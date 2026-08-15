use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Stdio;

use crate::domain::repository::{
    ChangedFile, CommitSummary, FileDiffPayload, FileDiffRequest, FileStatus, GitWorkspaceSummary,
    RepositoryRequest, SourceKind,
};
use crate::error::AppError;
use crate::services::git_content::{content_at, worktree_content};
use crate::services::git_history::{
    commit_parent_or_empty, recent_commits, switch_branch, workspace_summary,
};
use crate::services::hidden_process::hidden_command;
use crate::services::untracked::{build_untracked_diff, describe_untracked_file};

const FULL_FILE_CONTEXT_LINES: u32 = 1_000_000;

pub struct GitService {
    repository: PathBuf,
}

impl GitService {
    pub fn new(path: impl AsRef<Path>) -> Result<Self, AppError> {
        let path = path.as_ref();
        if !path.exists() {
            return Err(AppError::MissingRepository(path.display().to_string()));
        }
        Ok(Self {
            repository: path.canonicalize()?,
        })
    }

    pub fn changed_files(&self, request: &RepositoryRequest) -> Result<Vec<ChangedFile>, AppError> {
        let mut args = vec![
            "diff".to_owned(),
            "--numstat".to_owned(),
            "--no-renames".to_owned(),
        ];
        args.extend(self.diff_range(request)?);
        args.push("--".to_owned());
        let output = self.run(&args)?;
        let mut files = parse_numstat(&output);
        let statuses = self.file_statuses(request)?;
        for file in &mut files {
            file.status = statuses
                .get(&file.path)
                .copied()
                .unwrap_or(FileStatus::Modified);
        }
        if matches!(request.source_kind, SourceKind::WorkingTree) {
            for path in self
                .run(&[
                    "ls-files".to_owned(),
                    "--others".to_owned(),
                    "--exclude-standard".to_owned(),
                ])?
                .lines()
            {
                match describe_untracked_file(&self.repository, path) {
                    Ok(file) => files.push(file),
                    Err(AppError::Io(error)) if error.kind() == std::io::ErrorKind::NotFound => {
                        // The watcher may observe a file deletion between `git ls-files`
                        // and this metadata read. The next refresh will remove the row.
                    }
                    Err(error) => return Err(error),
                }
            }
        }
        Ok(files)
    }

    fn file_statuses(
        &self,
        request: &RepositoryRequest,
    ) -> Result<HashMap<String, FileStatus>, AppError> {
        let mut args = vec![
            "diff".to_owned(),
            "--name-status".to_owned(),
            "--no-renames".to_owned(),
        ];
        args.extend(self.diff_range(request)?);
        args.push("--".to_owned());
        Ok(parse_name_status(&self.run(&args)?))
    }

    pub fn recent_commits(&self, limit: u16) -> Result<Vec<CommitSummary>, AppError> {
        recent_commits(&self.repository, limit)
    }

    pub fn workspace_summary(&self) -> Result<GitWorkspaceSummary, AppError> {
        workspace_summary(&self.repository)
    }

    pub fn switch_branch(&self, branch: &str) -> Result<GitWorkspaceSummary, AppError> {
        switch_branch(&self.repository, branch)
    }

    pub fn file_diff(&self, request: &FileDiffRequest) -> Result<String, AppError> {
        self.validate_relative_path(&request.file_path)?;
        if matches!(request.repository.source_kind, SourceKind::WorkingTree)
            && !self.is_tracked(&request.file_path)?
        {
            return match build_untracked_diff(&self.repository, &request.file_path) {
                Err(AppError::Io(error)) if error.kind() == std::io::ErrorKind::NotFound => {
                    Ok(String::new())
                }
                result => result,
            };
        }
        let mut args = vec![
            "diff".to_owned(),
            "--no-ext-diff".to_owned(),
            "--no-textconv".to_owned(),
            if request.repository.full_file {
                format!("--unified={FULL_FILE_CONTEXT_LINES}")
            } else {
                format!(
                    "--unified={}",
                    request.repository.context_lines.unwrap_or(3).min(20)
                )
            },
        ];
        args.extend(self.diff_range(&request.repository)?);
        args.push("--".to_owned());
        args.push(request.file_path.clone());
        self.run(&args)
    }

