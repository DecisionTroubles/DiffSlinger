use std::path::Path;

use tauri::{AppHandle, Manager};

use crate::error::AppError;
use crate::services::index::CodeIndex;
use crate::services::index::types::{
    ClusterEntry, CodeSpan, IndexStats, Neighborhood, ProjectSummary, SearchHit,
};
use crate::services::index::types_view::{
    BoardPayload, BoardSummary, CodeNote, CreateCodeNoteRequest, FileSymbolItem, Landscape,
    LoadedBoard, ModuleXRay, PathfinderResult, PatternCard, PatternDetail, PatternEditRequest,
    ProjectAtlas, ProjectBlueprint, ReadingMark, SymbolBreakdown, SymbolReaderData, SystemFlow,
    TraceResult,
};

async fn with_index<T: Send + 'static>(
    app: AppHandle,
    work: impl FnOnce(CodeIndex) -> Result<T, AppError> + Send + 'static,
) -> Result<T, AppError> {
    let directory = app
        .path()
        .app_data_dir()
        .map_err(|error| AppError::Index(error.to_string()))?;
    tauri::async_runtime::spawn_blocking(move || work(CodeIndex::open(&directory)?))
        .await
        .map_err(|error| AppError::Index(error.to_string()))?
}

#[tauri::command(rename_all = "camelCase")]
pub async fn register_project(
    app: AppHandle,
    root_path: String,
) -> Result<ProjectSummary, AppError> {
    with_index(app, move |index| {
        index.register_project(Path::new(&root_path))
    })
    .await
}

#[tauri::command(rename_all = "camelCase")]
pub async fn index_project(app: AppHandle, project_id: i64) -> Result<IndexStats, AppError> {
    with_index(app, move |mut index| index.index_project(project_id)).await
}

#[tauri::command(rename_all = "camelCase")]
pub async fn sync_project_paths(
    app: AppHandle,
    project_id: i64,
    paths: Vec<String>,
) -> Result<IndexStats, AppError> {
    with_index(app, move |mut index| {
        index.sync_project_paths(project_id, &paths)
    })
    .await
}

#[tauri::command(rename_all = "camelCase")]
pub async fn get_project_overview(
    app: AppHandle,
    project_id: i64,
) -> Result<ProjectSummary, AppError> {
    with_index(app, move |index| index.project_overview(project_id)).await
}

#[tauri::command(rename_all = "camelCase")]
pub async fn search_code(
    app: AppHandle,
    project_id: i64,
    query: String,
    limit: Option<usize>,
) -> Result<Vec<SearchHit>, AppError> {
    with_index(app, move |index| {
        index.search_code(project_id, &query, limit.unwrap_or(30))
    })
    .await
}

#[tauri::command(rename_all = "camelCase")]
pub async fn list_clusters(
    app: AppHandle,
    project_id: i64,
    prefix: String,
) -> Result<Vec<ClusterEntry>, AppError> {
    with_index(app, move |index| index.list_clusters(project_id, &prefix)).await
}

#[tauri::command(rename_all = "camelCase")]
pub async fn get_neighborhood(
    app: AppHandle,
    project_id: i64,
    focus_kind: String,
    focus_id: i64,
    max_neighbors: Option<usize>,
) -> Result<Neighborhood, AppError> {
    with_index(app, move |index| {
        index.neighborhood(
            project_id,
            &focus_kind,
            focus_id,
            max_neighbors.unwrap_or(25),
        )
    })
    .await
}

#[tauri::command(rename_all = "camelCase")]
pub async fn get_code_span(
    app: AppHandle,
    project_id: i64,
    file_id: i64,
    start_line: u32,
    end_line: u32,
    context_lines: Option<u32>,
) -> Result<CodeSpan, AppError> {
    with_index(app, move |index| {
        index.code_span(
            project_id,
            file_id,
            start_line,
            end_line,
            context_lines.unwrap_or(8),
        )
    })
    .await
}

#[tauri::command(rename_all = "camelCase")]
pub async fn get_landscape(
    app: AppHandle,
    project_id: i64,
    prefix: String,
) -> Result<Landscape, AppError> {
    with_index(app, move |index| index.landscape(project_id, &prefix)).await
}

#[tauri::command(rename_all = "camelCase")]
pub async fn list_file_symbols(
    app: AppHandle,
    project_id: i64,
    file_id: i64,
) -> Result<Vec<FileSymbolItem>, AppError> {
    with_index(app, move |index| index.file_symbols(project_id, file_id)).await
}

#[tauri::command(rename_all = "camelCase")]
pub async fn expand_trace(
    app: AppHandle,
    project_id: i64,
    root_symbol_id: i64,
    direction: String,
    max_depth: Option<usize>,
    max_nodes: Option<usize>,
) -> Result<TraceResult, AppError> {
    with_index(app, move |index| {
        index.expand_trace(
            project_id,
            root_symbol_id,
            &direction,
            max_depth.unwrap_or(2),
            max_nodes.unwrap_or(10),
        )
    })
    .await
}

#[tauri::command(rename_all = "camelCase")]
pub async fn list_boards(app: AppHandle, project_id: i64) -> Result<Vec<BoardSummary>, AppError> {
    with_index(app, move |index| index.list_boards(project_id)).await
}

#[tauri::command(rename_all = "camelCase")]
pub async fn save_board(app: AppHandle, board: BoardPayload) -> Result<BoardSummary, AppError> {
    with_index(app, move |mut index| index.save_board(&board)).await
}

#[tauri::command(rename_all = "camelCase")]
pub async fn load_board(app: AppHandle, board_id: i64) -> Result<LoadedBoard, AppError> {
    with_index(app, move |index| index.load_board(board_id)).await
}

