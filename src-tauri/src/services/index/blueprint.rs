use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::path::Path;

use rusqlite::{Connection, params};

use crate::error::AppError;
use crate::services::index::types_view::{
    BlueprintModule, HotspotSymbol, ModuleKeySymbol, ModuleLink, ModuleXRay, ProjectBlueprint,
    SinkSummary, SubmoduleSummary, XRayCallRef, XRayFile, XRaySymbol,
};
use crate::services::index::{flows, method_details, workspace};

struct FileRow {
    id: i64,
    rel_path: String,
    language: String,
}

struct SymRow {
    id: i64,
    file_id: i64,
    name: String,
    qualified_name: String,
    kind: String,
    signature: String,
    start_line: u32,
    end_line: u32,
    is_exported: bool,
}

pub fn get_project_blueprint(
    connection: &Connection,
    project_id: i64,
) -> Result<ProjectBlueprint, AppError> {
    let (project_name, root_path): (String, String) = connection.query_row(
        "SELECT name, root_path FROM projects WHERE id = ?1",
        [project_id],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    let ws = workspace::discover_workspace(Path::new(&root_path));
    let files = load_files(connection, project_id)?;
    let symbols = load_symbols(connection, project_id)?;
    let understood = load_understood_keys(connection, project_id)?;
    let note_counts = load_note_counts_by_module(connection, project_id)?;
    let sinks_by_sym = flows::detect_symbol_sinks(connection, project_id)?;

    let non_root_crates: Vec<&workspace::WorkspacePackage> = ws
        .packages
        .iter()
        .filter(|p| p.kind == "crate" && !p.dir.is_empty())
        .collect();
    let is_workspace = non_root_crates.len() >= 2;
    let file_to_module = assign_files_to_modules(&files, &ws, is_workspace);
    let mut syms_by_file: HashMap<i64, Vec<&SymRow>> = HashMap::new();
    let mut file_by_id: HashMap<i64, &FileRow> = HashMap::new();
    for f in &files {
        file_by_id.insert(f.id, f);
    }
    for s in &symbols {
        syms_by_file.entry(s.file_id).or_default().push(s);
    }

    // Count incoming/outgoing edges per symbol and bundle inter-module links.
    let mut sym_in: HashMap<i64, usize> = HashMap::new();
    let mut sym_out: HashMap<i64, usize> = HashMap::new();
    let mut mod_links: HashMap<(String, String), (usize, usize)> = HashMap::new();
    {
        let mut stmt = connection.prepare(
            "SELECT e.from_kind, e.from_id, e.to_kind, e.to_id, e.kind, e.file_id,
                    COALESCE(ts.file_id, e.to_id) AS target_file_id
             FROM edges e
             LEFT JOIN symbols ts ON e.to_kind = 'symbol' AND ts.id = e.to_id
             WHERE e.project_id = ?1
               AND e.to_id IS NOT NULL
               AND e.kind IN ('calls', 'crosses-boundary', 'imports')",
        )?;
        let rows = stmt.query_map([project_id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, i64>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, i64>(5)?,
                row.get::<_, i64>(6)?,
            ))
        })?;
        for row in rows {
            let (from_kind, from_id, to_kind, to_id, kind, from_file_id, target_file_id) = row?;
            if from_kind == "symbol" && to_kind == "symbol" && from_id != to_id {
                *sym_out.entry(from_id).or_insert(0) += 1;
                *sym_in.entry(to_id).or_insert(0) += 1;
            }
            if let (Some(from_mod), Some(to_mod)) = (
                file_to_module.get(&from_file_id),
                file_to_module.get(&target_file_id),
            ) {
                if from_mod != to_mod {
                    let entry = mod_links
                        .entry((from_mod.clone(), to_mod.clone()))
                        .or_insert((0, 0));
                    entry.0 += 1;
                    if kind == "crosses-boundary" {
                        entry.1 += 1;
                    }
                }
            }
        }
    }

    // When analyzing a Rust Cargo workspace, only keep cross-crate links that are legal
    // according to Cargo.toml dependencies (prevents false cycles from generic method names).
    let mut declared_crate_edges: HashSet<(String, String)> = HashSet::new();
    let crate_dirs_set: HashSet<String> = ws
        .packages
        .iter()
        .filter(|p| p.kind == "crate" && !p.dir.is_empty())
        .map(|p| p.dir.clone())
        .collect();
    for pkg in &ws.packages {
        if pkg.dir.is_empty() {
            continue;
        }
        for dep in &pkg.deps {
            let target_dir = ws
                .rust_crate_dirs
                .get(&dep.replace('-', "_"))
                .or_else(|| ws.js_package_dirs.get(dep));
            if let Some(to_dir) = target_dir {
                if !to_dir.is_empty() && to_dir != &pkg.dir {
                    declared_crate_edges.insert((pkg.dir.clone(), to_dir.clone()));
                    let entry = mod_links
                        .entry((pkg.dir.clone(), to_dir.clone()))
                        .or_insert((0, 0));
                    if entry.0 == 0 {
                        entry.0 = 1;
                    }
                }
            }
        }
    }
    if is_workspace && !declared_crate_edges.is_empty() {
        mod_links.retain(|(from, to), _| {
            !(crate_dirs_set.contains(from)
                && crate_dirs_set.contains(to)
                && !declared_crate_edges.contains(&(from.clone(), to.clone())))
        });
    }

    // Group files by module path.
    let mut files_by_mod: BTreeMap<String, Vec<&FileRow>> = BTreeMap::new();
    for f in &files {
        if let Some(m) = file_to_module.get(&f.id) {
            files_by_mod.entry(m.clone()).or_default().push(f);
        }
    }

    let mut total_readable = 0usize;
    let mut total_understood = 0usize;
    let mut sink_totals: BTreeMap<String, usize> = BTreeMap::new();
    let mut modules: Vec<BlueprintModule> = Vec::new();

    for (mod_path, mod_files) in &files_by_mod {
        let mut sym_count = 0usize;
        let mut cmd_count = 0usize;
        let mut understood_count = 0usize;
        let mut mod_sinks: BTreeSet<String> = BTreeSet::new();
        let mut fn_candidates: Vec<(i32, ModuleKeySymbol)> = Vec::new();
        let mut type_candidates: Vec<(i32, ModuleKeySymbol)> = Vec::new();

        for f in mod_files {
            for s in syms_by_file.get(&f.id).into_iter().flatten() {
                sym_count += 1;
                if s.kind == "command" {
                    cmd_count += 1;
                }
                if is_readable_kind(&s.kind) {
                    total_readable += 1;
                    if understood.contains(&(s.qualified_name.clone(), s.kind.clone())) {
                        understood_count += 1;
                        total_understood += 1;
                    }
                }
                if let Some(sinks) = sinks_by_sym.get(&s.id) {
                    for sk in sinks {
                        mod_sinks.insert(sk.clone());
                        *sink_totals.entry(sk.clone()).or_insert(0) += 1;
                    }
                }
                let inc = sym_in.get(&s.id).copied().unwrap_or(0) as i32;
                let outc = sym_out.get(&s.id).copied().unwrap_or(0) as i32;
                let key_sym = ModuleKeySymbol {
                    symbol_id: s.id,
                    file_id: s.file_id,
                    name: s.name.clone(),
                    kind: s.kind.clone(),
                    rel_path: f.rel_path.clone(),
                    start_line: s.start_line,
                };
                if is_type_kind(&s.kind) {
                    let score = (if s.is_exported { 30 } else { 0 })
                        + inc * 8
                        + (s.end_line.saturating_sub(s.start_line) as i32).min(40);
                    type_candidates.push((score, key_sym));
                } else if matches!(
                    s.kind.as_str(),
                    "function" | "method" | "component" | "command"
                ) {
                    let score = (if s.is_exported { 25 } else { 0 })
                        + (if s.kind == "command" || s.kind == "component" {
                            20
                        } else {
                            0
                        })
                        + inc * 5
                        + outc * 3;
                    fn_candidates.push((score, key_sym));
                }
            }
        }

        fn_candidates.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.name.cmp(&b.1.name)));
        type_candidates.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.name.cmp(&b.1.name)));

        let mut incoming: Vec<ModuleLink> = mod_links
            .iter()
            .filter(|((_, to), _)| to == mod_path)
            .map(|((from, _), (cnt, ipc))| ModuleLink {
                path: from.clone(),
                label: display_module_label(from),
                edge_count: *cnt,
                boundary_count: *ipc,
            })
            .collect();
        incoming.sort_by(|a, b| {
            b.boundary_count
                .cmp(&a.boundary_count)
                .then_with(|| b.edge_count.cmp(&a.edge_count))
        });

        let mut outgoing: Vec<ModuleLink> = mod_links
            .iter()
            .filter(|((from, _), _)| from == mod_path)
            .map(|((_, to), (cnt, ipc))| ModuleLink {
                path: to.clone(),
                label: display_module_label(to),
                edge_count: *cnt,
                boundary_count: *ipc,
            })
            .collect();
        outgoing.sort_by(|a, b| {
            b.boundary_count
                .cmp(&a.boundary_count)
                .then_with(|| b.edge_count.cmp(&a.edge_count))
        });

        let layer = classify_module_layer(mod_path, cmd_count, mod_files).to_owned();
        let pkg_meta = ws.by_dir.get(mod_path);
        let kind = pkg_meta.map(|p| p.kind).unwrap_or("module").to_owned();
        let description = pkg_meta.and_then(|p| p.description.clone());
        let note_count = note_counts.get(mod_path).copied().unwrap_or(0);
        modules.push(BlueprintModule {
            path: mod_path.clone(),
            label: pkg_meta
                .map(|p| p.name.clone())
                .unwrap_or_else(|| display_module_label(mod_path)),
            layer,
            kind,
            description,
            tier: 0,
            file_count: mod_files.len(),
            symbol_count: sym_count,
            command_count: cmd_count,
            understood_count,
            note_count,
            sinks: mod_sinks.into_iter().collect(),
            key_symbols: dedup_key_symbols(fn_candidates, 6),
            key_types: dedup_key_symbols(type_candidates, 3),
            incoming,
            outgoing,
        });
    }

    assign_topological_tiers(&mut modules);

    modules.sort_by(|a, b| {
        a.tier
            .cmp(&b.tier)
            .then_with(|| layer_rank(&a.layer).cmp(&layer_rank(&b.layer)))
            .then_with(|| b.symbol_count.cmp(&a.symbol_count))
            .then_with(|| a.label.cmp(&b.label))
    });

    // Top core data shapes across the whole project.
    let mut core_types: Vec<(i32, HotspotSymbol)> = Vec::new();
    for s in &symbols {
        if !is_type_kind(&s.kind) {
            continue;
        }
        let Some(f) = file_by_id.get(&s.file_id) else {
            continue;
        };
        let inc = sym_in.get(&s.id).copied().unwrap_or(0);
        let score = (if s.is_exported { 35 } else { 0 })
            + (inc as i32) * 10
            + (s.end_line.saturating_sub(s.start_line) as i32).min(50);
        core_types.push((
            score,
            HotspotSymbol {
                symbol_id: s.id,
                file_id: s.file_id,
                name: s.name.clone(),
                qualified_name: s.qualified_name.clone(),
                kind: s.kind.clone(),
                rel_path: f.rel_path.clone(),
                start_line: s.start_line,
                incoming_count: inc,
                outgoing_count: 0,
            },
        ));
    }
    core_types.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.name.cmp(&b.1.name)));

    let mut sinks: Vec<SinkSummary> = sink_totals
        .into_iter()
        .map(|(name, symbol_count)| SinkSummary { name, symbol_count })
        .collect();
    sinks.sort_by(|a, b| {
        b.symbol_count
            .cmp(&a.symbol_count)
            .then_with(|| a.name.cmp(&b.name))
    });

    let mut lang_set: BTreeSet<&'static str> = BTreeSet::new();
    for f in &files {
        lang_set.insert(display_language(&f.language));
    }

    Ok(ProjectBlueprint {
        project_name,
        is_workspace,
        languages: lang_set.into_iter().map(str::to_owned).collect(),
        file_count: files.len(),
        symbol_count: symbols.len(),
        total_readable_symbols: total_readable,
        understood_symbols: total_understood,
        modules,
        core_types: core_types.into_iter().take(12).map(|(_, h)| h).collect(),
        sinks,
    })
}

