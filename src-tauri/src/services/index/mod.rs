mod blueprint;
mod boards;
mod boundary_tauri;
mod db;
mod flows;
mod landscape;
mod lang_go;
mod lang_python;
mod lang_rust;
mod lang_ts;
mod method_details;
mod notes;
mod parser;
mod pathfinder;
mod patterns;
mod queries;
mod reader;
mod resolver;
mod scanner;
pub mod types;
pub mod types_view;
mod workspace;

use std::path::Path;

use rusqlite::Connection;

use crate::error::AppError;
use crate::services::index::types::{
    ClusterEntry, CodeSpan, IndexStats, Neighborhood, ProjectSummary, SearchHit,
};
use crate::services::index::types_view::{
    BoardPayload, BoardSummary, CodeNote, CreateCodeNoteRequest, FileSymbolItem, Landscape,
    LoadedBoard, ModuleXRay, PathfinderResult, PatternCard, PatternDetail, PatternEditRequest,
    ProjectAtlas, ProjectBlueprint, ReadingMark, SymbolBreakdown, SymbolReaderData, SystemFlow,
    TraceResult,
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

    pub fn symbol_reader_data(
        &self,
        project_id: i64,
        symbol_id: i64,
    ) -> Result<SymbolReaderData, AppError> {
        reader::get_symbol_reader_data(&self.connection, project_id, symbol_id)
    }

    pub fn set_reading_mark(
        &self,
        project_id: i64,
        symbol_id: i64,
        understood: bool,
        note: &str,
    ) -> Result<ReadingMark, AppError> {
        reader::set_reading_mark(&self.connection, project_id, symbol_id, understood, note)
    }

    pub fn list_reading_marks(&self, project_id: i64) -> Result<Vec<ReadingMark>, AppError> {
        reader::list_reading_marks(&self.connection, project_id)
    }

    pub fn project_atlas(&self, project_id: i64, prefix: &str) -> Result<ProjectAtlas, AppError> {
        pathfinder::get_project_atlas(&self.connection, project_id, prefix)
    }

    pub fn project_blueprint(&self, project_id: i64) -> Result<ProjectBlueprint, AppError> {
        blueprint::get_project_blueprint(&self.connection, project_id)
    }

    pub fn module_xray(&self, project_id: i64, module_path: &str) -> Result<ModuleXRay, AppError> {
        blueprint::get_module_xray(&self.connection, project_id, module_path)
    }

    pub fn list_code_notes(&self, project_id: i64) -> Result<Vec<CodeNote>, AppError> {
        notes::list_code_notes(&self.connection, project_id)
    }

    pub fn create_code_note(&self, req: &CreateCodeNoteRequest) -> Result<CodeNote, AppError> {
        notes::create_code_note(&self.connection, req)
    }

    pub fn update_code_note(
        &self,
        note_id: i64,
        kind: &str,
        body: &str,
    ) -> Result<CodeNote, AppError> {
        notes::update_code_note(&self.connection, note_id, kind, body)
    }

    pub fn delete_code_note(&self, note_id: i64) -> Result<(), AppError> {
        notes::delete_code_note(&self.connection, note_id)
    }

    pub fn find_reachability_paths(
        &self,
        project_id: i64,
        from_symbol_id: Option<i64>,
        to_symbol_id: Option<i64>,
        to_sink: Option<&str>,
        max_depth: usize,
    ) -> Result<PathfinderResult, AppError> {
        pathfinder::find_reachability_paths(
            &self.connection,
            project_id,
            from_symbol_id,
            to_symbol_id,
            to_sink,
            max_depth,
        )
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

        // Symbol reader data returns inline calls, noise-filtered skeleton, and signal lines.
        let reader_data = index.symbol_reader_data(project.id, api_hit[0].symbol_id)?;
        assert!(
            reader_data
                .inline_calls
                .iter()
                .any(|c| c.target_name == "load_file_diff" && c.edge_kind == "crosses-boundary")
        );
        assert!(!reader_data.skeleton.is_empty());
        assert!(!reader_data.signal_lines.is_empty());

        // Reading marks persist across re-indexes and update atlas coverage.
        let mark = index.set_reading_mark(
            project.id,
            api_hit[0].symbol_id,
            true,
            "Bridges UI to Rust diff command",
        )?;
        assert!(mark.understood);
        assert_eq!(index.list_reading_marks(project.id)?.len(), 1);

        let atlas = index.project_atlas(project.id, "")?;
        assert!(!atlas.zones.is_empty());
        assert_eq!(atlas.understood_symbols, 1);

        // Pathfinder traces forward across the IPC boundary and reverse from target to entry.
        let panel_now = index.search_code(project.id, "DiffPanel", 5)?;
        let patch_now = index.search_code(project.id, "read_patch", 5)?;
        let forward = index.find_reachability_paths(
            project.id,
            Some(panel_now[0].symbol_id),
            Some(patch_now[0].symbol_id),
            None,
            6,
        )?;
        assert!(!forward.paths.is_empty());
        assert!(forward.paths[0].has_boundary);
        assert_eq!(forward.paths[0].steps.first().unwrap().name, "DiffPanel");
        assert_eq!(forward.paths[0].steps.last().unwrap().name, "read_patch");

        let reverse = index.find_reachability_paths(
            project.id,
            None,
            Some(patch_now[0].symbol_id),
            None,
            6,
        )?;
        assert!(!reverse.paths.is_empty());
        assert!(reverse.paths.iter().any(|p| p.steps[0].name == "DiffPanel"));

        // Project blueprint auto-unwraps modules and module_xray lists files & calls.
        let bp = index.project_blueprint(project.id)?;
        assert!(!bp.modules.is_empty());
        assert!(bp.modules.iter().any(|m| !m.key_symbols.is_empty()));
        let first_mod = &bp.modules[0].path;
        let xray = index.module_xray(project.id, first_mod)?;
        assert!(!xray.files.is_empty());
        Ok(())
    }

    #[test]
    fn indexes_python_and_go_projects_with_method_details_and_docstrings() -> Result<(), AppError> {
        let temp = TemporaryDirectory::create()?;
        let root = &temp.0;
        fs::create_dir_all(root.join("api"))?;
        fs::create_dir_all(root.join("services"))?;
        fs::create_dir_all(root.join("cmd/worker"))?;
        fs::create_dir_all(root.join("internal/store"))?;

        fs::write(
            root.join("services/billing.py"),
            r#"class Invoice:
    pass

def charge_invoice(invoice: Invoice, amount: float) -> bool:
    """Validates positive amount and persists the charge to SQL."""
    if amount <= 0:
        return False
    return execute_charge(invoice, amount)

def execute_charge(invoice: Invoice, amount: float) -> bool:
    return True
"#,
        )?;
        fs::write(
            root.join("api/routes.py"),
            r#"from services.billing import charge_invoice, Invoice

@router.post("/charge")
async def create_charge(amount: float) -> bool:
    """HTTP endpoint that triggers invoice billing."""
    inv = Invoice()
    return charge_invoice(inv, amount)
"#,
        )?;
        fs::write(
            root.join("internal/store/repo.go"),
            r#"package store

type Record struct {
    ID string
}

// SaveRecord persists a record into the database.
func SaveRecord(rec Record) error {
    if rec.ID == "" {
        return nil
    }
    return nil
}
"#,
        )?;
        fs::write(
            root.join("cmd/worker/main.go"),
            r#"package main

import "example.com/app/internal/store"

// RunJob fetches work and delegates persistence to SaveRecord.
func RunJob(id string) error {
    return store.SaveRecord(store.Record{ID: id})
}
"#,
        )?;

        let mut index = CodeIndex::open_in_memory()?;
        let project = index.register_project(root)?;
        let stats = index.index_project(project.id)?;
        assert_eq!(stats.files_scanned, 4);

        let bp = index.project_blueprint(project.id)?;
        assert!(bp.languages.contains(&"Python".to_owned()));
        assert!(bp.languages.contains(&"Go".to_owned()));
        assert!(bp.modules.len() >= 3);

        // Python route + method details (docstring, params, referenced type, steps).
        let py_hits = index.search_code(project.id, "charge_invoice", 5)?;
        let py_reader = index.symbol_reader_data(project.id, py_hits[0].symbol_id)?;
        assert!(
            py_reader
                .details
                .doc_comment
                .as_deref()
                .unwrap_or("")
                .contains("persists the charge")
        );
        assert_eq!(py_reader.details.params.len(), 2);
        assert_eq!(py_reader.details.return_type.as_deref(), Some("bool"));
        assert!(
            py_reader
                .details
                .referenced_types
                .iter()
                .any(|t| t.name == "Invoice")
        );
        assert!(py_reader.details.guard_count >= 1);
        assert!(py_reader.callers.iter().any(|c| c.name == "create_charge"));

        // Go doc comment + cross-package call resolution.
        let go_hits = index.search_code(project.id, "SaveRecord", 5)?;
        let go_reader = index.symbol_reader_data(project.id, go_hits[0].symbol_id)?;
        assert!(
            go_reader
                .details
                .doc_comment
                .as_deref()
                .unwrap_or("")
                .contains("persists a record")
        );
        assert!(go_reader.callers.iter().any(|c| c.name == "RunJob"));
        assert!(
            go_reader
                .details
                .referenced_types
                .iter()
                .any(|t| t.name == "Record")
        );
        Ok(())
    }

    #[test]
    fn resolves_rust_workspace_crates_and_persists_multi_anchor_code_notes() -> Result<(), AppError>
    {
        let temp = TemporaryDirectory::create()?;
        let root = &temp.0;
        fs::create_dir_all(root.join("crates/core/src"))?;
        fs::create_dir_all(root.join("crates/app/src"))?;

        fs::write(
            root.join("Cargo.toml"),
            "[workspace]\nmembers = [\"crates/core\", \"crates/app\"]\n",
        )?;
        fs::write(
            root.join("crates/core/Cargo.toml"),
            "[package]\nname = \"my-core\"\ndescription = \"Shared protocol types\"\n",
        )?;
        fs::write(
            root.join("crates/core/src/lib.rs"),
            "pub struct Packet { pub id: u32 }\npub fn encode(p: Packet) -> u32 { p.id }\n",
        )?;
        fs::write(
            root.join("crates/app/Cargo.toml"),
            "[package]\nname = \"my-app\"\ndescription = \"Main client binary\"\n[dependencies]\nmy-core = { path = \"../core\" }\n",
        )?;
        fs::write(
            root.join("crates/app/src/main.rs"),
            "use my_core::{Packet, encode};\npub fn run() -> u32 { encode(Packet { id: 7 }) }\n",
        )?;

        let mut index = CodeIndex::open_in_memory()?;
        let project = index.register_project(root)?;
        let _ = index.index_project(project.id)?;

        let bp = index.project_blueprint(project.id)?;
        assert!(bp.is_workspace);
        assert_eq!(bp.modules.len(), 2);
        let app_mod = bp.modules.iter().find(|m| m.label == "my-app").unwrap();
        let core_mod = bp.modules.iter().find(|m| m.label == "my-core").unwrap();
        assert_eq!(app_mod.description.as_deref(), Some("Main client binary"));
        assert!(app_mod.outgoing.iter().any(|l| l.path == core_mod.path));
        assert!(core_mod.tier > app_mod.tier);

        // Multi-anchor code notes (module + line note) persist and resolve symbol/file IDs.
        let run_hits = index.search_code(project.id, "run", 5)?;
        let note = index.create_code_note(&CreateCodeNoteRequest {
            project_id: project.id,
            anchor_kind: "line".into(),
            module_path: Some(app_mod.path.clone()),
            rel_path: Some("crates/app/src/main.rs".into()),
            symbol_id: Some(run_hits[0].symbol_id),
            start_line: Some(2),
            end_line: Some(2),
            kind: "question".into(),
            body: "Should encode return a Result?".into(),
        })?;
        assert_eq!(note.kind, "question");
        assert_eq!(note.symbol_id, Some(run_hits[0].symbol_id));
        let listed = index.list_code_notes(project.id)?;
        assert_eq!(listed.len(), 1);
        let updated = index.update_code_note(note.id, "insight", "Infallible by design")?;
        assert_eq!(updated.kind, "insight");
        index.delete_code_note(note.id)?;
        assert!(index.list_code_notes(project.id)?.is_empty());
        Ok(())
    }

    #[test]
    #[ignore]
    fn dump_real_repo_blueprint_for_verification() -> Result<(), AppError> {
        let repo = std::env::var("DIFFSLINGER_DUMP_REPO").expect("set DIFFSLINGER_DUMP_REPO");
        let out_path = std::env::var("DIFFSLINGER_DUMP_OUT").expect("set DIFFSLINGER_DUMP_OUT");
        let start = std::time::Instant::now();
        let mut index = CodeIndex::open_in_memory()?;
        let project = index.register_project(Path::new(&repo))?;
        let stats = index.index_project(project.id)?;
        let bp = index.project_blueprint(project.id)?;
        let first_mod = bp
            .modules
            .first()
            .map(|m| m.path.clone())
            .unwrap_or_default();
        let xray = if !first_mod.is_empty() {
            Some(index.module_xray(project.id, &first_mod)?)
        } else {
            None
        };
        let first_sym_id = bp
            .modules
            .iter()
            .flat_map(|m| m.key_symbols.iter())
            .next()
            .map(|s| s.symbol_id);
        let reader = match first_sym_id {
            Some(sid) => Some(index.symbol_reader_data(project.id, sid)?),
            None => None,
        };
        let file_syms = match &reader {
            Some(r) => index.file_symbols(project.id, r.symbol.file_id)?,
            None => Vec::new(),
        };
        let payload = serde_json::json!({
            "elapsedMs": start.elapsed().as_millis(),
            "project": project,
            "stats": stats,
            "blueprint": bp,
            "xray": xray,
            "reader": reader,
            "fileSymbols": file_syms,
        });
        fs::write(&out_path, serde_json::to_string_pretty(&payload).unwrap())?;
        println!(
            "Indexed {} in {}ms: {} files, {} symbols, {} modules (workspace={})",
            repo,
            start.elapsed().as_millis(),
            stats.files_scanned,
            stats.symbols_total,
            bp.modules.len(),
            bp.is_workspace
        );
        Ok(())
    }
}
