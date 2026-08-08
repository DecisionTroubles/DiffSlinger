use std::path::Path;

use crate::domain::repository::CommitSummary;
use crate::error::AppError;
use crate::services::hidden_process::hidden_command;

pub fn recent_commits(repository: &Path, limit: u16) -> Result<Vec<CommitSummary>, AppError> {
    let output = hidden_command("git")
        .args([
            "log",
            &format!("--max-count={}", limit.clamp(1, 200)),
            "--date=short",
            "--pretty=format:%H%x1f%h%x1f%s%x1f%b%x1f%an%x1f%ad%x1e",
        ])
        .current_dir(repository)
        .output()?;
    if !output.status.success() {
        return Err(AppError::Git(
            String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        ));
    }
    Ok(parse_commits(&String::from_utf8_lossy(&output.stdout)))
}

pub fn commit_parent_or_empty(repository: &Path, head: &str) -> String {
    const EMPTY_TREE: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";
    let reference = format!("{head}^");
    hidden_command("git")
        .args(["rev-parse", "--verify", &reference])
        .current_dir(repository)
        .output()
        .ok()
        .filter(|value| value.status.success())
        .and_then(|value| String::from_utf8(value.stdout).ok())
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| EMPTY_TREE.to_owned())
}

fn parse_commits(output: &str) -> Vec<CommitSummary> {
    output
        .split('\x1e')
        .filter_map(|record| {
            let fields: Vec<_> = record.trim().split('\x1f').collect();
            (fields.len() == 6).then(|| CommitSummary {
                hash: fields[0].to_owned(),
                short_hash: fields[1].to_owned(),
                subject: fields[2].to_owned(),
                body: fields[3].trim().to_owned(),
                author: fields[4].to_owned(),
                authored_date: fields[5].to_owned(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::parse_commits;

    #[test]
    fn parses_commit_records() {
        let commits = parse_commits(
            "abc\x1fabc1234\x1fFix UI\x1fExplain why.\n\nMore detail.\x1fSanzhar\x1f2026-08-06\x1e",
        );
        assert_eq!(commits.len(), 1);
        assert_eq!(commits[0].subject, "Fix UI");
        assert_eq!(commits[0].body, "Explain why.\n\nMore detail.");
    }
}
