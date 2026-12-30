use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};

use rusqlite::{Connection, params};

use crate::error::AppError;
use crate::services::index::queries;
use crate::services::index::types_view::{
    FileSymbolItem, HotspotSymbol, Landscape, TraceResult, ZoneEdge, ZoneSummary,
};

pub fn get_landscape(
    connection: &Connection,
    project_id: i64,
    prefix: &str,
) -> Result<Landscape, AppError> {
    let clean_prefix = prefix.trim_matches('/');
    let mut file_to_zone: HashMap<i64, String> = HashMap::new();
    let mut zones_map: BTreeMap<String, ZoneAcc> = BTreeMap::new();

    {
        let mut stmt = connection.prepare(
            "SELECT f.id, f.rel_path,
                    (SELECT COUNT(*) FROM symbols s WHERE s.file_id = f.id),
                    (SELECT COUNT(*) FROM symbols s WHERE s.file_id = f.id AND s.kind = 'command'),
                    (SELECT COUNT(*) FROM symbols s WHERE s.file_id = f.id AND s.is_exported = 1)
             FROM files f WHERE f.project_id = ?1",
        )?;
        let rows = stmt.query_map([project_id], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, i64>(2)? as usize,
                row.get::<_, i64>(3)? as usize,
                row.get::<_, i64>(4)? as usize,
            ))
        })?;
        for row in rows {
            let (file_id, rel_path, symbols, commands, exported) = row?;
            let Some((zone_path, zone_name, has_child)) = zone_key(&rel_path, clean_prefix) else {
                continue;
            };
            file_to_zone.insert(file_id, zone_path.clone());
            let entry = zones_map
                .entry(zone_path)
                .or_insert_with(|| ZoneAcc::new(zone_name));
            entry.file_count += 1;
            entry.symbol_count += symbols;
            entry.command_count += commands;
            entry.exported_count += exported;
            entry.has_children |= has_child;
        }
    }

    let zone_edges = bundle_zone_edges(connection, project_id, &file_to_zone)?;
    let entry_points = load_entry_points(connection, project_id, clean_prefix)?;
    let hotspots = load_hotspots(connection, project_id, clean_prefix)?;

    let mut zones: Vec<ZoneSummary> = zones_map
        .into_iter()
        .map(|(path, acc)| ZoneSummary {
            path,
            name: acc.name,
            file_count: acc.file_count,
            symbol_count: acc.symbol_count,
            command_count: acc.command_count,
            exported_count: acc.exported_count,
            has_children: acc.has_children,
        })
        .collect();
    zones.sort_by(|a, b| {
        b.symbol_count
            .cmp(&a.symbol_count)
            .then_with(|| a.path.cmp(&b.path))
    });

    Ok(Landscape {
        prefix: clean_prefix.to_owned(),
        zones,
        zone_edges,
        entry_points,
        hotspots,
    })
}

