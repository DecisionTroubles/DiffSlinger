use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};

use crate::error::AppError;
use crate::services::index::parser;
use crate::services::index::patterns;
use crate::services::index::resolver;
use crate::services::index::scanner;
use crate::services::index::types::{
    EdgeKind, IndexStats, NodeKind, PARSER_VERSION, ParsedFile, ProjectSummary, Resolution,
};

const SCHEMA_VERSION: i64 = 3;

pub fn open_db(directory: &Path) -> Result<Connection, AppError> {
    fs::create_dir_all(directory)?;
    let path = directory.join("code_index.sqlite3");
    let connection = Connection::open(&path)?;
    let version = schema_version(&connection)?;
    if version != SCHEMA_VERSION && version != 0 {
        drop(connection);
        let _ = fs::remove_file(&path);
        return init(Connection::open(&path)?);
    }
    init(connection)
}

#[cfg(test)]
pub fn open_memory() -> Result<Connection, AppError> {
    init(Connection::open_in_memory()?)
}

fn init(mut connection: Connection) -> Result<Connection, AppError> {
    connection.busy_timeout(Duration::from_secs(3))?;
    connection.pragma_update(None, "foreign_keys", true)?;
    if schema_version(&connection)? == 0 {
        let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        if schema_version(&tx)? == 0 {
            tx.execute_batch(include_str!("schema.sql"))?;
            tx.pragma_update(None, "user_version", SCHEMA_VERSION)?;
        }
        tx.commit()?;
    } else {
        connection.execute_batch(
            "CREATE TABLE IF NOT EXISTS reading_marks (
                project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
                qualified_name TEXT NOT NULL,
                symbol_kind TEXT NOT NULL,
                understood INTEGER NOT NULL DEFAULT 0,
                note TEXT NOT NULL DEFAULT '',
                updated_at INTEGER NOT NULL,
                PRIMARY KEY (project_id, qualified_name, symbol_kind)
            );
            CREATE INDEX IF NOT EXISTS reading_marks_project ON reading_marks(project_id);
            CREATE TABLE IF NOT EXISTS code_notes (
                id INTEGER PRIMARY KEY,
                project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
                anchor_kind TEXT NOT NULL,
                module_path TEXT,
                rel_path TEXT,
                symbol_qualified_name TEXT,
                symbol_kind TEXT,
                start_line INTEGER,
                end_line INTEGER,
                kind TEXT NOT NULL DEFAULT 'insight',
                body TEXT NOT NULL,
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL
            );
            CREATE INDEX IF NOT EXISTS code_notes_project ON code_notes(project_id, updated_at DESC);",
        )?;
    }
    Ok(connection)
}

fn schema_version(connection: &Connection) -> rusqlite::Result<i64> {
    connection.pragma_query_value(None, "user_version", |row| row.get(0))
}

pub fn register_project(
    connection: &Connection,
    root_path: &Path,
) -> Result<ProjectSummary, AppError> {
    let canonical = root_path.canonicalize()?;
    let root_str = normalize_root_path(&canonical);
    let name = Path::new(&root_str)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| root_str.clone());
    let is_git = i64::from(scanner::is_git_repo(&canonical));
    connection.execute(
        "INSERT INTO projects (root_path, name, is_git) VALUES (?1, ?2, ?3)
         ON CONFLICT(root_path) DO UPDATE SET name = excluded.name, is_git = excluded.is_git",
        params![root_str, name, is_git],
    )?;
    let id: i64 = connection.query_row(
        "SELECT id FROM projects WHERE root_path = ?1",
        [&root_str],
        |row| row.get(0),
    )?;
    project_summary(connection, id)
}

