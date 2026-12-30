use std::collections::HashMap;

use rusqlite::{Transaction, params};

use crate::error::AppError;
use crate::services::index::types::{EdgeKind, NodeKind, Resolution};

pub fn link_tauri_boundaries(tx: &Transaction<'_>, project_id: i64) -> Result<(), AppError> {
    let mut commands: HashMap<String, i64> = HashMap::new();
    {
        let mut stmt =
            tx.prepare("SELECT id, name FROM symbols WHERE project_id = ?1 AND kind = 'command'")?;
        let rows = stmt.query_map([project_id], |row| {
            Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
        })?;
        for row in rows {
            let (id, name) = row?;
            commands.insert(name, id);
        }
    }

    let mut invokes: Vec<(i64, i64, String, i64, i64)> = Vec::new();
    {
        let mut stmt = tx.prepare(
            "SELECT p.symbol_id, p.file_id, p.target_label, p.start_byte, p.start_line
             FROM pieces p JOIN files f ON f.id = p.file_id
             WHERE f.project_id = ?1 AND p.kind = 'ipc-invoke' AND p.target_label IS NOT NULL",
        )?;
        let rows = stmt.query_map([project_id], |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
            ))
        })?;
        for row in rows {
            invokes.push(row?);
        }
    }

    for (symbol_id, file_id, command_name, start_byte, start_line) in invokes {
        let target = commands.get(&command_name).copied();
        let (to_kind, resolution) = match target {
            Some(_) => (NodeKind::Symbol, Resolution::Resolved),
            None => (NodeKind::External, Resolution::Unresolved),
        };
        tx.execute(
            "INSERT INTO edges (project_id, from_kind, from_id, to_kind, to_id, target_label, kind, resolution, file_id, start_byte, start_line)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                project_id,
                NodeKind::Symbol.as_str(),
                symbol_id,
                to_kind.as_str(),
                target,
                command_name,
                EdgeKind::CrossesBoundary.as_str(),
                resolution.as_str(),
                file_id,
                start_byte,
                start_line,
            ],
        )?;
    }
    Ok(())
}
