export type PocketStatus = "open" | "resolved" | "outdated";
export type MessageRole = "user" | "assistant";

export interface PocketAnchor {
  fileId: string;
  startRowId: string;
  endRowId: string;
  startLine: number;
  endLine: number;
  hunkId: string;
}

export interface PocketMessage {
  id: string;
  role: MessageRole;
  content: string;
  createdAt: string;
}

export interface Pocket {
  id: string;
  sourceId: string;
  title: string;
  anchor: PocketAnchor;
  status: PocketStatus;
  messages: PocketMessage[];
}

