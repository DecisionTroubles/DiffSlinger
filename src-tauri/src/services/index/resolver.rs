use std::collections::HashMap;
use std::path::Path;

use rusqlite::{Transaction, params};

use crate::error::AppError;
use crate::services::index::types::{EdgeKind, NodeKind, Resolution};
use crate::services::index::{boundary_tauri, workspace};

#[derive(Clone)]
struct SymRef {
    id: i64,
    file_id: i64,
    name: String,
    qualified_name: String,
    lang: String,
}

struct ImportRow {
    file_id: i64,
    raw_source: String,
    local_name: String,
    imported_name: String,
    start_byte: i64,
    start_line: i64,
}

pub fn resolve_project_edges(tx: &Transaction<'_>, project_id: i64) -> Result<(), AppError> {
    let root_path: String = tx.query_row(
        "SELECT root_path FROM projects WHERE id = ?1",
        [project_id],
        |row| row.get(0),
    )?;
    let ws = workspace::discover_workspace(Path::new(&root_path));
    let files = load_files(tx, project_id)?;
    let symbols = load_symbols(tx, project_id)?;
    let imports = load_imports(tx, project_id)?;

    let mut path_to_file: HashMap<String, i64> = HashMap::new();
    let mut file_lang: HashMap<i64, String> = HashMap::new();
    for (id, rel_path, lang) in &files {
        path_to_file.insert(rel_path.clone(), *id);
        file_lang.insert(*id, lang.clone());
    }

    let mut symbols_by_file: HashMap<i64, Vec<&SymRef>> = HashMap::new();
    let mut symbols_by_name: HashMap<(&str, &str), Vec<&SymRef>> = HashMap::new();
    for sym in &symbols {
        symbols_by_file.entry(sym.file_id).or_default().push(sym);
        symbols_by_name
            .entry((sym.lang.as_str(), sym.name.as_str()))
            .or_default()
            .push(sym);
    }

    // Track local import bindings per file: local_name -> (target_file_id, imported_name).
    let mut import_bindings: HashMap<i64, HashMap<String, (Option<i64>, String, bool)>> =
        HashMap::new();
    let mut rel_path_by_id: HashMap<i64, &str> = HashMap::new();
    for (id, rel_path, _) in &files {
        rel_path_by_id.insert(*id, rel_path.as_str());
    }

    // Reset previously resolved dynamic edges (imports, calls, crosses-boundary).
    tx.execute(
        "DELETE FROM edges WHERE project_id = ?1 AND kind IN ('imports', 'calls', 'crosses-boundary')",
        [project_id],
    )?;

    for imp in &imports {
        let Some(from_path) = rel_path_by_id.get(&imp.file_id) else {
            continue;
        };
        let lang = file_lang
            .get(&imp.file_id)
            .map(String::as_str)
            .unwrap_or("typescript");
        let (target_file, is_external) = match lang {
            "rust" => resolve_rust_import(&imp.raw_source, from_path, &path_to_file, &ws),
            "python" => resolve_python_import(&imp.raw_source, from_path, &path_to_file),
            "go" => resolve_go_import(&imp.raw_source, &path_to_file),
            _ => resolve_ts_import(&imp.raw_source, from_path, &path_to_file, &ws),
        };
        let resolution = if target_file.is_some() {
            Resolution::Resolved
        } else if is_external {
            Resolution::External
        } else {
            Resolution::Unresolved
        };
        let to_kind = if target_file.is_some() {
            NodeKind::File
        } else {
            NodeKind::External
        };
        tx.execute(
            "INSERT INTO edges (project_id, from_kind, from_id, to_kind, to_id, target_label, kind, resolution, file_id, start_byte, start_line)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                project_id,
                NodeKind::File.as_str(),
                imp.file_id,
                to_kind.as_str(),
                target_file,
                imp.raw_source,
                EdgeKind::Imports.as_str(),
                resolution.as_str(),
                imp.file_id,
                imp.start_byte,
                imp.start_line,
            ],
        )?;
        import_bindings.entry(imp.file_id).or_default().insert(
            imp.local_name.clone(),
            (target_file, imp.imported_name.clone(), is_external),
        );
    }

    let mut crate_by_file: HashMap<i64, String> = HashMap::new();
    let mut crate_dirs: Vec<&str> = ws
        .packages
        .iter()
        .filter(|p| p.kind == "crate" && !p.dir.is_empty())
        .map(|p| p.dir.as_str())
        .collect();
    crate_dirs.sort_by(|a, b| b.len().cmp(&a.len()));
    for (id, rel_path, _) in &files {
        if let Some(cdir) = crate_dirs
            .iter()
            .find(|d| rel_path.starts_with(&format!("{d}/")))
        {
            crate_by_file.insert(*id, (*cdir).to_owned());
        }
    }
    let mut allowed_crate_deps: HashMap<String, std::collections::HashSet<String>> = HashMap::new();
    for pkg in &ws.packages {
        if pkg.kind != "crate" || pkg.dir.is_empty() {
            continue;
        }
        let entry = allowed_crate_deps.entry(pkg.dir.clone()).or_default();
        entry.insert(pkg.dir.clone());
        for dep in &pkg.deps {
            if let Some(to_dir) = ws.rust_crate_dirs.get(&dep.replace('-', "_")) {
                entry.insert(to_dir.clone());
            }
        }
    }

    // Resolve call pieces into edges.
    let call_pieces = load_call_pieces(tx, project_id)?;
    for (symbol_id, file_id, target_label, start_byte, start_line) in call_pieces {
        let lang = file_lang
            .get(&file_id)
            .map(String::as_str)
            .unwrap_or("typescript");
        let (to_kind, to_id, resolution) = resolve_call_target(
            file_id,
            lang,
            &target_label,
            &symbols_by_file,
            &symbols_by_name,
            &import_bindings,
            &crate_by_file,
            &allowed_crate_deps,
        );
        tx.execute(
            "INSERT INTO edges (project_id, from_kind, from_id, to_kind, to_id, target_label, kind, resolution, file_id, start_byte, start_line)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                project_id,
                NodeKind::Symbol.as_str(),
                symbol_id,
                to_kind.as_str(),
                to_id,
                target_label,
                EdgeKind::Calls.as_str(),
                resolution.as_str(),
                file_id,
                start_byte,
                start_line,
            ],
        )?;
    }

    boundary_tauri::link_tauri_boundaries(tx, project_id)?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn resolve_call_target(
    file_id: i64,
    lang: &str,
    target: &str,
    symbols_by_file: &HashMap<i64, Vec<&SymRef>>,
    symbols_by_name: &HashMap<(&str, &str), Vec<&SymRef>>,
    import_bindings: &HashMap<i64, HashMap<String, (Option<i64>, String, bool)>>,
    crate_by_file: &HashMap<i64, String>,
    allowed_crate_deps: &HashMap<String, std::collections::HashSet<String>>,
) -> (NodeKind, Option<i64>, Resolution) {
    // 1. Same-file definition match.
    if let Some(local) = symbols_by_file.get(&file_id) {
        if let Some(found) = local.iter().find(|s| s.name == target) {
            return (NodeKind::Symbol, Some(found.id), Resolution::Resolved);
        }
    }
    // 2. Imported binding match.
    if let Some(bindings) = import_bindings.get(&file_id) {
        if let Some((Some(target_file), imported, _)) = bindings.get(target) {
            if let Some(candidates) = symbols_by_file.get(target_file) {
                let lookup = if imported == "default" {
                    target
                } else {
                    imported.as_str()
                };
                if let Some(found) = candidates
                    .iter()
                    .find(|s| s.name == lookup || s.qualified_name.ends_with(lookup))
                {
                    return (NodeKind::Symbol, Some(found.id), Resolution::Resolved);
                }
            }
        } else if let Some((None, _, true)) = bindings.get(target) {
            return (NodeKind::External, None, Resolution::External);
        }
    }
    // 3. Unique project-wide match within same language family (and respecting Cargo crate deps!).
    let family = language_family(lang);
    let from_crate = crate_by_file.get(&file_id);
    let allowed_targets = from_crate.and_then(|c| allowed_crate_deps.get(c));
    let mut matches: Vec<&SymRef> = Vec::new();
    for ((sym_lang, sym_name), list) in symbols_by_name {
        if language_family(sym_lang) == family && *sym_name == target {
            for sym in list {
                if let (Some(allowed), Some(target_crate)) =
                    (allowed_targets, crate_by_file.get(&sym.file_id))
                {
                    if !allowed.contains(target_crate) {
                        continue;
                    }
                }
                matches.push(sym);
            }
        }
    }
    match matches.as_slice() {
        [single] => (NodeKind::Symbol, Some(single.id), Resolution::Resolved),
        [] => (NodeKind::External, None, Resolution::Unresolved),
        _ => (NodeKind::External, None, Resolution::Ambiguous),
    }
}

