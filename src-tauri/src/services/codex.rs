use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use crate::domain::repository::ExplainRequest;
use crate::error::AppError;
use crate::services::hidden_process::hidden_command;

pub struct CodexService;

impl CodexService {
    pub fn explain(request: &ExplainRequest) -> Result<String, AppError> {
        let repository = Path::new(&request.repository_path).canonicalize()?;
        let command = required(&request.command, "Codex command")?;
        let prompt = required(&request.prompt, "Explanation prompt")?;
        if prompt.len() > 128_000 {
            return Err(AppError::Codex("prompt exceeds 128 KB".to_owned()));
        }

        let mut process = codex_command(command);
        process.args([
            "exec",
            "--ephemeral",
            "--ignore-user-config",
            "--sandbox",
            "read-only",
            "--color",
            "never",
        ]);
        if let Some(model) = request
            .model
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            process.args(["--model", model]);
        }
        process
            .arg("-")
            .current_dir(repository)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = process
            .spawn()
            .map_err(|error| AppError::Codex(error.to_string()))?;
        child
            .stdin
            .take()
            .ok_or_else(|| AppError::Codex("could not open Codex stdin".to_owned()))?
            .write_all(prompt.as_bytes())?;
        let output = child.wait_with_output()?;
        if !output.status.success() {
            let detail = String::from_utf8_lossy(&output.stderr).trim().to_owned();
            return Err(AppError::Codex(if detail.is_empty() {
                "process exited without a response".to_owned()
            } else {
                detail
            }));
        }
        let response = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        if response.is_empty() {
            return Err(AppError::Codex(
                "process returned an empty response".to_owned(),
            ));
        }
        Ok(response)
    }
}

fn codex_command(command: &str) -> Command {
    #[cfg(windows)]
    if command.eq_ignore_ascii_case("codex")
        || command.to_ascii_lowercase().ends_with(".cmd")
        || command.to_ascii_lowercase().ends_with(".bat")
    {
        let mut process = hidden_command("cmd.exe");
        process.args(["/d", "/s", "/c", command]);
        return process;
    }
    hidden_command(command)
}

fn required<'a>(value: &'a str, name: &str) -> Result<&'a str, AppError> {
    let value = value.trim();
    if value.is_empty() {
        return Err(AppError::Codex(format!("{name} is empty")));
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::CodexService;
    use crate::domain::repository::ExplainRequest;

    #[test]
    fn rejects_oversized_prompt_before_launch() {
        let request = ExplainRequest {
            repository_path: std::env::current_dir()
                .expect("current dir")
                .display()
                .to_string(),
            prompt: "x".repeat(128_001),
            command: "codex".to_owned(),
            model: None,
        };
        let error = CodexService::explain(&request).expect_err("oversized prompt should fail");
        assert!(error.to_string().contains("128 KB"));
    }
}