pub fn get_module_xray(
    connection: &Connection,
    project_id: i64,
    module_path: &str,
) -> Result<ModuleXRay, AppError> {
    let clean_mod = module_path.trim_matches('/');
    let root_path: String = connection.query_row(
        "SELECT root_path FROM projects WHERE id = ?1",
        [project_id],
        |row| row.get(0),
    )?;
    let ws = workspace::discover_workspace(Path::new(&root_path));
    let non_root_crates = ws
        .packages
        .iter()
        .filter(|p| p.kind == "crate" && !p.dir.is_empty())
        .count();
    let is_workspace = non_root_crates >= 2;
    let files = load_files(connection, project_id)?;
    let symbols = load_symbols(connection, project_id)?;
    let understood = load_understood_keys(connection, project_id)?;
    let sinks_by_sym = flows::detect_symbol_sinks(connection, project_id)?;
    let file_to_module = assign_files_to_modules(&files, &ws, is_workspace);

    let mod_files: Vec<&FileRow> = files
        .iter()
        .filter(|f| {
            if clean_mod == "root" {
                !f.rel_path.contains('/')
            } else {
                f.rel_path == clean_mod
                    || f.rel_path.starts_with(&format!("{clean_mod}/"))
                    || file_to_module.get(&f.id).is_some_and(|m| m == clean_mod)
            }
        })
        .collect();
    let mod_file_ids: HashSet<i64> = mod_files.iter().map(|f| f.id).collect();

    let mut file_by_id: HashMap<i64, &FileRow> = HashMap::new();
    for f in &files {
        file_by_id.insert(f.id, f);
    }
    let mut sym_by_id: HashMap<i64, &SymRow> = HashMap::new();
    let mut syms_by_file: HashMap<i64, Vec<&SymRow>> = HashMap::new();
    for s in &symbols {
        sym_by_id.insert(s.id, s);
        syms_by_file.entry(s.file_id).or_default().push(s);
    }

    let mut sym_in: HashMap<i64, usize> = HashMap::new();
    let mut sym_out: HashMap<i64, usize> = HashMap::new();
    let mut sym_calls: HashMap<i64, Vec<XRayCallRef>> = HashMap::new();
    let mut incoming_mods: HashMap<String, (usize, usize)> = HashMap::new();
    let mut outgoing_mods: HashMap<String, (usize, usize)> = HashMap::new();

    {
        let mut stmt = connection.prepare(
            "SELECT e.from_kind, e.from_id, e.to_kind, e.to_id, e.kind, e.file_id,
                    COALESCE(ts.file_id, e.to_id) AS target_file_id
             FROM edges e
             LEFT JOIN symbols ts ON e.to_kind = 'symbol' AND ts.id = e.to_id
             WHERE e.project_id = ?1
               AND e.to_id IS NOT NULL
               AND e.kind IN ('calls', 'crosses-boundary', 'imports')
             ORDER BY e.start_byte",
        )?;
        let rows = stmt.query_map([project_id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, i64>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, i64>(5)?,
                row.get::<_, i64>(6)?,
            ))
        })?;
        for row in rows {
            let (from_kind, from_id, to_kind, to_id, kind, from_file_id, target_file_id) = row?;
            if from_kind == "symbol" && to_kind == "symbol" && from_id != to_id {
                *sym_out.entry(from_id).or_insert(0) += 1;
                *sym_in.entry(to_id).or_insert(0) += 1;
                if mod_file_ids.contains(&from_file_id) {
                    if let Some(target_sym) = sym_by_id.get(&to_id) {
                        if let Some(target_file) = file_by_id.get(&target_sym.file_id) {
                            let list = sym_calls.entry(from_id).or_default();
                            if !list.iter().any(|c| c.symbol_id == to_id) {
                                list.push(XRayCallRef {
                                    symbol_id: to_id,
                                    name: target_sym.name.clone(),
                                    rel_path: target_file.rel_path.clone(),
                                    edge_kind: kind.clone(),
                                });
                            }
                        }
                    }
                }
            }
            let from_in = mod_file_ids.contains(&from_file_id);
            let to_in = mod_file_ids.contains(&target_file_id);
            if from_in && !to_in {
                if let Some(to_mod) = file_to_module.get(&target_file_id) {
                    let entry = outgoing_mods.entry(to_mod.clone()).or_insert((0, 0));
                    entry.0 += 1;
                    if kind == "crosses-boundary" {
                        entry.1 += 1;
                    }
                }
            } else if !from_in && to_in {
                if let Some(from_mod) = file_to_module.get(&from_file_id) {
                    let entry = incoming_mods.entry(from_mod.clone()).or_insert((0, 0));
                    entry.0 += 1;
                    if kind == "crosses-boundary" {
                        entry.1 += 1;
                    }
                }
            }
        }
    }

    let mut total_syms = 0usize;
    let mut cmd_count = 0usize;
    let mut mod_sinks: BTreeSet<String> = BTreeSet::new();
    let mut xray_files: Vec<XRayFile> = Vec::new();

    let root = Path::new(&root_path);
    let (submodules, direct_files) = partition_submodules(clean_mod, &mod_files, &syms_by_file);

    for f in &direct_files {
        let source_text = fs::read_to_string(root.join(&f.rel_path)).unwrap_or_default();
        let file_lines: Vec<&str> = source_text.lines().collect();
        let mut types = Vec::new();
        let mut functions = Vec::new();
        for s in syms_by_file.get(&f.id).into_iter().flatten() {
            total_syms += 1;
            if s.kind == "command" {
                cmd_count += 1;
            }
            if let Some(sinks) = sinks_by_sym.get(&s.id) {
                for sk in sinks {
                    mod_sinks.insert(sk.clone());
                }
            }
            let (params, return_type) =
                method_details::parse_signature_io(&s.signature, &f.language);
            let param_summary = method_details::format_param_summary(&params);
            let doc_excerpt = method_details::extract_doc_comment(
                &file_lines,
                s.start_line,
                s.end_line,
                &f.language,
            );
            let line_count = s.end_line.saturating_sub(s.start_line) + 1;
            let is_async = s.signature.contains("async ");
            let item = XRaySymbol {
                id: s.id,
                file_id: s.file_id,
                name: s.name.clone(),
                qualified_name: s.qualified_name.clone(),
                kind: s.kind.clone(),
                signature: s.signature.clone(),
                doc_excerpt,
                param_summary,
                return_type,
                line_count,
                is_async,
                start_line: s.start_line,
                end_line: s.end_line,
                is_exported: s.is_exported,
                understood: understood.contains(&(s.qualified_name.clone(), s.kind.clone())),
                incoming_count: sym_in.get(&s.id).copied().unwrap_or(0),
                outgoing_count: sym_out.get(&s.id).copied().unwrap_or(0),
                calls: sym_calls.remove(&s.id).unwrap_or_default(),
            };
            if is_type_kind(&s.kind) {
                types.push(item);
            } else {
                functions.push(item);
            }
        }
        xray_files.push(XRayFile {
            file_id: f.id,
            rel_path: f.rel_path.clone(),
            name: f
                .rel_path
                .rsplit('/')
                .next()
                .unwrap_or(&f.rel_path)
                .to_owned(),
            language: f.language.clone(),
            types,
            functions,
        });
    }

    xray_files.sort_by(|a, b| {
        (b.functions.len() + b.types.len())
            .cmp(&(a.functions.len() + a.types.len()))
            .then_with(|| a.name.cmp(&b.name))
    });

    let mut incoming: Vec<ModuleLink> = incoming_mods
        .into_iter()
        .map(|(path, (edge_count, boundary_count))| ModuleLink {
            label: display_module_label(&path),
            path,
            edge_count,
            boundary_count,
        })
        .collect();
    incoming.sort_by(|a, b| b.edge_count.cmp(&a.edge_count));

    let mut outgoing: Vec<ModuleLink> = outgoing_mods
        .into_iter()
        .map(|(path, (edge_count, boundary_count))| ModuleLink {
            label: display_module_label(&path),
            path,
            edge_count,
            boundary_count,
        })
        .collect();
    outgoing.sort_by(|a, b| b.edge_count.cmp(&a.edge_count));

    let layer = classify_module_layer(clean_mod, cmd_count, &mod_files).to_owned();
    let pkg_meta = ws.by_dir.get(clean_mod);
    Ok(ModuleXRay {
        path: clean_mod.to_owned(),
        label: pkg_meta
            .map(|p| p.name.clone())
            .unwrap_or_else(|| display_module_label(clean_mod)),
        layer,
        description: pkg_meta.and_then(|p| p.description.clone()),
        file_count: mod_files.len(),
        symbol_count: total_syms,
        sinks: mod_sinks.into_iter().collect(),
        incoming,
        outgoing,
        submodules,
        files: xray_files,
    })
}

