use serde::{Deserialize, Serialize};

pub const PARSER_VERSION: i64 = 2;
pub const MAX_PARSED_FILE_BYTES: u64 = 1_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Language {
    TypeScript,
    Tsx,
    JavaScript,
    Rust,
    Python,
    Go,
}

impl Language {
    pub fn from_path(rel_path: &str) -> Option<Self> {
        let lower = rel_path.to_ascii_lowercase();
        if lower.ends_with(".tsx") {
            Some(Self::Tsx)
        } else if lower.ends_with(".ts") || lower.ends_with(".mts") || lower.ends_with(".cts") {
            Some(Self::TypeScript)
        } else if lower.ends_with(".jsx")
            || lower.ends_with(".js")
            || lower.ends_with(".mjs")
            || lower.ends_with(".cjs")
        {
            Some(Self::JavaScript)
        } else if lower.ends_with(".rs") {
            Some(Self::Rust)
        } else if lower.ends_with(".py") {
            Some(Self::Python)
        } else if lower.ends_with(".go") {
            Some(Self::Go)
        } else {
            None
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::TypeScript => "typescript",
            Self::Tsx => "tsx",
            Self::JavaScript => "javascript",
            Self::Rust => "rust",
            Self::Python => "python",
            Self::Go => "go",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SymbolKind {
    Function,
    Method,
    Component,
    Struct,
    Enum,
    Trait,
    Class,
    Interface,
    Type,
    Const,
    Module,
    Command,
}

impl SymbolKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Function => "function",
            Self::Method => "method",
            Self::Component => "component",
            Self::Struct => "struct",
            Self::Enum => "enum",
            Self::Trait => "trait",
            Self::Class => "class",
            Self::Interface => "interface",
            Self::Type => "type",
            Self::Const => "const",
            Self::Module => "module",
            Self::Command => "command",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PieceKind {
    Call,
    IpcInvoke,
    Guard,
    Await,
    Branch,
    Return,
    StateWrite,
    ErrorHandle,
}

impl PieceKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Call => "call",
            Self::IpcInvoke => "ipc-invoke",
            Self::Guard => "guard",
            Self::Await => "await",
            Self::Branch => "branch",
            Self::Return => "return",
            Self::StateWrite => "state-write",
            Self::ErrorHandle => "error-handle",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum EdgeKind {
    Defines,
    Imports,
    Calls,
    CrossesBoundary,
    Implements,
}

impl EdgeKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Defines => "defines",
            Self::Imports => "imports",
            Self::Calls => "calls",
            Self::CrossesBoundary => "crosses-boundary",
            Self::Implements => "implements",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Resolution {
    Resolved,
    Ambiguous,
    External,
    Unresolved,
}

impl Resolution {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Resolved => "resolved",
            Self::Ambiguous => "ambiguous",
            Self::External => "external",
            Self::Unresolved => "unresolved",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum NodeKind {
    File,
    Symbol,
    Piece,
    External,
}

impl NodeKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::File => "file",
            Self::Symbol => "symbol",
            Self::Piece => "piece",
            Self::External => "external",
        }
    }
}

#[derive(Debug, Clone)]
pub struct ParsedFile {
    pub symbols: Vec<ParsedSymbol>,
    pub pieces: Vec<ParsedPiece>,
    pub imports: Vec<ParsedImport>,
    pub implements: Vec<ParsedImplements>,
}

#[derive(Debug, Clone)]
pub struct ParsedSymbol {
    pub temp_id: usize,
    pub parent_temp_id: Option<usize>,
    pub kind: SymbolKind,
    pub name: String,
    pub qualified_name: String,
    pub signature: String,
    pub start_byte: usize,
    pub end_byte: usize,
    pub start_line: u32,
    pub end_line: u32,
    pub is_exported: bool,
    pub body_hash: String,
}

#[derive(Debug, Clone)]
pub struct ParsedPiece {
    pub symbol_temp_id: usize,
    pub kind: PieceKind,
    pub label: String,
    pub target_label: Option<String>,
    pub start_byte: usize,
    pub end_byte: usize,
    pub start_line: u32,
    pub end_line: u32,
}

#[derive(Debug, Clone)]
pub struct ParsedImport {
    pub raw_source: String,
    pub local_name: String,
    pub imported_name: String,
    pub start_byte: usize,
    pub start_line: u32,
}

#[derive(Debug, Clone)]
pub struct ParsedImplements {
    pub type_temp_id: Option<usize>,
    pub trait_name: String,
    pub start_byte: usize,
    pub start_line: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectSummary {
    pub id: i64,
    pub root_path: String,
    pub name: String,
    pub is_git: bool,
    pub file_count: usize,
    pub symbol_count: usize,
    pub edge_count: usize,
    pub last_indexed_at: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IndexStats {
    pub project_id: i64,
    pub files_scanned: usize,
    pub files_parsed: usize,
    pub files_skipped_unchanged: usize,
    pub files_removed: usize,
    pub symbols_total: usize,
    pub edges_total: usize,
    pub unresolved_edges: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClusterEntry {
    pub path: String,
    pub name: String,
    pub is_dir: bool,
    pub file_id: Option<i64>,
    pub file_count: usize,
    pub symbol_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchHit {
    pub symbol_id: i64,
    pub file_id: i64,
    pub name: String,
    pub qualified_name: String,
    pub kind: String,
    pub rel_path: String,
    pub start_line: u32,
    pub signature: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SymbolSummary {
    pub id: i64,
    pub file_id: i64,
    pub rel_path: String,
    pub kind: String,
    pub name: String,
    pub qualified_name: String,
    pub signature: String,
    pub start_byte: usize,
    pub end_byte: usize,
    pub start_line: u32,
    pub end_line: u32,
    pub is_exported: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PieceSummary {
    pub id: i64,
    pub kind: String,
    pub label: String,
    pub target_label: Option<String>,
    pub order_index: usize,
    pub start_byte: usize,
    pub end_byte: usize,
    pub start_line: u32,
    pub end_line: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EdgeView {
    pub id: i64,
    pub kind: String,
    pub resolution: String,
    pub target_label: String,
    pub peer_kind: String,
    pub peer_id: Option<i64>,
    pub peer_name: String,
    pub peer_path: Option<String>,
    pub peer_symbol_kind: Option<String>,
    pub start_byte: usize,
    pub start_line: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Neighborhood {
    pub focus_kind: String,
    pub focus_id: i64,
    pub focus_symbol: Option<SymbolSummary>,
    pub focus_file_path: String,
    pub pieces: Vec<PieceSummary>,
    pub incoming: Vec<EdgeView>,
    pub incoming_total: usize,
    pub outgoing: Vec<EdgeView>,
    pub outgoing_total: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CodeSpan {
    pub rel_path: String,
    pub language: String,
    pub start_line: u32,
    pub end_line: u32,
    pub highlight_start_line: u32,
    pub highlight_end_line: u32,
    pub content: String,
}