fn resolve_ts_import(
    raw: &str,
    from_path: &str,
    path_to_file: &HashMap<String, i64>,
    ws: &workspace::WorkspaceInfo,
) -> (Option<i64>, bool) {
    if !raw.starts_with('.') {
        // Check local workspace packages (e.g. `@scope/shared` or `shared/utils`).
        for (pkg_name, pkg_dir) in &ws.js_package_dirs {
            if raw == pkg_name || raw.starts_with(&format!("{pkg_name}/")) {
                let tail = raw
                    .strip_prefix(pkg_name)
                    .unwrap_or("")
                    .trim_start_matches('/');
                let base = if tail.is_empty() {
                    format!("{pkg_dir}/src")
                } else {
                    format!("{pkg_dir}/src/{tail}")
                };
                for suffix in [
                    "",
                    ".ts",
                    ".tsx",
                    ".js",
                    "/index.ts",
                    "/index.tsx",
                    "/index.js",
                ] {
                    if let Some(&id) = path_to_file.get(&format!("{base}{suffix}")) {
                        return (Some(id), false);
                    }
                }
            }
        }
        return (None, true);
    }
    let base_dir = from_path.rsplit_once('/').map(|(d, _)| d).unwrap_or("");
    let normalized = normalize_rel_path(base_dir, raw);
    let extensions = ["", ".ts", ".tsx", ".js", ".jsx", ".mts", ".mjs"];
    for ext in extensions {
        let candidate = format!("{normalized}{ext}");
        if let Some(id) = path_to_file.get(&candidate) {
            return (Some(*id), false);
        }
    }
    for index in ["/index.ts", "/index.tsx", "/index.js", "/index.jsx"] {
        let candidate = format!("{normalized}{index}");
        if let Some(id) = path_to_file.get(&candidate) {
            return (Some(*id), false);
        }
    }
    (None, false)
}

