use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct WorkspacePackage {
    pub dir: String,
    pub name: String,
    pub rust_ident: String,
    pub description: Option<String>,
    pub kind: &'static str, // "crate" | "package"
    pub deps: Vec<String>,
}

#[derive(Debug, Default)]
pub struct WorkspaceInfo {
    pub packages: Vec<WorkspacePackage>,
    /// Rust crate ident (e.g. `sapsan_core`) -> relative crate dir (e.g. `crates/sapsan-core`).
    pub rust_crate_dirs: HashMap<String, String>,
    /// Package name (e.g. `@org/shared`) -> relative package dir.
    pub js_package_dirs: HashMap<String, String>,
    /// Relative dir -> package metadata.
    pub by_dir: HashMap<String, WorkspacePackage>,
}

pub fn discover_workspace(root: &Path) -> WorkspaceInfo {
    let mut info = WorkspaceInfo::default();
    let mut dirs_to_visit = vec![(root.to_path_buf(), String::new(), 0usize)];

    while let Some((abs_dir, rel_dir, depth)) = dirs_to_visit.pop() {
        let cargo = abs_dir.join("Cargo.toml");
        if cargo.is_file() {
            if let Ok(text) = fs::read_to_string(&cargo) {
                if let Some(pkg) = parse_cargo_toml(&text, &rel_dir) {
                    info.rust_crate_dirs
                        .insert(pkg.rust_ident.clone(), pkg.dir.clone());
                    info.by_dir.insert(pkg.dir.clone(), pkg.clone());
                    info.packages.push(pkg);
                }
            }
        }

        let pkg_json = abs_dir.join("package.json");
        if pkg_json.is_file() && !rel_dir.is_empty() {
            if let Ok(text) = fs::read_to_string(&pkg_json) {
                if let Some(pkg) = parse_package_json(&text, &rel_dir) {
                    info.js_package_dirs
                        .insert(pkg.name.clone(), pkg.dir.clone());
                    info.by_dir
                        .entry(pkg.dir.clone())
                        .or_insert_with(|| pkg.clone());
                    info.packages.push(pkg);
                }
            }
        }

        if depth >= 3 {
            continue;
        }
        let Ok(entries) = fs::read_dir(&abs_dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(ft) = entry.file_type() else {
                continue;
            };
            if !ft.is_dir() || ft.is_symlink() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            if matches!(
                name.as_str(),
                ".git"
                    | "target"
                    | "node_modules"
                    | "dist"
                    | "build"
                    | ".venv"
                    | "__pycache__"
                    | "vendor"
            ) || name.starts_with('.')
            {
                continue;
            }
            let next_rel = if rel_dir.is_empty() {
                name
            } else {
                format!("{rel_dir}/{name}")
            };
            dirs_to_visit.push((entry.path(), next_rel, depth + 1));
        }
    }

    // Filter each package's deps down to local workspace members only.
    let local_rust: HashSet<String> = info.rust_crate_dirs.keys().cloned().collect();
    let local_js: HashSet<String> = info.js_package_dirs.keys().cloned().collect();
    for pkg in &mut info.packages {
        pkg.deps.retain(|d| {
            let ident = d.replace('-', "_");
            (local_rust.contains(&ident) && ident != pkg.rust_ident)
                || (local_js.contains(d) && d != &pkg.name)
        });
        if let Some(stored) = info.by_dir.get_mut(&pkg.dir) {
            stored.deps = pkg.deps.clone();
        }
    }

    info
}

fn parse_cargo_toml(text: &str, rel_dir: &str) -> Option<WorkspacePackage> {
    let mut section = String::new();
    let mut name: Option<String> = None;
    let mut description: Option<String> = None;
    let mut deps: Vec<String> = Vec::new();

    for raw_line in text.lines() {
        let line = raw_line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            section = line
                .trim_matches(|c| c == '[' || c == ']')
                .trim()
                .to_owned();
            continue;
        }
        if section == "package" {
            if let Some((k, v)) = line.split_once('=') {
                let key = k.trim();
                let val = v.trim();
                if key == "name" && val.starts_with('"') {
                    name = Some(unquote(val));
                } else if key == "description" && val.starts_with('"') {
                    description = Some(unquote(val));
                }
            }
        } else if matches!(
            section.as_str(),
            "dependencies" | "dev-dependencies" | "build-dependencies"
        ) || section.ends_with(".dependencies")
        {
            if let Some((k, _)) = line.split_once('=') {
                let dep = k
                    .trim()
                    .split('.')
                    .next()
                    .unwrap_or("")
                    .trim()
                    .trim_matches('"')
                    .to_owned();
                if !dep.is_empty() && !deps.contains(&dep) {
                    deps.push(dep);
                }
            }
        } else if let Some(dep_name) = section.strip_prefix("dependencies.") {
            let dep = dep_name.split('.').next().unwrap_or("").trim().to_owned();
            if !dep.is_empty() && !deps.contains(&dep) {
                deps.push(dep);
            }
        }
    }

    let pkg_name = name?;
    let rust_ident = pkg_name.replace('-', "_");
    Some(WorkspacePackage {
        dir: rel_dir.to_owned(),
        name: pkg_name,
        rust_ident,
        description,
        kind: "crate",
        deps,
    })
}

fn parse_package_json(text: &str, rel_dir: &str) -> Option<WorkspacePackage> {
    let val: serde_json::Value = serde_json::from_str(text).ok()?;
    let name = val.get("name")?.as_str()?.to_owned();
    let description = val
        .get("description")
        .and_then(|d| d.as_str())
        .map(str::to_owned);
    let mut deps = Vec::new();
    for key in ["dependencies", "devDependencies", "peerDependencies"] {
        if let Some(obj) = val.get(key).and_then(|v| v.as_object()) {
            for dep in obj.keys() {
                if !deps.contains(dep) {
                    deps.push(dep.clone());
                }
            }
        }
    }
    Some(WorkspacePackage {
        dir: rel_dir.to_owned(),
        rust_ident: name.replace('-', "_"),
        name,
        description,
        kind: "package",
        deps,
    })
}

fn unquote(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.len() >= 2 && trimmed.starts_with('"') && trimmed.ends_with('"') {
        trimmed[1..trimmed.len() - 1].to_owned()
    } else {
        trimmed.to_owned()
    }
}
