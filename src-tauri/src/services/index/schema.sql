CREATE TABLE projects (
    id INTEGER PRIMARY KEY,
    root_path TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL,
    is_git INTEGER NOT NULL,
    last_indexed_at INTEGER
);

CREATE TABLE files (
    id INTEGER PRIMARY KEY,
    project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    rel_path TEXT NOT NULL,
    language TEXT NOT NULL,
    digest TEXT NOT NULL,
    size_bytes INTEGER NOT NULL,
    mtime_ms INTEGER NOT NULL,
    parse_status TEXT NOT NULL,
    parser_version INTEGER NOT NULL,
    UNIQUE (project_id, rel_path)
);

CREATE TABLE symbols (
    id INTEGER PRIMARY KEY,
    project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    file_id INTEGER NOT NULL REFERENCES files(id) ON DELETE CASCADE,
    parent_symbol_id INTEGER REFERENCES symbols(id) ON DELETE CASCADE,
    kind TEXT NOT NULL,
    name TEXT NOT NULL,
    qualified_name TEXT NOT NULL,
    signature TEXT NOT NULL,
    start_byte INTEGER NOT NULL,
    end_byte INTEGER NOT NULL,
    start_line INTEGER NOT NULL,
    end_line INTEGER NOT NULL,
    is_exported INTEGER NOT NULL,
    body_hash TEXT NOT NULL
);

CREATE TABLE pieces (
    id INTEGER PRIMARY KEY,
    symbol_id INTEGER NOT NULL REFERENCES symbols(id) ON DELETE CASCADE,
    file_id INTEGER NOT NULL REFERENCES files(id) ON DELETE CASCADE,
    kind TEXT NOT NULL,
    label TEXT NOT NULL,
    target_label TEXT,
    order_index INTEGER NOT NULL,
    start_byte INTEGER NOT NULL,
    end_byte INTEGER NOT NULL,
    start_line INTEGER NOT NULL,
    end_line INTEGER NOT NULL
);

CREATE TABLE imports (
    id INTEGER PRIMARY KEY,
    project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    file_id INTEGER NOT NULL REFERENCES files(id) ON DELETE CASCADE,
    raw_source TEXT NOT NULL,
    local_name TEXT NOT NULL,
    imported_name TEXT NOT NULL,
    start_byte INTEGER NOT NULL,
    start_line INTEGER NOT NULL
);

CREATE TABLE edges (
    id INTEGER PRIMARY KEY,
    project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    from_kind TEXT NOT NULL,
    from_id INTEGER NOT NULL,
    to_kind TEXT NOT NULL,
    to_id INTEGER,
    target_label TEXT NOT NULL,
    kind TEXT NOT NULL,
    resolution TEXT NOT NULL,
    file_id INTEGER NOT NULL REFERENCES files(id) ON DELETE CASCADE,
    start_byte INTEGER NOT NULL,
    start_line INTEGER NOT NULL
);

CREATE TABLE boards (
    id INTEGER PRIMARY KEY,
    project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    layout_mode TEXT NOT NULL DEFAULT 'free',
    viewport_x REAL NOT NULL DEFAULT 0,
    viewport_y REAL NOT NULL DEFAULT 0,
    viewport_zoom REAL NOT NULL DEFAULT 1.0,
    updated_at INTEGER NOT NULL
);

CREATE TABLE board_nodes (
    board_id INTEGER NOT NULL REFERENCES boards(id) ON DELETE CASCADE,
    symbol_id INTEGER NOT NULL REFERENCES symbols(id) ON DELETE CASCADE,
    x REAL NOT NULL,
    y REAL NOT NULL,
    detail_mode TEXT NOT NULL DEFAULT 'pieces',
    pinned INTEGER NOT NULL DEFAULT 0,
    note TEXT,
    PRIMARY KEY (board_id, symbol_id)
);

CREATE TABLE patterns (
    id TEXT PRIMARY KEY,
    plain_title TEXT NOT NULL,
    technical_name TEXT NOT NULL,
    definition TEXT NOT NULL,
    kind TEXT NOT NULL,
    purpose TEXT NOT NULL
);

CREATE TABLE pattern_occurrences (
    id TEXT PRIMARY KEY,
    project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    pattern_id TEXT NOT NULL REFERENCES patterns(id) ON DELETE CASCADE,
    title TEXT NOT NULL,
    scale TEXT NOT NULL,
    problem TEXT NOT NULL,
    mechanism TEXT NOT NULL,
    consequence TEXT NOT NULL,
    tradeoff TEXT,
    origin TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'active',
    user_edited INTEGER NOT NULL DEFAULT 0,
    updated_at INTEGER NOT NULL
);

CREATE TABLE pattern_participants (
    id INTEGER PRIMARY KEY,
    occurrence_id TEXT NOT NULL REFERENCES pattern_occurrences(id) ON DELETE CASCADE,
    role TEXT NOT NULL,
    symbol_id INTEGER REFERENCES symbols(id) ON DELETE SET NULL,
    rel_path TEXT NOT NULL,
    symbol_name TEXT NOT NULL,
    start_line INTEGER NOT NULL,
    excerpt TEXT NOT NULL
);

CREATE TABLE reading_marks (
    project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    qualified_name TEXT NOT NULL,
    symbol_kind TEXT NOT NULL,
    understood INTEGER NOT NULL DEFAULT 0,
    note TEXT NOT NULL DEFAULT '',
    updated_at INTEGER NOT NULL,
    PRIMARY KEY (project_id, qualified_name, symbol_kind)
);

CREATE TABLE code_notes (
    id INTEGER PRIMARY KEY,
    project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    anchor_kind TEXT NOT NULL,
    module_path TEXT,
    rel_path TEXT,
    symbol_qualified_name TEXT,
    symbol_kind TEXT,
    start_line INTEGER,
    end_line INTEGER,
    kind TEXT NOT NULL DEFAULT 'insight',
    body TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);

CREATE INDEX code_notes_project ON code_notes(project_id, updated_at DESC);

CREATE INDEX files_project ON files(project_id);
CREATE INDEX symbols_file ON symbols(file_id);
CREATE INDEX symbols_project_name ON symbols(project_id, name);
CREATE INDEX symbols_parent ON symbols(parent_symbol_id);
CREATE INDEX pieces_symbol ON pieces(symbol_id, order_index);
CREATE INDEX imports_file ON imports(file_id);
CREATE INDEX edges_from ON edges(project_id, from_kind, from_id);
CREATE INDEX edges_to ON edges(project_id, to_kind, to_id);
CREATE INDEX edges_file ON edges(file_id);
CREATE INDEX edges_kind ON edges(project_id, kind);
CREATE INDEX boards_project ON boards(project_id, updated_at DESC);
CREATE INDEX occurrences_project ON pattern_occurrences(project_id, status);
CREATE INDEX occurrences_pattern ON pattern_occurrences(pattern_id);
CREATE INDEX participants_occurrence ON pattern_participants(occurrence_id);

CREATE VIRTUAL TABLE symbols_fts USING fts5(
    symbol_id UNINDEXED,
    project_id UNINDEXED,
    name,
    qualified_name,
    signature,
    rel_path
);

CREATE VIRTUAL TABLE patterns_fts USING fts5(
    occurrence_id UNINDEXED,
    project_id UNINDEXED,
    title,
    technical_name,
    kind,
    purpose,
    body
);
