use std::collections::HashSet;
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{Connection, OptionalExtension, Transaction, params};

use crate::error::AppError;
use crate::services::index::types_view::{
    PatternCard, PatternDetail, PatternEditRequest, PatternParticipantView,
};

struct DetectedOccurrence {
    id: String,
    pattern_id: &'static str,
    title: String,
    scale: &'static str,
    problem: String,
    mechanism: String,
    consequence: String,
    tradeoff: Option<String>,
    participants: Vec<DetectedParticipant>,
}

struct DetectedParticipant {
    role: &'static str,
    symbol_id: i64,
    rel_path: String,
    symbol_name: String,
    start_line: i64,
    excerpt: String,
}

pub fn detect_patterns(tx: &Transaction<'_>, project_id: i64) -> Result<(), AppError> {
    seed_pattern_definitions(tx)?;

    let mut detected = Vec::new();
    detect_stale_async_guards(tx, project_id, &mut detected)?;
    detect_ipc_boundaries(tx, project_id, &mut detected)?;
    detect_guarded_error_boundaries(tx, project_id, &mut detected)?;
    detect_shared_hubs(tx, project_id, &mut detected)?;

    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    let active_ids: HashSet<String> = detected.iter().map(|d| d.id.clone()).collect();

    for occ in &detected {
        let existing: Option<(i64, String)> = tx
            .query_row(
                "SELECT user_edited, status FROM pattern_occurrences WHERE id = ?1",
                [&occ.id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;

        match existing {
            Some((1, _)) => {
                // Preserve user wording while refreshing symbol links and timestamps.
                tx.execute(
                    "UPDATE pattern_occurrences SET updated_at = ?1 WHERE id = ?2",
                    params![now_ms, occ.id],
                )?;
            }
            Some((_, status)) => {
                let next_status = if status == "dismissed" {
                    "dismissed"
                } else {
                    "active"
                };
                tx.execute(
                    "UPDATE pattern_occurrences
                     SET title = ?1, scale = ?2, problem = ?3, mechanism = ?4, consequence = ?5,
                         tradeoff = ?6, status = ?7, updated_at = ?8
                     WHERE id = ?9",
                    params![
                        occ.title,
                        occ.scale,
                        occ.problem,
                        occ.mechanism,
                        occ.consequence,
                        occ.tradeoff,
                        next_status,
                        now_ms,
                        occ.id,
                    ],
                )?;
            }
            None => {
                tx.execute(
                    "INSERT INTO pattern_occurrences
                     (id, project_id, pattern_id, title, scale, problem, mechanism, consequence, tradeoff, origin, status, user_edited, updated_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, 'rule', 'active', 0, ?10)",
                    params![
                        occ.id,
                        project_id,
                        occ.pattern_id,
                        occ.title,
                        occ.scale,
                        occ.problem,
                        occ.mechanism,
                        occ.consequence,
                        occ.tradeoff,
                        now_ms,
                    ],
                )?;
            }
        }

        tx.execute(
            "DELETE FROM pattern_participants WHERE occurrence_id = ?1",
            [&occ.id],
        )?;
        for part in &occ.participants {
            tx.execute(
                "INSERT INTO pattern_participants (occurrence_id, role, symbol_id, rel_path, symbol_name, start_line, excerpt)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    occ.id,
                    part.role,
                    part.symbol_id,
                    part.rel_path,
                    part.symbol_name,
                    part.start_line,
                    part.excerpt,
                ],
            )?;
        }
    }

    // Clean up stale unedited rule occurrences; mark user-edited ones stale instead of deleting.
    let mut existing_rule_ids = Vec::new();
    {
        let mut stmt = tx.prepare(
            "SELECT id, user_edited FROM pattern_occurrences WHERE project_id = ?1 AND origin = 'rule'",
        )?;
        let rows = stmt.query_map([project_id], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
        })?;
        for row in rows {
            existing_rule_ids.push(row?);
        }
    }
    for (id, user_edited) in existing_rule_ids {
        if !active_ids.contains(&id) {
            if user_edited != 0 {
                tx.execute(
                    "UPDATE pattern_occurrences SET status = 'stale' WHERE id = ?1",
                    [&id],
                )?;
            } else {
                tx.execute("DELETE FROM pattern_occurrences WHERE id = ?1", [&id])?;
            }
        }
    }

    rebuild_patterns_fts(tx, project_id)?;
    Ok(())
}

