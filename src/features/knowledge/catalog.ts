import { invoke } from "@tauri-apps/api/core";

export interface IdeaSummary {
  occurrenceId: string;
  title: string;
  kind: string;
  scale: string;
  behavior: string;
  consequence: string;
}

export interface EvidenceLink {
  id: string;
  symbol: string;
  role: string;
}

export interface Evidence extends Omit<EvidenceLink, "id"> {
  path: string;
  startLine: number;
  excerpt: string;
}

export interface Frame {
  id: string;
  title: string;
  explanation: string;
  sceneStep: number;
  question: string | null;
  evidenceId: string | null;
}

export interface Occurrence {
  problem: string;
  mechanism: string;
  consequence: string;
  evidence: EvidenceLink[];
  frames: Frame[];
}

export const searchIdeas = (query: string) => invoke<IdeaSummary[]>("search_ideas", { query });
export const getOccurrence = (id: string) => invoke<Occurrence>("get_occurrence", { id });
export const getEvidence = (id: string) => invoke<Evidence>("get_evidence", { id });

export function catalogError(error: unknown) {
  return error instanceof Error ? error.message : String(error);
}
