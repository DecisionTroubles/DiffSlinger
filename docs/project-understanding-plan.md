# Project understanding in DiffSlinger

**Proposed implementation plan · December 2026**

Build a local, searchable database of the ideas used in a developer’s projects. A beginner should be able to ask “How does this project keep old results off the screen?” and find an answer without knowing a pattern name. An experienced developer should be able to ask “Where else have I used this idea?” and compare implementations.

The central design decision is to give a **reusable idea** and **each use of that idea** different identities. “Discard stale async results” is one idea. DiffSlinger’s file-selection controller is one occurrence. A search box in another project could be another. Each occurrence owns its explanation, tradeoffs, and evidence. The grid, map, and frames read these records. Editing a title or reopening a frame never requires regenerating a presentation.

## The first useful session

1. Open a project. Show its purpose, a suggested place to start, and any previously extracted ideas immediately. On first use, offer one bounded action such as **Explore how file selection works**. Display the scope that will be read.
2. Show an idea card titled **Keep an old file from replacing the one you just selected**. Put the technical term, if one is useful, under the explanation. Opening the card shows the problem, the mechanism, its consequence, and **Show me in the code**.
3. Enter a full-window walkthrough. Pick file A. Pick file B before A finishes. Freeze when A’s result arrives. Ask the reader which file should stay on screen, then reveal the generation check. This is an illustrative ordering allowed by the code. Label it as such.
4. Hover or focus the generation counter to learn its role in this example. Click it to see its definition and references. Returning restores the same frame and map position. The final frame links to other occurrences of this idea, when available.

The source anchors for this first walkthrough already exist in `selectReviewFile` and its generation check. Another useful seed is the temporary Git index in `capture_snapshot`. It teaches isolation using an actual design choice. [Review controller](../src/features/review/repositoryController.ts) · [Checkpoint service](../src-tauri/src/services/checkpoints.rs)

## What belongs in the database

Use three independent facets. **Kind** describes the idea, such as a data structure, algorithm, concurrency technique, design pattern, or architectural decision. **Scale** describes where a particular occurrence operates, from one function to a system boundary. **Purpose** uses searchable phrases such as “avoid duplicate work” or “isolate writes.” This supports both “show me this project’s architecture” and “show me ways to keep an interface responsive.”

A dependency declaration establishes that a library is declared. A claim that the project uses a connection pool should point to where the pool is created or acquired and where connections are reused. A claim about why the author chose it needs stronger evidence, such as a comment or decision record. Otherwise phrase the explanation as an effect the reader can verify. Project-specific ideas can have ordinary names and remain valuable knowledge.

| Record | Minimum contents | Identity and behavior |
| --- | --- | --- |
| Project and snapshot | Local project ID, working directory, Git revision when available, indexed scope, file versions, extractor version | Assign project IDs locally. Store an immutable manifest for each published scope. A worktree snapshot includes the actual file digests. |
| Idea | Stable ID, plain-language title, definition, aliases, kinds and purposes | Shared across projects. A user can rename, merge, or split ideas while retaining occurrence links. |
| Occurrence | Stable occurrence ID, project, idea, participants and scope | One project may implement the same idea in two independent places. Identify them by their participating symbols and roles. |
| Occurrence version | Snapshot ID, problem, mechanism, consequence, tradeoff when evidenced, origin, review status | Separate generated text from user corrections. Publish a new version when the implementation changes. |
| Evidence and references | File digest, relative path, symbol key, byte span, source encoding, small excerpt and typed reference edges | Link evidence to individual claims. A reference can be resolved, ambiguous, or external. Keep unresolved references visible. |
| Relationships | Typed edges with evidence, such as a subsystem containing an occurrence or one mechanism using another | Store shared nodes once. The map can expand a branch or link back to an already visible node. |
| Walkthrough and frame | Ordered frame IDs, occurrence version, question, short explanation, participants, visible change, evidence IDs | Save frames and navigation independently. An occurrence can appear in several walkthroughs. |

