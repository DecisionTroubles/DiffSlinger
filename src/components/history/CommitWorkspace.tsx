import type { Component, JSX } from "solid-js";
import { createMemo, createSignal, For, Show } from "solid-js";
import { reviewStore } from "../../features/review/reviewStore";
import { selectCommit, switchBranch } from "../../features/review/repositoryController";
import { IconButton } from "../common/IconButton";
import { WorkspaceOverlay } from "../common/WorkspaceOverlay";

export const CommitWorkspace: Component = () => {
  const [query, setQuery] = createSignal("");
  const workspace = () => reviewStore.gitWorkspace();
  const repositoryName = () => reviewStore.repositoryPath()?.replace(/[\\/]$/, "").split(/[\\/]/).at(-1) ?? "Repository";
  const commits = createMemo(() => {
    const needle = query().trim().toLowerCase();
    return reviewStore.commits.filter((commit) => !needle || `${commit.hash} ${commit.subject} ${commit.author} ${commit.refs.join(" ")}`.toLowerCase().includes(needle));
  });

  const close = () => reviewStore.setHistoryOpen(false);
  const openCommit = async (hash: string) => {
    close();
    await selectCommit(hash);
  };

  return (
    <WorkspaceOverlay label="Git history" class="history-workspace" onClose={close}>
      <header class="history-header">
        <div><span>GIT HISTORY</span><h1>{repositoryName()}</h1></div>
        <IconButton icon="close" label="Close Git history" onClick={close} />
      </header>

      <aside class="history-branches">
        <Show when={workspace()} fallback={<div class="history-empty">Branch metadata unavailable</div>}>
          {(git) => (
            <>
              <section class="head-status">
                <span>LOCAL HEAD</span>
                <strong>{git().currentBranch || "Detached HEAD"}</strong>
                <code>{git().headHash}</code>
                <div class="tracking-status">
                  <span>REMOTE TRACKING</span>
                  <Show when={git().upstream} fallback={<p>No upstream configured</p>}>
                    <strong>{git().upstream}</strong>
                    <code>{git().upstreamHeadHash}</code>
                    <p>{divergenceLabel(git().ahead, git().behind)}</p>
                  </Show>
                </div>
              </section>

              <BranchGroup title="Local branches">
                <For each={git().localBranches}>
                  {(branch) => (
                    <button classList={{ active: branch.isCurrent }} disabled={reviewStore.loading()} onClick={() => void switchBranch(branch.name)}>
                      <span><strong>{branch.name}</strong><small>{branch.subject}</small></span>
                      <code>{branch.commitHash.slice(0, 7)}</code>
                    </button>
                  )}
                </For>
              </BranchGroup>

              <BranchGroup title="Remote branches">
                <For each={git().remoteBranches}>
                  {(branch) => (
                    <div class="remote-branch">
                      <span><strong>{branch.name}</strong><small>{branch.subject}</small></span>
                      <code>{branch.commitHash.slice(0, 7)}</code>
                    </div>
                  )}
                </For>
              </BranchGroup>
            </>
          )}
        </Show>
      </aside>

      <main class="history-main">
        <div class="history-tools">
          <input value={query()} onInput={(event) => setQuery(event.currentTarget.value)} placeholder="Search commits, authors, refs…" autofocus />
          <span>{commits().length} commits</span>
        </div>
        <div class="commit-timeline">
          <Show when={commits().length > 0} fallback={<div class="history-empty"><strong>No matching commits</strong><span>Try a hash, author, branch, or message.</span></div>}>
            <For each={commits()}>
              {(commit) => (
                <button class="commit-row" classList={{ active: commit.hash === reviewStore.selectedCommitHash() }} onClick={() => void openCommit(commit.hash)}>
                  <span class="commit-graph"><i /></span>
                  <span class="commit-copy-main">
                    <strong>{commit.subject}</strong>
                    <small>{commit.author} · {commit.authoredDate}</small>
                    <Show when={commit.refs.length > 0}>
                      <span class="commit-refs"><For each={commit.refs}>{(ref) => <em>{cleanRef(ref)}</em>}</For></span>
                    </Show>
                  </span>
                  <code>{commit.shortHash}</code>
                </button>
              )}
            </For>
          </Show>
        </div>
      </main>
    </WorkspaceOverlay>
  );
};

const BranchGroup: Component<{ title: string; children: JSX.Element }> = (props) => (
  <section class="branch-group"><h2>{props.title}</h2><div>{props.children}</div></section>
);

function divergenceLabel(ahead: number, behind: number) {
  if (!ahead && !behind) return "Local and remote are synchronized";
  if (ahead && behind) return `${ahead} ahead · ${behind} behind remote`;
  return ahead ? `${ahead} commit${ahead === 1 ? "" : "s"} ahead of remote` : `${behind} commit${behind === 1 ? "" : "s"} behind remote`;
}

function cleanRef(ref: string) {
  return ref.replace(/^HEAD -> /, "");
}