pub fn project_summary(
    connection: &Connection,
    project_id: i64,
) -> Result<ProjectSummary, AppError> {
    let (root_path, name, is_git, last_indexed_at): (String, String, i64, Option<i64>) = connection
        .query_row(
            "SELECT root_path, name, is_git, last_indexed_at FROM projects WHERE id = ?1",
            [project_id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )?;
    let file_count: i64 = connection.query_row(
        "SELECT COUNT(*) FROM files WHERE project_id = ?1",
        [project_id],
        |row| row.get(0),
    )?;
    let symbol_count: i64 = connection.query_row(
        "SELECT COUNT(*) FROM symbols WHERE project_id = ?1",
        [project_id],
        |row| row.get(0),
    )?;
    let edge_count: i64 = connection.query_row(
        "SELECT COUNT(*) FROM edges WHERE project_id = ?1",
        [project_id],
        |row| row.get(0),
    )?;
    Ok(ProjectSummary {
        id: project_id,
        root_path,
        name,
        is_git: is_git != 0,
        file_count: file_count as usize,
        symbol_count: symbol_count as usize,
        edge_count: edge_count as usize,
        last_indexed_at,
    })
}

pub fn index_project(connection: &mut Connection, project_id: i64) -> Result<IndexStats, AppError> {
    let root_path: String = connection.query_row(
        "SELECT root_path FROM projects WHERE id = ?1",
        [project_id],
        |row| row.get(0),
    )?;
    let root = Path::new(&root_path);
    let scanned = scanner::scan_project_files(root)?;
    let files_scanned = scanned.len();
    let scanned_paths: HashSet<String> = scanned.iter().map(|f| f.rel_path.clone()).collect();

    let existing = existing_files(connection, project_id)?;
    let mut to_parse = Vec::new();
    let mut skipped = 0usize;
    for file in scanned {
        let unchanged = existing
            .get(&file.rel_path)
            .is_some_and(|(_, digest, version)| {
                digest == &file.digest && *version == PARSER_VERSION
            });
        if unchanged {
            skipped += 1;
        } else {
            let parsed = parser::parse_source(file.language, &file.source)?;
            to_parse.push((file, parsed));
        }
    }

    let removed_ids: Vec<i64> = existing
        .iter()
        .filter(|(rel, _)| !scanned_paths.contains(rel.as_str()))
        .map(|(_, (id, _, _))| *id)
        .collect();
    let files_removed = removed_ids.len();
    let files_parsed = to_parse.len();

    let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    for file_id in removed_ids {
        delete_file_fts(&tx, file_id)?;
        tx.execute("DELETE FROM files WHERE id = ?1", [file_id])?;
    }
    for (file, parsed) in &to_parse {
        upsert_parsed_file(&tx, project_id, file, parsed)?;
    }
    if files_parsed > 0 || files_removed > 0 {
        resolver::resolve_project_edges(&tx, project_id)?;
        patterns::detect_patterns(&tx, project_id)?;
    } else {
        let pattern_count: i64 = tx.query_row(
            "SELECT COUNT(*) FROM pattern_occurrences WHERE project_id = ?1",
            [project_id],
            |row| row.get(0),
        )?;
        if pattern_count == 0 {
            patterns::detect_patterns(&tx, project_id)?;
        }
    }
    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    tx.execute(
        "UPDATE projects SET last_indexed_at = ?1 WHERE id = ?2",
        params![now_ms, project_id],
    )?;
    let (symbols_total, edges_total, unresolved_edges) = count_project_totals(&tx, project_id)?;
    tx.commit()?;

    Ok(IndexStats {
        project_id,
        files_scanned,
        files_parsed,
        files_skipped_unchanged: skipped,
        files_removed,
        symbols_total,
        edges_total,
        unresolved_edges,
    })
}

pub fn sync_project_paths(
    connection: &mut Connection,
    project_id: i64,
    paths: &[String],
) -> Result<IndexStats, AppError> {
    if paths.is_empty() {
        return index_project(connection, project_id);
    }
    let root_path: String = connection.query_row(
        "SELECT root_path FROM projects WHERE id = ?1",
        [project_id],
        |row| row.get(0),
    )?;
    let root = Path::new(&root_path);
    let existing = existing_files(connection, project_id)?;

    let mut unique_paths: Vec<String> = paths
        .iter()
        .map(|p| p.replace('\\', "/"))
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    unique_paths.sort();

    let mut to_parse = Vec::new();
    let mut removed_ids = Vec::new();
    let mut skipped = 0usize;

    for rel in &unique_paths {
        match scanner::scan_single_file(root, rel) {
            Some(file) => {
                let unchanged = existing
                    .get(&file.rel_path)
                    .is_some_and(|(_, digest, version)| {
                        digest == &file.digest && *version == PARSER_VERSION
                    });
                if unchanged {
                    skipped += 1;
                } else {
                    let parsed = parser::parse_source(file.language, &file.source)?;
                    to_parse.push((file, parsed));
                }
            }
            None => {
                if let Some((file_id, _, _)) = existing.get(rel) {
                    removed_ids.push(*file_id);
                }
            }
        }
    }

    let files_parsed = to_parse.len();
    let files_removed = removed_ids.len();

    let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    for file_id in removed_ids {
        delete_file_fts(&tx, file_id)?;
        tx.execute("DELETE FROM files WHERE id = ?1", [file_id])?;
    }
    for (file, parsed) in &to_parse {
        upsert_parsed_file(&tx, project_id, file, parsed)?;
    }
    if files_parsed > 0 || files_removed > 0 {
        resolver::resolve_project_edges(&tx, project_id)?;
        patterns::detect_patterns(&tx, project_id)?;
        let now_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0);
        tx.execute(
            "UPDATE projects SET last_indexed_at = ?1 WHERE id = ?2",
            params![now_ms, project_id],
        )?;
    }
    let (symbols_total, edges_total, unresolved_edges) = count_project_totals(&tx, project_id)?;
    tx.commit()?;

    Ok(IndexStats {
        project_id,
        files_scanned: unique_paths.len(),
        files_parsed,
        files_skipped_unchanged: skipped,
        files_removed,
        symbols_total,
        edges_total,
        unresolved_edges,
    })
}

