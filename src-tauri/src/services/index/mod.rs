mod boards;
mod boundary_tauri;
mod db;
mod flows;
mod landscape;
mod lang_rust;
mod lang_ts;
mod parser;
mod patterns;
mod queries;
mod resolver;
mod scanner;
pub mod types;
pub mod types_view;

use std::path::Path;

use rusqlite::Connection;

use crate::error::AppError;
use crate::services::index::types::{
    ClusterEntry, CodeSpan, IndexStats, Neighborhood, ProjectSummary, SearchHit,
};
use crate::services::index::types_view::{
    BoardPayload, BoardSummary, FileSymbolItem, Landscape, LoadedBoard, PatternCard, PatternDetail,
    PatternEditRequest, SymbolBreakdown, SystemFlow, TraceResult,
};

pub struct CodeIndex {
    connection: Connection,
}

impl CodeIndex {
    pub fn open(directory: &Path) -> Result<Self, AppError> {
        Ok(Self {
            connection: db::open_db(directory)?,
        })
    }

    #[cfg(test)]
    pub fn open_in_memory() -> Result<Self, AppError> {
        Ok(Self {
            connection: db::open_memory()?,
        })
    }

    pub fn register_project(&self, root_path: &Path) -> Result<ProjectSummary, AppError> {
        db::register_project(&self.connection, root_path)
    }

    pub fn index_project(&mut self, project_id: i64) -> Result<IndexStats, AppError> {
        db::index_project(&mut self.connection, project_id)
    }

    pub fn sync_project_paths(
        &mut self,
        project_id: i64,
        paths: &[String],
    ) -> Result<IndexStats, AppError> {
        db::sync_project_paths(&mut self.connection, project_id, paths)
    }

    pub fn project_overview(&self, project_id: i64) -> Result<ProjectSummary, AppError> {
        db::project_summary(&self.connection, project_id)
    }

    pub fn search_code(
        &self,
        project_id: i64,
        query: &str,
        limit: usize,
    ) -> Result<Vec<SearchHit>, AppError> {
        queries::search_code(&self.connection, project_id, query, limit)
    }

    pub fn list_clusters(
        &self,
        project_id: i64,
        prefix: &str,
    ) -> Result<Vec<ClusterEntry>, AppError> {
        queries::list_clusters(&self.connection, project_id, prefix)
    }

    pub fn neighborhood(
        &self,
        project_id: i64,
        focus_kind: &str,
        focus_id: i64,
        max_neighbors: usize,
    ) -> Result<Neighborhood, AppError> {
        queries::get_neighborhood(
            &self.connection,
            project_id,
            focus_kind,
            focus_id,
            max_neighbors,
        )
    }

    pub fn code_span(
        &self,
        project_id: i64,
        file_id: i64,
        start_line: u32,
        end_line: u32,
        context_lines: u32,
    ) -> Result<CodeSpan, AppError> {
        queries::get_code_span(
            &self.connection,
            project_id,
            file_id,
            start_line,
            end_line,
            context_lines,
        )
    }

    pub fn landscape(&self, project_id: i64, prefix: &str) -> Result<Landscape, AppError> {
        landscape::get_landscape(&self.connection, project_id, prefix)
    }

    pub fn file_symbols(
        &self,
        project_id: i64,
        file_id: i64,
    ) -> Result<Vec<FileSymbolItem>, AppError> {
        landscape::list_file_symbols(&self.connection, project_id, file_id)
    }

    pub fn expand_trace(
        &self,
        project_id: i64,
        root_symbol_id: i64,
        direction: &str,
        max_depth: usize,
        max_nodes: usize,
    ) -> Result<TraceResult, AppError> {
        landscape::expand_trace(
            &self.connection,
            project_id,
            root_symbol_id,
            direction,
            max_depth,
            max_nodes,
        )
    }

    pub fn list_boards(&self, project_id: i64) -> Result<Vec<BoardSummary>, AppError> {
        boards::list_boards(&self.connection, project_id)
    }

    pub fn save_board(&mut self, payload: &BoardPayload) -> Result<BoardSummary, AppError> {
        boards::save_board(&mut self.connection, payload)
    }

    pub fn load_board(&self, board_id: i64) -> Result<LoadedBoard, AppError> {
        boards::load_board(&self.connection, board_id)
    }

    pub fn delete_board(&self, board_id: i64) -> Result<(), AppError> {
        boards::delete_board(&self.connection, board_id)
    }

    pub fn list_patterns(
        &self,
        project_id: Option<i64>,
        query: &str,
        include_dismissed: bool,
    ) -> Result<Vec<PatternCard>, AppError> {
        patterns::list_patterns(&self.connection, project_id, query, include_dismissed)
    }

