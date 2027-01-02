use std::collections::{BTreeSet, HashMap, HashSet};

use rusqlite::{Connection, params};

use crate::error::AppError;
use crate::services::index::types_view::{BreakdownNode, FlowStep, SymbolBreakdown, SystemFlow};

#[derive(Clone)]
struct SymMeta {
    id: i64,
    file_id: i64,
    name: String,
    qualified_name: String,
    kind: String,
    signature: String,
    rel_path: String,
    start_line: u32,
    end_line: u32,
    is_exported: bool,
    layer: String,
}

#[derive(Clone)]
struct OutEdge {
    to_id: i64,
    kind: String,
    start_byte: i64,
}

pub fn get_system_flows(
    connection: &Connection,
    project_id: i64,
) -> Result<Vec<SystemFlow>, AppError> {
    let syms = load_symbols(connection, project_id)?;
    if syms.is_empty() {
        return Ok(Vec::new());
    }
    let sym_map: HashMap<i64, &SymMeta> = syms.iter().map(|s| (s.id, s)).collect();

    let mut outgoing: HashMap<i64, Vec<OutEdge>> = HashMap::new();
    let mut incoming_counts: HashMap<i64, usize> = HashMap::new();
    let mut outgoing_counts: HashMap<i64, usize> = HashMap::new();
    {
        let mut stmt = connection.prepare(
            "SELECT from_id, to_id, kind, start_byte
             FROM edges
             WHERE project_id = ?1
               AND from_kind = 'symbol' AND to_kind = 'symbol' AND to_id IS NOT NULL
               AND kind IN ('calls', 'crosses-boundary')
             ORDER BY start_byte",
        )?;
        let rows = stmt.query_map([project_id], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, i64>(3)?,
            ))
        })?;
        for row in rows {
            let (from_id, to_id, kind, start_byte) = row?;
            if from_id == to_id {
                continue;
            }
            *outgoing_counts.entry(from_id).or_insert(0) += 1;
            *incoming_counts.entry(to_id).or_insert(0) += 1;
            let list = outgoing.entry(from_id).or_default();
            if !list.iter().any(|e| e.to_id == to_id && e.kind == kind) {
                list.push(OutEdge {
                    to_id,
                    kind,
                    start_byte,
                });
            }
        }
    }

    let sinks_by_symbol = detect_symbol_sinks(connection, project_id)?;

    // Score candidate entry roots (UI components, exported actions/controllers, IPC commands, CLI/main).
    let mut candidates: Vec<(i64, i32)> = Vec::new();
    for sym in &syms {
        if !matches!(
            sym.kind.as_str(),
            "function" | "method" | "component" | "command"
        ) {
            continue;
        }
        let out_c = outgoing.get(&sym.id).map(Vec::len).unwrap_or(0);
        if out_c == 0 {
            continue;
        }
        let in_c = incoming_counts.get(&sym.id).copied().unwrap_or(0);
        let mut score: i32 = 0;
        if in_c == 0 {
            score += 35;
        } else if in_c <= 2 {
            score += 12;
        }
        if sym.is_exported {
            score += 15;
        }
        if sym.kind == "component" {
            score += 22;
        } else if sym.kind == "command" {
            score += 18;
        }
        if is_action_entry_name(&sym.name) {
            score += 18;
        }
        score += (out_c.min(8) as i32) * 3;
        candidates.push((sym.id, score));
    }
    candidates.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    let mut raw_flows: Vec<(i32, SystemFlow, HashSet<i64>)> = Vec::new();
    for (root_id, base_score) in candidates.into_iter().take(60) {
        let chain = trace_flow_chain(
            root_id,
            &sym_map,
            &outgoing,
            &incoming_counts,
            &outgoing_counts,
        );
        if chain.len() < 2 {
            continue;
        }
        let mut layers_ordered: Vec<String> = Vec::new();
        let mut sink_set: BTreeSet<String> = BTreeSet::new();
        let mut has_boundary = false;
        let mut member_ids: HashSet<i64> = HashSet::new();

        for step in &chain {
            member_ids.insert(step.symbol_id);
            if step.edge_kind.as_deref() == Some("crosses-boundary") {
                has_boundary = true;
            }
            if !layers_ordered.contains(&step.layer) {
                layers_ordered.push(step.layer.clone());
            }
            if let Some(sinks) = sinks_by_symbol.get(&step.symbol_id) {
                for s in sinks {
                    sink_set.insert(s.clone());
                }
            }
        }

        let Some(entry) = sym_map.get(&root_id) else {
            continue;
        };
        let sinks: Vec<String> = sink_set.into_iter().collect();
        let title = humanize_flow_title(&entry.name, has_boundary);
        let summary = build_flow_summary(&chain, &sinks, has_boundary);
        let richness = base_score
            + (chain.len() as i32) * 14
            + (layers_ordered.len() as i32) * 18
            + if has_boundary { 45 } else { 0 }
            + (sinks.len() as i32) * 10;

        raw_flows.push((
            richness,
            SystemFlow {
                id: format!("flow:{root_id}"),
                title,
                summary,
                entry_symbol_id: root_id,
                has_boundary,
                layers: layers_ordered,
                sinks,
                steps: chain,
            },
            member_ids,
        ));
    }

    // Deduplicate: keep richest flows whose core steps aren't already mostly covered.
    raw_flows.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.title.cmp(&b.1.title)));
    let mut selected: Vec<SystemFlow> = Vec::new();
    let mut covered_sets: Vec<HashSet<i64>> = Vec::new();

    for (_, flow, members) in raw_flows {
        let duplicate = covered_sets.iter().any(|existing| {
            let overlap = members.intersection(existing).count();
            overlap * 100 >= members.len() * 75
        });
        if duplicate {
            continue;
        }
        covered_sets.push(members);
        selected.push(flow);
        if selected.len() >= 18 {
            break;
        }
    }

    Ok(selected)
}