fn language_family(lang: &str) -> &'static str {
    match lang {
        "rust" => "rust",
        "python" => "python",
        "go" => "go",
        _ => "script",
    }
}

fn resolve_python_import(
    raw: &str,
    from_path: &str,
    path_to_file: &HashMap<String, i64>,
) -> (Option<i64>, bool) {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return (None, false);
    }
    let dots = trimmed.chars().take_while(|c| *c == '.').count();
    let rest = trimmed[dots..].replace('.', "/");
    let candidate_base = if dots > 0 {
        let mut base = from_path
            .rsplit_once('/')
            .map(|(d, _)| d)
            .unwrap_or("")
            .to_owned();
        for _ in 1..dots {
            base = base
                .rsplit_once('/')
                .map(|(d, _)| d)
                .unwrap_or("")
                .to_owned();
        }
        if rest.is_empty() {
            base
        } else if base.is_empty() {
            rest
        } else {
            format!("{base}/{rest}")
        }
    } else {
        rest
    };

    for suffix in [".py", "/__init__.py"] {
        let direct = format!("{candidate_base}{suffix}");
        if let Some(&id) = path_to_file.get(&direct) {
            return (Some(id), false);
        }
        let under_src = format!("src/{candidate_base}{suffix}");
        if let Some(&id) = path_to_file.get(&under_src) {
            return (Some(id), false);
        }
    }
    (None, dots == 0)
}

fn resolve_go_import(raw: &str, path_to_file: &HashMap<String, i64>) -> (Option<i64>, bool) {
    let pkg_suffix = raw.trim().trim_matches('/');
    if pkg_suffix.is_empty() {
        return (None, true);
    }
    // Match the trailing package path against indexed local `.go` directories.
    let segments: Vec<&str> = pkg_suffix.split('/').collect();
    for drop in 0..segments.len() {
        let tail = segments[drop..].join("/");
        let prefix = format!("{tail}/");
        if let Some((_, &id)) = path_to_file.iter().find(|(path, _)| {
            path.ends_with(".go")
                && (path.starts_with(&prefix) || path.contains(&format!("/{prefix}")))
        }) {
            return (Some(id), false);
        }
    }
    (None, true)
}

