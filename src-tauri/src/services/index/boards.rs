use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{Connection, TransactionBehavior, params};

use crate::error::AppError;
use crate::services::index::queries;
use crate::services::index::types_view::{
    BoardNodeRecord, BoardPayload, BoardSummary, LoadedBoard,
};

pub fn list_boards(
    connection: &Connection,
    project_id: i64,
) -> Result<Vec<BoardSummary>, AppError> {
    let mut stmt = connection.prepare(
        "SELECT b.id, b.project_id, b.name, b.layout_mode,
                (SELECT COUNT(*) FROM board_nodes bn WHERE bn.board_id = b.id),
                b.updated_at
         FROM boards b
         WHERE b.project_id = ?1
         ORDER BY b.updated_at DESC",
    )?;
    let rows = stmt
        .query_map([project_id], |row| {
            Ok(BoardSummary {
                id: row.get(0)?,
                project_id: row.get(1)?,
                name: row.get(2)?,
                layout_mode: row.get(3)?,
                node_count: row.get::<_, i64>(4)? as usize,
                updated_at: row.get(5)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn save_board(
    connection: &mut Connection,
    payload: &BoardPayload,
) -> Result<BoardSummary, AppError> {
    let name = payload.name.trim();
    if name.is_empty() {
        return Err(AppError::Index("board name cannot be empty".into()));
    }
    let now_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let board_id = if let Some(existing_id) = payload.id {
        let updated = tx.execute(
            "UPDATE boards SET name = ?1, layout_mode = ?2, viewport_x = ?3, viewport_y = ?4, viewport_zoom = ?5, updated_at = ?6
             WHERE id = ?7 AND project_id = ?8",
            params![
                name,
                payload.layout_mode,
                payload.viewport_x,
                payload.viewport_y,
                payload.viewport_zoom,
                now_ms,
                existing_id,
                payload.project_id,
            ],
        )?;
        if updated == 0 {
            return Err(AppError::Index(format!("board {existing_id} not found")));
        }
        tx.execute("DELETE FROM board_nodes WHERE board_id = ?1", [existing_id])?;
        existing_id
    } else {
        tx.execute(
            "INSERT INTO boards (project_id, name, layout_mode, viewport_x, viewport_y, viewport_zoom, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                payload.project_id,
                name,
                payload.layout_mode,
                payload.viewport_x,
                payload.viewport_y,
                payload.viewport_zoom,
                now_ms,
            ],
        )?;
        tx.last_insert_rowid()
    };

    for node in &payload.nodes {
        tx.execute(
            "INSERT OR REPLACE INTO board_nodes (board_id, symbol_id, x, y, detail_mode, pinned, note)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                board_id,
                node.symbol_id,
                node.x,
                node.y,
                node.detail_mode,
                i64::from(node.pinned),
                node.note,
            ],
        )?;
    }
    tx.commit()?;

    Ok(BoardSummary {
        id: board_id,
        project_id: payload.project_id,
        name: name.to_owned(),
        layout_mode: payload.layout_mode.clone(),
        node_count: payload.nodes.len(),
        updated_at: now_ms,
    })
}

pub fn load_board(connection: &Connection, board_id: i64) -> Result<LoadedBoard, AppError> {
    let (project_id, name, layout_mode, viewport_x, viewport_y, viewport_zoom): (
        i64,
        String,
        String,
        f64,
        f64,
        f64,
    ) = connection.query_row(
        "SELECT project_id, name, layout_mode, viewport_x, viewport_y, viewport_zoom
         FROM boards WHERE id = ?1",
        [board_id],
        |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
                row.get(5)?,
            ))
        },
    )?;

    let mut stmt = connection.prepare(
        "SELECT symbol_id, x, y, detail_mode, pinned, note FROM board_nodes WHERE board_id = ?1",
    )?;
    let nodes = stmt
        .query_map([board_id], |row| {
            Ok(BoardNodeRecord {
                symbol_id: row.get(0)?,
                x: row.get(1)?,
                y: row.get(2)?,
                detail_mode: row.get(3)?,
                pinned: row.get::<_, i64>(4)? != 0,
                note: row.get(5)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    let mut neighborhoods = Vec::with_capacity(nodes.len());
    for node in &nodes {
        if let Ok(hood) =
            queries::get_neighborhood(connection, project_id, "symbol", node.symbol_id, 25)
        {
            neighborhoods.push(hood);
        }
    }

    Ok(LoadedBoard {
        board: BoardPayload {
            id: Some(board_id),
            project_id,
            name,
            layout_mode,
            viewport_x,
            viewport_y,
            viewport_zoom,
            nodes,
        },
        neighborhoods,
    })
}

pub fn delete_board(connection: &Connection, board_id: i64) -> Result<(), AppError> {
    connection.execute("DELETE FROM boards WHERE id = ?1", [board_id])?;
    Ok(())
}
