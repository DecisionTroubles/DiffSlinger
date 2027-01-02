use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{Connection, OptionalExtension, params};

use crate::error::AppError;
use crate::services::index::types_view::{CodeNote, CreateCodeNoteRequest};

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn sanitize_kind(kind: &str) -> &'static str {
    match kind.trim().to_ascii_lowercase().as_str() {
        "question" => "question",
        "warning" => "warning",
        "todo" => "todo",
        _ => "insight",
    }
}

fn sanitize_anchor(anchor: &str) -> &'static str {
    match anchor.trim().to_ascii_lowercase().as_str() {
        "module" => "module",
        "file" => "file",
        "line" => "line",
        _ => "symbol",
    }
}

pub fn create_code_note(
    connection: &Connection,
    req: &CreateCodeNoteRequest,
) -> Result<CodeNote, AppError> {
    let body = req.body.trim();
    if body.is_empty() {
        return Err(AppError::Index("Note body cannot be empty".into()));
    }
    let anchor_kind = sanitize_anchor(&req.anchor_kind);
    let kind = sanitize_kind(&req.kind);

    let mut rel_path = req.rel_path.clone();
    let mut symbol_qualified_name: Option<String> = None;
    let mut symbol_kind: Option<String> = None;

    if let Some(sym_id) = req.symbol_id {
        let info: Option<(String, String, String)> = connection
            .query_row(
                "SELECT s.qualified_name, s.kind, f.rel_path
                 FROM symbols s JOIN files f ON f.id = s.file_id
                 WHERE s.project_id = ?1 AND s.id = ?2",
                params![req.project_id, sym_id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()?;
        if let Some((qname, skind, rpath)) = info {
            symbol_qualified_name = Some(qname);
            symbol_kind = Some(skind);
            if rel_path.is_none() {
                rel_path = Some(rpath);
            }
        }
    }

    let now = now_ms();
    connection.execute(
        "INSERT INTO code_notes
         (project_id, anchor_kind, module_path, rel_path, symbol_qualified_name, symbol_kind,
          start_line, end_line, kind, body, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
        params![
            req.project_id,
            anchor_kind,
            req.module_path,
            rel_path,
            symbol_qualified_name,
            symbol_kind,
            req.start_line.map(i64::from),
            req.end_line.map(i64::from),
            kind,
            body,
            now,
            now,
        ],
    )?;
    let id = connection.last_insert_rowid();
    get_code_note(connection, id)
}

pub fn update_code_note(
    connection: &Connection,
    note_id: i64,
    kind: &str,
    body: &str,
) -> Result<CodeNote, AppError> {
    let clean = body.trim();
    if clean.is_empty() {
        return Err(AppError::Index("Note body cannot be empty".into()));
    }
    connection.execute(
        "UPDATE code_notes SET kind = ?1, body = ?2, updated_at = ?3 WHERE id = ?4",
        params![sanitize_kind(kind), clean, now_ms(), note_id],
    )?;
    get_code_note(connection, note_id)
}

pub fn delete_code_note(connection: &Connection, note_id: i64) -> Result<(), AppError> {
    connection.execute("DELETE FROM code_notes WHERE id = ?1", [note_id])?;
    Ok(())
}

pub fn list_code_notes(
    connection: &Connection,
    project_id: i64,
) -> Result<Vec<CodeNote>, AppError> {
    let mut stmt = connection.prepare(
        "SELECT n.id, n.project_id, n.anchor_kind, n.module_path, n.rel_path,
                f.id AS file_id, s.id AS symbol_id,
                n.symbol_qualified_name, n.symbol_kind,
                n.start_line, n.end_line, n.kind, n.body, n.created_at, n.updated_at
         FROM code_notes n
         LEFT JOIN files f
           ON f.project_id = n.project_id AND f.rel_path = n.rel_path
         LEFT JOIN symbols s
           ON s.project_id = n.project_id
          AND s.qualified_name = n.symbol_qualified_name
          AND s.kind = n.symbol_kind
          AND (f.id IS NULL OR s.file_id = f.id)
         WHERE n.project_id = ?1
         ORDER BY n.updated_at DESC, n.id DESC",
    )?;
    let rows = stmt
        .query_map([project_id], map_note)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

fn get_code_note(connection: &Connection, note_id: i64) -> Result<CodeNote, AppError> {
    Ok(connection.query_row(
        "SELECT n.id, n.project_id, n.anchor_kind, n.module_path, n.rel_path,
                f.id AS file_id, s.id AS symbol_id,
                n.symbol_qualified_name, n.symbol_kind,
                n.start_line, n.end_line, n.kind, n.body, n.created_at, n.updated_at
         FROM code_notes n
         LEFT JOIN files f
           ON f.project_id = n.project_id AND f.rel_path = n.rel_path
         LEFT JOIN symbols s
           ON s.project_id = n.project_id
          AND s.qualified_name = n.symbol_qualified_name
          AND s.kind = n.symbol_kind
          AND (f.id IS NULL OR s.file_id = f.id)
         WHERE n.id = ?1",
        [note_id],
        map_note,
    )?)
}

fn map_note(row: &rusqlite::Row<'_>) -> rusqlite::Result<CodeNote> {
    Ok(CodeNote {
        id: row.get(0)?,
        project_id: row.get(1)?,
        anchor_kind: row.get(2)?,
        module_path: row.get(3)?,
        rel_path: row.get(4)?,
        file_id: row.get(5)?,
        symbol_id: row.get(6)?,
        symbol_qualified_name: row.get(7)?,
        symbol_kind: row.get(8)?,
        start_line: row.get::<_, Option<i64>>(9)?.map(|v| v as u32),
        end_line: row.get::<_, Option<i64>>(10)?.map(|v| v as u32),
        kind: row.get(11)?,
        body: row.get(12)?,
        created_at: row.get(13)?,
        updated_at: row.get(14)?,
    })
}
