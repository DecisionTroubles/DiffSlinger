use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::domain::repository::{FileDiffRequest, RepositoryRequest, SourceKind};
use crate::services::git::GitService;

#[test]
fn loads_tracked_and_untracked_working_tree_files_with_ids() {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system time")
        .as_nanos();
    let root = std::env::temp_dir().join(format!("diffslinger-git-test-{nonce}"));
    fs::create_dir_all(&root).expect("create repository fixture");
    run_git(&root, &["init"]);
    run_git(&root, &["config", "user.email", "test@diffslinger.dev"]);
    run_git(&root, &["config", "user.name", "DiffSlinger Test"]);
    fs::write(root.join("tracked.txt"), "before\n").expect("write tracked baseline");
    run_git(&root, &["add", "tracked.txt"]);
    run_git(&root, &["commit", "-m", "baseline"]);
    run_git(&root, &["branch", "feature"]);

    fs::write(root.join("tracked.txt"), "after\n").expect("modify tracked file");
    fs::write(root.join("new.txt"), "new\nfile\n").expect("write untracked file");

    let request = RepositoryRequest {
        repository_path: root.display().to_string(),
        source_kind: SourceKind::WorkingTree,
        base: None,
        head: None,
        context_lines: Some(3),
    };
    let service = GitService::new(&root).expect("create Git service");
    let workspace = service.workspace_summary().expect("load Git workspace");
    assert_eq!(workspace.local_branches.len(), 2);
    assert!(workspace.upstream.is_none());
    let switched = service
        .switch_branch("feature")
        .expect("switch local branch");
    assert_eq!(switched.current_branch, "feature");
    let files = service.changed_files(&request).expect("load changed files");

    assert_eq!(files.len(), 2);
    assert!(files.iter().all(|file| !file.id.is_empty()));
    assert!(files.iter().any(|file| file.path == "tracked.txt"));
    assert!(files.iter().any(|file| file.path == "new.txt"));

    let commits = service.recent_commits(10).expect("load commit history");
    assert_eq!(commits.len(), 1);
    let committed = service
        .file_diff_payload(&FileDiffRequest {
            repository: RepositoryRequest {
                repository_path: root.display().to_string(),
                source_kind: SourceKind::Commit,
                base: None,
                head: Some(commits[0].hash.clone()),
                context_lines: Some(3),
            },
            file_path: "tracked.txt".to_owned(),
        })
        .expect("load root commit diff payload");
    assert!(committed.diff.contains("+before"));
    assert_eq!(committed.old_content, None);
    assert_eq!(committed.new_content.as_deref(), Some("before\n"));

    let tracked = service
        .file_diff_payload(&FileDiffRequest {
            repository: request.clone(),
            file_path: "tracked.txt".to_owned(),
        })
        .expect("load tracked diff payload");
    assert_eq!(tracked.old_content.as_deref(), Some("before\n"));
    assert_eq!(tracked.new_content.as_deref(), Some("after\n"));

    let untracked = service
        .file_diff_payload(&FileDiffRequest {
            repository: request,
            file_path: "new.txt".to_owned(),
        })
        .expect("load untracked diff");
    assert!(untracked.diff.contains("+file"));
    assert_eq!(untracked.old_content, None);
    assert_eq!(untracked.new_content.as_deref(), Some("new\nfile\n"));

    fs::remove_dir_all(&root).expect("remove repository fixture");
}

fn run_git(root: &Path, args: &[&str]) {
    let output = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .expect("run Git fixture command");
    assert!(
        output.status.success(),
        "Git fixture command failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}
