use crate::error::AppError;
use rusqlite::{Transaction, params};
use sha2::{Digest, Sha256};

pub const SNAPSHOT: &str = "diffslinger-curated-v1";
const REVIEW_PATH: &str = "src/features/review/repositoryController.ts";
const REVIEW_SOURCE: &str = include_str!("../../../../src/features/review/repositoryController.ts");
const CHECKPOINT_PATH: &str = "src-tauri/src/services/checkpoints.rs";
const CHECKPOINT_SOURCE: &str = include_str!("../checkpoints.rs");

pub fn insert(db: &Transaction) -> Result<(), AppError> {
    db.execute(
        "INSERT INTO projects VALUES ('diffslinger', 'DiffSlinger')",
        [],
    )?;
    db.execute(
        "INSERT INTO snapshots VALUES (?1, 'diffslinger', 'Bundled source')",
        [SNAPSHOT],
    )?;
    review(db)?;
    checkpoint(db)?;
    db.execute(
        "INSERT INTO occurrence_search
         SELECT o.id, i.title, i.aliases, i.purpose, i.kind, o.scale,
                v.problem || ' ' || v.mechanism || ' ' || v.consequence || ' ' || i.definition
         FROM occurrences o JOIN ideas i ON i.id = o.idea_id
         JOIN occurrence_versions v ON v.occurrence_id = o.id AND v.snapshot_id = ?1",
        [SNAPSHOT],
    )?;
    Ok(())
}

fn review(db: &Transaction) -> Result<(), AppError> {
    db.execute(
        "INSERT INTO ideas VALUES ('discard-stale-results',
          'Keep an old file from replacing the one you just selected',
          'Track which asynchronous request is current and discard results from older requests.',
          'Discard stale results', 'Concurrency technique',
          'keep old results off the screen; prevent outdated responses; latest request wins')",
        [],
    )?;
    db.execute(
        "INSERT INTO occurrences VALUES ('review-file-selection', 'diffslinger', 'discard-stale-results',
          'Review a changed file', 'Function')",
        [],
    )?;
    db.execute(
        "INSERT INTO occurrence_versions VALUES ('review-file-selection', ?1,
          'An earlier file read can finish after you have selected a different file.',
          'Each selection increments a shared generation counter. After reading the patch, the request compares its saved generation to the current counter before updating the review.',
          'An old request cannot replace the current selection’s patch or clear its loading state.',
          'Curated')",
        [SNAPSHOT],
    )?;
    save_evidence(
        db,
        "review-file-selection",
        REVIEW_PATH,
        REVIEW_SOURCE,
        &[
            Anchor {
                id: "review-shared-counter",
                scope: "let loadGeneration = 0;",
                line: "let loadGeneration = 0;",
                symbol: "loadGeneration",
                role: "The shared counter tracks which load is current.",
            },
            Anchor {
                id: "review-generation",
                scope: "export async function selectReviewFile(",
                line: "const generation = ++loadGeneration;",
                symbol: "generation",
                role: "Each selection saves its request number before it starts reading the patch.",
            },
            Anchor {
                id: "review-await",
                scope: "export async function selectReviewFile(",
                line: "const payload = await loadFileDiff({",
                symbol: "loadFileDiff",
                role: "While this request waits for the patch, another selection can start and finish.",
            },
            Anchor {
                id: "review-guard",
                scope: "export async function selectReviewFile(",
                line: "if (generation !== loadGeneration) return;",
                symbol: "generation check",
                role: "An earlier request returns here before it can update the displayed patch.",
            },
        ],
    )?;
    db.execute(
        "INSERT INTO frames VALUES
          ('race-first', 'review-file-selection', ?1, 0, 'Open the first file',
           'You select theme.ts. Its patch is still loading.', 0, NULL, 'review-generation'),
          ('race-second', 'review-file-selection', ?1, 1, 'Open a second file',
           'You select layout.ts while the first request is pending. The second request finishes first.', 1, NULL, 'review-await'),
          ('race-predict', 'review-file-selection', ?1, 2, 'The earlier request returns',
           'The layout.ts patch is on screen when the theme.ts patch arrives.', 2,
           'Which patch should stay on screen?', NULL),
          ('race-reveal', 'review-file-selection', ?1, 3, 'The guard keeps the current patch',
           'The returning request saved generation 1. The current generation is 2, so the guard returns and layout.ts stays on screen.', 2, NULL, 'review-guard')",
        [SNAPSHOT],
    )?;
    Ok(())
}