pub fn get_symbol_breakdown(
    connection: &Connection,
    project_id: i64,
    symbol_id: i64,
) -> Result<SymbolBreakdown, AppError> {
    let sym = load_single_symbol(connection, project_id, symbol_id)?;
    let (in_count, out_count) = edge_counts(connection, project_id, symbol_id)?;
    let symbol_step = to_flow_step(&sym, None, in_count, out_count);

    // Load resolved/unresolved outgoing edges from this symbol keyed by start_byte.
    let mut edge_by_byte: HashMap<i64, (Option<i64>, String, Option<String>, String, String)> =
        HashMap::new();
    {
        let mut stmt = connection.prepare(
            "SELECT e.start_byte, e.to_id, COALESCE(s.qualified_name, e.target_label), f.rel_path, e.kind, e.resolution
             FROM edges e
             LEFT JOIN symbols s ON e.to_kind = 'symbol' AND s.id = e.to_id
             LEFT JOIN files f ON f.id = s.file_id
             WHERE e.project_id = ?1 AND e.from_kind = 'symbol' AND e.from_id = ?2
               AND e.kind IN ('calls', 'crosses-boundary')",
        )?;
        let rows = stmt.query_map(params![project_id, symbol_id], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, Option<i64>>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, Option<String>>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, String>(5)?,
            ))
        })?;
        for row in rows {
            let (sb, to_id, target_name, target_path, kind, res) = row?;
            // Prefer crosses-boundary if same byte has both.
            let replace = edge_by_byte
                .get(&sb)
                .map(|(_, _, _, existing_kind, _)| existing_kind != "crosses-boundary")
                .unwrap_or(true);
            if replace {
                edge_by_byte.insert(sb, (to_id, target_name, target_path, kind, res));
            }
        }
    }

    struct RawPiece {
        id: i64,
        kind: String,
        label: String,
        start_byte: i64,
        end_byte: i64,
        start_line: u32,
        end_line: u32,
    }

    let mut raw_pieces = Vec::new();
    {
        let mut stmt = connection.prepare(
            "SELECT id, kind, label, start_byte, end_byte, start_line, end_line
             FROM pieces WHERE symbol_id = ?1 ORDER BY start_byte, (end_byte - start_byte) DESC",
        )?;
        let rows = stmt.query_map([symbol_id], |row| {
            Ok(RawPiece {
                id: row.get(0)?,
                kind: row.get(1)?,
                label: row.get(2)?,
                start_byte: row.get(3)?,
                end_byte: row.get(4)?,
                start_line: row.get::<_, i64>(5)? as u32,
                end_line: row.get::<_, i64>(6)? as u32,
            })
        })?;
        for row in rows {
            raw_pieces.push(row?);
        }
    }

    // Build nested control-flow tree based on byte-span containment, filtering redundant inner return/await noise.
    let mut flat_nodes: Vec<(i64, i64, BreakdownNode)> = Vec::new();
    for piece in raw_pieces {
        let edge_info = edge_by_byte.get(&piece.start_byte);
        let node = BreakdownNode {
            id: piece.id,
            kind: piece.kind,
            label: piece.label,
            start_line: piece.start_line,
            end_line: piece.end_line,
            target_symbol_id: edge_info.and_then(|e| e.0),
            target_name: edge_info.map(|e| e.1.clone()),
            target_path: edge_info.and_then(|e| e.2.clone()),
            edge_kind: edge_info.map(|e| e.3.clone()),
            resolution: edge_info.map(|e| e.4.clone()),
            children: Vec::new(),
        };
        flat_nodes.push((piece.start_byte, piece.end_byte, node));
    }

    let nodes = nest_breakdown_nodes(flat_nodes);
    let callers = load_neighbor_steps(connection, project_id, symbol_id, true)?;
    let callees = load_neighbor_steps(connection, project_id, symbol_id, false)?;

    Ok(SymbolBreakdown {
        symbol: symbol_step,
        signature: sym.signature,
        nodes,
        callers,
        callees,
    })
}