Start with one Rust-owned SQLite file in application data. Use schema migrations, foreign keys, and indexes on project, snapshot, idea, and evidence file. Use FTS5 for titles, aliases, purposes, and explanations after verifying it in the packaged SQLite build. Each search result opens a specific occurrence and its source. Start ranking by exact title or alias, current project, then full-text relevance. A vector service can wait until real missed searches justify one.

## How extraction works

1. **Inventory and scope.** For a Git repository, use the index and ignore rules to enumerate paths. Read manifests, README headings, and entry points first. Describe analyzed and skipped areas explicitly. On demand, follow a selected entry point into nearby modules. For ordinary folders, use an ignore-aware walk and content digests. Skip generated output, vendored dependencies, binary files, and secret-bearing files by default. Lockfiles can supply library names and versions without indexing dependency source.
2. **Build facts.** Add a parser interface that emits definitions, imports, exports, call sites, and containment with file-relative spans. Start with TypeScript/TSX and Rust because DiffSlinger exercises both. Use syntax trees for candidates and a small resolver for supported imports, scopes, and aliases. Unresolvable dynamic calls stay unresolved. One framework-specific rule can connect a literal Tauri `invoke` name to its registered Rust command. A manifest-and-documents fallback gives other languages a useful inventory and a clear coverage label.
3. **Propose occurrences.** Combine inexpensive rules for recognizable mechanisms with AI discovery for project-specific ideas. For stale-result protection, seek a request identity captured before an await and compared before a state write. For architectural ideas, assemble a bounded packet across a boundary, such as the caller, IPC contract, handler, and service. Ask Codex to propose a title, participant roles, claims, and evidence IDs in a typed JSON response. Let it return an empty set when the packet supports little.
4. **Validate and publish.** Rust checks the response shape, snapshot, allowed evidence IDs, and cited spans. A valid citation establishes where to inspect a claim. Stronger labels require a deterministic rule that checks the mechanism or an explicit human review. Label AI interpretations as inferred. Reserve observed execution for actual trace data. Save useful inferred results without making the user approve every card.
5. **Deduplicate and curate.** Repeated extraction of the same snapshot and participants updates the same occurrence. Match existing ideas using aliases and participant roles. Surface ambiguous merges for the user. Preserve corrected wording and dismissals across refreshes. Search defaults to the current project and offers **All projects**.
6. **Refresh incrementally.** Cache parse facts by content digest and parser version. Keep a reverse index from files and symbols to dependent occurrences and frames. A watcher event marks affected records stale. A changed import, manifest, parser, or extraction rule also invalidates the relevant resolution or discovery scope. Recheck digests before publishing, discard superseded jobs, and commit each completed batch in one transaction. Historical frames can still open their saved excerpts when current source has moved.

## Three ways to use the same records

| Surface | Primary question | Implementation |
| --- | --- | --- |
| **Idea grid** | What ideas does this project contain? | Search, filter by purpose/kind/scale, and group by idea. A card shows a plain title, a concrete consequence, and the number of occurrences. Switch to architecture to see boundaries and their supporting mechanisms. |
| **Node map** | Where does this fit? | Start at one behavior or subsystem. Expand one level at a time. Render containment as a tree and show cross-links on demand. Preserve the selected occurrence when moving between grid, map, and frames. |
| **Frame player** | What happens here, and why? | Each full-window frame has one question and one visible change. Use a small set of layouts for a handoff, decision, state change, or boundary. Animate movement only when it explains that change. Support keyboard, pointer, reduced motion, and direct source access. |

The reference inspector should answer three things in order: **what this is, what role it plays here, and where the evidence lives**. Open local methods at their indexed definition. For a dependency, show the package, declared or locked version, and relevant local usage. Clicking pins the inspector so a reader can explore it without holding a hover. Save a navigation stack containing project, snapshot, occurrence, frame, and selection so Back reliably returns to the interrupted explanation.

