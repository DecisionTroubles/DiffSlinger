use crate::domain::repository::{ChangedFile, FileDiffPayload, FileDiffRequest, RepositoryRequest};
use crate::error::AppError;
use crate::services::git::GitService;

#[tauri::command]
pub async fn inspect_repository(request: RepositoryRequest) -> Result<Vec<ChangedFile>, AppError> {
    tauri::async_runtime::spawn_blocking(move || {
        GitService::new(&request.repository_path)?.changed_files(&request)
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
