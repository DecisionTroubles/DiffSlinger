use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use rusqlite::{Connection, params};

use crate::error::AppError;
use crate::services::index::types::{
    ClusterEntry, CodeSpan, EdgeView, Neighborhood, PieceSummary, SearchHit, SymbolSummary,
};

pub fn search_code(
    connection: &Connection,
    project_id: i64,
    query: &str,
    limit: usize,
) -> Result<Vec<SearchHit>, AppError> {
    let limit = limit.clamp(1, 100) as i64;
    let terms = query
        .split(|c: char| !c.is_alphanumeric() && c != '_')
        .filter(|w| !w.is_empty() && w.len() <= 64)
        .take(16)
        .map(|w| format!("\"{w}\"*"))
        .collect::<Vec<_>>()
        .join(" OR ");
    if terms.is_empty() {
        return Ok(Vec::new());
    }
    let mut stmt = connection.prepare(
        "SELECT s.id, s.file_id, s.name, s.qualified_name, s.kind, f.rel_path, s.start_line, s.signature
         FROM symbols_fts fts
         JOIN symbols s ON s.id = fts.symbol_id
         JOIN files f ON f.id = s.file_id
         WHERE fts.project_id = ?1 AND symbols_fts MATCH ?2
         ORDER BY (s.name = ?3 COLLATE NOCASE) DESC,
                  bm25(symbols_fts, 0, 0, 5, 4, 2, 1),
                  s.start_line
         LIMIT ?4",
    )?;
    let hits = stmt
        .query_map(params![project_id, terms, query.trim(), limit], |row| {
            Ok(SearchHit {
                symbol_id: row.get(0)?,
                file_id: row.get(1)?,
                name: row.get(2)?,
                qualified_name: row.get(3)?,
                kind: row.get(4)?,
                rel_path: row.get(5)?,
                start_line: row.get::<_, i64>(6)? as u32,
                signature: row.get(7)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(hits)
}

pub fn list_clusters(
    connection: &Connection,
    project_id: i64,
    prefix: &str,
) -> Result<Vec<ClusterEntry>, AppError> {
    let clean_prefix = prefix.trim_matches('/');
    let mut stmt = connection.prepare(
        "SELECT f.id, f.rel_path, (SELECT COUNT(*) FROM symbols s WHERE s.file_id = f.id)
         FROM files f WHERE f.project_id = ?1 ORDER BY f.rel_path",
    )?;
    let rows = stmt.query_map([project_id], |row| {
        Ok((
            row.get::<_, i64>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, i64>(2)? as usize,
        ))
    })?;

    let mut dirs: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let mut files: Vec<ClusterEntry> = Vec::new();
    for row in rows {
        let (file_id, rel_path, sym_count) = row?;
        let remainder = if clean_prefix.is_empty() {
            rel_path.as_str()
        } else {
            let Some(rest) = rel_path
                .strip_prefix(clean_prefix)
                .and_then(|r| r.strip_prefix('/'))
            else {
                continue;
            };
            rest
        };
        if let Some((dir_name, _)) = remainder.split_once('/') {
            let entry = dirs.entry(dir_name.to_owned()).or_insert((0, 0));
            entry.0 += 1;
            entry.1 += sym_count;
        } else {
            let name = remainder.to_owned();
            files.push(ClusterEntry {
                path: rel_path,
                name,
                is_dir: false,
                file_id: Some(file_id),
                file_count: 1,
                symbol_count: sym_count,
            });
        }
    }

    let mut result: Vec<ClusterEntry> = dirs
        .into_iter()
        .map(|(name, (file_count, symbol_count))| {
            let path = if clean_prefix.is_empty() {
                name.clone()
            } else {
                format!("{clean_prefix}/{name}")
            };
            ClusterEntry {
                path,
                name,
                is_dir: true,
                file_id: None,
                file_count,
                symbol_count,
            }
        })
        .collect();
    result.extend(files);
    Ok(result)
}

pub fn get_neighborhood(
    connection: &Connection,
    project_id: i64,
    focus_kind: &str,
    focus_id: i64,
    max_neighbors: usize,
) -> Result<Neighborhood, AppError> {
    let cap = max_neighbors.clamp(1, 200) as i64;
    let (focus_symbol, focus_file_path) = if focus_kind == "symbol" {
        let sym = connection.query_row(
            "SELECT s.id, s.file_id, f.rel_path, s.kind, s.name, s.qualified_name, s.signature,
                    s.start_byte, s.end_byte, s.start_line, s.end_line, s.is_exported
             FROM symbols s JOIN files f ON f.id = s.file_id
             WHERE s.project_id = ?1 AND s.id = ?2",
            params![project_id, focus_id],
            |row| {
                Ok(SymbolSummary {
                    id: row.get(0)?,
                    file_id: row.get(1)?,
                    rel_path: row.get(2)?,
                    kind: row.get(3)?,
                    name: row.get(4)?,
                    qualified_name: row.get(5)?,
                    signature: row.get(6)?,
                    start_byte: row.get::<_, i64>(7)? as usize,
                    end_byte: row.get::<_, i64>(8)? as usize,
                    start_line: row.get::<_, i64>(9)? as u32,
                    end_line: row.get::<_, i64>(10)? as u32,
                    is_exported: row.get::<_, i64>(11)? != 0,
                })
            },
        )?;
        let path = sym.rel_path.clone();
        (Some(sym), path)
    } else {
        let path: String = connection.query_row(
            "SELECT rel_path FROM files WHERE project_id = ?1 AND id = ?2",
            params![project_id, focus_id],
            |row| row.get(0),
        )?;
        (None, path)
    };

    let pieces = if focus_kind == "symbol" {
        let mut stmt = connection.prepare(
            "SELECT id, kind, label, target_label, order_index, start_byte, end_byte, start_line, end_line
             FROM pieces WHERE symbol_id = ?1 ORDER BY order_index",
        )?;
        stmt.query_map([focus_id], |row| {
            Ok(PieceSummary {
                id: row.get(0)?,
                kind: row.get(1)?,
                label: row.get(2)?,
                target_label: row.get(3)?,
                order_index: row.get::<_, i64>(4)? as usize,
                start_byte: row.get::<_, i64>(5)? as usize,
                end_byte: row.get::<_, i64>(6)? as usize,
                start_line: row.get::<_, i64>(7)? as u32,
                end_line: row.get::<_, i64>(8)? as u32,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?
    } else {
        Vec::new()
    };

    let incoming_total: i64 = connection.query_row(
        "SELECT COUNT(*) FROM edges WHERE project_id = ?1 AND to_kind = ?2 AND to_id = ?3 AND kind != 'defines'",
        params![project_id, focus_kind, focus_id],
        |row| row.get(0),
    )?;
    let incoming = query_edges(
        connection,
        "SELECT e.id, e.kind, e.resolution, e.target_label, e.from_kind, e.from_id,
                COALESCE(s.qualified_name, f.rel_path, e.target_label),
                COALESCE(sf.rel_path, f.rel_path), s.kind, e.start_byte, e.start_line
         FROM edges e
         LEFT JOIN symbols s ON e.from_kind = 'symbol' AND s.id = e.from_id
         LEFT JOIN files sf ON sf.id = s.file_id
         LEFT JOIN files f ON e.from_kind = 'file' AND f.id = e.from_id
         WHERE e.project_id = ?1 AND e.to_kind = ?2 AND e.to_id = ?3 AND e.kind != 'defines'
         ORDER BY e.kind, e.start_line LIMIT ?4",
        params![project_id, focus_kind, focus_id, cap],
    )?;

    let outgoing_total: i64 = connection.query_row(
        "SELECT COUNT(*) FROM edges WHERE project_id = ?1 AND from_kind = ?2 AND from_id = ?3",
        params![project_id, focus_kind, focus_id],
        |row| row.get(0),
    )?;
    let outgoing = query_edges(
        connection,
        "SELECT e.id, e.kind, e.resolution, e.target_label, e.to_kind, e.to_id,
                COALESCE(s.qualified_name, f.rel_path, e.target_label),
                COALESCE(sf.rel_path, f.rel_path), s.kind, e.start_byte, e.start_line
         FROM edges e
         LEFT JOIN symbols s ON e.to_kind = 'symbol' AND s.id = e.to_id
         LEFT JOIN files sf ON sf.id = s.file_id
         LEFT JOIN files f ON e.to_kind = 'file' AND f.id = e.to_id
         WHERE e.project_id = ?1 AND e.from_kind = ?2 AND e.from_id = ?3
         ORDER BY e.start_byte LIMIT ?4",
        params![project_id, focus_kind, focus_id, cap],
    )?;

    Ok(Neighborhood {
        focus_kind: focus_kind.to_owned(),
        focus_id,
        focus_symbol,
        focus_file_path,
        pieces,
        incoming,
        incoming_total: incoming_total as usize,
        outgoing,
        outgoing_total: outgoing_total as usize,
    })
}

pub fn get_code_span(
    connection: &Connection,
    project_id: i64,
    file_id: i64,
    start_line: u32,
    end_line: u32,
    context_lines: u32,
) -> Result<CodeSpan, AppError> {
    let (root_path, rel_path, language): (String, String, String) = connection.query_row(
        "SELECT p.root_path, f.rel_path, f.language
         FROM files f JOIN projects p ON p.id = f.project_id
         WHERE p.id = ?1 AND f.id = ?2",
        params![project_id, file_id],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    )?;
    let root = Path::new(&root_path).canonicalize()?;
    let full = root.join(&rel_path).canonicalize()?;
    if !full.starts_with(&root) {
        return Err(AppError::PathOutsideRepository(rel_path));
    }
    let source = fs::read_to_string(&full)?;
    let lines: Vec<&str> = source.lines().collect();
    if lines.is_empty() {
        return Ok(CodeSpan {
            rel_path,
            language,
            start_line: 1,
            end_line: 1,
            highlight_start_line: 1,
            highlight_end_line: 1,
            content: String::new(),
        });
    }
    let total = lines.len() as u32;
    let hi_start = start_line.clamp(1, total);
    let hi_end = end_line.clamp(hi_start, total);
    let from = hi_start.saturating_sub(context_lines).max(1);
    let to = hi_end.saturating_add(context_lines).min(total);
    let content = lines[(from - 1) as usize..to as usize].join("\n");
    Ok(CodeSpan {
        rel_path,
        language,
        start_line: from,
        end_line: to,
        highlight_start_line: hi_start,
        highlight_end_line: hi_end,
        content,
    })
}

fn query_edges(
    connection: &Connection,
    sql: &str,
    params: impl rusqlite::Params,
) -> Result<Vec<EdgeView>, AppError> {
    let mut stmt = connection.prepare(sql)?;
    let rows = stmt
        .query_map(params, |row| {
            Ok(EdgeView {
                id: row.get(0)?,
                kind: row.get(1)?,
                resolution: row.get(2)?,
                target_label: row.get(3)?,
                peer_kind: row.get(4)?,
                peer_id: row.get(5)?,
                peer_name: row.get(6)?,
                peer_path: row.get(7)?,
                peer_symbol_kind: row.get(8)?,
                start_byte: row.get::<_, i64>(9)? as usize,
                start_line: row.get::<_, i64>(10)? as u32,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}