fn assign_topological_tiers(modules: &mut [BlueprintModule]) {
    let idx_by_path: HashMap<String, usize> = modules
        .iter()
        .enumerate()
        .map(|(i, m)| (m.path.clone(), i))
        .collect();
    let n = modules.len();
    let mut tiers = vec![0usize; n];
    for _ in 0..n.min(8) {
        let mut changed = false;
        for i in 0..n {
            for link in &modules[i].outgoing {
                if let Some(&j) = idx_by_path.get(&link.path) {
                    if j != i && tiers[j] <= tiers[i] && tiers[i] < 5 {
                        tiers[j] = tiers[i] + 1;
                        changed = true;
                    }
                }
            }
        }
        if !changed {
            break;
        }
    }
    let max_tier = tiers.iter().copied().max().unwrap_or(0);
    for (i, t) in tiers.into_iter().enumerate() {
        // Place isolated utility folders with 0 incoming and 0 outgoing links at the bottom tier
        // instead of floating alone in Tier 0 above actual entry crates.
        let isolated = modules[i].incoming.is_empty() && modules[i].outgoing.is_empty();
        modules[i].tier = if isolated && max_tier > 0 {
            max_tier
        } else {
            t
        };
    }
}

fn partition_submodules<'a>(
    clean_mod: &str,
    mod_files: &[&'a FileRow],
    syms_by_file: &HashMap<i64, Vec<&SymRow>>,
) -> (Vec<SubmoduleSummary>, Vec<&'a FileRow>) {
    if mod_files.len() <= 10 || clean_mod.is_empty() || clean_mod == "root" {
        return (Vec::new(), mod_files.to_vec());
    }
    let src_prefix = format!("{clean_mod}/src/");
    let has_src = mod_files
        .iter()
        .any(|f| f.rel_path.starts_with(&src_prefix));
    let base_prefix = if has_src {
        src_prefix
    } else {
        format!("{clean_mod}/")
    };

    let mut groups: BTreeMap<String, Vec<&FileRow>> = BTreeMap::new();
    let mut direct: Vec<&FileRow> = Vec::new();
    for &f in mod_files {
        let Some(rest) = f.rel_path.strip_prefix(&base_prefix) else {
            direct.push(f);
            continue;
        };
        if let Some((dir, _)) = rest.split_once('/') {
            let sub_path = format!("{base_prefix}{dir}");
            groups.entry(sub_path).or_default().push(f);
        } else {
            direct.push(f);
        }
    }
    if groups.is_empty() {
        return (Vec::new(), mod_files.to_vec());
    }

    let mut subs: Vec<SubmoduleSummary> = groups
        .into_iter()
        .map(|(path, gfiles)| {
            let label = path.rsplit('/').next().unwrap_or(&path).to_owned();
            let mut sym_count = 0usize;
            let mut names: Vec<String> = Vec::new();
            for f in &gfiles {
                for s in syms_by_file.get(&f.id).into_iter().flatten() {
                    sym_count += 1;
                    if s.is_exported && names.len() < 4 && !names.contains(&s.name) {
                        names.push(s.name.clone());
                    }
                }
            }
            SubmoduleSummary {
                path,
                label,
                file_count: gfiles.len(),
                symbol_count: sym_count,
                key_symbols: names,
            }
        })
        .collect();
    subs.sort_by(|a, b| {
        b.file_count
            .cmp(&a.file_count)
            .then_with(|| a.label.cmp(&b.label))
    });
    (subs, direct)
}