    pub fn pattern_detail(&self, occurrence_id: &str) -> Result<PatternDetail, AppError> {
        patterns::get_pattern_detail(&self.connection, occurrence_id)
    }

    pub fn update_pattern(&mut self, edit: &PatternEditRequest) -> Result<PatternDetail, AppError> {
        patterns::update_pattern_occurrence(&mut self.connection, edit)
    }

    pub fn set_pattern_dismissed(
        &self,
        occurrence_id: &str,
        dismissed: bool,
    ) -> Result<(), AppError> {
        patterns::set_pattern_dismissed(&self.connection, occurrence_id, dismissed)
    }

    pub fn system_flows(&self, project_id: i64) -> Result<Vec<SystemFlow>, AppError> {
        flows::get_system_flows(&self.connection, project_id)
    }

    pub fn symbol_breakdown(
        &self,
        project_id: i64,
        symbol_id: i64,
    ) -> Result<SymbolBreakdown, AppError> {
        flows::get_symbol_breakdown(&self.connection, project_id, symbol_id)
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::services::temporary_directory::TemporaryDirectory;

    #[test]
    fn indexes_mixed_ts_and_rust_with_boundaries_and_incremental_updates() -> Result<(), AppError> {
        let temp = TemporaryDirectory::create()?;
        let root = &temp.0;
        fs::create_dir_all(root.join("src"))?;
        fs::create_dir_all(root.join("src-tauri/src"))?;

        fs::write(
            root.join("src/api.ts"),
            r#"import { invoke } from "@tauri-apps/api/core";
export async function fetchDiff(path: string) {
  if (!path) return "";
  return await invoke<string>("load_file_diff", { path });
}
"#,
        )?;
        fs::write(
            root.join("src/ui.tsx"),
            r#"import { fetchDiff } from "./api";
export function DiffPanel(props: { path: string }) {
  const dynamicCall = (window as any).missingHelper;
  dynamicCall();
  return fetchDiff(props.path);
}
"#,
        )?;
        fs::write(
            root.join("src-tauri/src/commands.rs"),
            r#"use crate::service::read_patch;
#[tauri::command]
pub async fn load_file_diff(path: String) -> String {
    if path.is_empty() {
        return String::new();
    }
    read_patch(&path)
}
"#,
        )?;
        fs::write(
            root.join("src-tauri/src/service.rs"),
            r#"pub fn read_patch(path: &str) -> String {
    format!("diff {path}")
}
"#,
        )?;

        let mut index = CodeIndex::open_in_memory()?;
        let project = index.register_project(root)?;
        let first = index.index_project(project.id)?;
        assert_eq!(first.files_scanned, 4);
        assert_eq!(first.files_parsed, 4);

        let hits = index.search_code(project.id, "fetchDiff", 10)?;
        assert_eq!(hits[0].name, "fetchDiff");

        let fetch_hood = index.neighborhood(project.id, "symbol", hits[0].symbol_id, 25)?;
        assert!(fetch_hood.pieces.iter().any(|p| p.kind == "guard"));
        assert!(fetch_hood.pieces.iter().any(|p| p.kind == "await"));
        assert!(
            fetch_hood.pieces.iter().any(|p| p.kind == "ipc-invoke"),
            "pieces were: {:?}",
            fetch_hood.pieces
        );
        assert!(
            fetch_hood
                .incoming
                .iter()
                .any(|e| e.kind == "calls" && e.peer_name == "DiffPanel")
        );
        assert!(fetch_hood.outgoing.iter().any(|e| {
            e.kind == "crosses-boundary"
                && e.resolution == "resolved"
                && e.target_label == "load_file_diff"
        }));

        let panel_hits = index.search_code(project.id, "DiffPanel", 10)?;
        let panel_hood = index.neighborhood(project.id, "symbol", panel_hits[0].symbol_id, 25)?;
        assert!(
            panel_hood
                .outgoing
                .iter()
                .any(|e| e.resolution == "unresolved" && e.target_label == "dynamicCall")
        );

        let cmd_hits = index.search_code(project.id, "load_file_diff", 10)?;
        assert_eq!(cmd_hits[0].kind, "command");
        let cmd_hood = index.neighborhood(project.id, "symbol", cmd_hits[0].symbol_id, 25)?;
        assert!(cmd_hood.outgoing.iter().any(|e| e.kind == "calls"
            && e.peer_name == "read_patch"
            && e.resolution == "resolved"));

        let span = index.code_span(project.id, hits[0].file_id, 2, 4, 1)?;
        assert!(span.content.contains("invoke<string>(\"load_file_diff\""));

        // Incremental re-index skips unchanged files.
        let second = index.index_project(project.id)?;
        assert_eq!(second.files_parsed, 0);
        assert_eq!(second.files_skipped_unchanged, 4);

        // Touching one file re-parses only that file.
        fs::write(
            root.join("src-tauri/src/service.rs"),
            "pub fn read_patch(path: &str) -> String { path.to_owned() }\n",
        )?;
        let third = index.index_project(project.id)?;
        assert_eq!(third.files_parsed, 1);
        assert_eq!(third.files_skipped_unchanged, 3);

        // Landscape bundles cross-zone boundary edges and lists entry points.
        let land = index.landscape(project.id, "")?;
        assert!(!land.zones.is_empty());
        assert!(land.entry_points.iter().any(|e| e.kind == "command"));
        assert!(land.zone_edges.iter().any(|e| e.boundary_count > 0));

        // File symbols and bounded BFS trace.
        let file_syms = index.file_symbols(project.id, hits[0].file_id)?;
        assert_eq!(file_syms.len(), 1);
        let trace = index.expand_trace(project.id, panel_hits[0].symbol_id, "outgoing", 3, 10)?;
        assert!(trace.neighborhoods.len() >= 3);

        // Save, list, reload, and delete a canvas board.
        let saved = index.save_board(&BoardPayload {
            id: None,
            project_id: project.id,
            name: "Diff trace".into(),
            layout_mode: "lanes".into(),
            viewport_x: 10.0,
            viewport_y: 20.0,
            viewport_zoom: 1.0,
            nodes: vec![types_view::BoardNodeRecord {
                symbol_id: hits[0].symbol_id,
                x: 120.0,
                y: 80.0,
                detail_mode: "pieces".into(),
                pinned: true,
                note: Some("IPC entry".into()),
            }],
        })?;
        assert_eq!(index.list_boards(project.id)?.len(), 1);
        let loaded = index.load_board(saved.id)?;
        assert_eq!(loaded.board.nodes.len(), 1);
        assert_eq!(loaded.neighborhoods.len(), 1);
        index.delete_board(saved.id)?;
        assert!(index.list_boards(project.id)?.is_empty());

        // Incremental single-path sync updates only the touched file.
        fs::write(
            root.join("src/api.ts"),
            r#"import { invoke } from "@tauri-apps/api/core";
export async function fetchDiff(path: string, gen: number) {
  const out = await invoke<string>("load_file_diff", { path });
  if (gen < 0) return "";
  return out;
}
"#,
        )?;
        let synced = index.sync_project_paths(project.id, &["src/api.ts".into()])?;
        assert_eq!(synced.files_parsed, 1);

        // AST pattern detectors catch both the IPC boundary and post-await guard.
        let detected = index.list_patterns(Some(project.id), "", false)?;
        assert!(
            detected
                .iter()
                .any(|p| p.pattern_id == "ipc-command-boundary")
        );
        assert!(detected.iter().any(|p| p.pattern_id == "stale-async-guard"));

        let guard_card = detected
            .iter()
            .find(|p| p.pattern_id == "stale-async-guard")
            .unwrap();
        let detail = index.pattern_detail(&guard_card.occurrence_id)?;
        assert_eq!(detail.participants.len(), 2);

        // User edits survive subsequent re-indexes.
        let edited = index.update_pattern(&PatternEditRequest {
            occurrence_id: guard_card.occurrence_id.clone(),
            title: "Custom async freshness check".into(),
            problem: detail.problem.clone(),
            mechanism: detail.mechanism.clone(),
            consequence: detail.consequence.clone(),
            tradeoff: detail.tradeoff.clone(),
        })?;
        assert!(edited.card.user_edited);
        let _ = index.sync_project_paths(project.id, &["src/api.ts".into()])?;
        let after = index.pattern_detail(&guard_card.occurrence_id)?;
        assert_eq!(after.card.title, "Custom async freshness check");

        // Auto-discovered system flows trace end-to-end across the IPC boundary.
        let flows = index.system_flows(project.id)?;
        assert!(!flows.is_empty());
        assert!(flows.iter().any(|f| f.has_boundary && f.steps.len() >= 3));

        // Nested symbol breakdown returns control-flow tree + callers + callees.
        let api_hit = index.search_code(project.id, "fetchDiff", 5)?;
        let breakdown = index.symbol_breakdown(project.id, api_hit[0].symbol_id)?;
        assert!(!breakdown.nodes.is_empty());
        assert!(breakdown.callers.iter().any(|c| c.name == "DiffPanel"));
        assert!(breakdown.callees.iter().any(|c| c.name == "load_file_diff"));
        Ok(())
    }
}
