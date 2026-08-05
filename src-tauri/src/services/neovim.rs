use std::path::Path;
use std::process::{Command, Output};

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
        let command = required(&request.command, "Neovim command")?;
        let server = required(&request.server_address, "Neovim server address")?;

        ensure_success(
            run_hidden(
                command,
                &repository,
                ["--server", server, "--remote-expr", "1"],
            )?,
            "connect to Neovim server",
        )?;
        let file_arg = absolute_file.to_string_lossy().into_owned();
        ensure_success(
            run_hidden(
                command,
                &repository,
                ["--server", server, "--remote", &file_arg],
            )?,
            "open file in Neovim",
        )?;
        let line_arg = format!(":{}<CR>", request.line.max(1));
        ensure_success(
            run_hidden(
                command,
                &repository,
                ["--server", server, "--remote-send", &line_arg],
            )?,
            "move Neovim cursor",
        )
    }
}

fn required<'a>(value: &'a str, name: &str) -> Result<&'a str, AppError> {
    let value = value.trim();
    if value.is_empty() {
        return Err(AppError::Neovim(format!("{name} is empty")));
    }
    Ok(value)
}

fn run_hidden<const N: usize>(
    command: &str,
    directory: &Path,
    args: [&str; N],
) -> Result<Output, AppError> {
    let mut process = Command::new(command);
    process.current_dir(directory).args(args);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        process.creation_flags(0x08000000);
    }
    process
        .output()
        .map_err(|error| AppError::Neovim(error.to_string()))
}

fn ensure_success(output: Output, action: &str) -> Result<(), AppError> {
    if output.status.success() {
        return Ok(());
    }
    let detail = String::from_utf8_lossy(&output.stderr).trim().to_owned();
    Err(AppError::Neovim(if detail.is_empty() {
        action.to_owned()
    } else {
        format!("{action}: {detail}")
    }))
}