fn checkpoint(db: &Transaction) -> Result<(), AppError> {
    db.execute(
        "INSERT INTO ideas VALUES ('isolate-writes', 'Capture a Git checkpoint without changing staged files',
          'Direct intermediate writes to a separate workspace so they do not change shared state.',
          'Isolate a Git index', 'Isolation technique', 'isolate writes; protect staging; temporary Git index')",
        [],
    )?;
    db.execute(
        "INSERT INTO occurrences VALUES ('checkpoint-index', 'diffslinger', 'isolate-writes',
          'Capture an agent checkpoint', 'Process boundary')",
        [],
    )?;
    db.execute(
        "INSERT INTO occurrence_versions VALUES ('checkpoint-index', ?1,
          'A checkpoint needs the working copy even when Git already has a different version staged.',
          'DiffSlinger creates a private index, passes it to Git through GIT_INDEX_FILE, and writes the checkpoint tree from that index.',
          'The checkpoint captures working edits while preserving the user’s staging area.',
          'Curated')",
        [SNAPSHOT],
    )?;
    save_evidence(
        db,
        "checkpoint-index",
        CHECKPOINT_PATH,
        CHECKPOINT_SOURCE,
        &[
            Anchor {
                id: "checkpoint-scratch",
                scope: "fn capture_snapshot(",
                line: "let index_path = scratch.0.join(\"index\");",
                symbol: "index_path",
                role: "The checkpoint prepares an index path in a temporary directory.",
            },
            Anchor {
                id: "checkpoint-environment",
                scope: "fn run_git(",
                line: "command.env(\"GIT_INDEX_FILE\", index_path);",
                symbol: "GIT_INDEX_FILE",
                role: "Git commands with an explicit index path use the temporary staging area.",
            },
            Anchor {
                id: "checkpoint-tree",
                scope: "fn capture_snapshot(",
                line: "let tree = run_git(repository, &[\"write-tree\"], Some(&index_value))?;",
                symbol: "write-tree",
                role: "Git writes a tree from the private index for the checkpoint commit.",
            },
        ],
    )
}

struct Anchor {
    id: &'static str,
    scope: &'static str,
    line: &'static str,
    symbol: &'static str,
    role: &'static str,
}

fn save_evidence(
    db: &Transaction,
    occurrence: &str,
    path: &str,
    source: &str,
    anchors: &[Anchor],
) -> Result<(), AppError> {
    let digest = format!("{:x}", Sha256::digest(source));
    db.execute(
        "INSERT INTO snapshot_files VALUES (?1, ?2, ?3, 'UTF-8')",
        params![SNAPSHOT, path, digest],
    )?;
    for anchor in anchors {
        let (start, line, excerpt) = locate(source, anchor).ok_or_else(|| {
            AppError::Knowledge(format!("missing source anchor {} in {path}", anchor.id))
        })?;
        db.execute(
            "INSERT INTO evidence VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                anchor.id,
                occurrence,
                SNAPSHOT,
                path,
                anchor.symbol,
                anchor.role,
                start as i64,
                (start + excerpt.len()) as i64,
                line as i64,
                excerpt,
            ],
        )?;
    }
    Ok(())
}

fn locate<'a>(source: &'a str, anchor: &Anchor) -> Option<(usize, usize, &'a str)> {
    let mut offset = 0;
    let mut in_scope = false;
    for (index, raw) in source.split_inclusive('\n').enumerate() {
        let line = raw.trim_end_matches(['\r', '\n']);
        if !in_scope {
            in_scope = line.starts_with(anchor.scope);
        }
        if in_scope {
            if line.trim() == anchor.line {
                return Some((offset, index + 1, line));
            }
            if line == "}" {
                return None;
            }
        }
        offset += raw.len();
    }
    None
}