fn resolve_rust_import(
    raw: &str,
    from_path: &str,
    path_to_file: &HashMap<String, i64>,
    ws: &workspace::WorkspaceInfo,
) -> (Option<i64>, bool) {
    if let Some(rest) = raw.strip_prefix("crate::") {
        let crate_root = from_path
            .find("/src/")
            .map(|idx| &from_path[..idx + 5])
            .unwrap_or("src/");
        return resolve_rust_in_root(crate_root, rest, path_to_file);
    }
    if let Some(rest) = raw.strip_prefix("self::") {
        let base = from_path
            .rsplit_once('/')
            .map(|(d, _)| format!("{d}/"))
            .unwrap_or_default();
        return resolve_rust_in_root(&base, rest, path_to_file);
    }
    if let Some(rest) = raw.strip_prefix("super::") {
        let parent = from_path
            .rsplit_once('/')
            .and_then(|(d, _)| d.rsplit_once('/'))
            .map(|(p, _)| format!("{p}/"))
            .unwrap_or_default();
        return resolve_rust_in_root(&parent, rest, path_to_file);
    }
    // Cross-crate workspace imports: e.g. `fbl_shared::net::Packet` or `sapsan_core::Session`.
    let first_seg = raw.split("::").next().unwrap_or("");
    if let Some(crate_dir) = ws.rust_crate_dirs.get(first_seg) {
        let crate_root = if crate_dir.is_empty() {
            "src/".to_owned()
        } else {
            format!("{crate_dir}/src/")
        };
        let rest = raw
            .strip_prefix(first_seg)
            .unwrap_or("")
            .trim_start_matches("::");
        if rest.is_empty() {
            if let Some(&id) = path_to_file.get(&format!("{crate_root}lib.rs")) {
                return (Some(id), false);
            }
        } else {
            let (found, _) = resolve_rust_in_root(&crate_root, rest, path_to_file);
            if found.is_some() {
                return (found, false);
            }
            if let Some(&id) = path_to_file.get(&format!("{crate_root}lib.rs")) {
                return (Some(id), false);
            }
        }
        return (None, false);
    }
    (None, true)
}

fn resolve_rust_in_root(
    crate_root: &str,
    rest: &str,
    path_to_file: &HashMap<String, i64>,
) -> (Option<i64>, bool) {
    let rel_mod = rest.replace("::", "/");
    for suffix in [".rs", "/mod.rs"] {
        let candidate = format!("{crate_root}{rel_mod}{suffix}");
        if let Some(&id) = path_to_file.get(&candidate) {
            return (Some(id), false);
        }
    }
    if let Some((parent_mod, _)) = rel_mod.rsplit_once('/') {
        for suffix in [".rs", "/mod.rs"] {
            let candidate = format!("{crate_root}{parent_mod}{suffix}");
            if let Some(&id) = path_to_file.get(&candidate) {
                return (Some(id), false);
            }
        }
    }
    if let Some(&id) = path_to_file.get(&format!("{crate_root}lib.rs")) {
        return (Some(id), false);
    }
    (None, false)
}

fn normalize_rel_path(base_dir: &str, rel: &str) -> String {
    let mut parts: Vec<&str> = base_dir.split('/').filter(|p| !p.is_empty()).collect();
    for segment in rel.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    parts.join("/")
}

fn load_files(
    tx: &Transaction<'_>,
    project_id: i64,
) -> Result<Vec<(i64, String, String)>, AppError> {
    let mut stmt = tx.prepare("SELECT id, rel_path, language FROM files WHERE project_id = ?1")?;
    let rows = stmt
        .query_map([project_id], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

fn load_symbols(tx: &Transaction<'_>, project_id: i64) -> Result<Vec<SymRef>, AppError> {
    let mut stmt = tx.prepare(
        "SELECT s.id, s.file_id, s.name, s.qualified_name, f.language
         FROM symbols s JOIN files f ON f.id = s.file_id
         WHERE s.project_id = ?1",
    )?;
    let rows = stmt
        .query_map([project_id], |row| {
            Ok(SymRef {
                id: row.get(0)?,
                file_id: row.get(1)?,
                name: row.get(2)?,
                qualified_name: row.get(3)?,
                lang: row.get(4)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

fn load_imports(tx: &Transaction<'_>, project_id: i64) -> Result<Vec<ImportRow>, AppError> {
    let mut stmt = tx.prepare(
        "SELECT file_id, raw_source, local_name, imported_name, start_byte, start_line
         FROM imports WHERE project_id = ?1",
    )?;
    let rows = stmt
        .query_map([project_id], |row| {
            Ok(ImportRow {
                file_id: row.get(0)?,
                raw_source: row.get(1)?,
                local_name: row.get(2)?,
                imported_name: row.get(3)?,
                start_byte: row.get(4)?,
                start_line: row.get(5)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

fn load_call_pieces(
    tx: &Transaction<'_>,
    project_id: i64,
) -> Result<Vec<(i64, i64, String, i64, i64)>, AppError> {
    let mut stmt = tx.prepare(
        "SELECT p.symbol_id, p.file_id, p.target_label, p.start_byte, p.start_line
         FROM pieces p JOIN files f ON f.id = p.file_id
         WHERE f.project_id = ?1 AND p.kind IN ('call', 'state-write') AND p.target_label IS NOT NULL",
    )?;
    let rows = stmt
        .query_map([project_id], |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}
