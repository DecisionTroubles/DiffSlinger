use std::collections::{BTreeSet, HashMap, HashSet};
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{Connection, OptionalExtension, params};

use crate::error::AppError;
use crate::services::index::types_view::{
    FlowStep, InlineCallSite, ReadingMark, SkeletonStep, SymbolReaderData,
};
use crate::services::index::{flows, method_details};

struct LoadedSymbol {
    id: i64,
    file_id: i64,
    name: String,
    qualified_name: String,
    kind: String,
    signature: String,
    rel_path: String,
    language: String,
    start_line: u32,
    end_line: u32,
    is_exported: bool,
    layer: String,
}

pub fn get_symbol_reader_data(
    connection: &Connection,
    project_id: i64,
    symbol_id: i64,
) -> Result<SymbolReaderData, AppError> {
    let sym = load_symbol(connection, project_id, symbol_id)?;
    let (in_count, out_count) = edge_counts(connection, project_id, symbol_id)?;
    let symbol_step = to_step(&sym, None, in_count, out_count);

    let inline_calls = load_inline_calls(connection, project_id, symbol_id)?;
    let mut call_by_byte: HashMap<usize, &InlineCallSite> = HashMap::new();
    let mut call_by_line_target: HashMap<(u32, String), &InlineCallSite> = HashMap::new();
    for call in &inline_calls {
        call_by_byte.insert(call.start_byte, call);
        call_by_line_target.insert((call.line, call.target_label.clone()), call);
    }

    let (skeleton, mut signal_set, sinks, branch_count) =
        build_skeleton_and_signals(connection, symbol_id, &call_by_byte, &call_by_line_target)?;
    signal_set.insert(sym.start_line);
    for call in &inline_calls {
        signal_set.insert(call.line);
    }

    let callers = load_neighbors(connection, project_id, symbol_id, true)?;
    let callees = load_neighbors(connection, project_id, symbol_id, false)?;

    let mark: Option<(i64, String)> = connection
        .query_row(
            "SELECT understood, note FROM reading_marks
             WHERE project_id = ?1 AND qualified_name = ?2 AND symbol_kind = ?3",
            params![project_id, sym.qualified_name, sym.kind],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    let (understood, note) = mark
        .map(|(u, n)| (u != 0, n))
        .unwrap_or((false, String::new()));

    let details = method_details::build_method_details(
        connection,
        project_id,
        sym.id,
        &sym.name,
        &sym.kind,
        &sym.signature,
        &sym.rel_path,
        &sym.language,
        sym.start_line,
        sym.end_line,
        sym.is_exported,
        &skeleton,
        &sinks,
        branch_count,
    )?;

    Ok(SymbolReaderData {
        symbol: symbol_step,
        signature: sym.signature,
        inline_calls,
        skeleton,
        signal_lines: signal_set.into_iter().collect(),
        callers,
        callees,
        sinks,
        understood,
        note,
        details,
    })
}

pub fn set_reading_mark(
    connection: &Connection,
    project_id: i64,
    symbol_id: i64,
    understood: bool,
    note: &str,
) -> Result<ReadingMark, AppError> {
    let (qualified_name, kind): (String, String) = connection.query_row(
        "SELECT qualified_name, kind FROM symbols WHERE project_id = ?1 AND id = ?2",
        params![project_id, symbol_id],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    let clean_note = note.trim().to_owned();
    if !understood && clean_note.is_empty() {
        connection.execute(
            "DELETE FROM reading_marks
             WHERE project_id = ?1 AND qualified_name = ?2 AND symbol_kind = ?3",
            params![project_id, qualified_name, kind],
        )?;
    } else {
        connection.execute(
            "INSERT INTO reading_marks (project_id, qualified_name, symbol_kind, understood, note, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(project_id, qualified_name, symbol_kind)
             DO UPDATE SET understood = excluded.understood, note = excluded.note, updated_at = excluded.updated_at",
            params![
                project_id,
                qualified_name,
                kind,
                i64::from(understood),
                clean_note,
                now_ms
            ],
        )?;
    }
    Ok(ReadingMark {
        symbol_id,
        qualified_name,
        kind,
        understood,
        note: clean_note,
    })
}

pub fn list_reading_marks(
    connection: &Connection,
    project_id: i64,
) -> Result<Vec<ReadingMark>, AppError> {
    let mut stmt = connection.prepare(
        "SELECT s.id, rm.qualified_name, rm.symbol_kind, rm.understood, rm.note
         FROM reading_marks rm
         JOIN symbols s
           ON s.project_id = rm.project_id
          AND s.qualified_name = rm.qualified_name
          AND s.kind = rm.symbol_kind
         WHERE rm.project_id = ?1
         ORDER BY rm.updated_at DESC",
    )?;
    let rows = stmt
        .query_map([project_id], |row| {
            Ok(ReadingMark {
                symbol_id: row.get(0)?,
                qualified_name: row.get(1)?,
                kind: row.get(2)?,
                understood: row.get::<_, i64>(3)? != 0,
                note: row.get(4)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

fn load_inline_calls(
    connection: &Connection,
    project_id: i64,
    symbol_id: i64,
) -> Result<Vec<InlineCallSite>, AppError> {
    let mut stmt = connection.prepare(
        "SELECT e.start_line, e.start_byte, e.target_label, s.id, s.name, s.qualified_name,
                f.rel_path, s.kind, e.kind
         FROM edges e
         JOIN symbols s ON e.to_kind = 'symbol' AND s.id = e.to_id
         JOIN files f ON f.id = s.file_id
         WHERE e.project_id = ?1
           AND e.from_kind = 'symbol' AND e.from_id = ?2
           AND e.to_id IS NOT NULL AND e.to_id != ?2
           AND e.kind IN ('calls', 'crosses-boundary')
         ORDER BY e.start_line, e.start_byte",
    )?;
    let rows = stmt.query_map(params![project_id, symbol_id], |row| {
        let target_path: String = row.get(6)?;
        let target_kind: String = row.get(7)?;
        let target_layer = flows::infer_layer(&target_path, &target_kind).to_owned();
        Ok(InlineCallSite {
            line: row.get::<_, i64>(0)? as u32,
            start_byte: row.get::<_, i64>(1)? as usize,
            target_label: row.get(2)?,
            target_symbol_id: row.get(3)?,
            target_name: row.get(4)?,
            target_qualified_name: row.get(5)?,
            target_path,
            target_layer,
            target_kind,
            edge_kind: row.get(8)?,
        })
    })?;

    let mut out: Vec<InlineCallSite> = Vec::new();
    let mut seen: HashMap<(u32, i64), usize> = HashMap::new();
    for row in rows {
        let site = row?;
        let key = (site.line, site.target_symbol_id);
        if let Some(&idx) = seen.get(&key) {
            if site.edge_kind == "crosses-boundary" && out[idx].edge_kind != "crosses-boundary" {
                out[idx] = site;
            }
        } else {
            seen.insert(key, out.len());
            out.push(site);
        }
    }
    Ok(out)
}

fn build_skeleton_and_signals(
    connection: &Connection,
    symbol_id: i64,
    call_by_byte: &HashMap<usize, &InlineCallSite>,
    call_by_line_target: &HashMap<(u32, String), &InlineCallSite>,
) -> Result<(Vec<SkeletonStep>, BTreeSet<u32>, Vec<String>, usize), AppError> {
    let mut stmt = connection.prepare(
        "SELECT kind, label, target_label, start_byte, start_line, end_line
         FROM pieces WHERE symbol_id = ?1 ORDER BY start_byte, order_index",
    )?;
    let rows = stmt.query_map([symbol_id], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, Option<String>>(2)?,
            row.get::<_, i64>(3)? as usize,
            row.get::<_, i64>(4)? as u32,
            row.get::<_, i64>(5)? as u32,
        ))
    })?;

    let mut steps: Vec<SkeletonStep> = Vec::new();
    let mut signal_lines: BTreeSet<u32> = BTreeSet::new();
    let mut sinks: BTreeSet<String> = BTreeSet::new();
    let mut guard_lines: HashSet<u32> = HashSet::new();
    let mut seen_keys: HashSet<(u32, String, Option<i64>)> = HashSet::new();
    let mut branch_count = 0usize;

    for row in rows {
        let (kind, raw_label, target_label, start_byte, start_line, end_line) = row?;
        let sink = detect_piece_sink(&kind, &raw_label, target_label.as_deref());
        if let Some(s) = &sink {
            sinks.insert(s.clone());
        }

        let resolved = call_by_byte.get(&start_byte).copied().or_else(|| {
            target_label
                .as_ref()
                .and_then(|t| call_by_line_target.get(&(start_line, t.clone())).copied())
        });

        match kind.as_str() {
            "ipc-invoke" => {
                signal_lines.insert(start_line);
                let target_id = resolved.map(|c| c.target_symbol_id);
                let label = resolved
                    .map(|c| format!("IPC → {}", c.target_name))
                    .or_else(|| target_label.as_ref().map(|t| format!("IPC → {t}")))
                    .unwrap_or_else(|| clean_short_label(&raw_label, 64));
                push_unique_step(
                    &mut steps,
                    &mut seen_keys,
                    SkeletonStep {
                        kind: "ipc-invoke".into(),
                        label,
                        start_line,
                        end_line,
                        target_symbol_id: target_id,
                        target_name: resolved.map(|c| c.target_name.clone()),
                        target_path: resolved.map(|c| c.target_path.clone()),
                        edge_kind: Some("crosses-boundary".into()),
                        sink: Some("IPC".into()),
                    },
                );
            }
            "call" => {
                if let Some(call) = resolved {
                    signal_lines.insert(start_line);
                    let is_ipc = call.edge_kind == "crosses-boundary";
                    push_unique_step(
                        &mut steps,
                        &mut seen_keys,
                        SkeletonStep {
                            kind: if is_ipc { "ipc-invoke" } else { "call" }.into(),
                            label: if is_ipc {
                                format!("IPC → {}", call.target_name)
                            } else {
                                call.target_qualified_name.clone()
                            },
                            start_line,
                            end_line,
                            target_symbol_id: Some(call.target_symbol_id),
                            target_name: Some(call.target_name.clone()),
                            target_path: Some(call.target_path.clone()),
                            edge_kind: Some(call.edge_kind.clone()),
                            sink,
                        },
                    );
                } else if let Some(sink_name) = sink {
                    signal_lines.insert(start_line);
                    let label = target_label
                        .as_deref()
                        .map(|t| format!("{sink_name}: {t}()"))
                        .unwrap_or_else(|| clean_short_label(&raw_label, 64));
                    push_unique_step(
                        &mut steps,
                        &mut seen_keys,
                        SkeletonStep {
                            kind: "sink".into(),
                            label,
                            start_line,
                            end_line,
                            target_symbol_id: None,
                            target_name: None,
                            target_path: None,
                            edge_kind: None,
                            sink: Some(sink_name),
                        },
                    );
                }
            }
            "state-write" => {
                signal_lines.insert(start_line);
                let label = target_label
                    .as_deref()
                    .map(|t| format!("{t}(…)"))
                    .unwrap_or_else(|| clean_short_label(&raw_label, 64));
                push_unique_step(
                    &mut steps,
                    &mut seen_keys,
                    SkeletonStep {
                        kind: "state-write".into(),
                        label,
                        start_line,
                        end_line,
                        target_symbol_id: resolved.map(|c| c.target_symbol_id),
                        target_name: resolved.map(|c| c.target_name.clone()),
                        target_path: resolved.map(|c| c.target_path.clone()),
                        edge_kind: resolved.map(|c| c.edge_kind.clone()),
                        sink: Some("State".into()),
                    },
                );
            }
            "guard" => {
                signal_lines.insert(start_line);
                guard_lines.insert(start_line);
                push_unique_step(
                    &mut steps,
                    &mut seen_keys,
                    SkeletonStep {
                        kind: "guard".into(),
                        label: extract_guard_condition(&raw_label),
                        start_line,
                        end_line,
                        target_symbol_id: None,
                        target_name: None,
                        target_path: None,
                        edge_kind: None,
                        sink: None,
                    },
                );
            }
            "branch" => {
                branch_count += 1;
                signal_lines.insert(start_line);
            }
            "error-handle" => {
                if end_line > start_line {
                    signal_lines.insert(start_line);
                    push_unique_step(
                        &mut steps,
                        &mut seen_keys,
                        SkeletonStep {
                            kind: "error-handle".into(),
                            label: extract_error_header(&raw_label),
                            start_line,
                            end_line,
                            target_symbol_id: None,
                            target_name: None,
                            target_path: None,
                            edge_kind: None,
                            sink: None,
                        },
                    );
                }
            }
            "return" => {
                if !guard_lines.contains(&start_line) {
                    signal_lines.insert(start_line);
                    let trimmed = raw_label.trim();
                    if trimmed != "return;" && trimmed != "return" {
                        push_unique_step(
                            &mut steps,
                            &mut seen_keys,
                            SkeletonStep {
                                kind: "return".into(),
                                label: clean_short_label(trimmed, 64),
                                start_line,
                                end_line,
                                target_symbol_id: None,
                                target_name: None,
                                target_path: None,
                                edge_kind: None,
                                sink: None,
                            },
                        );
                    }
                }
            }
            _ => {}
        }
    }

    Ok((
        steps,
        signal_lines,
        sinks.into_iter().collect(),
        branch_count,
    ))
}

fn push_unique_step(
    steps: &mut Vec<SkeletonStep>,
    seen: &mut HashSet<(u32, String, Option<i64>)>,
    step: SkeletonStep,
) {
    let key = (step.start_line, step.kind.clone(), step.target_symbol_id);
    if seen.insert(key) {
        steps.push(step);
    }
}

fn detect_piece_sink(kind: &str, label: &str, target: Option<&str>) -> Option<String> {
    if kind == "ipc-invoke" {
        return Some("IPC".into());
    }
    if kind == "state-write" {
        return Some("State".into());
    }
    let lower = format!("{label} {}", target.unwrap_or("")).to_ascii_lowercase();
    if lower.contains("execute")
        || lower.contains("query_row")
        || lower.contains("prepare(")
        || lower.contains("sqlite")
        || lower.contains("sqlx")
        || lower.contains("sqlalchemy")
        || lower.contains("psycopg")
        || lower.contains("prisma")
        || lower.contains("db.query")
        || lower.contains("db.exec")
    {
        Some("Database".into())
    } else if lower.contains("fetch(")
        || lower.contains("axios")
        || lower.contains("reqwest")
        || lower.contains("httpx")
        || lower.contains("requests.")
        || lower.contains("http.get")
        || lower.contains("http.post")
    {
        Some("HTTP / API".into())
    } else if lower.contains("hidden_command")
        || lower.contains("\"git\"")
        || lower.contains("subprocess")
        || lower.contains("exec.command")
        || lower.contains("command::new")
    {
        Some("OS / Process".into())
    } else if lower.contains("fs::")
        || lower.contains("read_to_string")
        || lower.contains("os.open")
        || lower.contains("os.readfile")
        || lower.contains("pathlib")
    {
        Some("Filesystem".into())
    } else if lower.contains("localstorage") || lower.contains("redis") {
        Some("Cache / Storage".into())
    } else {
        None
    }
}

fn extract_guard_condition(raw: &str) -> String {
    let head = raw
        .split('{')
        .next()
        .unwrap_or(raw)
        .split("return")
        .next()
        .unwrap_or(raw)
        .trim();
    clean_short_label(head, 68)
}

fn extract_error_header(raw: &str) -> String {
    let head = raw.split('{').next().unwrap_or(raw).trim();
    if head.is_empty() {
        "error boundary".into()
    } else {
        clean_short_label(head, 56)
    }
}

fn clean_short_label(raw: &str, max_chars: usize) -> String {
    let collapsed = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    let count = collapsed.chars().count();
    if count <= max_chars {
        collapsed
    } else {
        let mut s: String = collapsed
            .chars()
            .take(max_chars.saturating_sub(1))
            .collect();
        s.push('…');
        s
    }
}

fn load_symbol(
    connection: &Connection,
    project_id: i64,
    symbol_id: i64,
) -> Result<LoadedSymbol, AppError> {
    Ok(connection.query_row(
        "SELECT s.id, s.file_id, s.name, s.qualified_name, s.kind, s.signature, f.rel_path,
                f.language, s.start_line, s.end_line, s.is_exported
         FROM symbols s JOIN files f ON f.id = s.file_id
         WHERE s.project_id = ?1 AND s.id = ?2",
        params![project_id, symbol_id],
        |row| {
            let rel_path: String = row.get(6)?;
            let kind: String = row.get(4)?;
            let layer = flows::infer_layer(&rel_path, &kind).to_owned();
            Ok(LoadedSymbol {
                id: row.get(0)?,
                file_id: row.get(1)?,
                name: row.get(2)?,
                qualified_name: row.get(3)?,
                kind,
                signature: row.get(5)?,
                rel_path,
                language: row.get(7)?,
                start_line: row.get::<_, i64>(8)? as u32,
                end_line: row.get::<_, i64>(9)? as u32,
                is_exported: row.get::<_, i64>(10)? != 0,
                layer,
            })
        },
    )?)
}

fn edge_counts(
    connection: &Connection,
    project_id: i64,
    symbol_id: i64,
) -> Result<(usize, usize), AppError> {
    let inc: i64 = connection.query_row(
        "SELECT COUNT(*) FROM edges WHERE project_id = ?1 AND to_kind = 'symbol' AND to_id = ?2 AND kind IN ('calls', 'crosses-boundary')",
        params![project_id, symbol_id],
        |row| row.get(0),
    )?;
    let outc: i64 = connection.query_row(
        "SELECT COUNT(*) FROM edges WHERE project_id = ?1 AND from_kind = 'symbol' AND from_id = ?2 AND kind IN ('calls', 'crosses-boundary')",
        params![project_id, symbol_id],
        |row| row.get(0),
    )?;
    Ok((inc as usize, outc as usize))
}

fn load_neighbors(
    connection: &Connection,
    project_id: i64,
    symbol_id: i64,
    incoming: bool,
) -> Result<Vec<FlowStep>, AppError> {
    let sql = if incoming {
        "SELECT DISTINCT s.id, s.file_id, s.name, s.qualified_name, s.kind, s.signature, f.rel_path,
                f.language, s.start_line, s.end_line, s.is_exported, e.kind
         FROM edges e
         JOIN symbols s ON e.from_kind = 'symbol' AND s.id = e.from_id
         JOIN files f ON f.id = s.file_id
         WHERE e.project_id = ?1 AND e.to_kind = 'symbol' AND e.to_id = ?2
           AND e.from_id != ?2 AND e.kind IN ('calls', 'crosses-boundary')
         LIMIT 24"
    } else {
        "SELECT DISTINCT s.id, s.file_id, s.name, s.qualified_name, s.kind, s.signature, f.rel_path,
                f.language, s.start_line, s.end_line, s.is_exported, e.kind
         FROM edges e
         JOIN symbols s ON e.to_kind = 'symbol' AND s.id = e.to_id
         JOIN files f ON f.id = s.file_id
         WHERE e.project_id = ?1 AND e.from_kind = 'symbol' AND e.from_id = ?2
           AND e.to_id != ?2 AND e.kind IN ('calls', 'crosses-boundary')
         LIMIT 24"
    };
    let mut stmt = connection.prepare(sql)?;
    let rows = stmt.query_map(params![project_id, symbol_id], |row| {
        let rel_path: String = row.get(6)?;
        let kind: String = row.get(4)?;
        let layer = flows::infer_layer(&rel_path, &kind).to_owned();
        Ok((
            LoadedSymbol {
                id: row.get(0)?,
                file_id: row.get(1)?,
                name: row.get(2)?,
                qualified_name: row.get(3)?,
                kind,
                signature: row.get(5)?,
                rel_path,
                language: row.get(7)?,
                start_line: row.get::<_, i64>(8)? as u32,
                end_line: row.get::<_, i64>(9)? as u32,
                is_exported: row.get::<_, i64>(10)? != 0,
                layer,
            },
            row.get::<_, String>(11)?,
        ))
    })?;
    let mut out = Vec::new();
    for row in rows {
        let (sym, edge_kind) = row?;
        let (inc, outc) = edge_counts(connection, project_id, sym.id)?;
        out.push(to_step(&sym, Some(edge_kind), inc, outc));
    }
    Ok(out)
}

fn to_step(sym: &LoadedSymbol, edge_kind: Option<String>, inc: usize, outc: usize) -> FlowStep {
    FlowStep {
        symbol_id: sym.id,
        file_id: sym.file_id,
        name: sym.name.clone(),
        qualified_name: sym.qualified_name.clone(),
        kind: sym.kind.clone(),
        rel_path: sym.rel_path.clone(),
        start_line: sym.start_line,
        end_line: sym.end_line,
        layer: sym.layer.clone(),
        edge_kind,
        incoming_count: inc,
        outgoing_count: outc,
    }
}