fn nest_breakdown_nodes(items: Vec<(i64, i64, BreakdownNode)>) -> Vec<BreakdownNode> {
    let mut roots: Vec<(i64, i64, BreakdownNode)> = Vec::new();
    for (start, end, node) in items {
        insert_nested(&mut roots, start, end, node);
    }
    roots.into_iter().map(|(_, _, n)| n).collect()
}

fn insert_nested(
    siblings: &mut Vec<(i64, i64, BreakdownNode)>,
    start: i64,
    end: i64,
    node: BreakdownNode,
) {
    if let Some((p_start, p_end, parent)) = siblings.last_mut() {
        if *p_start <= start && end <= *p_end && (*p_start != start || *p_end != end) {
            // Skip redundant plain return nested inside a one-line guard.
            if parent.kind == "guard"
                && node.kind == "return"
                && parent.start_line == node.start_line
            {
                return;
            }
            // Skip redundant `await foo` child directly inside an `ipc-invoke` on the same line.
            if parent.kind == "ipc-invoke" && node.kind == "await" {
                return;
            }
            // Recursively nest into the last child if it contains this span.
            if let Some(last_child) = parent.children.last_mut() {
                if last_child.start_line <= node.start_line
                    && node.end_line <= last_child.end_line
                    && matches!(
                        last_child.kind.as_str(),
                        "branch" | "error-handle" | "guard"
                    )
                {
                    if last_child.kind == "guard"
                        && node.kind == "return"
                        && last_child.start_line == node.start_line
                    {
                        return;
                    }
                    last_child.children.push(node);
                    return;
                }
            }
            parent.children.push(node);
            return;
        }
    }
    siblings.push((start, end, node));
}

