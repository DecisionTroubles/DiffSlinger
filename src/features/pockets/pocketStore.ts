import { createSignal } from "solid-js";
import type { Pocket, PocketAnchor, PocketMessage, PocketScope } from "../../domain/pocket";

const storageKey = "diffslinger.pockets.v2";
const [pockets, setPockets] = createSignal<Pocket[]>(readPockets());
const [panelOpen, setPanelOpen] = createSignal(false);
const [workspaceOpen, setWorkspaceOpen] = createSignal(false);
const [explorerOpen, setExplorerOpen] = createSignal(false);
const [activePocketId, setActivePocketId] = createSignal<string | null>(null);

const activePocket = () => pockets().find((pocket) => pocket.id === activePocketId()) ?? null;

function openPocket(id: string) {
  setActivePocketId(id);
  setWorkspaceOpen(true);
  setExplorerOpen(false);
}

interface CreatePocketInput {
  sourceId: string;
  sourceLabel: string;
  repositoryPath: string;
  filePath: string;
  scope: PocketScope;
  anchor: PocketAnchor;
  question: string;
  context: string;
}

function createPocket(input: CreatePocketInput): string {
  const id = crypto.randomUUID();
  const message: PocketMessage = {
    id: crypto.randomUUID(),
    role: "user",
    content: input.question,
    createdAt: new Date().toISOString(),
  };
  const title = input.scope === "file"
    ? "File explanation"
    : input.question.length > 42 ? `${input.question.slice(0, 39)}…` : input.question;

  updatePockets((current) => [...current, {
    id,
    sourceId: input.sourceId,
    sourceLabel: input.sourceLabel,
    repositoryPath: input.repositoryPath,
    filePath: input.filePath,
    scope: input.scope,
    title,
    anchor: input.anchor,
    context: input.context,
    status: "open",
    messages: [message],
  }]);
  setActivePocketId(id);
  setPanelOpen(true);
  setWorkspaceOpen(true);
  setExplorerOpen(false);
  return id;
}

function openExplorer() {
  setWorkspaceOpen(false);
  setExplorerOpen(true);
}

function addMessage(pocketId: string, role: PocketMessage["role"], content: string): string {
  const messageId = crypto.randomUUID();
  updatePockets((current) =>
    current.map((pocket) =>
      pocket.id === pocketId
        ? {
            ...pocket,
            messages: [...pocket.messages, { id: messageId, role, content, createdAt: new Date().toISOString() }],
          }
        : pocket,
    ),
  );
  return messageId;
}

function updateMessage(pocketId: string, messageId: string, content: string) {
  updatePockets((current) => current.map((pocket) => pocket.id === pocketId
    ? { ...pocket, messages: pocket.messages.map((message) => message.id === messageId ? { ...message, content } : message) }
    : pocket));
}

function readPockets(): Pocket[] {
  try {
    const saved = localStorage.getItem(storageKey);
    const entries: Pocket[] = saved ? JSON.parse(saved) : [];
    return entries.map((pocket) => pocket.filePath
      ? { ...pocket, anchor: { ...pocket.anchor, fileId: pocket.filePath } }
      : pocket);
  } catch {
    return [];
  }
}

function updatePockets(update: (current: Pocket[]) => Pocket[]) {
  setPockets((current) => {
    const next = update(current);
    localStorage.setItem(storageKey, JSON.stringify(next));
    return next;
  });
}

export const pocketStore = {
  pockets,
  panelOpen,
  setPanelOpen,
  workspaceOpen,
  setWorkspaceOpen,
  explorerOpen,
  setExplorerOpen,
  activePocketId,
  activePocket,
  openPocket,
  openExplorer,
  createPocket,
  addMessage,
  updateMessage,
};
