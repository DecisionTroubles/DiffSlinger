use serde::{Deserialize, Serialize};

use crate::services::index::types::Neighborhood;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZoneSummary {
    pub path: String,
    pub name: String,
    pub file_count: usize,
    pub symbol_count: usize,
    pub command_count: usize,
    pub exported_count: usize,
    pub has_children: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZoneEdge {
    pub from_zone: String,
    pub to_zone: String,
    pub edge_count: usize,
    pub boundary_count: usize,
    pub kinds: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HotspotSymbol {
    pub symbol_id: i64,
    pub file_id: i64,
    pub name: String,
    pub qualified_name: String,
    pub kind: String,
    pub rel_path: String,
    pub start_line: u32,
    pub incoming_count: usize,
    pub outgoing_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Landscape {
    pub prefix: String,
    pub zones: Vec<ZoneSummary>,
    pub zone_edges: Vec<ZoneEdge>,
    pub entry_points: Vec<HotspotSymbol>,
    pub hotspots: Vec<HotspotSymbol>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileSymbolItem {
    pub id: i64,
    pub file_id: i64,
    pub name: String,
    pub qualified_name: String,
    pub kind: String,
    pub signature: String,
    pub start_line: u32,
    pub end_line: u32,
    pub is_exported: bool,
    pub incoming_count: usize,
    pub outgoing_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TraceResult {
    pub root_symbol_id: i64,
    pub neighborhoods: Vec<Neighborhood>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BoardSummary {
    pub id: i64,
    pub project_id: i64,
    pub name: String,
    pub layout_mode: String,
    pub node_count: usize,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BoardNodeRecord {
    pub symbol_id: i64,
    pub x: f64,
    pub y: f64,
    pub detail_mode: String,
    pub pinned: bool,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BoardPayload {
    pub id: Option<i64>,
    pub project_id: i64,
    pub name: String,
    pub layout_mode: String,
    pub viewport_x: f64,
    pub viewport_y: f64,
    pub viewport_zoom: f64,
    pub nodes: Vec<BoardNodeRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoadedBoard {
    pub board: BoardPayload,
    pub neighborhoods: Vec<Neighborhood>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PatternCard {
    pub occurrence_id: String,
    pub project_id: i64,
    pub project_name: String,
    pub pattern_id: String,
    pub title: String,
    pub technical_name: String,
    pub kind: String,
    pub scale: String,
    pub purpose: String,
    pub consequence: String,
    pub origin: String,
    pub status: String,
    pub user_edited: bool,
    pub participant_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PatternParticipantView {
    pub id: i64,
    pub role: String,
    pub symbol_id: Option<i64>,
    pub rel_path: String,
    pub symbol_name: String,
    pub start_line: u32,
    pub excerpt: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PatternDetail {
    pub card: PatternCard,
    pub definition: String,
    pub problem: String,
    pub mechanism: String,
    pub consequence: String,
    pub tradeoff: Option<String>,
    pub participants: Vec<PatternParticipantView>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PatternEditRequest {
    pub occurrence_id: String,
    pub title: String,
    pub problem: String,
    pub mechanism: String,
    pub consequence: String,
    pub tradeoff: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FlowStep {
    pub symbol_id: i64,
    pub file_id: i64,
    pub name: String,
    pub qualified_name: String,
    pub kind: String,
    pub rel_path: String,
    pub start_line: u32,
    pub end_line: u32,
    pub layer: String,
    pub edge_kind: Option<String>,
    pub incoming_count: usize,
    pub outgoing_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemFlow {
    pub id: String,
    pub title: String,
    pub summary: String,
    pub entry_symbol_id: i64,
    pub has_boundary: bool,
    pub layers: Vec<String>,
    pub sinks: Vec<String>,
    pub steps: Vec<FlowStep>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BreakdownNode {
    pub id: i64,
    pub kind: String,
    pub label: String,
    pub start_line: u32,
    pub end_line: u32,
    pub target_symbol_id: Option<i64>,
    pub target_name: Option<String>,
    pub target_path: Option<String>,
    pub edge_kind: Option<String>,
    pub resolution: Option<String>,
    pub children: Vec<BreakdownNode>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SymbolBreakdown {
    pub symbol: FlowStep,
    pub signature: String,
    pub nodes: Vec<BreakdownNode>,
    pub callers: Vec<FlowStep>,
    pub callees: Vec<FlowStep>,
}