fn trace_flow_chain(
    root_id: i64,
    sym_map: &HashMap<i64, &SymMeta>,
    outgoing: &HashMap<i64, Vec<OutEdge>>,
    incoming_counts: &HashMap<i64, usize>,
    outgoing_counts: &HashMap<i64, usize>,
) -> Vec<FlowStep> {
    let mut visited: HashSet<i64> = HashSet::new();
    let mut steps: Vec<FlowStep> = Vec::new();
    let Some(root) = sym_map.get(&root_id) else {
        return steps;
    };
    visited.insert(root_id);
    steps.push(to_flow_step(
        root,
        None,
        incoming_counts.get(&root_id).copied().unwrap_or(0),
        outgoing_counts.get(&root_id).copied().unwrap_or(0),
    ));

    // Greedy layered walk: prioritize cross-boundary hops, then deeper callees across layers.
    let mut frontier = vec![root_id];
    while !frontier.is_empty() && steps.len() < 8 {
        let mut next_frontier = Vec::new();
        for current_id in frontier {
            let Some(edges) = outgoing.get(&current_id) else {
                continue;
            };
            let mut ranked: Vec<(&OutEdge, i32)> = edges
                .iter()
                .filter(|e| !visited.contains(&e.to_id))
                .filter_map(|e| {
                    let target = sym_map.get(&e.to_id)?;
                    let mut priority: i32 = 0;
                    if e.kind == "crosses-boundary" {
                        priority += 100;
                    }
                    let target_out = outgoing.get(&e.to_id).map(Vec::len).unwrap_or(0);
                    if target_out > 0 {
                        priority += 20;
                    }
                    if let Some(cur) = sym_map.get(&current_id) {
                        if cur.layer != target.layer {
                            priority += 30;
                        }
                    }
                    // De-prioritize ultra-generic utilities.
                    let target_in = incoming_counts.get(&e.to_id).copied().unwrap_or(0);
                    if target_in > 12 {
                        priority -= 25;
                    }
                    Some((e, priority))
                })
                .collect();
            ranked.sort_by(|a, b| {
                b.1.cmp(&a.1)
                    .then_with(|| a.0.start_byte.cmp(&b.0.start_byte))
            });
            for (edge, _) in ranked.into_iter().take(2) {
                if steps.len() >= 8 {
                    break;
                }
                if visited.insert(edge.to_id) {
                    if let Some(target) = sym_map.get(&edge.to_id) {
                        steps.push(to_flow_step(
                            target,
                            Some(edge.kind.clone()),
                            incoming_counts.get(&edge.to_id).copied().unwrap_or(0),
                            outgoing_counts.get(&edge.to_id).copied().unwrap_or(0),
                        ));
                        next_frontier.push(edge.to_id);
                    }
                }
            }
        }
        frontier = next_frontier;
    }
    steps
}

pub(crate) fn detect_symbol_sinks(
    connection: &Connection,
    project_id: i64,
) -> Result<HashMap<i64, Vec<String>>, AppError> {
    let mut map: HashMap<i64, BTreeSet<String>> = HashMap::new();
    let mut stmt = connection.prepare(
        "SELECT p.symbol_id, p.kind, p.label, COALESCE(p.target_label, '')
         FROM pieces p JOIN files f ON f.id = p.file_id
         WHERE f.project_id = ?1",
    )?;
    let rows = stmt.query_map([project_id], |row| {
        Ok((
            row.get::<_, i64>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, String>(3)?,
        ))
    })?;
    for row in rows {
        let (sym_id, kind, label, target) = row?;
        let lower = format!("{label} {target}").to_ascii_lowercase();
        let entry = map.entry(sym_id).or_default();
        if kind == "ipc-invoke" {
            entry.insert("IPC".into());
        } else if kind == "state-write" {
            entry.insert("State".into());
        } else if lower.contains("execute")
            || lower.contains("query_row")
            || lower.contains("prepare(")
            || lower.contains("sqlite")
            || lower.contains("sqlx")
            || lower.contains("sqlalchemy")
            || lower.contains("psycopg")
            || lower.contains("prisma")
            || lower.contains("db.query")
            || lower.contains("db.exec")
        {
            entry.insert("Database".into());
        } else if lower.contains("fetch(")
            || lower.contains("axios")
            || lower.contains("reqwest")
            || lower.contains("httpx")
            || lower.contains("requests.")
            || lower.contains("http.get")
            || lower.contains("http.post")
            || lower.contains("http.newrequest")
        {
            entry.insert("HTTP / API".into());
        } else if lower.contains("hidden_command")
            || lower.contains("\"git\"")
            || lower.contains("subprocess")
            || lower.contains("exec.command")
            || lower.contains("command::new")
        {
            entry.insert("OS / Process".into());
        } else if lower.contains("fs::")
            || lower.contains("read_to_string")
            || lower.contains("os.open")
            || lower.contains("os.readfile")
            || lower.contains("pathlib")
        {
            entry.insert("Filesystem".into());
        } else if lower.contains("localstorage") || lower.contains("redis") {
            entry.insert("Cache / Storage".into());
        }
    }
    Ok(map
        .into_iter()
        .map(|(k, v)| (k, v.into_iter().collect()))
        .collect())
}