fn assign_files_to_modules(
    files: &[FileRow],
    ws: &workspace::WorkspaceInfo,
    is_workspace: bool,
) -> HashMap<i64, String> {
    let mut dir_counts: HashMap<String, usize> = HashMap::new();
    for f in files {
        let dir = parent_dir(&f.rel_path);
        *dir_counts.entry(dir).or_insert(0) += 1;
    }

    let mut crate_dirs: Vec<&str> = ws
        .packages
        .iter()
        .filter(|p| p.kind == "crate" && !p.dir.is_empty())
        .map(|p| p.dir.as_str())
        .collect();
    crate_dirs.sort_by(|a, b| b.len().cmp(&a.len()));

    let mut result = HashMap::with_capacity(files.len());
    for f in files {
        if is_workspace {
            if let Some(cdir) = crate_dirs
                .iter()
                .find(|d| f.rel_path.starts_with(&format!("{d}/")))
            {
                result.insert(f.id, (*cdir).to_owned());
                continue;
            }
        }
        let mod_path = compute_module_path(&f.rel_path, &dir_counts);
        result.insert(f.id, mod_path);
    }
    result
}

fn load_note_counts_by_module(
    connection: &Connection,
    project_id: i64,
) -> Result<HashMap<String, usize>, AppError> {
    let mut stmt = connection.prepare(
        "SELECT module_path FROM code_notes WHERE project_id = ?1 AND module_path IS NOT NULL",
    )?;
    let mut map: HashMap<String, usize> = HashMap::new();
    let rows = stmt.query_map([project_id], |row| row.get::<_, String>(0))?;
    for row in rows {
        let mp = row?;
        *map.entry(mp).or_insert(0) += 1;
    }
    Ok(map)
}

