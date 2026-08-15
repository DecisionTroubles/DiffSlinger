use std::fs;
use std::path::Path;

use crate::domain::repository::{ChangedFile, FileStatus};
use crate::error::AppError;

pub fn describe_untracked_file(repository: &Path, relative: &str) -> Result<ChangedFile, AppError> {
    let bytes = fs::read(repository.join(relative))?;
    let additions = std::str::from_utf8(&bytes)
        .map(|text| text.lines().count() as u64)
        .unwrap_or(0);
    Ok(ChangedFile {
        id: relative.replace(['/', '\\'], "-"),
        path: relative.to_owned(),
        additions,
        deletions: 0,
        viewed: false,
        status: FileStatus::Added,
    })
}

pub fn build_untracked_diff(repository: &Path, relative: &str) -> Result<String, AppError> {
    let bytes = fs::read(repository.join(relative))?;
    let Ok(text) = std::str::from_utf8(&bytes) else {
        return Ok(format!(
            "diff --git a/{relative} b/{relative}\nBinary file b/{relative} added\n"
        ));
    };
    let line_count = text.lines().count();
    let mut diff = format!(
        "diff --git a/{relative} b/{relative}\nnew file mode 100644\n--- /dev/null\n+++ b/{relative}\n@@ -0,0 +1,{line_count} @@\n"
    );
    for line in text.lines() {
        diff.push('+');
        diff.push_str(line);
        diff.push('\n');
    }
    Ok(diff)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use crate::domain::repository::FileStatus;

    use super::{build_untracked_diff, describe_untracked_file};

    #[test]
    fn creates_stats_and_diff_for_untracked_text() {
        let root = std::env::temp_dir().join(format!("diffslinger-test-{}", std::process::id()));
        fs::create_dir_all(&root).expect("create fixture");
        fs::write(root.join("new.ts"), "one\ntwo\n").expect("write fixture");

        let file = describe_untracked_file(&root, "new.ts").expect("describe file");
        let diff = build_untracked_diff(&root, "new.ts").expect("build diff");

        assert_eq!(file.additions, 2);
        assert_eq!(file.status, FileStatus::Added);
        assert!(diff.contains("@@ -0,0 +1,2 @@"));
        assert!(diff.contains("+two"));
        fs::remove_dir_all(&root).expect("remove fixture");
    }
}
