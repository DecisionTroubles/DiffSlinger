use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

use rusqlite::{Connection, params};

use crate::error::AppError;
use crate::services::index::flows;
use crate::services::index::landscape;
use crate::services::index::queries;
use crate::services::index::types_view::{
    AtlasZone, FlowStep, HotspotSymbol, PathfinderResult, ProjectAtlas, ReachabilityPath,
    SinkSummary,
};

pub fn get_project_atlas(
    connection: &Connection,
    project_id: i64,
    prefix: &str,
) -> Result<ProjectAtlas, AppError> {
    let clean_prefix = prefix.trim_matches('/');
    let land = landscape::get_landscape(connection, project_id, clean_prefix)?;
    let clusters = queries::list_clusters(connection, project_id, clean_prefix)?;
    let files = clusters.into_iter().filter(|c| !c.is_dir).collect();

    let understood_by_zone = load_understood_by_zone(connection, project_id, clean_prefix)?;
    let zones = land
        .zones
        .into_iter()
        .map(|z| {
            let understood_count = understood_by_zone.get(&z.path).copied().unwrap_or(0);
            AtlasZone {
                path: z.path,
                name: z.name,
                file_count: z.file_count,
                symbol_count: z.symbol_count,
                command_count: z.command_count,
                exported_count: z.exported_count,
                understood_count,
                has_children: z.has_children,
            }
        })
        .collect();

    let core_types = load_core_types(connection, project_id, clean_prefix)?;
    let sinks = load_sink_summaries(connection, project_id, clean_prefix)?;
    let (total_readable_symbols, understood_symbols) =
        load_reading_progress(connection, project_id)?;

    Ok(ProjectAtlas {
        prefix: clean_prefix.to_owned(),
        zones,
        zone_edges: land.zone_edges,
        files,
        entry_points: land.entry_points,
        core_types,
        sinks,
        total_readable_symbols,
        understood_symbols,
    })
}