fn compute_module_path(rel_path: &str, _dir_counts: &HashMap<String, usize>) -> String {
    let parts: Vec<&str> = rel_path.split('/').collect();
    if parts.len() <= 1 {
        return "root".into();
    }
    let dirs = &parts[..parts.len() - 1];
    if dirs.len() >= 3 && is_monorepo_root(dirs[0]) {
        let mut idx = 2usize;
        while idx < dirs.len() && dirs[idx].eq_ignore_ascii_case("src") {
            idx += 1;
        }
        if idx < dirs.len() {
            let take_end = if idx + 1 < dirs.len() && is_category_dir(dirs[idx]) {
                idx + 2
            } else {
                idx + 1
            };
            return dirs[..take_end].join("/");
        }
        return dirs[..2].join("/");
    }

    let mut idx = 0usize;
    while idx < dirs.len() && is_wrapper_dir(dirs[idx]) {
        idx += 1;
    }
    if idx >= dirs.len() {
        return dirs.join("/");
    }
    let take_end = if idx + 1 < dirs.len() && is_category_dir(dirs[idx]) {
        idx + 2
    } else {
        idx + 1
    };
    dirs[..take_end].join("/")
}

fn is_monorepo_root(seg: &str) -> bool {
    matches!(
        seg.to_ascii_lowercase().as_str(),
        "apps" | "packages" | "crates" | "workspaces"
    )
}

