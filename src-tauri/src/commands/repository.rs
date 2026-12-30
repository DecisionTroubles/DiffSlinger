use tauri::{AppHandle, State};

use crate::domain::repository::{
    ChangedFile, CommitSummary, FileDiffPayload, FileDiffRequest, GitWorkspaceSummary,
    RepositoryRequest,
};
use crate::error::AppError;
use crate::services::git::GitService;
use crate::services::repository_watch::RepositoryWatchState;

#[tauri::command]
pub async fn inspect_repository(
    request: RepositoryRequest,
    changed_paths: Option<Vec<String>>,
) -> Result<Vec<ChangedFile>, AppError> {
    tauri::async_runtime::spawn_blocking(move || {
        GitService::new(&request.repository_path)?
            .changed_files(&request, changed_paths.as_deref().unwrap_or_default())
    })
    .await
    .map_err(|error| AppError::Git(error.to_string()))?
}

#[tauri::command]
pub async fn load_file_diff(request: FileDiffRequest) -> Result<FileDiffPayload, AppError> {
    tauri::async_runtime::spawn_blocking(move || {
        GitService::new(&request.repository.repository_path)?.file_diff_payload(&request)
    })
    .await
    .map_err(|error| AppError::Git(error.to_string()))?
}

#[tauri::command(rename_all = "camelCase")]
pub async fn list_commits(repository_path: String) -> Result<Vec<CommitSummary>, AppError> {
    tauri::async_runtime::spawn_blocking(move || {
        GitService::new(repository_path)?.recent_commits(100)
    })
    .await
    .map_err(|error| AppError::Git(error.to_string()))?
}

#[tauri::command(rename_all = "camelCase")]
pub async fn get_git_workspace(repository_path: String) -> Result<GitWorkspaceSummary, AppError> {
    tauri::async_runtime::spawn_blocking(move || {
        GitService::new(repository_path)?.workspace_summary()
    })
    .await
    .map_err(|error| AppError::Git(error.to_string()))?
}

#[tauri::command(rename_all = "camelCase")]
pub async fn switch_repository_branch(
    repository_path: String,
    branch: String,
) -> Result<GitWorkspaceSummary, AppError> {
    tauri::async_runtime::spawn_blocking(move || {
        GitService::new(repository_path)?.switch_branch(&branch)
    })
    .await
    .map_err(|error| AppError::Git(error.to_string()))?
}

#[tauri::command(rename_all = "camelCase")]
pub fn watch_repository(
    repository_path: String,
    app: AppHandle,
    state: State<'_, RepositoryWatchState>,
) -> Result<(), AppError> {
    state.watch(&repository_path, app)
}