    pub fn file_diff_payload(
        &self,
        request: &FileDiffRequest,
    ) -> Result<FileDiffPayload, AppError> {
        let diff = self.file_diff(request)?;
        let (old_content, new_content) =
            match request.repository.source_kind {
                SourceKind::WorkingTree => (
                    content_at(&self.repository, "HEAD", &request.file_path),
                    worktree_content(&self.repository, &request.file_path),
                ),
                SourceKind::Commit => {
                    let head = request.repository.head.as_deref().unwrap_or("HEAD");
                    (
                        content_at(&self.repository, &format!("{head}^"), &request.file_path),
                        content_at(&self.repository, head, &request.file_path),
                    )
                }
                SourceKind::PullRequest | SourceKind::AgentStep => {
                    (
                        request.repository.base.as_deref().and_then(|base| {
                            content_at(&self.repository, base, &request.file_path)
                        }),
                        request.repository.head.as_deref().and_then(|head| {
                            content_at(&self.repository, head, &request.file_path)
                        }),
                    )
                }
            };
        Ok(FileDiffPayload {
            diff,
            old_content,
            new_content,
        })
    }

    fn is_tracked(&self, relative: &str) -> Result<bool, AppError> {
        let status = hidden_command("git")
            .args(["ls-files", "--error-unmatch", "--", relative])
            .current_dir(&self.repository)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()?;
        Ok(status.success())
    }

    fn validate_relative_path(&self, relative: &str) -> Result<(), AppError> {
        let candidate = self.repository.join(relative);
        if candidate
            .components()
            .any(|part| matches!(part, std::path::Component::ParentDir))
        {
            return Err(AppError::PathOutsideRepository(relative.to_owned()));
        }
        Ok(())
    }

    fn run(&self, args: &[String]) -> Result<String, AppError> {
        let output = hidden_command("git")
            .args(args)
            .current_dir(&self.repository)
            .output()?;
        if !output.status.success() {
            return Err(AppError::Git(
                String::from_utf8_lossy(&output.stderr).trim().to_owned(),
            ));
        }
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    }

    fn diff_range(&self, request: &RepositoryRequest) -> Result<Vec<String>, AppError> {
        match request.source_kind {
            SourceKind::WorkingTree => Ok(vec!["HEAD".to_owned()]),
            SourceKind::Commit => {
                let head = request.head.as_deref().unwrap_or("HEAD");
                Ok(vec![
                    commit_parent_or_empty(&self.repository, head),
                    head.to_owned(),
                ])
            }
            SourceKind::PullRequest | SourceKind::AgentStep => {
                Ok(match (&request.base, &request.head) {
                    (Some(base), Some(head)) => vec![base.clone(), head.clone()],
                    _ => vec!["HEAD".to_owned()],
                })
            }
        }
    }
}

fn parse_numstat(output: &str) -> Vec<ChangedFile> {
    output
        .lines()
        .filter_map(|line| {
            let mut fields = line.splitn(3, '\t');
            let additions = fields.next()?.parse().unwrap_or(0);
            let deletions = fields.next()?.parse().unwrap_or(0);
            let path = fields.next()?.to_owned();
            Some(ChangedFile {
                id: path.replace(['/', '\\'], "-"),
                path,
                additions,
                deletions,
                viewed: false,
                status: FileStatus::Modified,
            })
        })
        .collect()
}

fn parse_name_status(output: &str) -> HashMap<String, FileStatus> {
    output
        .lines()
        .filter_map(|line| {
            let (code, path) = line.split_once('\t')?;
            let status = match code.chars().next()? {
                'A' => FileStatus::Added,
                'D' => FileStatus::Deleted,
                _ => FileStatus::Modified,
            };
            Some((path.to_owned(), status))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::domain::repository::FileStatus;

    use super::{parse_name_status, parse_numstat};

    #[test]
    fn parses_text_and_binary_stats() {
        let files = parse_numstat("12\t3\tsrc/retry.ts\n-\t-\timage.png\n");
        assert_eq!(files.len(), 2);
        assert_eq!(files[0].additions, 12);
        assert_eq!(files[0].path, "src/retry.ts");
        assert_eq!(files[1].additions, 0);
    }

    #[test]
    fn parses_file_lifecycle_statuses() {
        let statuses = parse_name_status("A\tsrc/new.rs\nM\tsrc/lib.rs\nD\tsrc/old.rs\n");
        assert_eq!(statuses["src/new.rs"], FileStatus::Added);
        assert_eq!(statuses["src/lib.rs"], FileStatus::Modified);
        assert_eq!(statuses["src/old.rs"], FileStatus::Deleted);
    }
}