fn is_wrapper_dir(seg: &str) -> bool {
    matches!(
        seg.to_ascii_lowercase().as_str(),
        "src" | "src-tauri" | "app" | "internal" | "pkg"
    )
}

fn is_category_dir(seg: &str) -> bool {
    matches!(
        seg.to_ascii_lowercase().as_str(),
        "components"
            | "features"
            | "services"
            | "modules"
            | "domains"
            | "core"
            | "layers"
            | "cmd"
            | "api"
    )
}

fn display_language(lang: &str) -> &'static str {
    match lang {
        "typescript" | "tsx" => "TypeScript",
        "javascript" => "JavaScript",
        "rust" => "Rust",
        "python" => "Python",
        "go" => "Go",
        _ => "Code",
    }
}

fn display_module_label(mod_path: &str) -> String {
    let stripped = mod_path
        .strip_prefix("src-tauri/src/")
        .or_else(|| mod_path.strip_prefix("src/"))
        .unwrap_or(mod_path)
        .replace("/src/", "/");
    if stripped.is_empty() {
        mod_path.to_owned()
    } else {
        stripped
    }
}

fn classify_module_layer(mod_path: &str, cmd_count: usize, files: &[&FileRow]) -> &'static str {
    let lower = mod_path.to_ascii_lowercase();
    if cmd_count > 0
        || lower.contains("commands")
        || lower.contains("routes")
        || lower.contains("handlers")
        || lower.contains("/api")
        || lower.starts_with("api")
        || lower.starts_with("cmd/")
    {
        return "API & Entry";
    }
    let has_backend = files
        .iter()
        .any(|f| matches!(f.language.as_str(), "rust" | "python" | "go"));
    if has_backend {
        return "Backend & Storage";
    }
    if lower.contains("pages")
        || lower.contains("components")
        || lower.contains("views")
        || lower.ends_with("/app")
        || lower == "src/app"
    {
        return "UI Views";
    }
    if lower.contains("features")
        || lower.contains("store")
        || lower.contains("hooks")
        || lower.contains("state")
        || lower.contains("controllers")
    {
        return "State & Logic";
    }
    "Domain & Utils"
}

