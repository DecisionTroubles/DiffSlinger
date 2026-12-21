mod seed;

use crate::error::AppError;
use rusqlite::{Connection, TransactionBehavior, params};
use serde::Serialize;
use std::{fs, path::Path, time::Duration};

pub struct Catalog(Connection);

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IdeaSummary {
    occurrence_id: String,
    title: String,
    kind: String,
    scale: String,
    behavior: String,
    consequence: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Occurrence {
    problem: String,
    mechanism: String,
    consequence: String,
    evidence: Vec<EvidenceLink>,
    frames: Vec<Frame>,
}

#[derive(Serialize)]
pub struct EvidenceLink {
    id: String,
    symbol: String,
    role: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Evidence {
    path: String,
    symbol: String,
    role: String,
    start_line: u32,
    excerpt: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Frame {
    id: String,
    title: String,
    explanation: String,
    scene_step: u32,
    question: Option<String>,
    evidence_id: Option<String>,
}

impl Catalog {
    pub fn open(directory: &Path) -> Result<Self, AppError> {
        fs::create_dir_all(directory)?;
        Self::migrate(Connection::open(directory.join("knowledge.sqlite3"))?)
    }

    fn migrate(mut connection: Connection) -> Result<Self, AppError> {
        connection.busy_timeout(Duration::from_secs(2))?;
        connection.pragma_update(None, "foreign_keys", true)?;
        if schema_version(&connection)? != 1 {
            let transaction =
                connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
            match schema_version(&transaction)? {
                0 => {
                    transaction.execute_batch(include_str!("001_catalog.sql"))?;
                    seed::insert(&transaction)?;
                    transaction.pragma_update(None, "user_version", 1)?;
                }
                1 => {}
                version => {
                    return Err(AppError::Knowledge(format!(
                        "unsupported schema version {version}"
                    )));
                }
            }
            transaction.commit()?;
        }
        Ok(Self(connection))
    }

    pub fn search(&self, query: &str) -> Result<Vec<IdeaSummary>, AppError> {
        let sql = "SELECT o.id, i.title, i.kind, o.scale, o.behavior, v.consequence
                   FROM occurrences o JOIN ideas i ON i.id = o.idea_id
                   JOIN occurrence_versions v ON v.occurrence_id = o.id AND v.snapshot_id = ?1";
        let read = |row: &rusqlite::Row| {
            Ok(IdeaSummary {
                occurrence_id: row.get(0)?,
                title: row.get(1)?,
                kind: row.get(2)?,
                scale: row.get(3)?,
                behavior: row.get(4)?,
                consequence: row.get(5)?,
            })
        };
        if query.trim().is_empty() {
            let mut statement = self.0.prepare(&format!("{sql} ORDER BY o.id"))?;
            return Ok(statement
                .query_map([seed::SNAPSHOT], read)?
                .collect::<Result<_, _>>()?);
        }
        let terms = query
            .split(|character: char| !character.is_alphanumeric())
            .filter(|word| !word.is_empty() && word.len() <= 64)
            .take(24)
            .map(|word| format!("\"{word}\"*"))
            .collect::<Vec<_>>()
            .join(" OR ");
        if terms.is_empty() {
            return Ok(Vec::new());
        }
        let mut statement = self.0.prepare(&format!(
            "{sql} JOIN occurrence_search s ON s.occurrence_id = o.id
             WHERE occurrence_search MATCH ?2
             ORDER BY (i.title = ?3 COLLATE NOCASE OR i.aliases = ?3 COLLATE NOCASE) DESC,
                      bm25(occurrence_search, 0, 5, 4, 2, 1, 1, 1), o.id"
        ))?;
        Ok(statement
            .query_map(params![seed::SNAPSHOT, terms, query.trim()], read)?
            .collect::<Result<_, _>>()?)
    }

    pub fn occurrence(&self, id: &str) -> Result<Occurrence, AppError> {
        let (problem, mechanism, consequence) = self.0.query_row(
            "SELECT problem, mechanism, consequence FROM occurrence_versions
             WHERE occurrence_id = ?1 AND snapshot_id = ?2",
            params![id, seed::SNAPSHOT],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )?;
        let mut evidence = self.0.prepare(
            "SELECT id, symbol, role FROM evidence WHERE occurrence_id = ?1 AND snapshot_id = ?2
             ORDER BY path, start_byte",
        )?;
        let mut frames = self.0.prepare(
            "SELECT id, title, explanation, scene_step, question, evidence_id FROM frames
             WHERE occurrence_id = ?1 AND snapshot_id = ?2 ORDER BY position",
        )?;
        let snapshot = params![id, seed::SNAPSHOT];
        Ok(Occurrence {
            problem,
            mechanism,
            consequence,
            evidence: evidence
                .query_map(snapshot, |row| {
                    Ok(EvidenceLink {
                        id: row.get(0)?,
                        symbol: row.get(1)?,
                        role: row.get(2)?,
                    })
                })?
                .collect::<Result<_, _>>()?,
            frames: frames
                .query_map(params![id, seed::SNAPSHOT], |row| {
                    Ok(Frame {
                        id: row.get(0)?,
                        title: row.get(1)?,
                        explanation: row.get(2)?,
                        scene_step: row.get(3)?,
                        question: row.get(4)?,
                        evidence_id: row.get(5)?,
                    })
                })?
                .collect::<Result<_, _>>()?,
        })
    }

    pub fn evidence(&self, id: &str) -> Result<Evidence, AppError> {
        Ok(self.0.query_row(
            "SELECT path, symbol, role, start_line, excerpt FROM evidence WHERE id = ?1",
            [id],
            |row| {
                Ok(Evidence {
                    path: row.get(0)?,
                    symbol: row.get(1)?,
                    role: row.get(2)?,
                    start_line: row.get(3)?,
                    excerpt: row.get(4)?,
                })
            },
        )?)
    }
}

fn schema_version(connection: &Connection) -> rusqlite::Result<i64> {
    connection.pragma_query_value(None, "user_version", |row| row.get(0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reopens_catalog_with_search_index_frames_and_source() -> Result<(), AppError> {
        let temporary = crate::services::temporary_directory::TemporaryDirectory::create()?;
        assert_eq!(Catalog::open(&temporary.0)?.search("")?.len(), 2);
        let reopened = Catalog::open(&temporary.0)?;
        let hits = reopened.search("How does this project keep old results off the screen?")?;
        assert_eq!(hits[0].occurrence_id, "review-file-selection");
        assert!(reopened.search("\" (")?.is_empty());
        assert!(reopened.search("xylophone")?.is_empty());
        let occurrence = reopened.occurrence(&hits[0].occurrence_id)?;
        assert_eq!(occurrence.frames.len(), 4);
        assert!(occurrence.frames[2].question.is_some());
        let guard = reopened.evidence(occurrence.frames[3].evidence_id.as_deref().unwrap())?;
        assert!(
            guard
                .excerpt
                .contains("if (generation !== loadGeneration) return;")
        );
        let checkpoint = reopened.occurrence("checkpoint-index")?;
        assert_eq!(checkpoint.evidence.len(), 3);
        Ok(())
    }
}
