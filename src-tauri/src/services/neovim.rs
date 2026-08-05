use std::path::Path;
use std::process::Command;

use crate::domain::repository::NeovimRequest;
use crate::error::AppError;

pub struct NeovimService;

impl NeovimService {
    pub fn open(request: &NeovimRequest) -> Result<(), AppError> {
        let repository = Path::new(&request.repository_path).canonicalize()?;
        let file = repository.join(&request.file_path);
        let absolute_file = if file.exists() {
            file.canonicalize()?
        } else {
            file
        };
        if !absolute_file.starts_with(&repository) {
            return Err(AppError::PathOutsideRepository(request.file_path.clone()));
        }

        let command = request.command.trim();
        if command.is_empty() {
            return Err(AppError::Neovim("Neovim command is empty".to_owned()));
        }

        Command::new(command)
            .current_dir(repository)
            .arg(format!("+{}", request.line.max(1)))
            .arg(absolute_file)
            .spawn()
            .map_err(|error| AppError::Neovim(error.to_string()))?;
        Ok(())
    }
}
