use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::domain::repository::StepSummary;
use crate::error::AppError;
use crate::services::hidden_process::hidden_command;

static TEMP_INDEX_SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Default)]
pub struct StepTrackerState {
    trackers: Arc<Mutex<HashMap<PathBuf, RepositoryTracker>>>,
}

struct RepositoryTracker {
    last_commit: String,
    steps: Vec<StepSummary>,
}

impl StepTrackerState {
    pub fn start(&self, repository_path: &str) -> Result<Vec<StepSummary>, AppError> {
        let repository = canonical_repository(repository_path)?;
        let already_tracking = self
            .trackers
            .lock()
            .map_err(|_| AppError::Git("step tracker lock poisoned".to_owned()))?
            .contains_key(&repository);
        if already_tracking {
            let _ = self.capture(repository_path)?;
            return self.list(repository_path);
        }
        let baseline = capture_snapshot(&repository, None, "DiffSlinger baseline")?;
        self.trackers
            .lock()
            .map_err(|_| AppError::Git("step tracker lock poisoned".to_owned()))?
            .insert(
                repository,
                RepositoryTracker {
                    last_commit: baseline,
                    steps: Vec::new(),
                },
            );
        Ok(Vec::new())
    }

    pub fn capture(&self, repository_path: &str) -> Result<Option<StepSummary>, AppError> {
        let repository = canonical_repository(repository_path)?;
        let mut trackers = self
            .trackers
            .lock()
            .map_err(|_| AppError::Git("step tracker lock poisoned".to_owned()))?;
        let tracker = trackers
            .get_mut(&repository)
            .ok_or_else(|| AppError::Git("step tracker is not initialized".to_owned()))?;
        let next_sequence = tracker.steps.len() as u64 + 1;
        let next_commit = capture_snapshot(
            &repository,
            Some(&tracker.last_commit),
            &format!("DiffSlinger step {next_sequence}"),
        )?;
        let files = diff_files(&repository, &tracker.last_commit, &next_commit)?;
        if files.is_empty() {
            return Ok(None);
        }
        let additions = files.iter().map(|file| file.0).sum();
        let deletions = files.iter().map(|file| file.1).sum();
        let step = StepSummary {
            id: next_commit.clone(),
            sequence: next_sequence,
            base: tracker.last_commit.clone(),
            head: next_commit.clone(),
            created_at: now_millis(),
            files_changed: files.len(),
            additions,
            deletions,
        };
        tracker.last_commit = next_commit;
        tracker.steps.push(step.clone());
        Ok(Some(step))
    }

    pub fn list(&self, repository_path: &str) -> Result<Vec<StepSummary>, AppError> {
        let repository = canonical_repository(repository_path)?;
        let trackers = self
            .trackers
            .lock()
            .map_err(|_| AppError::Git("step tracker lock poisoned".to_owned()))?;
        Ok(trackers
            .get(&repository)
            .map(|tracker| tracker.steps.clone())
            .unwrap_or_default())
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
    parent: Option<&str>,
    message: &str,
) -> Result<String, AppError> {
    let index_path = std::env::temp_dir().join(format!(
        "diffslinger-index-{}-{}",
        std::process::id(),
        TEMP_INDEX_SEQUENCE.fetch_add(1, Ordering::Relaxed)
    ));
    let index_value = index_path.to_string_lossy().into_owned();
    let head = parent.map(str::to_owned).or_else(|| git_head(repository));

    let result = (|| {
        if let Some(reference) = &head {
            run_git(repository, &["read-tree", reference], Some(&index_value))?;
        } else {
            run_git(repository, &["read-tree", "--empty"], Some(&index_value))?;
        }
        run_git(repository, &["add", "-A", "--", "."], Some(&index_value))?;
        let tree = run_git(repository, &["write-tree"], Some(&index_value))?;
        let mut args = vec!["commit-tree", tree.trim()];
        if let Some(reference) = &head {
            args.extend(["-p", reference]);
        }
        args.extend(["-m", message]);
        run_git(repository, &args, None).map(|value| value.trim().to_owned())
    })();

    let _ = std::fs::remove_file(index_path);
    result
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
            .capture(&root.display().to_string())
            .expect("capture step")
            .expect("changed step");
        assert_eq!(step.sequence, 1);
        assert_eq!(step.files_changed, 2);
        assert!(
            tracker
                .capture(&root.display().to_string())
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
