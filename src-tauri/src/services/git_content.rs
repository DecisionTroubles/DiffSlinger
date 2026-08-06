use std::path::Path;

use crate::services::hidden_process::hidden_command;

pub fn content_at(repository: &Path, reference: &str, relative: &str) -> Option<String> {
    let output = hidden_command("git")
        .args(["show", &format!("{reference}:{relative}")])
        .current_dir(repository)
        .output()
        .ok()?;
    limited_text(output.status.success().then_some(output.stdout)?)
}

pub fn worktree_content(repository: &Path, relative: &str) -> Option<String> {
    std::fs::read(repository.join(relative))
        .ok()
        .and_then(limited_text)
}

fn limited_text(bytes: Vec<u8>) -> Option<String> {
    const HIGHLIGHT_LIMIT_BYTES: usize = 1_000_000;
    if bytes.len() > HIGHLIGHT_LIMIT_BYTES {
        return None;
    }
    String::from_utf8(bytes).ok()
}
