export interface Point {
  x: number;
  y: number;
}

export interface WireGeometry {
  path: string;
  midX: number;
  midY: number;
  backward: boolean;
}

export function computeWirePath(from: Point, to: Point): WireGeometry {
  const dx = to.x - from.x;
  const dy = to.y - from.y;
  const backward = dx < -24;

  if (!backward) {
    const spread = Math.max(48, Math.min(180, Math.abs(dx) * 0.52));
    const c1x = from.x + spread;
    const c1y = from.y;
    const c2x = to.x - spread;
    const c2y = to.y;
    return {
      path: `M ${r(from.x)} ${r(from.y)} C ${r(c1x)} ${r(c1y)}, ${r(c2x)} ${r(c2y)}, ${r(to.x)} ${r(to.y)}`,
      midX: r(0.125 * from.x + 0.375 * c1x + 0.375 * c2x + 0.125 * to.x),
      midY: r(0.125 * from.y + 0.375 * c1y + 0.375 * c2y + 0.125 * to.y),
      backward: false,
    };
  }

  // Loop gently above or below when wiring to a bubble to the left (e.g., feedback / recursive call).
  const arcOffset = dy >= 0 ? -76 : 76;
  const c1x = from.x + 84;
  const c1y = from.y + arcOffset;
  const c2x = to.x - 84;
  const c2y = to.y + arcOffset;
  return {
    path: `M ${r(from.x)} ${r(from.y)} C ${r(c1x)} ${r(c1y)}, ${r(c2x)} ${r(c2y)}, ${r(to.x)} ${r(to.y)}`,
    midX: r((from.x + to.x) / 2),
    midY: r((from.y + to.y) / 2 + arcOffset * 0.75),
    backward: true,
  };
}

function r(value: number): number {
  return Math.round(value * 10) / 10;
}
