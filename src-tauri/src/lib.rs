mod commands;
mod domain;
mod error;
mod services;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(services::repository_watch::RepositoryWatchState::default())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            commands::explanation::explain_with_codex,
            commands::index::register_project,
            commands::index::index_project,
            commands::index::sync_project_paths,
            commands::index::get_project_overview,
            commands::index::search_code,
            commands::index::list_clusters,
            commands::index::get_neighborhood,
            commands::index::get_code_span,
            commands::index::get_landscape,
            commands::index::list_file_symbols,
            commands::index::expand_trace,
            commands::index::list_boards,
            commands::index::save_board,
            commands::index::load_board,
            commands::index::delete_board,
            commands::index::list_patterns,
            commands::index::get_pattern_detail,
            commands::index::update_pattern_occurrence,
            commands::index::set_pattern_dismissed,
            commands::index::get_system_flows,
            commands::index::get_symbol_breakdown,
            commands::index::get_symbol_reader_data,
            commands::index::set_reading_mark,
            commands::index::list_reading_marks,
            commands::index::get_project_atlas,
            commands::index::get_project_blueprint,
            commands::index::get_module_xray,
            commands::index::list_code_notes,
            commands::index::create_code_note,
            commands::index::update_code_note,
            commands::index::delete_code_note,
            commands::index::find_reachability_paths,
            commands::repository::inspect_repository,
            commands::repository::load_file_diff,
            commands::repository::list_commits,
            commands::repository::get_git_workspace,
            commands::repository::switch_repository_branch,
            commands::repository::watch_repository,
            commands::editor::open_in_neovim,
        ])
        .run(tauri::generate_context!())
        .expect("failed to run Scope");
}
