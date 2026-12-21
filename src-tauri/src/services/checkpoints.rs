use crate::services::temporary_directory::TemporaryDirectory;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::domain::repository::StepSummary;
use crate::error::AppError;
use crate::services::hidden_process::hidden_command;

type TrackerSlot = Arc<Mutex<Option<RepositoryTracker>>>;

#[derive(Clone, Default)]
pub struct StepTrackerState {
    trackers: Arc<Mutex<HashMap<PathBuf, TrackerSlot>>>,
}

struct RepositoryTracker {
    last: Snapshot,
    steps: Vec<StepSummary>,
}

struct Snapshot {
    commit: String,
    tree: String,
}

impl StepTrackerState {
    fn slot(&self, repository: &Path) -> Result<TrackerSlot, AppError> {
        let mut trackers = self.trackers.lock().map_err(lock_error)?;
        Ok(trackers.entry(repository.to_owned()).or_default().clone())
    }

    pub fn start(&self, path: &str) -> Result<Vec<StepSummary>, AppError> {
        let repository = canonical_repository(path)?;
        let slot = self.slot(&repository)?;
        let mut guard = slot.lock().map_err(lock_error)?;
        if let Some(tracker) = guard.as_mut() {
            tracker.capture(&repository, None)?;
            return Ok(tracker.steps.clone());
        }
        let last = capture_snapshot(&repository, None, "DiffSlinger baseline", None)?
            .ok_or_else(|| AppError::Git("missing baseline snapshot".into()))?;
        *guard = Some(RepositoryTracker {
            last,
            steps: Vec::new(),
        });
        Ok(Vec::new())
    }

    pub fn capture(
        &self,
        path: &str,
        paths: Option<&[String]>,
    ) -> Result<Option<StepSummary>, AppError> {
        let repository = canonical_repository(path)?;
        let slot = self.slot(&repository)?;
        let mut guard = slot.lock().map_err(lock_error)?;
        guard
            .as_mut()
            .ok_or_else(|| AppError::Git("step tracker is not initialized".into()))?
            .capture(&repository, paths)
    }

    pub fn list(&self, path: &str) -> Result<Vec<StepSummary>, AppError> {
        let slot = self.slot(&canonical_repository(path)?)?;
        let guard = slot.lock().map_err(lock_error)?;
        Ok(guard
            .as_ref()
            .map(|tracker| tracker.steps.clone())
            .unwrap_or_default())
    }
}

fn lock_error<T>(_: std::sync::PoisonError<T>) -> AppError {
    AppError::Git("step tracker lock poisoned".into())
}

impl RepositoryTracker {
    fn capture(
        &mut self,
        repository: &Path,
        paths: Option<&[String]>,
    ) -> Result<Option<StepSummary>, AppError> {
        let sequence = self.steps.len() as u64 + 1;
        let Some(next) = capture_snapshot(
            repository,
            Some(&self.last),
            &format!("DiffSlinger step {sequence}"),
            paths,
        )?
        else {
            return Ok(None);
        };
        let files = diff_files(repository, &self.last.commit, &next.commit)?;
        let step = StepSummary {
            id: next.commit.clone(),
            sequence,
            base: self.last.commit.clone(),
            head: next.commit.clone(),
            created_at: now_millis(),
            files_changed: files.len(),
            additions: files.iter().map(|file| file.0).sum(),
            deletions: files.iter().map(|file| file.1).sum(),
        };
        self.last = next;
        self.steps.push(step.clone());
        Ok(Some(step))
    }
}

fn canonical_repository(repository_path: &str) -> Result<PathBuf, AppError> {
    let path = Path::new(repository_path);
    if !path.exists() {
        return Err(AppError::MissingRepository(repository_path.to_owned()));
    }
    Ok(path.canonicalize()?)
}