pub fn find_reachability_paths(
    connection: &Connection,
    project_id: i64,
    from_symbol_id: Option<i64>,
    to_symbol_id: Option<i64>,
    to_sink: Option<&str>,
    max_depth: usize,
) -> Result<PathfinderResult, AppError> {
    let depth_limit = max_depth.clamp(1, 8);
    let syms = load_all_symbols(connection, project_id)?;
    let sym_map: HashMap<i64, &SymNode> = syms.iter().map(|s| (s.id, s)).collect();

    let mut outgoing: HashMap<i64, Vec<(i64, String)>> = HashMap::new();
    let mut incoming: HashMap<i64, Vec<(i64, String)>> = HashMap::new();
    {
        let mut stmt = connection.prepare(
            "SELECT from_id, to_id, kind FROM edges
             WHERE project_id = ?1
               AND from_kind = 'symbol' AND to_kind = 'symbol'
               AND to_id IS NOT NULL AND from_id != to_id
               AND kind IN ('calls', 'crosses-boundary')
             ORDER BY start_byte",
        )?;
        let rows = stmt.query_map([project_id], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, String>(2)?,
            ))
        })?;
        for row in rows {
            let (from_id, to_id, kind) = row?;
            let out_list = outgoing.entry(from_id).or_default();
            if !out_list.iter().any(|(id, k)| *id == to_id && k == &kind) {
                out_list.push((to_id, kind.clone()));
            }
            let in_list = incoming.entry(to_id).or_default();
            if !in_list.iter().any(|(id, k)| *id == from_id && k == &kind) {
                in_list.push((from_id, kind));
            }
        }
    }

    let mut targets: HashSet<i64> = HashSet::new();
    let to_label = if let Some(tid) = to_symbol_id {
        targets.insert(tid);
        sym_map
            .get(&tid)
            .map(|s| s.qualified_name.clone())
            .unwrap_or_else(|| format!("symbol #{tid}"))
    } else if let Some(sink_name) = to_sink.filter(|s| !s.trim().is_empty()) {
        let sinks_by_sym = flows::detect_symbol_sinks(connection, project_id)?;
        let wanted = sink_name.trim().to_ascii_lowercase();
        for (sid, list) in sinks_by_sym {
            if list.iter().any(|s| s.to_ascii_lowercase() == wanted) {
                targets.insert(sid);
            }
        }
        format!("Sink: {}", sink_name.trim())
    } else {
        return Ok(PathfinderResult {
            from_label: String::new(),
            to_label: String::new(),
            paths: Vec::new(),
            nodes_visited: 0,
        });
    };

    if targets.is_empty() {
        let from_label = from_symbol_id
            .and_then(|id| sym_map.get(&id).map(|s| s.qualified_name.clone()))
            .unwrap_or_else(|| "Any entry point".into());
        return Ok(PathfinderResult {
            from_label,
            to_label,
            paths: Vec::new(),
            nodes_visited: 0,
        });
    }

    let (from_label, raw_paths, visited_count) = if let Some(start_id) = from_symbol_id {
        let label = sym_map
            .get(&start_id)
            .map(|s| s.qualified_name.clone())
            .unwrap_or_else(|| format!("symbol #{start_id}"));
        let (paths, visited) = bfs_forward(start_id, &targets, &outgoing, depth_limit, 6, 600);
        (label, paths, visited)
    } else {
        let (paths, visited) =
            bfs_reverse_to_entries(&targets, &incoming, &sym_map, depth_limit, 8, 600);
        ("Any entry point".into(), paths, visited)
    };

    let mut result_paths = Vec::new();
    for raw in raw_paths {
        let mut steps = Vec::with_capacity(raw.len());
        let mut has_boundary = false;
        for (sid, edge_kind) in raw {
            let Some(meta) = sym_map.get(&sid) else {
                continue;
            };
            if edge_kind.as_deref() == Some("crosses-boundary") {
                has_boundary = true;
            }
            steps.push(FlowStep {
                symbol_id: meta.id,
                file_id: meta.file_id,
                name: meta.name.clone(),
                qualified_name: meta.qualified_name.clone(),
                kind: meta.kind.clone(),
                rel_path: meta.rel_path.clone(),
                start_line: meta.start_line,
                end_line: meta.end_line,
                layer: meta.layer.clone(),
                edge_kind,
                incoming_count: incoming.get(&sid).map(Vec::len).unwrap_or(0),
                outgoing_count: outgoing.get(&sid).map(Vec::len).unwrap_or(0),
            });
        }
        if !steps.is_empty() {
            result_paths.push(ReachabilityPath {
                steps,
                has_boundary,
            });
        }
    }

    Ok(PathfinderResult {
        from_label,
        to_label,
        paths: result_paths,
        nodes_visited: visited_count,
    })
}

fn bfs_forward(
    start_id: i64,
    targets: &HashSet<i64>,
    outgoing: &HashMap<i64, Vec<(i64, String)>>,
    max_depth: usize,
    max_paths: usize,
    max_pops: usize,
) -> (Vec<Vec<(i64, Option<String>)>>, usize) {
    let mut queue: VecDeque<Vec<(i64, Option<String>)>> = VecDeque::new();
    queue.push_back(vec![(start_id, None)]);
    let mut found = Vec::new();
    let mut visited_nodes: HashSet<i64> = HashSet::from([start_id]);
    let mut pops = 0usize;

    while let Some(path) = queue.pop_front() {
        pops += 1;
        if pops > max_pops || found.len() >= max_paths {
            break;
        }
        let Some(&(last_id, _)) = path.last() else {
            continue;
        };
        if path.len() > 1 && targets.contains(&last_id) {
            found.push(path);
            continue;
        }
        if path.len() - 1 >= max_depth {
            continue;
        }
        if let Some(edges) = outgoing.get(&last_id) {
            for (next_id, edge_kind) in edges {
                if path.iter().any(|(id, _)| *id == *next_id) {
                    continue;
                }
                visited_nodes.insert(*next_id);
                let mut next_path = path.clone();
                next_path.push((*next_id, Some(edge_kind.clone())));
                queue.push_back(next_path);
            }
        }
    }
    (found, visited_nodes.len())
}