fn load_symbols(connection: &Connection, project_id: i64) -> Result<Vec<SymMeta>, AppError> {
    let mut stmt = connection.prepare(
        "SELECT s.id, s.file_id, s.name, s.qualified_name, s.kind, s.signature, f.rel_path,
                s.start_line, s.end_line, s.is_exported
         FROM symbols s JOIN files f ON f.id = s.file_id
         WHERE s.project_id = ?1",
    )?;
    let rows = stmt
        .query_map([project_id], map_sym_meta)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

fn load_single_symbol(
    connection: &Connection,
    project_id: i64,
    symbol_id: i64,
) -> Result<SymMeta, AppError> {
    Ok(connection.query_row(
        "SELECT s.id, s.file_id, s.name, s.qualified_name, s.kind, s.signature, f.rel_path,
                s.start_line, s.end_line, s.is_exported
         FROM symbols s JOIN files f ON f.id = s.file_id
         WHERE s.project_id = ?1 AND s.id = ?2",
        params![project_id, symbol_id],
        map_sym_meta,
    )?)
}

fn map_sym_meta(row: &rusqlite::Row<'_>) -> rusqlite::Result<SymMeta> {
    let rel_path: String = row.get(6)?;
    let kind: String = row.get(4)?;
    let layer = infer_layer(&rel_path, &kind).to_owned();
    Ok(SymMeta {
        id: row.get(0)?,
        file_id: row.get(1)?,
        name: row.get(2)?,
        qualified_name: row.get(3)?,
        kind,
        signature: row.get(5)?,
        rel_path,
        start_line: row.get::<_, i64>(7)? as u32,
        end_line: row.get::<_, i64>(8)? as u32,
        is_exported: row.get::<_, i64>(9)? != 0,
        layer,
    })
}

fn edge_counts(
    connection: &Connection,
    project_id: i64,
    symbol_id: i64,
) -> Result<(usize, usize), AppError> {
    let inc: i64 = connection.query_row(
        "SELECT COUNT(*) FROM edges WHERE project_id = ?1 AND to_kind = 'symbol' AND to_id = ?2 AND kind IN ('calls', 'crosses-boundary')",
        params![project_id, symbol_id],
        |row| row.get(0),
    )?;
    let outc: i64 = connection.query_row(
        "SELECT COUNT(*) FROM edges WHERE project_id = ?1 AND from_kind = 'symbol' AND from_id = ?2 AND kind IN ('calls', 'crosses-boundary')",
        params![project_id, symbol_id],
        |row| row.get(0),
    )?;
    Ok((inc as usize, outc as usize))
}

fn load_neighbor_steps(
    connection: &Connection,
    project_id: i64,
    symbol_id: i64,
    incoming: bool,
) -> Result<Vec<FlowStep>, AppError> {
    let sql = if incoming {
        "SELECT DISTINCT s.id, s.file_id, s.name, s.qualified_name, s.kind, s.signature, f.rel_path,
                s.start_line, s.end_line, s.is_exported, e.kind
         FROM edges e
         JOIN symbols s ON e.from_kind = 'symbol' AND s.id = e.from_id
         JOIN files f ON f.id = s.file_id
         WHERE e.project_id = ?1 AND e.to_kind = 'symbol' AND e.to_id = ?2
           AND e.kind IN ('calls', 'crosses-boundary')
         LIMIT 20"
    } else {
        "SELECT DISTINCT s.id, s.file_id, s.name, s.qualified_name, s.kind, s.signature, f.rel_path,
                s.start_line, s.end_line, s.is_exported, e.kind
         FROM edges e
         JOIN symbols s ON e.to_kind = 'symbol' AND s.id = e.to_id
         JOIN files f ON f.id = s.file_id
         WHERE e.project_id = ?1 AND e.from_kind = 'symbol' AND e.from_id = ?2
           AND e.kind IN ('calls', 'crosses-boundary')
         LIMIT 20"
    };
    let mut stmt = connection.prepare(sql)?;
    let rows = stmt.query_map(params![project_id, symbol_id], |row| {
        let meta = map_sym_meta(row)?;
        let edge_kind: String = row.get(10)?;
        Ok((meta, edge_kind))
    })?;
    let mut out = Vec::new();
    for row in rows {
        let (meta, edge_kind) = row?;
        let (inc, outc) = edge_counts(connection, project_id, meta.id)?;
        out.push(to_flow_step(&meta, Some(edge_kind), inc, outc));
    }
    Ok(out)
}

fn to_flow_step(
    meta: &SymMeta,
    edge_kind: Option<String>,
    incoming_count: usize,
    outgoing_count: usize,
) -> FlowStep {
    FlowStep {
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
        incoming_count,
        outgoing_count,
    }
}

pub(crate) fn infer_layer(rel_path: &str, kind: &str) -> &'static str {
    let lower = rel_path.to_ascii_lowercase();
    if kind == "command"
        || lower.contains("/commands/")
        || lower.contains("/routes/")
        || lower.contains("/handlers/")
        || lower.contains("/api/")
        || lower.starts_with("cmd/")
    {
        "API / Entry"
    } else if lower.ends_with(".rs") || lower.ends_with(".go") || lower.ends_with(".py") {
        if lower.contains("/services/")
            || lower.contains("/db")
            || lower.contains("/store")
            || lower.contains("/repo")
            || lower.contains("/index/")
            || lower.contains("/models")
        {
            "Engine / Storage"
        } else {
            "Backend Core"
        }
    } else if lower.contains("/services/") || lower.ends_with("api.ts") {
        "Client Bridge"
    } else if lower.contains("/pages/")
        || lower.contains("/components/")
        || lower.ends_with(".tsx")
        || lower.ends_with(".jsx")
    {
        "UI View"
    } else if lower.contains("/features/")
        || lower.contains("store")
        || lower.contains("controller")
    {
        "Controller / State"
    } else {
        "Domain"
    }
}

