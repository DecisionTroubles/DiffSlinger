export type PocketStatus = "open" | "resolved" | "outdated";
export type MessageRole = "user" | "assistant";
export type PocketScope = "file" | "selection";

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
  sourceLabel?: string;
  repositoryPath?: string;
  filePath?: string;
  scope?: PocketScope;
  title: string;
  anchor: PocketAnchor;
  context?: string;
  status: PocketStatus;
  messages: PocketMessage[];
}
