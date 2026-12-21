use crate::error::AppError;
use crate::services::knowledge::{Catalog, Evidence, IdeaSummary, Occurrence};
use tauri::{AppHandle, Manager};

async fn with_catalog<T: Send + 'static>(
    app: AppHandle,
    read: impl FnOnce(Catalog) -> Result<T, AppError> + Send + 'static,
) -> Result<T, AppError> {
    let directory = app
        .path()
        .app_data_dir()
        .map_err(|error| AppError::Knowledge(error.to_string()))?;
    tauri::async_runtime::spawn_blocking(move || read(Catalog::open(&directory)?))
        .await
        .map_err(|error| AppError::Knowledge(error.to_string()))?
}

#[tauri::command]
pub async fn search_ideas(app: AppHandle, query: String) -> Result<Vec<IdeaSummary>, AppError> {
    with_catalog(app, move |catalog| catalog.search(&query)).await
}

#[tauri::command]
pub async fn get_occurrence(app: AppHandle, id: String) -> Result<Occurrence, AppError> {
    with_catalog(app, move |catalog| catalog.occurrence(&id)).await
}

#[tauri::command]
pub async fn get_evidence(app: AppHandle, id: String) -> Result<Evidence, AppError> {
    with_catalog(app, move |catalog| catalog.evidence(&id)).await
}
