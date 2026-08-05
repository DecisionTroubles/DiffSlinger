import type { HighlightRequest, HighlightResponse } from "../../domain/syntax";

let worker: Worker | null = null;
let nextId = 0;
const pending = new Map<number, { resolve: (response: HighlightResponse) => void; reject: (error: Error) => void }>();

export function highlightInWorker(input: Omit<HighlightRequest, "id">): Promise<HighlightResponse> {
  const id = ++nextId;
  const activeWorker = getWorker();
  return new Promise((resolve, reject) => {
    pending.set(id, { resolve, reject });
    activeWorker.postMessage({ ...input, id } satisfies HighlightRequest);
  });
}

function getWorker(): Worker {
  if (worker) return worker;
  worker = new Worker(new URL("./syntax.worker.ts", import.meta.url), { type: "module", name: "diffslinger-syntax" });
  worker.onmessage = (event: MessageEvent<HighlightResponse>) => {
    const handler = pending.get(event.data.id);
    if (!handler) return;
    pending.delete(event.data.id);
    handler.resolve(event.data);
  };
  worker.onerror = (event) => {
    const error = new Error(event.message || "Syntax worker failed");
    for (const handler of pending.values()) handler.reject(error);
    pending.clear();
    worker?.terminate();
    worker = null;
  };
  return worker;
}

