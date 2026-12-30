import { DEFAULT_BUBBLE_WIDTH, type LayoutBox } from "./autoLayout";

export type LayerKey =
  | "ui"
  | "features"
  | "ipc"
  | "rust-commands"
  | "rust-services"
  | "other";

export interface LayerColumn {
  key: LayerKey;
  label: string;
  x: number;
  width: number;
  height: number;
  nodeIds: number[];
}

export interface LaneInput extends LayoutBox {
  relPath: string;
  symbolKind: string;
}

export interface LaneLayoutResult {
  lanes: LayerColumn[];
  positions: Map<number, { x: number; y: number }>;
}

const LAYER_ORDER: ReadonlyArray<{ key: LayerKey; label: string }> = [
  { key: "ui", label: "UI & Pages" },
  { key: "features", label: "Features & State" },
  { key: "ipc", label: "Client Services / IPC" },
  { key: "rust-commands", label: "Rust Commands" },
  { key: "rust-services", label: "Rust Services & DB" },
  { key: "other", label: "Domain & Shared" },
];

const LANE_PAD_X = 24;
const LANE_TOP = 64;
const LANE_GAP = 56;
const CARD_GAP = 28;

export function inferLayer(relPath: string, symbolKind: string): LayerKey {
  const path = relPath.replace(/\\/g, "/").toLowerCase();
  if (symbolKind === "command" || path.includes("/commands/")) return "rust-commands";
  if (path.endsWith(".rs")) {
    if (path.includes("/services/") || path.includes("/db") || path.includes("/index/")) {
      return "rust-services";
    }
    return "other";
  }
  if (path.includes("/services/") || path.includes("api.ts")) return "ipc";
  if (path.includes("/pages/") || path.includes("/components/") || path.endsWith(".tsx") || path.endsWith(".jsx")) {
    return "ui";
  }
  if (path.includes("/features/") || path.includes("store") || path.includes("controller")) {
    return "features";
  }
  return "other";
}

export function computeLaneLayout(nodes: readonly LaneInput[]): LaneLayoutResult {
  const grouped = new Map<LayerKey, LaneInput[]>();
  for (const node of nodes) {
    const key = inferLayer(node.relPath, node.symbolKind);
    const list = grouped.get(key) ?? [];
    list.push(node);
    grouped.set(key, list);
  }

  const lanes: LayerColumn[] = [];
  const positions = new Map<number, { x: number; y: number }>();
  let laneX = 36;

  for (const meta of LAYER_ORDER) {
    const items = grouped.get(meta.key);
    if (!items || items.length === 0) continue;
    items.sort((a, b) => a.relPath.localeCompare(b.relPath) || a.y - b.y || a.id - b.id);
    const maxCardWidth = items.reduce((max, item) => Math.max(max, item.width), DEFAULT_BUBBLE_WIDTH);
    const laneWidth = maxCardWidth + LANE_PAD_X * 2;
    let cardY = LANE_TOP;
    for (const item of items) {
      positions.set(item.id, { x: Math.round(laneX + LANE_PAD_X), y: Math.round(cardY) });
      cardY += item.height + CARD_GAP;
    }
    lanes.push({
      key: meta.key,
      label: meta.label,
      x: Math.round(laneX),
      width: Math.round(laneWidth),
      height: Math.round(Math.max(260, cardY + 24)),
      nodeIds: items.map((item) => item.id),
    });
    laneX += laneWidth + LANE_GAP;
  }

  return { lanes, positions };
}
