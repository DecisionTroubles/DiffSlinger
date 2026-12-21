use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::domain::repository::{
    ChangedFile, CommitSummary, FileDiffPayload, FileDiffRequest, FileStatus, GitWorkspaceSummary,
    PreviewKind, RepositoryRequest, SourceKind,
};
use crate::error::AppError;
use crate::services::git_content::{Content, content_at, decoded_patch, worktree_content};
use crate::services::git_history::{
    recent_commits, ref_or_empty_tree, switch_branch, workspace_summary,
};
use crate::services::hidden_process::hidden_command;
use crate::services::untracked::{describe_untracked_files, untracked_payload};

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

    pub fn changed_files(
        &self,
        request: &RepositoryRequest,
        changed_paths: &[String],
    ) -> Result<Vec<ChangedFile>, AppError> {
        let mut args = vec![
            "diff".to_owned(),
            "--numstat".to_owned(),
            "-z".to_owned(),
            "--no-renames".to_owned(),
        ];
        let range = self.diff_range(request)?;
        args.extend_from_slice(&range);
        args.push("--".to_owned());
        let output = self.run(&args)?;
        let mut files = parse_numstat(&output);
        let statuses = self.file_statuses(&range)?;
        for file in &mut files {
            file.status = statuses
                .get(&file.path)
                .copied()
                .unwrap_or(FileStatus::Modified);
        }
        if matches!(request.source_kind, SourceKind::WorkingTree) {
            let paths = self.run(&[
                "ls-files".into(),
                "--others".into(),
                "-z".into(),
                "--exclude-standard".into(),
            ])?;
            files.extend(describe_untracked_files(
                &self.repository,
                &paths,
                changed_paths,
            )?);
        }
        Ok(files)
    }

    fn file_statuses(&self, range: &[String]) -> Result<HashMap<String, FileStatus>, AppError> {
        let mut args = vec![
            "diff".to_owned(),
            "--name-status".to_owned(),
            "-z".to_owned(),
            "--no-renames".to_owned(),
        ];
        args.extend_from_slice(range);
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

    pub fn file_diff_payload(
        &self,
        request: &FileDiffRequest,
    ) -> Result<FileDiffPayload, AppError> {
        let path = request.file_path.as_str();
        self.validate_relative_path(path)?;
        let source = &request.repository;
        if matches!(source.source_kind, SourceKind::WorkingTree) && self.is_untracked(path)? {
            return untracked_payload(&self.repository, path);
        }

        let lines = if source.full_file {
            FULL_FILE_CONTEXT_LINES
        } else {
            source.context_lines.unwrap_or(3).min(20).into()
        };
        let context = format!("--unified={lines}");
        let mut args = vec![
            "diff".into(),
            "--no-ext-diff".into(),
            "--no-color".into(),
            "--no-renames".into(),
            "--no-textconv".into(),
            context.clone(),
        ];
        args.extend(self.diff_range(source)?);
        args.extend(["--".into(), path.into()]);
        let patch = self.run_bytes(&args)?;
        let mut kind = PreviewKind::Patch;
        let mut diff = match String::from_utf8(patch) {
            Ok(text) => text,
            Err(_) => {
                kind = PreviewKind::UnsupportedEncoding;
                String::new()
            }
        };
        if diff.contains('\0') || diff.lines().any(|line| line.starts_with("Binary files ")) {
            kind = PreviewKind::Binary;
        }
        let (old, new) = match source.source_kind {
            SourceKind::WorkingTree => (
                content_at(&self.repository, "HEAD", path)?,
                worktree_content(&self.repository, path)?,
            ),
            SourceKind::Commit => {
                let head = source.head.as_deref().unwrap_or("HEAD");
                (
                    content_at(&self.repository, &format!("{head}^"), path)?,
                    content_at(&self.repository, head, path)?,
                )
            }
            SourceKind::PullRequest | SourceKind::AgentStep => {
                let side = |revision: Option<&str>| match revision {
                    Some(rev) => content_at(&self.repository, rev, path),
                    None => Ok(Content::Absent),
                };
                (side(source.base.as_deref())?, side(source.head.as_deref())?)
            }
        };
        if kind != PreviewKind::Patch {
            match (&old, &new) {
                (Content::Unavailable(reason), _) | (_, Content::Unavailable(reason)) => {
                    kind = *reason
                }
                (Content::Text { utf16: true, .. }, _) | (_, Content::Text { utf16: true, .. }) => {
                    diff = decoded_patch(old.text(), new.text(), &context)?;
                    kind = if diff.is_empty() {
                        PreviewKind::EncodingChange
                    } else {
                        PreviewKind::Patch
                    };
                }
                _ => {}
            }
            if kind != PreviewKind::Patch {
                diff.clear();
            }
        }
        Ok(FileDiffPayload {
            diff,
            preview_kind: kind,
            old_content: old.into_text(),
            new_content: new.into_text(),
        })
    }

    fn is_untracked(&self, relative: &str) -> Result<bool, AppError> {
        let paths = self.run(&[
            "ls-files".into(),
            "-z".into(),
            "--others".into(),
            "--exclude-standard".into(),
            "--".into(),
            relative.into(),
        ])?;
        Ok(paths.split_terminator('\0').any(|path| path == relative))
    }

    fn validate_relative_path(&self, relative: &str) -> Result<(), AppError> {
        if relative.is_empty()
            || Path::new(relative)
                .components()
                .any(|part| !matches!(part, std::path::Component::Normal(_)))
        {
            return Err(AppError::PathOutsideRepository(relative.to_owned()));
        }
        Ok(())
    }

    fn run(&self, args: &[String]) -> Result<String, AppError> {
        String::from_utf8(self.run_bytes(args)?)
            .map_err(|_| AppError::Git("Git returned a filename that is not valid UTF-8".into()))
    }

    fn run_bytes(&self, args: &[String]) -> Result<Vec<u8>, AppError> {
        let output = hidden_command("git")
            .arg("--literal-pathspecs")
            .args(args)
            .current_dir(&self.repository)
            .output()?;
        if !output.status.success() {
            return Err(AppError::Git(
                String::from_utf8_lossy(&output.stderr).trim().to_owned(),
            ));
        }
        Ok(output.stdout)
    }

    fn diff_range(&self, request: &RepositoryRequest) -> Result<Vec<String>, AppError> {
        match request.source_kind {
            SourceKind::WorkingTree => Ok(vec![ref_or_empty_tree(&self.repository, "HEAD")?]),
            SourceKind::Commit => {
                let head = request.head.as_deref().unwrap_or("HEAD");
                Ok(vec![
                    ref_or_empty_tree(&self.repository, &format!("{head}^"))?,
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
        .split_terminator('\0')
        .filter_map(|line| {
            let mut fields = line.splitn(3, '\t');
            let additions = fields.next()?.parse().unwrap_or(0);
            let deletions = fields.next()?.parse().unwrap_or(0);
            let path = fields.next()?.to_owned();
            Some(ChangedFile {
                id: path.clone(),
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
    let mut fields = output.split_terminator('\0');
    let mut statuses = HashMap::new();
    while let (Some(code), Some(path)) = (fields.next(), fields.next()) {
        let status = match code {
            "A" => FileStatus::Added,
            "D" => FileStatus::Deleted,
            _ => FileStatus::Modified,
        };
        statuses.insert(path.to_owned(), status);
    }
    statuses
}

#[cfg(test)]
mod tests {
    use crate::domain::repository::FileStatus;

    use super::{parse_name_status, parse_numstat};

    #[test]
    fn parses_text_and_binary_stats() {
        let files = parse_numstat("12\t3\tsrc/retry.ts\0-\t-\timage.png\0");
        assert_eq!(files.len(), 2);
        assert_eq!(files[0].additions, 12);
        assert_eq!(files[0].path, "src/retry.ts");
        assert_eq!(files[1].additions, 0);
    }

    #[test]
    fn parses_file_lifecycle_statuses() {
        let statuses = parse_name_status("A\0src/new.rs\0M\0src/lib.rs\0D\0src/old.rs\0");
        assert_eq!(statuses["src/new.rs"], FileStatus::Added);
        assert_eq!(statuses["src/lib.rs"], FileStatus::Modified);
        assert_eq!(statuses["src/old.rs"], FileStatus::Deleted);
    }
}
