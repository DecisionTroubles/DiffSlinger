use std::fs;
use std::path::Path;
use std::time::UNIX_EPOCH;

use sha2::{Digest, Sha256};

use crate::error::AppError;
use crate::services::hidden_process::hidden_command;
use crate::services::index::types::{Language, MAX_PARSED_FILE_BYTES};

const SKIPPED_DIRS: &[&str] = &[
    ".git",
    "node_modules",
    "target",
    "dist",
    "build",
    "out",
    ".next",
    ".nuxt",
    ".svelte-kit",
    "coverage",
    "vendor",
    "__pycache__",
    ".venv",
];

#[derive(Debug, Clone)]
pub struct ScannedFile {
    pub rel_path: String,
    pub language: Language,
    pub digest: String,
    pub size_bytes: u64,
    pub mtime_ms: i64,
    pub source: String,
}

pub fn is_git_repo(root: &Path) -> bool {
    root.join(".git").exists()
}

pub fn scan_project_files(root: &Path) -> Result<Vec<ScannedFile>, AppError> {
    let candidates = if is_git_repo(root) {
        git_enumerate(root)?
    } else {
        let mut list = Vec::new();
        walk_dir(root, root, &mut list)?;
        list
    };

    let mut files = Vec::new();
    for rel_path in candidates {
        if let Some(scanned) = scan_single_file(root, &rel_path) {
            files.push(scanned);
        }
    }
    files.sort_by(|a, b| a.rel_path.cmp(&b.rel_path));
    Ok(files)
}

pub fn scan_single_file(root: &Path, rel_path: &str) -> Option<ScannedFile> {
    let normalized = rel_path.replace('\\', "/");
    if should_skip_path(&normalized) {
        return None;
    }
    let language = Language::from_path(&normalized)?;
    let full = root.join(&normalized);
    let metadata = fs::symlink_metadata(&full).ok()?;
    if !metadata.is_file() || metadata.len() > MAX_PARSED_FILE_BYTES {
        return None;
    }
    let bytes = fs::read(&full).ok()?;
    if bytes.contains(&0) {
        return None;
    }
    let source = String::from_utf8(bytes).ok()?;
    let digest = format!("{:x}", Sha256::digest(source.as_bytes()));
    let mtime_ms = metadata
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    Some(ScannedFile {
        rel_path: normalized,
        language,
        digest,
        size_bytes: metadata.len(),
        mtime_ms,
        source,
    })
}

fn git_enumerate(root: &Path) -> Result<Vec<String>, AppError> {
    let output = hidden_command("git")
        .args([
            "ls-files",
            "--cached",
            "--others",
            "--exclude-standard",
            "-z",
        ])
        .current_dir(root)
        .output()?;
    if !output.status.success() {
        let mut fallback = Vec::new();
        walk_dir(root, root, &mut fallback)?;
        return Ok(fallback);
    }
    let text = String::from_utf8_lossy(&output.stdout);
    Ok(text
        .split_terminator('\0')
        .filter(|path| !path.is_empty())
        .map(|path| path.replace('\\', "/"))
        .collect())
}

fn walk_dir(root: &Path, current: &Path, out: &mut Vec<String>) -> Result<(), AppError> {
    let Ok(entries) = fs::read_dir(current) else {
        return Ok(());
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_symlink() {
            continue;
        }
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if file_type.is_dir() {
            if SKIPPED_DIRS.iter().any(|skip| *skip == name) {
                continue;
            }
            walk_dir(root, &path, out)?;
        } else if file_type.is_file() {
            if let Ok(rel) = path.strip_prefix(root) {
                out.push(rel.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    Ok(())
}

fn should_skip_path(rel_path: &str) -> bool {
    let lower = rel_path.to_ascii_lowercase();
    for segment in lower.split('/') {
        if SKIPPED_DIRS.iter().any(|skip| *skip == segment) {
            return true;
        }
    }
    let file_name = lower.rsplit('/').next().unwrap_or(&lower);
    if file_name.starts_with(".env")
        || file_name.ends_with(".min.js")
        || file_name.ends_with(".d.ts")
        || file_name.ends_with(".pem")
        || file_name.ends_with(".key")
    {
        return true;
    }
    false
}