fn count_project_totals(
    tx: &Transaction<'_>,
    project_id: i64,
) -> Result<(usize, usize, usize), AppError> {
    let symbols_total: i64 = tx.query_row(
        "SELECT COUNT(*) FROM symbols WHERE project_id = ?1",
        [project_id],
        |row| row.get(0),
    )?;
    let edges_total: i64 = tx.query_row(
        "SELECT COUNT(*) FROM edges WHERE project_id = ?1",
        [project_id],
        |row| row.get(0),
    )?;
    let unresolved_edges: i64 = tx.query_row(
        "SELECT COUNT(*) FROM edges WHERE project_id = ?1 AND resolution = 'unresolved'",
        [project_id],
        |row| row.get(0),
    )?;
    Ok((
        symbols_total as usize,
        edges_total as usize,
        unresolved_edges as usize,
    ))
}

fn existing_files(
    connection: &Connection,
    project_id: i64,
) -> Result<HashMap<String, (i64, String, i64)>, AppError> {
    let mut stmt = connection
        .prepare("SELECT id, rel_path, digest, parser_version FROM files WHERE project_id = ?1")?;
    let rows = stmt
        .query_map([project_id], |row| {
            Ok((
                row.get::<_, String>(1)?,
                (
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, i64>(3)?,
                ),
            ))
        })?
        .collect::<Result<HashMap<_, _>, _>>()?;
    Ok(rows)
}

fn delete_file_fts(tx: &Transaction<'_>, file_id: i64) -> Result<(), AppError> {
    tx.execute(
        "DELETE FROM symbols_fts WHERE symbol_id IN (SELECT id FROM symbols WHERE file_id = ?1)",
        [file_id],
    )?;
    Ok(())
}