## Fit with the current application

| Area | Proposed change |
| --- | --- |
| Project navigation | Add an Understand route beside Review in `src/app/App.tsx`. Lift active-project selection out of the review store so a clean repository or ordinary folder can open directly in Understand. Scope keyboard shortcuts to the active surface. |
| Native services | Add focused knowledge services under `src-tauri/src/services/` for inventory/parsing, catalog persistence, and analysis jobs. Register their state and commands in `src-tauri/src/lib.rs`. Use the existing repository watcher and bounded text handling where applicable. |
| IPC | Start with `start_analysis(projectId, scope)`, `cancel_analysis(jobId)`, `search_ideas(query, filters, cursor)`, `get_occurrence(id, version)`, and `get_evidence(id)`. Add neighborhood and walkthrough queries when their views ship. Progress events carry project, snapshot, and job IDs. Rust resolves paths from evidence IDs. |
| AI provider | Reuse the configured Codex executable and process-launch boundary. Add a structured extraction operation with cancellation, timeout, and bounded output. The existing explanation command returns free-form text; keep that contract for review threads. Show the analysis scope and provider before sending source. Cached knowledge stays readable offline. |
| Solid UI | Put small page components in `src/pages/` and catalog, navigation, and job state in `src/features/knowledge/`. Fetch the visible result page or map neighborhood. Load excerpts and highlighted source only when opened. |

**Resource budget.** Opening Review or a saved catalog should launch zero extraction jobs. As initial, tunable limits, run one background analysis job, send at most 12 source excerpts and 32 KiB of text per provider request, and let the user cancel between files or during the provider call. Prioritize interactive review queries over indexing. Expose progress as files processed, scope remaining, and ideas found. Measure cached search against the existing 50 ms local-search target before introducing another search backend. [Performance contract](performance.md)

## Delivery order and exit criteria

| Milestone | Build | Evidence that it works |
| --- | --- | --- |
| **1. A real catalog and one learning loop** | SQLite migration, two hand-curated DiffSlinger occurrences, searchable grid, source inspector, one four-frame walkthrough, and a small map using those records. | A developer unfamiliar with the project can find the stale-result idea using their own words, predict what happens when A finishes last, inspect the guard, and return to the same frame. Reopening the app retrieves the same records offline. |
| **2. Extract one scope end to end** | Inventory, TS/TSX and Rust source anchors, one deterministic detector, Codex candidate extraction, validation, and idempotent persistence. Use the seeded examples as comparison cases. | Run it on DiffSlinger and a second unfamiliar project. Inspect the actual cited spans. Re-running an unchanged scope creates no duplicate cards. An unsupported claim remains visibly inferred or is discarded. |
| **3. Build the architectural view** | Resolve supported cross-file references and the Tauri boundary. Group occurrences under behaviors and subsystems. Generate and persist frames from approved evidence IDs. | A reader can move from “how the UI gets repository data” through the boundary to the method that reads Git, then back. Shared components appear consistently from either entry point. |
| **4. Make the database worth keeping** | Cross-project search, user edits and merges, working-tree invalidation, stale indicators, resumable jobs, and ordinary-folder support. | Find two implementations of one idea, compare their tradeoffs, edit one, and refresh its project. The other occurrence and the user’s notes survive. A cancelled or failed job leaves the last published catalog usable. |

Keep verification narrow. Use one small mixed-language fixture for anchor resolution and invalidation, and one database round trip for deduplication and retained user edits. Use manual usability sessions for navigation and comprehension. Before expanding extraction coverage, record which claims a reader could verify, which cards were duplicates or noise, and where readers lost their place. Those failures determine the next detector, language adapter, or UI change.

**First implementation PR:** the database migration, two source-backed occurrences, and a searchable Understand page that opens the exact supporting code. This delivers a useful database on its own. The first frame player and map then use the same occurrence IDs, making the rest of milestone 1 a small, observable product experiment.