fn is_action_entry_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    [
        "open", "load", "select", "sync", "index", "watch", "track", "explain", "switch", "save",
        "search", "handle", "start", "run", "main", "choose", "refresh",
    ]
    .iter()
    .any(|prefix| lower.starts_with(prefix))
}

fn humanize_flow_title(name: &str, has_boundary: bool) -> String {
    let mut words = String::new();
    for (idx, ch) in name.chars().enumerate() {
        if ch == '_' {
            words.push(' ');
        } else if ch.is_uppercase() && idx > 0 {
            words.push(' ');
            words.push(ch.to_ascii_lowercase());
        } else if idx == 0 {
            words.push(ch.to_ascii_uppercase());
        } else {
            words.push(ch);
        }
    }
    if has_boundary {
        format!("{words} (End-to-End)")
    } else {
        words
    }
}

fn build_flow_summary(steps: &[FlowStep], sinks: &[String], has_boundary: bool) -> String {
    let first = steps.first().map(|s| s.layer.as_str()).unwrap_or("Entry");
    let last = steps.last().map(|s| s.layer.as_str()).unwrap_or("Target");
    let mut parts = vec![format!("{first} → {last}")];
    if has_boundary {
        parts.push("crosses IPC boundary".into());
    }
    if !sinks.is_empty() {
        parts.push(format!("touches {}", sinks.join(", ")));
    }
    parts.join(" · ")
}
