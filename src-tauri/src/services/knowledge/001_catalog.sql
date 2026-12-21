CREATE TABLE projects (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL
);

CREATE TABLE snapshots (
    id TEXT PRIMARY KEY,
    project_id TEXT NOT NULL REFERENCES projects(id),
    origin TEXT NOT NULL
);

CREATE TABLE snapshot_files (
    snapshot_id TEXT NOT NULL REFERENCES snapshots(id),
    path TEXT NOT NULL,
    digest TEXT NOT NULL,
    encoding TEXT NOT NULL,
    PRIMARY KEY (snapshot_id, path)
);

CREATE TABLE ideas (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    definition TEXT NOT NULL,
    aliases TEXT NOT NULL,
    kind TEXT NOT NULL,
    purpose TEXT NOT NULL
);

CREATE TABLE occurrences (
    id TEXT PRIMARY KEY,
    project_id TEXT NOT NULL REFERENCES projects(id),
    idea_id TEXT NOT NULL REFERENCES ideas(id),
    behavior TEXT NOT NULL,
    scale TEXT NOT NULL
);

CREATE TABLE occurrence_versions (
    occurrence_id TEXT NOT NULL REFERENCES occurrences(id),
    snapshot_id TEXT NOT NULL REFERENCES snapshots(id),
    problem TEXT NOT NULL,
    mechanism TEXT NOT NULL,
    consequence TEXT NOT NULL,
    origin TEXT NOT NULL,
    PRIMARY KEY (occurrence_id, snapshot_id)
);

CREATE TABLE evidence (
    id TEXT PRIMARY KEY,
    occurrence_id TEXT NOT NULL,
    snapshot_id TEXT NOT NULL,
    path TEXT NOT NULL,
    symbol TEXT NOT NULL,
    role TEXT NOT NULL,
    start_byte INTEGER NOT NULL,
    end_byte INTEGER NOT NULL,
    start_line INTEGER NOT NULL,
    excerpt TEXT NOT NULL,
    FOREIGN KEY (occurrence_id, snapshot_id) REFERENCES occurrence_versions(occurrence_id, snapshot_id),
    FOREIGN KEY (snapshot_id, path) REFERENCES snapshot_files(snapshot_id, path)
);

CREATE TABLE frames (
    id TEXT PRIMARY KEY,
    occurrence_id TEXT NOT NULL,
    snapshot_id TEXT NOT NULL,
    position INTEGER NOT NULL,
    title TEXT NOT NULL,
    explanation TEXT NOT NULL,
    scene_step INTEGER NOT NULL,
    question TEXT,
    evidence_id TEXT REFERENCES evidence(id),
    UNIQUE (occurrence_id, snapshot_id, position),
    FOREIGN KEY (occurrence_id, snapshot_id) REFERENCES occurrence_versions(occurrence_id, snapshot_id)
);

CREATE INDEX occurrences_project ON occurrences(project_id);
CREATE INDEX occurrences_idea ON occurrences(idea_id);
CREATE INDEX evidence_file ON evidence(snapshot_id, path);
CREATE INDEX evidence_occurrence ON evidence(occurrence_id, snapshot_id);

CREATE VIRTUAL TABLE occurrence_search USING fts5(
    occurrence_id UNINDEXED, title, aliases, purpose, kind, scale, explanation
);
