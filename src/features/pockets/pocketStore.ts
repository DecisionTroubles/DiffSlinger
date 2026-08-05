import { createSignal } from "solid-js";
import type { Pocket, PocketAnchor, PocketMessage } from "../../domain/pocket";

const storageKey = "diffslinger.pockets.v2";
const [pockets, setPockets] = createSignal<Pocket[]>(readPockets());
const [panelOpen, setPanelOpen] = createSignal(false);
const [activePocketId, setActivePocketId] = createSignal<string | null>(null);

const activePocket = () => pockets().find((pocket) => pocket.id === activePocketId()) ?? null;

function openPocket(id: string) {
  setActivePocketId(id);
  setPanelOpen(true);
}

function createPocket(sourceId: string, anchor: PocketAnchor, question: string): string {
  const id = crypto.randomUUID();
  const message: PocketMessage = {
    id: crypto.randomUUID(),
    role: "user",
    content: question,
    createdAt: new Date().toISOString(),
  };
  const title = question.length > 42 ? `${question.slice(0, 39)}…` : question;

  updatePockets((current) => [...current, { id, sourceId, title, anchor, status: "open", messages: [message] }]);
  setActivePocketId(id);
  setPanelOpen(true);
  return id;
}

function addMessage(pocketId: string, role: PocketMessage["role"], content: string) {
  updatePockets((current) =>
    current.map((pocket) =>
      pocket.id === pocketId
        ? {
            ...pocket,
            messages: [...pocket.messages, { id: crypto.randomUUID(), role, content, createdAt: new Date().toISOString() }],
          }
        : pocket,
    ),
  );
}

function readPockets(): Pocket[] {
  try {
    const saved = localStorage.getItem(storageKey);
    return saved ? JSON.parse(saved) as Pocket[] : [];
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
  activePocketId,
  activePocket,
  openPocket,
  createPocket,
  addMessage,
};