pub fn list_patterns(
    connection: &Connection,
    project_id: Option<i64>,
    query: &str,
    include_dismissed: bool,
) -> Result<Vec<PatternCard>, AppError> {
    let status_clause = if include_dismissed {
        "o.status IN ('active', 'stale', 'dismissed')"
    } else {
        "o.status IN ('active', 'stale')"
    };
    let select = "SELECT o.id, o.project_id, pr.name, o.pattern_id, o.title, p.technical_name,
                         p.kind, o.scale, p.purpose, o.consequence, o.origin, o.status, o.user_edited,
                         (SELECT COUNT(*) FROM pattern_participants pp WHERE pp.occurrence_id = o.id)
                  FROM pattern_occurrences o
                  JOIN patterns p ON p.id = o.pattern_id
                  JOIN projects pr ON pr.id = o.project_id";

    let trimmed = query.trim();
    if trimmed.is_empty() {
        let sql = match project_id {
            Some(_) => format!(
                "{select} WHERE o.project_id = ?1 AND {status_clause} ORDER BY p.kind, o.title"
            ),
            None => format!("{select} WHERE {status_clause} ORDER BY pr.name, p.kind, o.title"),
        };
        let mut stmt = connection.prepare(&sql)?;
        let rows = match project_id {
            Some(pid) => stmt
                .query_map([pid], map_card)?
                .collect::<Result<Vec<_>, _>>()?,
            None => stmt
                .query_map([], map_card)?
                .collect::<Result<Vec<_>, _>>()?,
        };
        return Ok(rows);
    }

    let terms = trimmed
        .split(|c: char| !c.is_alphanumeric() && c != '_')
        .filter(|w| !w.is_empty() && w.len() <= 64)
        .take(16)
        .map(|w| format!("\"{w}\"*"))
        .collect::<Vec<_>>()
        .join(" OR ");
    if terms.is_empty() {
        return Ok(Vec::new());
    }

    let sql = match project_id {
        Some(_) => format!(
            "{select} JOIN patterns_fts f ON f.occurrence_id = o.id
             WHERE o.project_id = ?1 AND {status_clause} AND patterns_fts MATCH ?2
             ORDER BY bm25(patterns_fts, 0, 0, 5, 4, 2, 2, 1), o.title"
        ),
        None => format!(
            "{select} JOIN patterns_fts f ON f.occurrence_id = o.id
             WHERE {status_clause} AND patterns_fts MATCH ?1
             ORDER BY bm25(patterns_fts, 0, 0, 5, 4, 2, 2, 1), o.title"
        ),
    };
    let mut stmt = connection.prepare(&sql)?;
    let rows = match project_id {
        Some(pid) => stmt
            .query_map(params![pid, terms], map_card)?
            .collect::<Result<Vec<_>, _>>()?,
        None => stmt
            .query_map([terms], map_card)?
            .collect::<Result<Vec<_>, _>>()?,
    };
    Ok(rows)
}

