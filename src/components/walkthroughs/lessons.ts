import reviewSource from "../../features/review/repositoryController.ts?raw";
import checkpointSource from "../../../src-tauri/src/services/checkpoints.rs?raw";

export interface LessonFrame {
  title: string;
  description: string;
  action: string;
  anchor: string;
  symbol: string;
  definition: string;
}

export interface Lesson {
  name: string;
  path: string;
  lines: string[];
  functionStart: string;
  frames: LessonFrame[];
}

export const race: Lesson = {
  name: "Discard stale results",
  path: "src/features/review/repositoryController.ts",
  lines: reviewSource.split(/\r?\n/),
  functionStart: "export async function selectReviewFile",
  frames: [
    {
      title: "A patch is on its way.",
      description: "You opened theme.ts. Its patch is still loading when another file catches your eye.",
      action: "Select layout.ts",
      anchor: "const generation = ++loadGeneration;",
      symbol: "generation",
      definition: "Each selection remembers the value of the shared counter at the moment its request starts.",
    },
    {
      title: "The second file finishes first.",
      description: "You selected layout.ts. Its patch arrived immediately. The earlier request for theme.ts is still running.",
      action: "Deliver the late patch",
      anchor: "const payload = await loadFileDiff(",
      symbol: "loadFileDiff",
      definition: "This await yields control while Git reads the patch. Another selection can start and finish in the meantime.",
    },
    {
      title: "The late patch meets the guard.",
      description: "The first request has generation 1. The current selection has generation 2. An early return keeps the layout patch on screen.",
      action: "Replay without the guard",
      anchor: "if (generation !== loadGeneration) return;",
      symbol: "loadGeneration",
      definition: "The current counter is shared across loads. A mismatch means a newer selection owns the review window.",
    },
  ],
};

export const checkpoint: Lesson = {
  name: "Isolate a Git index",
  path: "src-tauri/src/services/checkpoints.rs",
  lines: checkpointSource.split(/\r?\n/),
  functionStart: "fn capture_snapshot(",
  frames: [
    {
      title: "One file has two edits.",
      description: "You staged mint, then changed the file to violet. Diffslinger starts a private index from the previous snapshot, where the value was slate.",
      action: "Capture the working edit",
      anchor: 'run_git(repository, &["read-tree", reference], Some(&index_value))?;',
      symbol: "read-tree",
      definition: "Git fills the private index from the previous checkpoint, or from HEAD for the first snapshot of a committed repository.",
    },
    {
      title: "The working edit enters the private index.",
      description: "Diffslinger stages the working copy in its temporary index. Your own staging area still holds mint for your next commit.",
      action: "Write the checkpoint",
      anchor: 'command.env("GIT_INDEX_FILE", index_path);',
      symbol: "GIT_INDEX_FILE",
      definition: "This environment variable directs the child Git command to the temporary index file.",
    },
    {
      title: "Two different versions survive.",
      description: "The checkpoint records violet. If you commit your staged changes now, Git will record mint.",
      action: "Replay checkpoint",
      anchor: 'let tree = run_git(repository, &["write-tree"], Some(&index_value))?;',
      symbol: "write-tree",
      definition: "Git writes the private index as a tree. Diffslinger uses that tree to create the checkpoint commit.",
    },
  ],
};
