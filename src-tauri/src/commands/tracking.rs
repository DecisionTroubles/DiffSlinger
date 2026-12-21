use tauri::{AppHandle, State};

use crate::domain::repository::StepSummary;
use crate::error::AppError;
use crate::services::checkpoints::StepTrackerState;
use crate::services::repository_watch::RepositoryWatchState;

#[tauri::command(rename_all = "camelCase")]
pub fn watch_repository(
    repository_path: String,
    app: AppHandle,
    state: State<'_, RepositoryWatchState>,
) -> Result<(), AppError> {
    state.watch(&repository_path, app)
}

#[tauri::command(rename_all = "camelCase")]
pub async fn start_repository_tracking(
    repository_path: String,
    state: State<'_, StepTrackerState>,
) -> Result<Vec<StepSummary>, AppError> {
    let tracker = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || tracker.start(&repository_path))
        .await
        .map_err(|error| AppError::Git(error.to_string()))?
}

#[tauri::command(rename_all = "camelCase")]
pub async fn capture_repository_step(
    repository_path: String,
    paths: Option<Vec<String>>,
    state: State<'_, StepTrackerState>,
) -> Result<Option<StepSummary>, AppError> {
    let tracker = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        tracker.capture(&repository_path, paths.as_deref())
    })
    .await
    .map_err(|error| AppError::Git(error.to_string()))?
}

#[tauri::command(rename_all = "camelCase")]
pub async fn list_repository_steps(
    repository_path: String,
    state: State<'_, StepTrackerState>,
) -> Result<Vec<StepSummary>, AppError> {
    let tracker = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || tracker.list(&repository_path))
        .await
        .map_err(|error| AppError::Git(error.to_string()))?
}