fn layer_rank(layer: &str) -> u8 {
    match layer {
        "UI Views" => 0,
        "State & Logic" => 1,
        "API & Entry" => 2,
        "Backend & Storage" => 3,
        _ => 4,
    }
}

fn dedup_key_symbols(
    candidates: Vec<(i32, ModuleKeySymbol)>,
    limit: usize,
) -> Vec<ModuleKeySymbol> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for (_, item) in candidates {
        if seen.insert(item.name.clone()) {
            out.push(item);
            if out.len() >= limit {
                break;
            }
        }
    }
    out
}

fn parent_dir(rel_path: &str) -> String {
    match rel_path.rsplit_once('/') {
        Some((dir, _)) => dir.to_owned(),
        None => String::new(),
    }
}

fn is_type_kind(kind: &str) -> bool {
    matches!(
        kind,
        "struct" | "interface" | "type" | "enum" | "trait" | "class"
    )
}

fn is_readable_kind(kind: &str) -> bool {
    is_type_kind(kind) || matches!(kind, "function" | "method" | "component" | "command")
}

fn load_files(connection: &Connection, project_id: i64) -> Result<Vec<FileRow>, AppError> {
    let mut stmt = connection.prepare(
        "SELECT id, rel_path, language FROM files WHERE project_id = ?1 ORDER BY rel_path",
    )?;
    let rows = stmt
        .query_map([project_id], |row| {
            Ok(FileRow {
                id: row.get(0)?,
                rel_path: row.get(1)?,
                language: row.get(2)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

fn load_symbols(connection: &Connection, project_id: i64) -> Result<Vec<SymRow>, AppError> {
    let mut stmt = connection.prepare(
        "SELECT id, file_id, name, qualified_name, kind, signature, start_line, end_line, is_exported
         FROM symbols WHERE project_id = ?1 ORDER BY file_id, start_line",
    )?;
    let rows = stmt
        .query_map([project_id], |row| {
            Ok(SymRow {
                id: row.get(0)?,
                file_id: row.get(1)?,
                name: row.get(2)?,
                qualified_name: row.get(3)?,
                kind: row.get(4)?,
                signature: row.get(5)?,
                start_line: row.get::<_, i64>(6)? as u32,
                end_line: row.get::<_, i64>(7)? as u32,
                is_exported: row.get::<_, i64>(8)? != 0,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

fn load_understood_keys(
    connection: &Connection,
    project_id: i64,
) -> Result<HashSet<(String, String)>, AppError> {
    let mut stmt = connection.prepare(
        "SELECT qualified_name, symbol_kind FROM reading_marks
         WHERE project_id = ?1 AND understood = 1",
    )?;
    let set = stmt
        .query_map(params![project_id], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?
        .collect::<Result<HashSet<_>, _>>()?;
    Ok(set)
}