fn upsert_parsed_file(
    tx: &Transaction<'_>,
    project_id: i64,
    file: &scanner::ScannedFile,
    parsed: &ParsedFile,
) -> Result<(), AppError> {
    let existing_id: Option<i64> = tx
        .query_row(
            "SELECT id FROM files WHERE project_id = ?1 AND rel_path = ?2",
            params![project_id, file.rel_path],
            |row| row.get(0),
        )
        .optional()?;
    let mut preserved_board_nodes: Vec<(
        i64,
        String,
        String,
        f64,
        f64,
        String,
        i64,
        Option<String>,
    )> = Vec::new();
    let file_id = if let Some(id) = existing_id {
        {
            let mut stmt = tx.prepare(
                "SELECT bn.board_id, s.qualified_name, s.kind, bn.x, bn.y, bn.detail_mode, bn.pinned, bn.note
                 FROM board_nodes bn
                 JOIN symbols s ON s.id = bn.symbol_id
                 WHERE s.file_id = ?1",
            )?;
            let rows = stmt.query_map([id], |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                    row.get(5)?,
                    row.get(6)?,
                    row.get(7)?,
                ))
            })?;
            for row in rows {
                preserved_board_nodes.push(row?);
            }
        }
        delete_file_fts(tx, id)?;
        tx.execute("DELETE FROM symbols WHERE file_id = ?1", [id])?;
        tx.execute("DELETE FROM pieces WHERE file_id = ?1", [id])?;
        tx.execute("DELETE FROM imports WHERE file_id = ?1", [id])?;
        tx.execute("DELETE FROM edges WHERE file_id = ?1", [id])?;
        tx.execute(
            "UPDATE files SET language = ?1, digest = ?2, size_bytes = ?3, mtime_ms = ?4, parse_status = 'ok', parser_version = ?5 WHERE id = ?6",
            params![file.language.as_str(), file.digest, file.size_bytes as i64, file.mtime_ms, PARSER_VERSION, id],
        )?;
        id
    } else {
        tx.execute(
            "INSERT INTO files (project_id, rel_path, language, digest, size_bytes, mtime_ms, parse_status, parser_version)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'ok', ?7)",
            params![project_id, file.rel_path, file.language.as_str(), file.digest, file.size_bytes as i64, file.mtime_ms, PARSER_VERSION],
        )?;
        tx.last_insert_rowid()
    };

    let mut temp_to_db: HashMap<usize, i64> = HashMap::new();
    let mut name_kind_to_db: HashMap<(String, String), i64> = HashMap::new();
    for sym in &parsed.symbols {
        let parent_db_id = sym.parent_temp_id.and_then(|t| temp_to_db.get(&t).copied());
        tx.execute(
            "INSERT INTO symbols (project_id, file_id, parent_symbol_id, kind, name, qualified_name, signature, start_byte, end_byte, start_line, end_line, is_exported, body_hash)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
            params![
                project_id,
                file_id,
                parent_db_id,
                sym.kind.as_str(),
                sym.name,
                sym.qualified_name,
                sym.signature,
                sym.start_byte as i64,
                sym.end_byte as i64,
                sym.start_line as i64,
                sym.end_line as i64,
                i64::from(sym.is_exported),
                sym.body_hash,
            ],
        )?;
        let sym_id = tx.last_insert_rowid();
        temp_to_db.insert(sym.temp_id, sym_id);
        name_kind_to_db.insert(
            (sym.qualified_name.clone(), sym.kind.as_str().to_owned()),
            sym_id,
        );
        tx.execute(
            "INSERT INTO symbols_fts (symbol_id, project_id, name, qualified_name, signature, rel_path)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![sym_id, project_id, sym.name, sym.qualified_name, sym.signature, file.rel_path],
        )?;
        tx.execute(
            "INSERT INTO edges (project_id, from_kind, from_id, to_kind, to_id, target_label, kind, resolution, file_id, start_byte, start_line)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                project_id,
                NodeKind::File.as_str(),
                file_id,
                NodeKind::Symbol.as_str(),
                sym_id,
                sym.name,
                EdgeKind::Defines.as_str(),
                Resolution::Resolved.as_str(),
                file_id,
                sym.start_byte as i64,
                sym.start_line as i64,
            ],
        )?;
    }

    let mut per_symbol_order: HashMap<i64, usize> = HashMap::new();
    for piece in &parsed.pieces {
        let Some(&sym_id) = temp_to_db.get(&piece.symbol_temp_id) else {
            continue;
        };
        let order_index = per_symbol_order.entry(sym_id).or_insert(0);
        tx.execute(
            "INSERT INTO pieces (symbol_id, file_id, kind, label, target_label, order_index, start_byte, end_byte, start_line, end_line)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                sym_id,
                file_id,
                piece.kind.as_str(),
                piece.label,
                piece.target_label,
                *order_index as i64,
                piece.start_byte as i64,
                piece.end_byte as i64,
                piece.start_line as i64,
                piece.end_line as i64,
            ],
        )?;
        *order_index += 1;
    }

    for imp in &parsed.imports {
        tx.execute(
            "INSERT INTO imports (project_id, file_id, raw_source, local_name, imported_name, start_byte, start_line)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                project_id,
                file_id,
                imp.raw_source,
                imp.local_name,
                imp.imported_name,
                imp.start_byte as i64,
                imp.start_line as i64,
            ],
        )?;
    }

    for impl_edge in &parsed.implements {
        if let Some(type_id) = impl_edge
            .type_temp_id
            .and_then(|t| temp_to_db.get(&t).copied())
        {
            tx.execute(
                "INSERT INTO edges (project_id, from_kind, from_id, to_kind, to_id, target_label, kind, resolution, file_id, start_byte, start_line)
                 VALUES (?1, ?2, ?3, ?4, NULL, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![
                    project_id,
                    NodeKind::Symbol.as_str(),
                    type_id,
                    NodeKind::External.as_str(),
                    impl_edge.trait_name,
                    EdgeKind::Implements.as_str(),
                    Resolution::Unresolved.as_str(),
                    file_id,
                    impl_edge.start_byte as i64,
                    impl_edge.start_line as i64,
                ],
            )?;
        }
    }
    for (board_id, qualified_name, kind, x, y, detail_mode, pinned, note) in preserved_board_nodes {
        if let Some(&new_sym_id) = name_kind_to_db.get(&(qualified_name, kind)) {
            tx.execute(
                "INSERT OR REPLACE INTO board_nodes (board_id, symbol_id, x, y, detail_mode, pinned, note)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![board_id, new_sym_id, x, y, detail_mode, pinned, note],
            )?;
        }
    }
    Ok(())
}

fn normalize_root_path(path: &Path) -> String {
    let forward = path.to_string_lossy().replace('\\', "/");
    let stripped = forward
        .strip_prefix("//?/UNC/")
        .map(|rest| format!("//{rest}"))
        .or_else(|| forward.strip_prefix("//?/").map(str::to_owned))
        .unwrap_or(forward);
    stripped.trim_end_matches('/').to_owned()
}
