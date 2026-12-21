use std::path::Path;

use crate::domain::repository::{BranchSummary, CommitSummary, GitWorkspaceSummary};
use crate::error::AppError;
use crate::services::hidden_process::hidden_command;

pub fn recent_commits(repository: &Path, limit: u16) -> Result<Vec<CommitSummary>, AppError> {
    if resolve_ref(repository, "HEAD")?.is_none() {
        return Ok(Vec::new());
    }
    let output = hidden_command("git")
        .args([
            "log",
            "--encoding=UTF-8",
            &format!("--max-count={}", limit.clamp(1, 200)),
            "--date=short",
            "--decorate=short",
            "--pretty=format:%H%x1f%h%x1f%s%x1f%b%x1f%an%x1f%ad%x1f%D%x1e",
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

fn resolve_ref(repository: &Path, reference: &str) -> Result<Option<String>, AppError> {
    let output = hidden_command("git")
        .args([
            "rev-parse",
            "--verify",
            "--quiet",
            "--end-of-options",
            reference,
        ])
        .current_dir(repository)
        .output()?;
    match output.status.code() {
        Some(0) => Ok(Some(
            String::from_utf8_lossy(&output.stdout).trim().to_owned(),
        )),
        Some(1) => Ok(None),
        _ => Err(AppError::Git(
            String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        )),
    }
}

pub fn ref_or_empty_tree(repository: &Path, reference: &str) -> Result<String, AppError> {
    match resolve_ref(repository, reference)? {
        Some(hash) => Ok(hash),
        None => run_git(repository, &["hash-object", "-t", "tree", "--stdin"]),
    }
}

fn parse_commits(output: &str) -> Vec<CommitSummary> {
    output
        .split('\x1e')
        .filter_map(|record| {
            let fields: Vec<_> = record.trim().split('\x1f').collect();
            (fields.len() == 7).then(|| CommitSummary {
                hash: fields[0].to_owned(),
                short_hash: fields[1].to_owned(),
                subject: fields[2].to_owned(),
                body: fields[3].trim().to_owned(),
                author: fields[4].to_owned(),
                authored_date: fields[5].to_owned(),
                refs: fields[6]
                    .split(',')
                    .map(str::trim)
                    .filter(|value| {
                        !value.is_empty()
                            && !value.ends_with("/HEAD")
                            && !value.contains("/HEAD ->")
                    })
                    .map(str::to_owned)
                    .collect(),
            })
        })
        .collect()
}

pub fn workspace_summary(repository: &Path) -> Result<GitWorkspaceSummary, AppError> {
    let current_branch = run_git(repository, &["branch", "--show-current"])?;
    let head_hash =
        run_git_optional(repository, &["rev-parse", "--short=12", "HEAD"]).unwrap_or_default();
    let upstream = run_git_optional(
        repository,
        &[
            "rev-parse",
            "--abbrev-ref",
            "--symbolic-full-name",
            "@{upstream}",
        ],
    );
    let (ahead, behind) = upstream
        .as_ref()
        .and_then(|_| {
            run_git_optional(
                repository,
                &["rev-list", "--left-right", "--count", "HEAD...@{upstream}"],
            )
        })
        .and_then(|value| parse_divergence(&value))
        .unwrap_or((0, 0));
    let upstream_head_hash = upstream
        .as_ref()
        .and_then(|name| run_git_optional(repository, &["rev-parse", "--short=12", name]));
    let refs = run_git(
        repository,
        &[
            "for-each-ref",
            "--sort=-committerdate",
            "--format=%(refname)%1f%(refname:short)%1f%(objectname:short=12)%1f%(subject)%1e",
            "refs/heads",
            "refs/remotes",
        ],
    )?;
    let (local_branches, remote_branches) = parse_branches(&refs, &current_branch);
    Ok(GitWorkspaceSummary {
        current_branch,
        head_hash,
        upstream,
        upstream_head_hash,
        ahead,
        behind,
        local_branches,
        remote_branches,
    })
}

pub fn switch_branch(repository: &Path, branch: &str) -> Result<GitWorkspaceSummary, AppError> {
    let summary = workspace_summary(repository)?;
    if !summary
        .local_branches
        .iter()
        .any(|item| item.name == branch)
    {
        return Err(AppError::Git(format!("unknown local branch: {branch}")));
    }
    run_git(repository, &["switch", branch])?;
    workspace_summary(repository)
}

fn parse_branches(output: &str, current: &str) -> (Vec<BranchSummary>, Vec<BranchSummary>) {
    let mut local = Vec::new();
    let mut remote = Vec::new();
    for record in output.split('\x1e') {
        let fields: Vec<_> = record.trim().split('\x1f').collect();
        if fields.len() != 4 || fields[0].ends_with("/HEAD") {
            continue;
        }
        let branch = BranchSummary {
            name: fields[1].to_owned(),
            commit_hash: fields[2].to_owned(),
            subject: fields[3].to_owned(),
            is_current: fields[0].starts_with("refs/heads/") && fields[1] == current,
        };
        if fields[0].starts_with("refs/heads/") {
            local.push(branch);
        } else if fields[0].starts_with("refs/remotes/") {
            remote.push(branch);
        }
    }
    (local, remote)
}

fn parse_divergence(value: &str) -> Option<(u64, u64)> {
    let mut fields = value.split_whitespace();
    Some((fields.next()?.parse().ok()?, fields.next()?.parse().ok()?))
}

fn run_git(repository: &Path, args: &[&str]) -> Result<String, AppError> {
    let output = hidden_command("git")
        .args(args)
        .current_dir(repository)
        .output()?;
    if !output.status.success() {
        return Err(AppError::Git(
            String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

fn run_git_optional(repository: &Path, args: &[&str]) -> Option<String> {
    run_git(repository, args)
        .ok()
        .filter(|value| !value.is_empty())
}

#[cfg(test)]
mod tests {
    use super::{parse_branches, parse_commits, parse_divergence};

    #[test]
    fn parses_commit_records() {
        let commits = parse_commits(
            "abc\x1fabc1234\x1fFix UI\x1fExplain why.\n\nMore detail.\x1fSanzhar\x1f2026-08-06\x1fHEAD -> main, origin/main\x1e",
        );
        assert_eq!(commits.len(), 1);
        assert_eq!(commits[0].subject, "Fix UI");
        assert_eq!(commits[0].body, "Explain why.\n\nMore detail.");
        assert_eq!(commits[0].refs, ["HEAD -> main", "origin/main"]);
    }

    #[test]
    fn parses_local_remote_branches_and_divergence() {
        let output = "refs/heads/main\x1fmain\x1fabc1234\x1fCurrent\x1e\
refs/heads/feature\x1ffeature\x1fdef5678\x1fFeature\x1e\
refs/remotes/origin/main\x1forigin/main\x1fabc1234\x1fCurrent\x1e\
refs/remotes/origin/HEAD\x1forigin/HEAD\x1fabc1234\x1fCurrent\x1e";
        let (local, remote) = parse_branches(output, "main");
        assert_eq!(local.len(), 2);
        assert!(local[0].is_current);
        assert_eq!(remote.len(), 1);
        assert_eq!(remote[0].name, "origin/main");
        assert_eq!(parse_divergence("3\t2"), Some((3, 2)));
    }
}
