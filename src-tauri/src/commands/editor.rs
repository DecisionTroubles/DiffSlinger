use crate::domain::repository::NeovimRequest;
use crate::error::AppError;
use crate::services::neovim::NeovimService;

#[tauri::command]
pub async fn open_in_neovim(request: NeovimRequest) -> Result<(), AppError> {
    tauri::async_runtime::spawn_blocking(move || NeovimService::open(&request))
        .await
        .map_err(|error| AppError::Neovim(error.to_string()))?
}