pub fn list_file_symbols(
    connection: &Connection,
    project_id: i64,
    file_id: i64,
) -> Result<Vec<FileSymbolItem>, AppError> {
    let mut stmt = connection.prepare(
        "SELECT s.id, s.file_id, s.name, s.qualified_name, s.kind, s.signature,
                s.start_line, s.end_line, s.is_exported,
                (SELECT COUNT(*) FROM edges e WHERE e.project_id = s.project_id AND e.to_kind = 'symbol' AND e.to_id = s.id AND e.kind != 'defines'),
                (SELECT COUNT(*) FROM edges e WHERE e.project_id = s.project_id AND e.from_kind = 'symbol' AND e.from_id = s.id)
         FROM symbols s
         WHERE s.project_id = ?1 AND s.file_id = ?2
         ORDER BY s.start_line",
    )?;
    let rows = stmt
        .query_map(params![project_id, file_id], |row| {
            Ok(FileSymbolItem {
                id: row.get(0)?,
                file_id: row.get(1)?,
                name: row.get(2)?,
                qualified_name: row.get(3)?,
                kind: row.get(4)?,
                signature: row.get(5)?,
                start_line: row.get::<_, i64>(6)? as u32,
                end_line: row.get::<_, i64>(7)? as u32,
                is_exported: row.get::<_, i64>(8)? != 0,
                incoming_count: row.get::<_, i64>(9)? as usize,
                outgoing_count: row.get::<_, i64>(10)? as usize,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn expand_trace(
    connection: &Connection,
    project_id: i64,
    root_symbol_id: i64,
    direction: &str,
    max_depth: usize,
    max_nodes: usize,
) -> Result<TraceResult, AppError> {
    let depth_cap = max_depth.clamp(1, 3);
    let node_cap = max_nodes.clamp(1, 14);
    let mut visited: HashSet<i64> = HashSet::new();
    let mut order: Vec<i64> = Vec::new();
    let mut queue: VecDeque<(i64, usize)> = VecDeque::new();
    visited.insert(root_symbol_id);
    queue.push_back((root_symbol_id, 0));

    let mut neighborhoods = Vec::new();
    while let Some((sym_id, depth)) = queue.pop_front() {
        let hood = queries::get_neighborhood(connection, project_id, "symbol", sym_id, 25)?;
        if depth < depth_cap && order.len() < node_cap {
            if direction == "outgoing" || direction == "both" {
                for edge in &hood.outgoing {
                    if order.len() + queue.len() >= node_cap {
                        break;
                    }
                    if edge.peer_kind == "symbol"
                        && matches!(edge.kind.as_str(), "calls" | "crosses-boundary")
                    {
                        if let Some(target_id) = edge.peer_id {
                            if visited.insert(target_id) {
                                queue.push_back((target_id, depth + 1));
                            }
                        }
                    }
                }
            }
            if direction == "incoming" || direction == "both" {
                for edge in &hood.incoming {
                    if order.len() + queue.len() >= node_cap {
                        break;
                    }
                    if edge.peer_kind == "symbol"
                        && matches!(edge.kind.as_str(), "calls" | "crosses-boundary")
                    {
                        if let Some(source_id) = edge.peer_id {
                            if visited.insert(source_id) {
                                queue.push_back((source_id, depth + 1));
                            }
                        }
                    }
                }
            }
        }
        order.push(sym_id);
        neighborhoods.push(hood);
        if order.len() >= node_cap {
            break;
        }
    }

    Ok(TraceResult {
        root_symbol_id,
        neighborhoods,
    })
}

struct ZoneAcc {
    name: String,
    file_count: usize,
    symbol_count: usize,
    command_count: usize,
    exported_count: usize,
    has_children: bool,
}

impl ZoneAcc {
    fn new(name: String) -> Self {
        Self {
            name,
            file_count: 0,
            symbol_count: 0,
            command_count: 0,
            exported_count: 0,
            has_children: false,
        }
    }
}

fn zone_key(rel_path: &str, prefix: &str) -> Option<(String, String, bool)> {
    let remainder = if prefix.is_empty() {
        rel_path
    } else {
        rel_path.strip_prefix(prefix)?.strip_prefix('/')?
    };
    let parts: Vec<&str> = remainder.split('/').collect();
    if parts.len() <= 1 {
        let name = if prefix.is_empty() {
            "(root)".to_owned()
        } else {
            remainder.to_owned()
        };
        let path = if prefix.is_empty() {
            "(root)".to_owned()
        } else {
            rel_path.to_owned()
        };
        return Some((path, name, false));
    }
    // At root level, group two segments deep when top dir is `src` or `src-tauri/src`.
    let take = if prefix.is_empty() {
        if parts[0] == "src-tauri" && parts.len() >= 3 && parts[1] == "src" {
            if parts.len() >= 4 { 3 } else { 2 }
        } else if parts[0] == "src" && parts.len() >= 3 {
            2
        } else {
            1
        }
    } else {
        1
    };
    let seg = parts[..take].join("/");
    let path = if prefix.is_empty() {
        seg.clone()
    } else {
        format!("{prefix}/{seg}")
    };
    let has_child = parts.len() > take + 1;
    Some((path, seg, has_child))
}

fn bundle_zone_edges(
    connection: &Connection,
    project_id: i64,
    file_to_zone: &HashMap<i64, String>,
) -> Result<Vec<ZoneEdge>, AppError> {
    let mut stmt = connection.prepare(
        "SELECT e.file_id, COALESCE(ts.file_id, e.to_id), e.kind
         FROM edges e
         LEFT JOIN symbols ts ON e.to_kind = 'symbol' AND ts.id = e.to_id
         WHERE e.project_id = ?1
           AND e.kind IN ('calls', 'imports', 'crosses-boundary')
           AND e.to_id IS NOT NULL",
    )?;
    let mut bundles: BTreeMap<(String, String), (usize, usize, BTreeSet<String>)> = BTreeMap::new();
    let rows = stmt.query_map([project_id], |row| {
        Ok((
            row.get::<_, i64>(0)?,
            row.get::<_, i64>(1)?,
            row.get::<_, String>(2)?,
        ))
    })?;
    for row in rows {
        let (from_file, to_file, kind) = row?;
        let (Some(from_zone), Some(to_zone)) =
            (file_to_zone.get(&from_file), file_to_zone.get(&to_file))
        else {
            continue;
        };
        if from_zone == to_zone {
            continue;
        }
        let entry = bundles
            .entry((from_zone.clone(), to_zone.clone()))
            .or_insert_with(|| (0, 0, BTreeSet::new()));
        entry.0 += 1;
        if kind == "crosses-boundary" {
            entry.1 += 1;
        }
        entry.2.insert(kind);
    }

    let mut edges: Vec<ZoneEdge> = bundles
        .into_iter()
        .map(
            |((from_zone, to_zone), (edge_count, boundary_count, kinds))| ZoneEdge {
                from_zone,
                to_zone,
                edge_count,
                boundary_count,
                kinds: kinds.into_iter().collect(),
            },
        )
        .collect();
    edges.sort_by(|a, b| {
        b.boundary_count
            .cmp(&a.boundary_count)
            .then_with(|| b.edge_count.cmp(&a.edge_count))
    });
    edges.truncate(60);
    Ok(edges)
}

fn load_entry_points(
    connection: &Connection,
    project_id: i64,
    prefix: &str,
) -> Result<Vec<HotspotSymbol>, AppError> {
    let like = if prefix.is_empty() {
        "%".to_owned()
    } else {
        format!("{prefix}/%")
    };
    let mut stmt = connection.prepare(
        "SELECT s.id, s.file_id, s.name, s.qualified_name, s.kind, f.rel_path, s.start_line,
                (SELECT COUNT(*) FROM edges e WHERE e.project_id = s.project_id AND e.to_kind = 'symbol' AND e.to_id = s.id AND e.kind != 'defines') AS inc,
                (SELECT COUNT(*) FROM edges e WHERE e.project_id = s.project_id AND e.from_kind = 'symbol' AND e.from_id = s.id) AS outc
         FROM symbols s JOIN files f ON f.id = s.file_id
         WHERE s.project_id = ?1 AND f.rel_path LIKE ?2
           AND (s.kind = 'command' OR (s.kind = 'component' AND s.is_exported = 1) OR (s.kind = 'function' AND s.is_exported = 1))
         ORDER BY (s.kind = 'command') DESC, (s.kind = 'component') DESC, outc DESC, s.name
         LIMIT 16",
    )?;
    let rows = stmt
        .query_map(params![project_id, like], map_hotspot)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

fn load_hotspots(
    connection: &Connection,
    project_id: i64,
    prefix: &str,
) -> Result<Vec<HotspotSymbol>, AppError> {
    let like = if prefix.is_empty() {
        "%".to_owned()
    } else {
        format!("{prefix}/%")
    };
    let mut stmt = connection.prepare(
        "SELECT s.id, s.file_id, s.name, s.qualified_name, s.kind, f.rel_path, s.start_line,
                (SELECT COUNT(*) FROM edges e WHERE e.project_id = s.project_id AND e.to_kind = 'symbol' AND e.to_id = s.id AND e.kind != 'defines') AS inc,
                (SELECT COUNT(*) FROM edges e WHERE e.project_id = s.project_id AND e.from_kind = 'symbol' AND e.from_id = s.id) AS outc
         FROM symbols s JOIN files f ON f.id = s.file_id
         WHERE s.project_id = ?1 AND f.rel_path LIKE ?2
           AND s.kind IN ('function', 'method', 'component', 'command')
         ORDER BY (inc + outc) DESC, inc DESC, s.name
         LIMIT 12",
    )?;
    let rows = stmt
        .query_map(params![project_id, like], map_hotspot)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

fn map_hotspot(row: &rusqlite::Row<'_>) -> rusqlite::Result<HotspotSymbol> {
    Ok(HotspotSymbol {
        symbol_id: row.get(0)?,
        file_id: row.get(1)?,
        name: row.get(2)?,
        qualified_name: row.get(3)?,
        kind: row.get(4)?,
        rel_path: row.get(5)?,
        start_line: row.get::<_, i64>(6)? as u32,
        incoming_count: row.get::<_, i64>(7)? as usize,
        outgoing_count: row.get::<_, i64>(8)? as usize,
    })
}