#[tauri::command(rename_all = "camelCase")]
pub async fn delete_board(app: AppHandle, board_id: i64) -> Result<(), AppError> {
    with_index(app, move |index| index.delete_board(board_id)).await
}

#[tauri::command(rename_all = "camelCase")]
pub async fn list_patterns(
    app: AppHandle,
    project_id: Option<i64>,
    query: String,
    include_dismissed: Option<bool>,
) -> Result<Vec<PatternCard>, AppError> {
    with_index(app, move |index| {
        index.list_patterns(project_id, &query, include_dismissed.unwrap_or(false))
    })
    .await
}

#[tauri::command(rename_all = "camelCase")]
pub async fn get_pattern_detail(
    app: AppHandle,
    occurrence_id: String,
) -> Result<PatternDetail, AppError> {
    with_index(app, move |index| index.pattern_detail(&occurrence_id)).await
}

#[tauri::command(rename_all = "camelCase")]
pub async fn update_pattern_occurrence(
    app: AppHandle,
    edit: PatternEditRequest,
) -> Result<PatternDetail, AppError> {
    with_index(app, move |mut index| index.update_pattern(&edit)).await
}

#[tauri::command(rename_all = "camelCase")]
pub async fn set_pattern_dismissed(
    app: AppHandle,
    occurrence_id: String,
    dismissed: bool,
) -> Result<(), AppError> {
    with_index(app, move |index| {
        index.set_pattern_dismissed(&occurrence_id, dismissed)
    })
    .await
}

#[tauri::command(rename_all = "camelCase")]
pub async fn get_system_flows(
    app: AppHandle,
    project_id: i64,
) -> Result<Vec<SystemFlow>, AppError> {
    with_index(app, move |index| index.system_flows(project_id)).await
}

#[tauri::command(rename_all = "camelCase")]
pub async fn get_symbol_breakdown(
    app: AppHandle,
    project_id: i64,
    symbol_id: i64,
) -> Result<SymbolBreakdown, AppError> {
    with_index(app, move |index| {
        index.symbol_breakdown(project_id, symbol_id)
    })
    .await
}

#[tauri::command(rename_all = "camelCase")]
pub async fn get_symbol_reader_data(
    app: AppHandle,
    project_id: i64,
    symbol_id: i64,
) -> Result<SymbolReaderData, AppError> {
    with_index(app, move |index| {
        index.symbol_reader_data(project_id, symbol_id)
    })
    .await
}

#[tauri::command(rename_all = "camelCase")]
pub async fn set_reading_mark(
    app: AppHandle,
    project_id: i64,
    symbol_id: i64,
    understood: bool,
    note: String,
) -> Result<ReadingMark, AppError> {
    with_index(app, move |index| {
        index.set_reading_mark(project_id, symbol_id, understood, &note)
    })
    .await
}

#[tauri::command(rename_all = "camelCase")]
pub async fn list_reading_marks(
    app: AppHandle,
    project_id: i64,
) -> Result<Vec<ReadingMark>, AppError> {
    with_index(app, move |index| index.list_reading_marks(project_id)).await
}

#[tauri::command(rename_all = "camelCase")]
pub async fn get_project_atlas(
    app: AppHandle,
    project_id: i64,
    prefix: String,
) -> Result<ProjectAtlas, AppError> {
    with_index(app, move |index| index.project_atlas(project_id, &prefix)).await
}

#[tauri::command(rename_all = "camelCase")]
pub async fn get_project_blueprint(
    app: AppHandle,
    project_id: i64,
) -> Result<ProjectBlueprint, AppError> {
    with_index(app, move |index| index.project_blueprint(project_id)).await
}

#[tauri::command(rename_all = "camelCase")]
pub async fn get_module_xray(
    app: AppHandle,
    project_id: i64,
    module_path: String,
) -> Result<ModuleXRay, AppError> {
    with_index(app, move |index| {
        index.module_xray(project_id, &module_path)
    })
    .await
}

#[tauri::command(rename_all = "camelCase")]
pub async fn list_code_notes(app: AppHandle, project_id: i64) -> Result<Vec<CodeNote>, AppError> {
    with_index(app, move |index| index.list_code_notes(project_id)).await
}

#[tauri::command(rename_all = "camelCase")]
pub async fn create_code_note(
    app: AppHandle,
    request: CreateCodeNoteRequest,
) -> Result<CodeNote, AppError> {
    with_index(app, move |index| index.create_code_note(&request)).await
}

#[tauri::command(rename_all = "camelCase")]
pub async fn update_code_note(
    app: AppHandle,
    note_id: i64,
    kind: String,
    body: String,
) -> Result<CodeNote, AppError> {
    with_index(app, move |index| {
        index.update_code_note(note_id, &kind, &body)
    })
    .await
}

#[tauri::command(rename_all = "camelCase")]
pub async fn delete_code_note(app: AppHandle, note_id: i64) -> Result<(), AppError> {
    with_index(app, move |index| index.delete_code_note(note_id)).await
}

#[tauri::command(rename_all = "camelCase")]
pub async fn find_reachability_paths(
    app: AppHandle,
    project_id: i64,
    from_symbol_id: Option<i64>,
    to_symbol_id: Option<i64>,
    to_sink: Option<String>,
    max_depth: Option<usize>,
) -> Result<PathfinderResult, AppError> {
    with_index(app, move |index| {
        index.find_reachability_paths(
            project_id,
            from_symbol_id,
            to_symbol_id,
            to_sink.as_deref(),
            max_depth.unwrap_or(6),
        )
    })
    .await
}