pub fn get_pattern_detail(
    connection: &Connection,
    occurrence_id: &str,
) -> Result<PatternDetail, AppError> {
    let (card, definition, problem, mechanism, consequence, tradeoff) = connection.query_row(
        "SELECT o.id, o.project_id, pr.name, o.pattern_id, o.title, p.technical_name,
                p.kind, o.scale, p.purpose, o.consequence, o.origin, o.status, o.user_edited,
                (SELECT COUNT(*) FROM pattern_participants pp WHERE pp.occurrence_id = o.id),
                p.definition, o.problem, o.mechanism, o.tradeoff
         FROM pattern_occurrences o
         JOIN patterns p ON p.id = o.pattern_id
         JOIN projects pr ON pr.id = o.project_id
         WHERE o.id = ?1",
        [occurrence_id],
        |row| {
            let card = map_card(row)?;
            let consequence = card.consequence.clone();
            Ok((
                card,
                row.get::<_, String>(14)?,
                row.get::<_, String>(15)?,
                row.get::<_, String>(16)?,
                consequence,
                row.get::<_, Option<String>>(17)?,
            ))
        },
    )?;

    let mut stmt = connection.prepare(
        "SELECT id, role, symbol_id, rel_path, symbol_name, start_line, excerpt
         FROM pattern_participants WHERE occurrence_id = ?1 ORDER BY id",
    )?;
    let participants = stmt
        .query_map([occurrence_id], |row| {
            Ok(PatternParticipantView {
                id: row.get(0)?,
                role: row.get(1)?,
                symbol_id: row.get(2)?,
                rel_path: row.get(3)?,
                symbol_name: row.get(4)?,
                start_line: row.get::<_, i64>(5)? as u32,
                excerpt: row.get(6)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(PatternDetail {
        card,
        definition,
        problem,
        mechanism,
        consequence,
        tradeoff,
        participants,
    })
}

pub fn update_pattern_occurrence(
    connection: &mut Connection,
    edit: &PatternEditRequest,
) -> Result<PatternDetail, AppError> {
    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    let tx = connection.transaction()?;
    let project_id: i64 = tx.query_row(
        "SELECT project_id FROM pattern_occurrences WHERE id = ?1",
        [&edit.occurrence_id],
        |row| row.get(0),
    )?;
    tx.execute(
        "UPDATE pattern_occurrences
         SET title = ?1, problem = ?2, mechanism = ?3, consequence = ?4, tradeoff = ?5,
             user_edited = 1, updated_at = ?6
         WHERE id = ?7",
        params![
            edit.title.trim(),
            edit.problem.trim(),
            edit.mechanism.trim(),
            edit.consequence.trim(),
            edit.tradeoff
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty()),
            now_ms,
            edit.occurrence_id,
        ],
    )?;
    rebuild_patterns_fts(&tx, project_id)?;
    tx.commit()?;
    get_pattern_detail(connection, &edit.occurrence_id)
}

pub fn set_pattern_dismissed(
    connection: &Connection,
    occurrence_id: &str,
    dismissed: bool,
) -> Result<(), AppError> {
    let status = if dismissed { "dismissed" } else { "active" };
    connection.execute(
        "UPDATE pattern_occurrences SET status = ?1 WHERE id = ?2",
        params![status, occurrence_id],
    )?;
    Ok(())
}

fn seed_pattern_definitions(tx: &Transaction<'_>) -> Result<(), AppError> {
    let defs = [
        (
            "stale-async-guard",
            "Guard async work against stale results",
            "Async cancellation / generation guard",
            "Check request freshness after an await boundary before committing results to state.",
            "Concurrency",
            "prevent stale results; ignore outdated async responses; keep UI state consistent",
        ),
        (
            "ipc-command-boundary",
            "Cross-process IPC command boundary",
            "Tauri IPC invoke bridge",
            "Keep OS and filesystem work in a native command handler called across a typed invoke boundary.",
            "Architecture",
            "isolate native work; cross frontend backend boundary; typed IPC bridge",
        ),
        (
            "guarded-error-boundary",
            "Guarded error handling & early exit",
            "Defensive error boundary",
            "Combine explicit error capture with early-return guards so failures cannot corrupt state.",
            "Resilience",
            "handle errors cleanly; prevent invalid state; fail fast with guards",
        ),
        (
            "shared-architectural-hub",
            "Shared core abstraction",
            "High fan-in hub",
            "A central symbol depended on across multiple modules, acting as a structural anchor.",
            "Architecture",
            "central hub; shared contract; high impact refactor point",
        ),
    ];
    for (id, plain, tech, def, kind, purpose) in defs {
        tx.execute(
            "INSERT OR IGNORE INTO patterns (id, plain_title, technical_name, definition, kind, purpose)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![id, plain, tech, def, kind, purpose],
        )?;
    }
    Ok(())
}

fn detect_stale_async_guards(
    tx: &Transaction<'_>,
    project_id: i64,
    out: &mut Vec<DetectedOccurrence>,
) -> Result<(), AppError> {
    let mut stmt = tx.prepare(
        "SELECT s.id, s.qualified_name, f.rel_path, s.start_line,
                aw.start_line, aw.label, g.start_line, g.label
         FROM symbols s
         JOIN files f ON f.id = s.file_id
         JOIN pieces aw ON aw.symbol_id = s.id AND aw.kind = 'await'
         JOIN pieces g ON g.symbol_id = s.id AND g.kind = 'guard' AND g.order_index > aw.order_index
         WHERE s.project_id = ?1
         GROUP BY s.id
         ORDER BY f.rel_path, s.start_line
         LIMIT 25",
    )?;
    let rows = stmt.query_map([project_id], |row| {
        Ok((
            row.get::<_, i64>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, i64>(3)?,
            row.get::<_, i64>(4)?,
            row.get::<_, String>(5)?,
            row.get::<_, i64>(6)?,
            row.get::<_, String>(7)?,
        ))
    })?;
    for row in rows {
        let (sym_id, sym_name, rel_path, _sym_line, aw_line, aw_label, g_line, g_label) = row?;
        out.push(DetectedOccurrence {
            id: format!("p{project_id}:stale-async:{rel_path}:{sym_name}"),
            pattern_id: "stale-async-guard",
            title: format!("Guard async updates in {sym_name}"),
            scale: "Function",
            problem: format!(
                "{sym_name} awaits asynchronous work, during which state or user selection can change."
            ),
            mechanism: format!(
                "Awaits `{aw_label}` and immediately checks `{g_label}` before applying downstream updates."
            ),
            consequence: "Outdated or cancelled async responses exit early instead of overwriting fresher state.".into(),
            tradeoff: Some("Callers must maintain the guard condition consistently across every early return path.".into()),
            participants: vec![
                DetectedParticipant {
                    role: "Async suspension point",
                    symbol_id: sym_id,
                    rel_path: rel_path.clone(),
                    symbol_name: sym_name.clone(),
                    start_line: aw_line,
                    excerpt: aw_label,
                },
                DetectedParticipant {
                    role: "Post-await guard",
                    symbol_id: sym_id,
                    rel_path,
                    symbol_name: sym_name,
                    start_line: g_line,
                    excerpt: g_label,
                },
            ],
        });
    }
    Ok(())
}

fn detect_ipc_boundaries(
    tx: &Transaction<'_>,
    project_id: i64,
    out: &mut Vec<DetectedOccurrence>,
) -> Result<(), AppError> {
    let mut stmt = tx.prepare(
        "SELECT e.from_id, fsym.qualified_name, ff.rel_path, e.start_line,
                e.to_id, tsym.qualified_name, tf.rel_path, tsym.start_line, e.target_label, tsym.signature
         FROM edges e
         JOIN symbols fsym ON fsym.id = e.from_id
         JOIN files ff ON ff.id = fsym.file_id
         JOIN symbols tsym ON tsym.id = e.to_id
         JOIN files tf ON tf.id = tsym.file_id
         WHERE e.project_id = ?1 AND e.kind = 'crosses-boundary' AND e.resolution = 'resolved'
         GROUP BY e.from_id, e.to_id
         ORDER BY e.target_label
         LIMIT 30",
    )?;
    let rows = stmt.query_map([project_id], |row| {
        Ok((
            row.get::<_, i64>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, i64>(3)?,
            row.get::<_, i64>(4)?,
            row.get::<_, String>(5)?,
            row.get::<_, String>(6)?,
            row.get::<_, i64>(7)?,
            row.get::<_, String>(8)?,
            row.get::<_, String>(9)?,
        ))
    })?;
    for row in rows {
        let (from_id, from_name, from_path, from_line, to_id, to_name, to_path, to_line, cmd, sig) =
            row?;
        out.push(DetectedOccurrence {
            id: format!("p{project_id}:ipc:{from_path}:{from_name}->{cmd}"),
            pattern_id: "ipc-command-boundary",
            title: format!("Bridge `{cmd}` from {from_name} to Rust"),
            scale: "Process boundary",
            problem: format!(
                "{from_name} needs native host capabilities that should stay out of the UI layer."
            ),
            mechanism: format!(
                "Dispatches `invoke(\"{cmd}\")` across IPC into the Rust handler `{to_name}`."
            ),
            consequence: "Keeps UI rendering decoupled from native filesystem, SQLite, and process execution.".into(),
            tradeoff: Some("Parameters and return values must remain JSON-serializable across the boundary.".into()),
            participants: vec![
                DetectedParticipant {
                    role: "Frontend invoke caller",
                    symbol_id: from_id,
                    rel_path: from_path,
                    symbol_name: from_name,
                    start_line: from_line,
                    excerpt: format!("invoke(\"{cmd}\", ...)"),
                },
                DetectedParticipant {
                    role: "Rust command handler",
                    symbol_id: to_id,
                    rel_path: to_path,
                    symbol_name: to_name,
                    start_line: to_line,
                    excerpt: sig,
                },
            ],
        });
    }
    Ok(())
}

fn detect_guarded_error_boundaries(
    tx: &Transaction<'_>,
    project_id: i64,
    out: &mut Vec<DetectedOccurrence>,
) -> Result<(), AppError> {
    let mut stmt = tx.prepare(
        "SELECT s.id, s.qualified_name, f.rel_path, s.start_line,
                g.start_line, g.label, err.start_line, err.label
         FROM symbols s
         JOIN files f ON f.id = s.file_id
         JOIN pieces g ON g.symbol_id = s.id AND g.kind = 'guard'
         JOIN pieces err ON err.symbol_id = s.id AND err.kind = 'error-handle'
         WHERE s.project_id = ?1
           AND NOT EXISTS (SELECT 1 FROM pieces aw WHERE aw.symbol_id = s.id AND aw.kind = 'await')
         GROUP BY s.id
         ORDER BY f.rel_path, s.start_line
         LIMIT 20",
    )?;
    let rows = stmt.query_map([project_id], |row| {
        Ok((
            row.get::<_, i64>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, i64>(3)?,
            row.get::<_, i64>(4)?,
            row.get::<_, String>(5)?,
            row.get::<_, i64>(6)?,
            row.get::<_, String>(7)?,
        ))
    })?;
    for row in rows {
        let (sym_id, sym_name, rel_path, _line, g_line, g_label, e_line, e_label) = row?;
        out.push(DetectedOccurrence {
            id: format!("p{project_id}:error-guard:{rel_path}:{sym_name}"),
            pattern_id: "guarded-error-boundary",
            title: format!("Fail-fast guard & error boundary in {sym_name}"),
            scale: "Function",
            problem: format!(
                "{sym_name} performs fallible work that could fail or leave partial state on bad inputs."
            ),
            mechanism: format!(
                "Checks `{g_label}` early and handles failures explicitly around `{e_label}`."
            ),
            consequence: "Invalid inputs exit early and errors propagate cleanly without silent corruption.".into(),
            tradeoff: None,
            participants: vec![
                DetectedParticipant {
                    role: "Precondition guard",
                    symbol_id: sym_id,
                    rel_path: rel_path.clone(),
                    symbol_name: sym_name.clone(),
                    start_line: g_line,
                    excerpt: g_label,
                },
                DetectedParticipant {
                    role: "Error handling site",
                    symbol_id: sym_id,
                    rel_path,
                    symbol_name: sym_name,
                    start_line: e_line,
                    excerpt: e_label,
                },
            ],
        });
    }
    Ok(())
}

fn detect_shared_hubs(
    tx: &Transaction<'_>,
    project_id: i64,
    out: &mut Vec<DetectedOccurrence>,
) -> Result<(), AppError> {
    let mut stmt = tx.prepare(
        "SELECT s.id, s.qualified_name, f.rel_path, s.start_line, s.signature,
                COUNT(DISTINCT e.from_id) AS callers,
                COUNT(DISTINCT e.file_id) AS caller_files
         FROM symbols s
         JOIN files f ON f.id = s.file_id
         JOIN edges e ON e.project_id = s.project_id AND e.to_kind = 'symbol' AND e.to_id = s.id AND e.kind = 'calls'
         WHERE s.project_id = ?1 AND s.kind IN ('function', 'method', 'component', 'command')
         GROUP BY s.id
         HAVING callers >= 4 AND caller_files >= 2
         ORDER BY callers DESC, s.qualified_name
         LIMIT 12",
    )?;
    let rows = stmt.query_map([project_id], |row| {
        Ok((
            row.get::<_, i64>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, i64>(3)?,
            row.get::<_, String>(4)?,
            row.get::<_, i64>(5)?,
            row.get::<_, i64>(6)?,
        ))
    })?;
    for row in rows {
        let (sym_id, sym_name, rel_path, start_line, sig, callers, caller_files) = row?;
        out.push(DetectedOccurrence {
            id: format!("p{project_id}:hub:{rel_path}:{sym_name}"),
            pattern_id: "shared-architectural-hub",
            title: format!("Shared hub `{sym_name}` ({callers} callers)"),
            scale: "Subsystem",
            problem: format!(
                "Multiple modules ({caller_files} files) depend on the same capability."
            ),
            mechanism: format!(
                "Centralizes behavior behind `{sym_name}`, invoked from {callers} distinct call sites."
            ),
            consequence: "Changes here fan out widely; inspecting its incoming lane reveals the blast radius immediately.".into(),
            tradeoff: Some("High fan-in reduces duplication but raises change-coordination cost.".into()),
            participants: vec![DetectedParticipant {
                role: "Central hub definition",
                symbol_id: sym_id,
                rel_path,
                symbol_name: sym_name,
                start_line,
                excerpt: sig,
            }],
        });
    }
    Ok(())
}

fn rebuild_patterns_fts(tx: &Transaction<'_>, project_id: i64) -> Result<(), AppError> {
    tx.execute(
        "DELETE FROM patterns_fts WHERE project_id = ?1",
        [project_id],
    )?;
    tx.execute(
        "INSERT INTO patterns_fts (occurrence_id, project_id, title, technical_name, kind, purpose, body)
         SELECT o.id, o.project_id, o.title, p.technical_name, p.kind, p.purpose,
                o.problem || ' ' || o.mechanism || ' ' || o.consequence || ' ' || COALESCE(o.tradeoff, '') || ' ' || p.definition
         FROM pattern_occurrences o
         JOIN patterns p ON p.id = o.pattern_id
         WHERE o.project_id = ?1",
        [project_id],
    )?;
    Ok(())
}

fn map_card(row: &rusqlite::Row<'_>) -> rusqlite::Result<PatternCard> {
    Ok(PatternCard {
        occurrence_id: row.get(0)?,
        project_id: row.get(1)?,
        project_name: row.get(2)?,
        pattern_id: row.get(3)?,
        title: row.get(4)?,
        technical_name: row.get(5)?,
        kind: row.get(6)?,
        scale: row.get(7)?,
        purpose: row.get(8)?,
        consequence: row.get(9)?,
        origin: row.get(10)?,
        status: row.get(11)?,
        user_edited: row.get::<_, i64>(12)? != 0,
        participant_count: row.get::<_, i64>(13)? as usize,
    })
}