fn bfs_reverse_to_entries(
    targets: &HashSet<i64>,
    incoming: &HashMap<i64, Vec<(i64, String)>>,
    sym_map: &HashMap<i64, &SymNode>,
    max_depth: usize,
    max_paths: usize,
    max_pops: usize,
) -> (Vec<Vec<(i64, Option<String>)>>, usize) {
    let mut queue: VecDeque<Vec<(i64, Option<String>)>> = VecDeque::new();
    let mut visited_nodes: HashSet<i64> = HashSet::new();
    for &tid in targets.iter().take(24) {
        queue.push_back(vec![(tid, None)]);
        visited_nodes.insert(tid);
    }
    let mut found: Vec<Vec<(i64, Option<String>)>> = Vec::new();
    let mut seen_entry: HashSet<(i64, i64)> = HashSet::new();
    let mut pops = 0usize;

    while let Some(rev_path) = queue.pop_front() {
        pops += 1;
        if pops > max_pops || found.len() >= max_paths {
            break;
        }
        let Some(&(head_id, _)) = rev_path.last() else {
            continue;
        };
        let callers = incoming.get(&head_id);
        let is_entry = callers.map(Vec::is_empty).unwrap_or(true)
            || sym_map
                .get(&head_id)
                .is_some_and(|s| s.kind == "component" || s.kind == "command");

        if is_entry && (rev_path.len() > 1 || callers.map(Vec::is_empty).unwrap_or(true)) {
            let target_id = rev_path[0].0;
            if seen_entry.insert((head_id, target_id)) {
                found.push(flip_reverse_path(&rev_path));
                if found.len() >= max_paths {
                    break;
                }
            }
            if callers.map(Vec::is_empty).unwrap_or(true) {
                continue;
            }
        }
        if rev_path.len() - 1 >= max_depth {
            continue;
        }
        if let Some(edges) = callers {
            for (caller_id, edge_kind) in edges.iter().take(6) {
                if rev_path.iter().any(|(id, _)| *id == *caller_id) {
                    continue;
                }
                visited_nodes.insert(*caller_id);
                let mut next = rev_path.clone();
                next.push((*caller_id, Some(edge_kind.clone())));
                queue.push_back(next);
            }
        }
    }

    // Prefer longer cross-layer paths first.
    found.sort_by(|a, b| b.len().cmp(&a.len()));
    (found, visited_nodes.len())
}

fn flip_reverse_path(rev: &[(i64, Option<String>)]) -> Vec<(i64, Option<String>)> {
    // rev = [(target, None), (mid, Some(mid->target)), (entry, Some(entry->mid))]
    let mut forward = Vec::with_capacity(rev.len());
    for idx in (0..rev.len()).rev() {
        let sid = rev[idx].0;
        let incoming_edge = if idx + 1 < rev.len() {
            rev[idx + 1].1.clone()
        } else {
            None
        };
        forward.push((sid, incoming_edge));
    }
    forward
}

struct SymNode {
    id: i64,
    file_id: i64,
    name: String,
    qualified_name: String,
    kind: String,
    rel_path: String,
    start_line: u32,
    end_line: u32,
    layer: String,
}

