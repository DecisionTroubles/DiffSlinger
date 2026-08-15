use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::domain::repository::{FileDiffRequest, FileStatus, RepositoryRequest, SourceKind};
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
    fs::write(root.join("tracked.txt"), "header\nbefore\nfooter\n")
        .expect("write tracked baseline");
    let spread_before = (1..=80)
        .map(|line| format!("line {line}\n"))
        .collect::<String>();
    fs::write(root.join("spread.txt"), &spread_before).expect("write spread baseline");
    run_git(&root, &["add", "tracked.txt", "spread.txt"]);
    run_git(&root, &["commit", "-m", "baseline"]);
    run_git(&root, &["branch", "feature"]);

    fs::write(root.join("tracked.txt"), "header\nafter\nfooter\n").expect("modify tracked file");
    let spread_after = spread_before
        .replace("line 10\n", "line 10\nfirst addition\n")
        .replace("line 70\n", "line 70\nsecond addition\n");
    fs::write(root.join("spread.txt"), spread_after).expect("modify separated regions");
    fs::write(root.join("new.txt"), "new\nfile\n").expect("write untracked file");

    let request = RepositoryRequest {
        repository_path: root.display().to_string(),
        source_kind: SourceKind::WorkingTree,
        base: None,
        head: None,
        context_lines: Some(0),
        full_file: true,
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

    assert_eq!(files.len(), 3);
    assert!(files.iter().all(|file| !file.id.is_empty()));
    assert!(files.iter().any(|file| file.path == "tracked.txt"));
    assert!(
        files
            .iter()
            .any(|file| file.path == "tracked.txt" && file.status == FileStatus::Modified)
    );
    assert!(
        files
            .iter()
            .any(|file| file.path == "new.txt" && file.status == FileStatus::Added)
    );

    let spread = service
        .file_diff_payload(&FileDiffRequest {
            repository: request.clone(),
            file_path: "spread.txt".to_owned(),
        })
        .expect("load separated full-file edits");
    assert_eq!(spread.diff.matches("\n@@").count(), 1);
    assert!(spread.diff.contains("+first addition"));
    assert!(spread.diff.contains("+second addition"));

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
                full_file: true,
            },
            file_path: "tracked.txt".to_owned(),
        })
        .expect("load root commit diff payload");
    assert!(committed.diff.contains("+before"));
    assert_eq!(committed.old_content, None);
    assert_eq!(
        committed.new_content.as_deref(),
        Some("header\nbefore\nfooter\n")
    );

    let tracked = service
        .file_diff_payload(&FileDiffRequest {
            repository: request.clone(),
            file_path: "tracked.txt".to_owned(),
        })
        .expect("load tracked diff payload");
    assert!(tracked.diff.contains(" header"));
    assert!(tracked.diff.contains(" footer"));
    assert_eq!(
        tracked.old_content.as_deref(),
        Some("header\nbefore\nfooter\n")
    );
    assert_eq!(
        tracked.new_content.as_deref(),
        Some("header\nafter\nfooter\n")
    );

    let untracked = service
        .file_diff_payload(&FileDiffRequest {
            repository: request.clone(),
            file_path: "new.txt".to_owned(),
        })
        .expect("load untracked diff");
    assert!(untracked.diff.contains("+file"));
    assert_eq!(untracked.old_content, None);
    assert_eq!(untracked.new_content.as_deref(), Some("new\nfile\n"));

    fs::remove_file(root.join("new.txt")).expect("remove untracked file during review");
    let vanished = service
        .file_diff_payload(&FileDiffRequest {
            repository: request.clone(),
            file_path: "new.txt".to_owned(),
        })
        .expect("missing untracked file is a safe stale selection");
    assert!(vanished.diff.is_empty());

    fs::remove_file(root.join("tracked.txt")).expect("delete tracked file");
    let deleted = service
        .file_diff_payload(&FileDiffRequest {
            repository: request,
            file_path: "tracked.txt".to_owned(),
        })
        .expect("load deleted tracked file from Git");
    assert!(deleted.diff.contains("-before"));
    assert_eq!(
        deleted.old_content.as_deref(),
        Some("header\nbefore\nfooter\n")
    );
    assert_eq!(deleted.new_content, None);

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
