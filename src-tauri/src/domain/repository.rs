use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SourceKind {
    AgentStep,
    Commit,
    PullRequest,
    WorkingTree,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RepositoryRequest {
    pub repository_path: String,
    pub source_kind: SourceKind,
    pub base: Option<String>,
    pub head: Option<String>,
    pub context_lines: Option<u8>,
    #[serde(default)]
    pub full_file: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileDiffRequest {
    #[serde(flatten)]
    pub repository: RepositoryRequest,
    pub file_path: String,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum FileStatus {
    Added,
    Modified,
    Deleted,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ChangedFile {
    pub id: String,
    pub path: String,
    pub additions: u64,
    pub deletions: u64,
    pub viewed: bool,
    pub status: FileStatus,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CommitSummary {
    pub hash: String,
    pub short_hash: String,
    pub subject: String,
    pub body: String,
    pub author: String,
    pub authored_date: String,
    pub refs: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BranchSummary {
    pub name: String,
    pub commit_hash: String,
    pub subject: String,
    pub is_current: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct GitWorkspaceSummary {
    pub current_branch: String,
    pub head_hash: String,
    pub upstream: Option<String>,
    pub upstream_head_hash: Option<String>,
    pub ahead: u64,
    pub behind: u64,
    pub local_branches: Vec<BranchSummary>,
    pub remote_branches: Vec<BranchSummary>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct StepSummary {
    pub id: String,
    pub sequence: u64,
    pub base: String,
    pub head: String,
    pub created_at: u64,
    pub files_changed: usize,
    pub additions: u64,
    pub deletions: u64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileDiffPayload {
    pub preview_kind: PreviewKind,
    pub diff: String,
    pub old_content: Option<String>,
    pub new_content: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum PreviewKind {
    Patch,
    Binary,
    UnsupportedEncoding,
    TooLarge,
    EncodingChange,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NeovimRequest {
    pub repository_path: String,
    pub file_path: String,
    pub line: u32,
    pub command: String,
    pub server_address: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExplainRequest {
    pub repository_path: String,
    pub prompt: String,
    pub command: String,
    pub model: Option<String>,
}
