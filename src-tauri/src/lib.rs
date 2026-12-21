mod commands;
mod domain;
mod error;
mod services;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(services::checkpoints::StepTrackerState::default())
        .manage(services::repository_watch::RepositoryWatchState::default())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            commands::explanation::explain_with_codex,
            commands::knowledge::search_ideas,
            commands::knowledge::get_occurrence,
            commands::knowledge::get_evidence,
            commands::repository::inspect_repository,
            commands::repository::load_file_diff,
            commands::repository::list_commits,
            commands::repository::get_git_workspace,
            commands::repository::switch_repository_branch,
            commands::tracking::watch_repository,
            commands::tracking::start_repository_tracking,
            commands::tracking::capture_repository_step,
            commands::tracking::list_repository_steps,
            commands::editor::open_in_neovim,
        ])
        .run(tauri::generate_context!())
        .expect("failed to run DiffSlinger");
}