fn capture_snapshot(
    repository: &Path,
    parent: Option<&Snapshot>,
    message: &str,
    paths: Option<&[String]>,
) -> Result<Option<Snapshot>, AppError> {
    let scratch = TemporaryDirectory::create()?;
    let index_path = scratch.0.join("index");
    let index_value = index_path.to_string_lossy().into_owned();
    let head = parent
        .map(|snapshot| snapshot.commit.clone())
        .or_else(|| git_head(repository));

    if let Some(reference) = &head {
        run_git(repository, &["read-tree", reference], Some(&index_value))?;
    } else {
        run_git(repository, &["read-tree", "--empty"], Some(&index_value))?;
    }
    // Fast path for normal watcher batches. Git expands directory events and filters
    // ignored paths against the private index, including paths deleted since the last step.
    if let Some(paths) =
        paths.filter(|paths| paths.iter().map(|p| p.len() + 3).sum::<usize>() < 12_000)
    {
        if paths.is_empty() {
            return Ok(None);
        }
        let mut args = vec![
            "--literal-pathspecs",
            "ls-files",
            "--cached",
            "--others",
            "--exclude-standard",
            "-z",
            "--",
        ];
        for path in paths {
            if path.is_empty()
                || !Path::new(path)
                    .components()
                    .all(|p| matches!(p, std::path::Component::Normal(_)))
            {
                return Err(AppError::PathOutsideRepository(path.clone()));
            }
            args.push(path);
        }
        let listed = hidden_command("git")
            .current_dir(repository)
            .env("GIT_INDEX_FILE", &index_value)
            .args(args)
            .output()?;
        if !listed.status.success() {
            return Err(AppError::Git(
                String::from_utf8_lossy(&listed.stderr).trim().into(),
            ));
        }
        if listed.stdout.is_empty() {
            return Ok(None);
        }
        let names = index_path.with_extension("paths");
        std::fs::write(&names, listed.stdout)?;
        let spec = format!("--pathspec-from-file={}", names.display());
        let added = run_git(
            repository,
            &[
                "--literal-pathspecs",
                "add",
                "-A",
                "--pathspec-file-nul",
                &spec,
            ],
            Some(&index_value),
        );
        added?;
    } else {
        run_git(repository, &["add", "-A", "--", "."], Some(&index_value))?;
    }
    let tree = run_git(repository, &["write-tree"], Some(&index_value))?;
    let tree = tree.trim().to_owned();
    if parent.is_some_and(|previous| previous.tree == tree) {
        return Ok(None);
    }
    let mut args = vec!["commit-tree", tree.as_str()];
    if let Some(reference) = &head {
        args.extend(["-p", reference]);
    }
    args.extend(["-m", message]);
    let commit = run_git(repository, &args, None)?.trim().to_owned();
    Ok(Some(Snapshot { commit, tree }))
}

fn git_head(repository: &Path) -> Option<String> {
    run_git(repository, &["rev-parse", "--verify", "HEAD"], None)
        .ok()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

fn diff_files(repository: &Path, base: &str, head: &str) -> Result<Vec<(u64, u64)>, AppError> {
    let output = run_git(
        repository,
        &["diff", "--numstat", "--no-renames", base, head, "--"],
        None,
    )?;
    Ok(output
        .lines()
        .filter_map(|line| {
            let mut fields = line.splitn(3, '\t');
            let additions = fields.next()?.parse().unwrap_or(0);
            let deletions = fields.next()?.parse().unwrap_or(0);
            fields.next()?;
            Some((additions, deletions))
        })
        .collect())
}

fn run_git(repository: &Path, args: &[&str], index_path: Option<&str>) -> Result<String, AppError> {
    let mut command = hidden_command("git");
    command
        .current_dir(repository)
        .args(args)
        .env("GIT_AUTHOR_NAME", "DiffSlinger")
        .env("GIT_AUTHOR_EMAIL", "diffslinger@localhost")
        .env("GIT_COMMITTER_NAME", "DiffSlinger")
        .env("GIT_COMMITTER_EMAIL", "diffslinger@localhost");
    if let Some(index_path) = index_path {
        command.env("GIT_INDEX_FILE", index_path);
    }
    let output = command.output()?;
    if !output.status.success() {
        return Err(AppError::Git(
            String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn now_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::{StepTrackerState, hidden_command};

    #[test]
    fn captures_isolated_edit_batches_without_mutating_index() {
        let root = std::env::temp_dir().join(format!(
            "diffslinger-checkpoint-test-{}-{}",
            std::process::id(),
            super::now_millis()
        ));
        fs::create_dir_all(&root).expect("create repository");
        let init = hidden_command("git")
            .arg("init")
            .current_dir(&root)
            .output()
            .expect("run git init");
        assert!(init.status.success());
        fs::write(root.join("tracked.txt"), "before\n").expect("write baseline");

        let tracker = StepTrackerState::default();
        tracker
            .start(&root.display().to_string())
            .expect("capture baseline");
        fs::write(root.join("tracked.txt"), "after\n").expect("update tracked file");
        fs::write(root.join("new.txt"), "new\n").expect("write new file");

        let step = tracker
            .capture(
                &root.display().to_string(),
                Some(&["tracked.txt".into(), "new.txt".into()]),
            )
            .expect("capture step")
            .expect("changed step");
        assert_eq!(step.sequence, 1);
        assert_eq!(step.files_changed, 2);
        assert!(
            tracker
                .capture(&root.display().to_string(), None)
                .expect("capture unchanged")
                .is_none()
        );

        let status = hidden_command("git")
            .args(["status", "--porcelain"])
            .current_dir(&root)
            .output()
            .expect("read status");
        assert!(String::from_utf8_lossy(&status.stdout).contains("tracked.txt"));
        fs::remove_dir_all(root).expect("remove repository");
    }
}
