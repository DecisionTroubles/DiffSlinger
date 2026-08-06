use crate::domain::repository::ExplainRequest;
use crate::error::AppError;
use crate::services::codex::CodexService;

#[tauri::command]
pub async fn explain_with_codex(request: ExplainRequest) -> Result<String, AppError> {
    tauri::async_runtime::spawn_blocking(move || CodexService::explain(&request))
        .await
        .map_err(|error| AppError::Codex(error.to_string()))?
}