fn load_all_symbols(connection: &Connection, project_id: i64) -> Result<Vec<SymNode>, AppError> {
    let mut stmt = connection.prepare(
        "SELECT s.id, s.file_id, s.name, s.qualified_name, s.kind, f.rel_path, s.start_line, s.end_line
         FROM symbols s JOIN files f ON f.id = s.file_id
         WHERE s.project_id = ?1",
    )?;
    let rows = stmt
        .query_map([project_id], |row| {
            let rel_path: String = row.get(5)?;
            let kind: String = row.get(4)?;
            let layer = flows::infer_layer(&rel_path, &kind).to_owned();
            Ok(SymNode {
                id: row.get(0)?,
                file_id: row.get(1)?,
                name: row.get(2)?,
                qualified_name: row.get(3)?,
                kind,
                rel_path,
                start_line: row.get::<_, i64>(6)? as u32,
                end_line: row.get::<_, i64>(7)? as u32,
                layer,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

fn load_understood_by_zone(
    connection: &Connection,
    project_id: i64,
    prefix: &str,
) -> Result<HashMap<String, usize>, AppError> {
    let mut stmt = connection.prepare(
        "SELECT f.rel_path
         FROM reading_marks rm
         JOIN symbols s
           ON s.project_id = rm.project_id
          AND s.qualified_name = rm.qualified_name
          AND s.kind = rm.symbol_kind
         JOIN files f ON f.id = s.file_id
         WHERE rm.project_id = ?1 AND rm.understood = 1",
    )?;
    let mut counts: HashMap<String, usize> = HashMap::new();
    let rows = stmt.query_map([project_id], |row| row.get::<_, String>(0))?;
    for row in rows {
        let rel = row?;
        if let Some(zone) = zone_key_for_prefix(&rel, prefix) {
            *counts.entry(zone).or_insert(0) += 1;
        }
    }
    Ok(counts)
}

fn zone_key_for_prefix(rel_path: &str, prefix: &str) -> Option<String> {
    let rest = if prefix.is_empty() {
        rel_path
    } else {
        rel_path.strip_prefix(prefix)?.strip_prefix('/')?
    };
    let seg = rest.split('/').next()?;
    if prefix.is_empty() {
        Some(seg.to_owned())
    } else {
        Some(format!("{prefix}/{seg}"))
    }
}

fn load_core_types(
    connection: &Connection,
    project_id: i64,
    prefix: &str,
) -> Result<Vec<HotspotSymbol>, AppError> {
    let like_pattern = if prefix.is_empty() {
        "%".to_owned()
    } else {
        format!("{prefix}/%")
    };
    let mut stmt = connection.prepare(
        "SELECT s.id, s.file_id, s.name, s.qualified_name, s.kind, f.rel_path, s.start_line,
                (SELECT COUNT(*) FROM edges e WHERE e.project_id = s.project_id AND e.to_kind = 'symbol' AND e.to_id = s.id) AS inc,
                (s.end_line - s.start_line) AS span_len
         FROM symbols s
         JOIN files f ON f.id = s.file_id
         WHERE s.project_id = ?1
           AND f.rel_path LIKE ?2
           AND s.kind IN ('struct', 'interface', 'type', 'enum', 'trait', 'class')
         ORDER BY s.is_exported DESC, inc DESC, span_len DESC, s.name ASC
         LIMIT 12",
    )?;
    let rows = stmt
        .query_map(params![project_id, like_pattern], |row| {
            Ok(HotspotSymbol {
                symbol_id: row.get(0)?,
                file_id: row.get(1)?,
                name: row.get(2)?,
                qualified_name: row.get(3)?,
                kind: row.get(4)?,
                rel_path: row.get(5)?,
                start_line: row.get::<_, i64>(6)? as u32,
                incoming_count: row.get::<_, i64>(7)? as usize,
                outgoing_count: 0,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

fn load_sink_summaries(
    connection: &Connection,
    project_id: i64,
    prefix: &str,
) -> Result<Vec<SinkSummary>, AppError> {
    let sinks_by_sym = flows::detect_symbol_sinks(connection, project_id)?;
    let mut allowed: Option<HashSet<i64>> = None;
    if !prefix.is_empty() {
        let like_pattern = format!("{prefix}/%");
        let mut stmt = connection.prepare(
            "SELECT s.id FROM symbols s JOIN files f ON f.id = s.file_id
             WHERE s.project_id = ?1 AND f.rel_path LIKE ?2",
        )?;
        let set: HashSet<i64> = stmt
            .query_map(params![project_id, like_pattern], |row| row.get(0))?
            .collect::<Result<_, _>>()?;
        allowed = Some(set);
    }
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for (sid, list) in sinks_by_sym {
        if let Some(ref set) = allowed {
            if !set.contains(&sid) {
                continue;
            }
        }
        for name in list {
            *counts.entry(name).or_insert(0) += 1;
        }
    }
    let mut out: Vec<SinkSummary> = counts
        .into_iter()
        .map(|(name, symbol_count)| SinkSummary { name, symbol_count })
        .collect();
    out.sort_by(|a, b| {
        b.symbol_count
            .cmp(&a.symbol_count)
            .then_with(|| a.name.cmp(&b.name))
    });
    Ok(out)
}

fn load_reading_progress(
    connection: &Connection,
    project_id: i64,
) -> Result<(usize, usize), AppError> {
    let total: i64 = connection.query_row(
        "SELECT COUNT(*) FROM symbols
         WHERE project_id = ?1
           AND kind IN ('function', 'method', 'component', 'command', 'struct', 'interface', 'type', 'enum', 'trait', 'class')",
        [project_id],
        |row| row.get(0),
    )?;
    let understood: i64 = connection.query_row(
        "SELECT COUNT(*) FROM reading_marks WHERE project_id = ?1 AND understood = 1",
        [project_id],
        |row| row.get(0),
    )?;
    Ok((total as usize, understood as usize))
}
