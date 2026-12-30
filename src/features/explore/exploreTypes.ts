export interface ProjectSummary {
  id: number;
  rootPath: string;
  name: string;
  isGit: boolean;
  fileCount: number;
  symbolCount: number;
  edgeCount: number;
  lastIndexedAt: number | null;
}

export interface IndexStats {
  projectId: number;
  filesScanned: number;
  filesParsed: number;
  filesSkippedUnchanged: number;
  filesRemoved: number;
  symbolsTotal: number;
  edgesTotal: number;
  unresolvedEdges: number;
}

export interface ClusterEntry {
  path: string;
  name: string;
  isDir: boolean;
  fileId: number | null;
  fileCount: number;
  symbolCount: number;
}

export interface SearchHit {
  symbolId: number;
  fileId: number;
  name: string;
  qualifiedName: string;
  kind: string;
  relPath: string;
  startLine: number;
  signature: string;
}

export interface SymbolSummary {
  id: number;
  fileId: number;
  relPath: string;
  kind: string;
  name: string;
  qualifiedName: string;
  signature: string;
  startByte: number;
  endByte: number;
  startLine: number;
  endLine: number;
  isExported: boolean;
}

export interface PieceSummary {
  id: number;
  kind: string;
  label: string;
  targetLabel: string | null;
  orderIndex: number;
  startByte: number;
  endByte: number;
  startLine: number;
  endLine: number;
}

export interface EdgeView {
  id: number;
  kind: string;
  resolution: string;
  targetLabel: string;
  peerKind: string;
  peerId: number | null;
  peerName: string;
  peerPath: string | null;
  peerSymbolKind: string | null;
  startByte: number;
  startLine: number;
}

export interface Neighborhood {
  focusKind: string;
  focusId: number;
  focusSymbol: SymbolSummary | null;
  focusFilePath: string;
  pieces: PieceSummary[];
  incoming: EdgeView[];
  incomingTotal: number;
  outgoing: EdgeView[];
  outgoingTotal: number;
}

export interface CodeSpan {
  relPath: string;
  language: string;
  startLine: number;
  endLine: number;
  highlightStartLine: number;
  highlightEndLine: number;
  content: string;
}

export interface ZoneSummary {
  path: string;
  name: string;
  fileCount: number;
  symbolCount: number;
  commandCount: number;
  exportedCount: number;
  hasChildren: boolean;
}

export interface ZoneEdge {
  fromZone: string;
  toZone: string;
  edgeCount: number;
  boundaryCount: number;
  kinds: string[];
}

export interface HotspotSymbol {
  symbolId: number;
  fileId: number;
  name: string;
  qualifiedName: string;
  kind: string;
  relPath: string;
  startLine: number;
  incomingCount: number;
  outgoingCount: number;
}

export interface Landscape {
  prefix: string;
  zones: ZoneSummary[];
  zoneEdges: ZoneEdge[];
  entryPoints: HotspotSymbol[];
  hotspots: HotspotSymbol[];
}

export interface FileSymbolItem {
  id: number;
  fileId: number;
  name: string;
  qualifiedName: string;
  kind: string;
  signature: string;
  startLine: number;
  endLine: number;
  isExported: boolean;
  incomingCount: number;
  outgoingCount: number;
}

export interface TraceResult {
  rootSymbolId: number;
  neighborhoods: Neighborhood[];
}

export interface BoardSummary {
  id: number;
  projectId: number;
  name: string;
  layoutMode: string;
  nodeCount: number;
  updatedAt: number;
}

export interface BoardNodeRecord {
  symbolId: number;
  x: number;
  y: number;
  detailMode: string;
  pinned: boolean;
  note: string | null;
}

export interface BoardPayload {
  id: number | null;
  projectId: number;
  name: string;
  layoutMode: string;
  viewportX: number;
  viewportY: number;
  viewportZoom: number;
  nodes: BoardNodeRecord[];
}

export interface LoadedBoard {
  board: BoardPayload;
  neighborhoods: Neighborhood[];
}

export type BubbleDetailMode = "pill" | "pieces" | "source";
export type ExploreViewMode = "landscape" | "canvas";
export type CanvasLayoutMode = "free" | "lanes";

export interface CanvasBubble {
  symbolId: number;
  x: number;
  y: number;
  width: number;
  height: number;
  detailMode: BubbleDetailMode;
  pinned: boolean;
  note: string | null;
  neighborhood: Neighborhood;
}

export interface PatternCard {
  occurrenceId: string;
  projectId: number;
  projectName: string;
  patternId: string;
  title: string;
  technicalName: string;
  kind: string;
  scale: string;
  purpose: string;
  consequence: string;
  origin: string;
  status: string;
  userEdited: boolean;
  participantCount: number;
}

export interface PatternParticipantView {
  id: number;
  role: string;
  symbolId: number | null;
  relPath: string;
  symbolName: string;
  startLine: number;
  excerpt: string;
}

export interface PatternDetail {
  card: PatternCard;
  definition: string;
  problem: string;
  mechanism: string;
  consequence: string;
  tradeoff: string | null;
  participants: PatternParticipantView[];
}

export interface PatternEditRequest {
  occurrenceId: string;
  title: string;
  problem: string;
  mechanism: string;
  consequence: string;
  tradeoff: string | null;
}

export interface FlowStep {
  symbolId: number;
  fileId: number;
  name: string;
  qualifiedName: string;
  kind: string;
  relPath: string;
  startLine: number;
  endLine: number;
  layer: string;
  edgeKind: string | null;
  incomingCount: number;
  outgoingCount: number;
}

export interface SystemFlow {
  id: string;
  title: string;
  summary: string;
  entrySymbolId: number;
  hasBoundary: boolean;
  layers: string[];
  sinks: string[];
  steps: FlowStep[];
}

export interface BreakdownNode {
  id: number;
  kind: string;
  label: string;
  startLine: number;
  endLine: number;
  targetSymbolId: number | null;
  targetName: string | null;
  targetPath: string | null;
  edgeKind: string | null;
  resolution: string | null;
  children: BreakdownNode[];
}

export interface SymbolBreakdown {
  symbol: FlowStep;
  signature: string;
  nodes: BreakdownNode[];
  callers: FlowStep[];
  callees: FlowStep[];
}
