use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};
use std::time::SystemTime;

use crate::domain::repository::{ChangedFile, FileDiffPayload, FileStatus, PreviewKind};
use crate::error::AppError;
use crate::services::git_content::{Content, TEXT_LIMIT, decode_text, read_worktree};

#[derive(Default)]
struct UntrackedStats {
    repository: PathBuf,
    files: HashMap<String, (SystemTime, u64, u64)>,
}
static STATS: LazyLock<Mutex<UntrackedStats>> = LazyLock::new(Default::default);

pub fn describe_untracked_files(
    repository: &Path,
    paths: &str,
    changed_paths: &[String],
) -> Result<Vec<ChangedFile>, AppError> {
    let invalidated: HashSet<&Path> = changed_paths.iter().map(Path::new).collect();
    let mut previous = {
        let mut cache = STATS.lock().unwrap_or_else(|err| err.into_inner());
        if cache.repository == repository {
            std::mem::take(&mut cache.files)
        } else {
            HashMap::new()
        }
    };
    let mut next = UntrackedStats {
        repository: repository.to_owned(),
        files: HashMap::new(),
    };
    let mut files = Vec::new();
    for relative in paths.split_terminator('\0') {
        let result = (|| -> Result<_, AppError> {
            let metadata = std::fs::symlink_metadata(repository.join(relative))?;
            let size = metadata.len();
            let modified = metadata.modified().ok();
            let cached = previous.remove(relative).filter(|(mtime, len, _)| {
                Some(*mtime) == modified
                    && *len == size
                    && !Path::new(relative)
                        .ancestors()
                        .any(|path| invalidated.contains(path))
            });
            let additions = match cached {
                Some((_, _, count)) => count,
                None if metadata.is_file() || metadata.is_symlink() => {
                    decode_text(read_worktree(repository, relative)?)
                        .map(|text| text.lines().count() as u64)
                        .unwrap_or(0)
                }
                None => 0,
            };
            if let Some(time) = modified {
                next.files
                    .insert(relative.to_owned(), (time, size, additions));
            }
            Ok(changed_file(relative, additions))
        })();
        match result {
            Ok(file) => files.push(file),
            Err(AppError::Io(err)) if err.kind() == std::io::ErrorKind::NotFound => continue,
            Err(err) => return Err(err),
        }
    }
    *STATS.lock().unwrap_or_else(|err| err.into_inner()) = next;
    Ok(files)
}

fn changed_file(relative: &str, additions: u64) -> ChangedFile {
    ChangedFile {
        id: relative.to_owned(),
        path: relative.to_owned(),
        additions,
        deletions: 0,
        viewed: false,
        status: FileStatus::Added,
    }
}

pub fn untracked_payload(repository: &Path, relative: &str) -> Result<FileDiffPayload, AppError> {
    let mut payload = FileDiffPayload {
        diff: String::new(),
        preview_kind: PreviewKind::Patch,
        old_content: None,
        new_content: None,
    };
    let bytes = match read_worktree(repository, relative) {
        Ok(bytes) => bytes,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(payload),
        Err(err) => return Err(err.into()),
    };
    let size = bytes.len();
    match Content::decode(bytes) {
        Content::Text { utf16: true, .. } if size > TEXT_LIMIT => {
            payload.preview_kind = PreviewKind::TooLarge
        }
        Content::Text { value, .. } => {
            payload.diff.push_str("new file mode 100644\n");
            if !value.is_empty() {
                payload
                    .diff
                    .push_str(&format!("@@ -0,0 +1,{} @@\n", value.lines().count()));
                for line in value.lines() {
                    payload.diff.push('+');
                    payload.diff.push_str(line);
                    payload.diff.push('\n');
                }
            }
            if size <= TEXT_LIMIT {
                payload.new_content = Some(value);
            }
        }
        Content::Unavailable(reason) => payload.preview_kind = reason,
        Content::Absent => {}
    }
    Ok(payload)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use crate::domain::repository::FileStatus;

    use super::{describe_untracked_files, untracked_payload};

    #[test]
    fn creates_stats_and_diff_for_untracked_text() {
        let root = std::env::temp_dir().join(format!("diffslinger-test-{}", std::process::id()));
        fs::create_dir_all(&root).expect("create fixture");
        fs::write(root.join("new.ts"), "one\ntwo\n").expect("write fixture");

        let file = describe_untracked_files(&root, "new.ts\0", &[])
            .expect("describe file")
            .remove(0);
        let diff = untracked_payload(&root, "new.ts").expect("build diff");

        assert_eq!(file.additions, 2);
        assert_eq!(file.status, FileStatus::Added);
        assert!(diff.diff.contains("@@ -0,0 +1,2 @@"));
        assert!(diff.diff.contains("+two"));
        fs::remove_dir_all(&root).expect("remove fixture");
    }
}
