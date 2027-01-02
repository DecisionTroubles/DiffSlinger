use serde::{Deserialize, Serialize};

use crate::services::index::types::{ClusterEntry, Neighborhood};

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

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InlineCallSite {
    pub line: u32,
    pub start_byte: usize,
    pub target_label: String,
    pub target_symbol_id: i64,
    pub target_name: String,
    pub target_qualified_name: String,
    pub target_path: String,
    pub target_layer: String,
    pub target_kind: String,
    pub edge_kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkeletonStep {
    pub kind: String,
    pub label: String,
    pub start_line: u32,
    pub end_line: u32,
    pub target_symbol_id: Option<i64>,
    pub target_name: Option<String>,
    pub target_path: Option<String>,
    pub edge_kind: Option<String>,
    pub sink: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReadingMark {
    pub symbol_id: i64,
    pub qualified_name: String,
    pub kind: String,
    pub understood: bool,
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParamDetail {
    pub name: String,
    pub type_text: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MethodStep {
    pub kind: String,
    pub verb: String,
    pub summary: String,
    pub line: u32,
    pub target_symbol_id: Option<i64>,
    pub target_path: Option<String>,
    pub edge_kind: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MethodDetails {
    pub doc_comment: Option<String>,
    pub summary: String,
    pub is_async: bool,
    pub is_fallible: bool,
    pub is_exported: bool,
    pub line_count: u32,
    pub guard_count: usize,
    pub branch_count: usize,
    pub params: Vec<ParamDetail>,
    pub return_type: Option<String>,
    pub referenced_types: Vec<ModuleKeySymbol>,
    pub steps: Vec<MethodStep>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SymbolReaderData {
    pub symbol: FlowStep,
    pub signature: String,
    pub inline_calls: Vec<InlineCallSite>,
    pub skeleton: Vec<SkeletonStep>,
    pub signal_lines: Vec<u32>,
    pub callers: Vec<FlowStep>,
    pub callees: Vec<FlowStep>,
    pub sinks: Vec<String>,
    pub understood: bool,
    pub note: String,
    pub details: MethodDetails,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AtlasZone {
    pub path: String,
    pub name: String,
    pub file_count: usize,
    pub symbol_count: usize,
    pub command_count: usize,
    pub exported_count: usize,
    pub understood_count: usize,
    pub has_children: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SinkSummary {
    pub name: String,
    pub symbol_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectAtlas {
    pub prefix: String,
    pub zones: Vec<AtlasZone>,
    pub zone_edges: Vec<ZoneEdge>,
    pub files: Vec<ClusterEntry>,
    pub entry_points: Vec<HotspotSymbol>,
    pub core_types: Vec<HotspotSymbol>,
    pub sinks: Vec<SinkSummary>,
    pub total_readable_symbols: usize,
    pub understood_symbols: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReachabilityPath {
    pub steps: Vec<FlowStep>,
    pub has_boundary: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PathfinderResult {
    pub from_label: String,
    pub to_label: String,
    pub paths: Vec<ReachabilityPath>,
    pub nodes_visited: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModuleLink {
    pub path: String,
    pub label: String,
    pub edge_count: usize,
    pub boundary_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModuleKeySymbol {
    pub symbol_id: i64,
    pub file_id: i64,
    pub name: String,
    pub kind: String,
    pub rel_path: String,
    pub start_line: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BlueprintModule {
    pub path: String,
    pub label: String,
    pub layer: String,
    pub kind: String,
    pub description: Option<String>,
    pub tier: usize,
    pub file_count: usize,
    pub symbol_count: usize,
    pub command_count: usize,
    pub understood_count: usize,
    pub note_count: usize,
    pub sinks: Vec<String>,
    pub key_symbols: Vec<ModuleKeySymbol>,
    pub key_types: Vec<ModuleKeySymbol>,
    pub incoming: Vec<ModuleLink>,
    pub outgoing: Vec<ModuleLink>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectBlueprint {
    pub project_name: String,
    pub is_workspace: bool,
    pub languages: Vec<String>,
    pub file_count: usize,
    pub symbol_count: usize,
    pub total_readable_symbols: usize,
    pub understood_symbols: usize,
    pub modules: Vec<BlueprintModule>,
    pub core_types: Vec<HotspotSymbol>,
    pub sinks: Vec<SinkSummary>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct XRayCallRef {
    pub symbol_id: i64,
    pub name: String,
    pub rel_path: String,
    pub edge_kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct XRaySymbol {
    pub id: i64,
    pub file_id: i64,
    pub name: String,
    pub qualified_name: String,
    pub kind: String,
    pub signature: String,
    pub doc_excerpt: Option<String>,
    pub param_summary: String,
    pub return_type: Option<String>,
    pub line_count: u32,
    pub is_async: bool,
    pub start_line: u32,
    pub end_line: u32,
    pub is_exported: bool,
    pub understood: bool,
    pub incoming_count: usize,
    pub outgoing_count: usize,
    pub calls: Vec<XRayCallRef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct XRayFile {
    pub file_id: i64,
    pub rel_path: String,
    pub name: String,
    pub language: String,
    pub types: Vec<XRaySymbol>,
    pub functions: Vec<XRaySymbol>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubmoduleSummary {
    pub path: String,
    pub label: String,
    pub file_count: usize,
    pub symbol_count: usize,
    pub key_symbols: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModuleXRay {
    pub path: String,
    pub label: String,
    pub layer: String,
    pub description: Option<String>,
    pub file_count: usize,
    pub symbol_count: usize,
    pub sinks: Vec<String>,
    pub incoming: Vec<ModuleLink>,
    pub outgoing: Vec<ModuleLink>,
    pub submodules: Vec<SubmoduleSummary>,
    pub files: Vec<XRayFile>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CodeNote {
    pub id: i64,
    pub project_id: i64,
    pub anchor_kind: String,
    pub module_path: Option<String>,
    pub rel_path: Option<String>,
    pub file_id: Option<i64>,
    pub symbol_id: Option<i64>,
    pub symbol_qualified_name: Option<String>,
    pub symbol_kind: Option<String>,
    pub start_line: Option<u32>,
    pub end_line: Option<u32>,
    pub kind: String,
    pub body: String,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateCodeNoteRequest {
    pub project_id: i64,
    pub anchor_kind: String,
    pub module_path: Option<String>,
    pub rel_path: Option<String>,
    pub symbol_id: Option<i64>,
    pub start_line: Option<u32>,
    pub end_line: Option<u32>,
    pub kind: String,
    pub body: String,
}
