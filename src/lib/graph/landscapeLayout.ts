export interface LandscapeZoneInput {
  path: string;
  symbolCount: number;
  fileCount: number;
}

export interface LandscapeZoneRect {
  path: string;
  x: number;
  y: number;
  width: number;
  height: number;
  centerX: number;
  centerY: number;
}

export interface LandscapeCurve {
  from: string;
  to: string;
  path: string;
  midX: number;
  midY: number;
}

export function layoutLandscapeZones(
  zones: readonly LandscapeZoneInput[],
  containerWidth = 960,
): { rects: LandscapeZoneRect[]; height: number } {
  if (zones.length === 0) return { rects: [], height: 240 };

  const pad = 16;
  const cols = zones.length <= 2 ? zones.length : zones.length <= 6 ? 3 : 4;
  const usableWidth = Math.max(520, containerWidth);
  const colWidth = (usableWidth - pad * (cols + 1)) / cols;
  const maxSymbols = Math.max(1, ...zones.map((z) => z.symbolCount));

  const rects: LandscapeZoneRect[] = [];
  const colHeights = new Array<number>(cols).fill(pad);

  for (const zone of zones) {
    // Place in shortest column so large zones balance cleanly without gaps.
    let col = 0;
    for (let i = 1; i < cols; i += 1) {
      if (colHeights[i] < colHeights[col]) col = i;
    }
    const weight = Math.sqrt(Math.max(1, zone.symbolCount) / maxSymbols);
    const height = Math.round(92 + weight * 66);
    const x = Math.round(pad + col * (colWidth + pad));
    const y = Math.round(colHeights[col]);
    const width = Math.round(colWidth);
    rects.push({
      path: zone.path,
      x,
      y,
      width,
      height,
      centerX: Math.round(x + width / 2),
      centerY: Math.round(y + height / 2),
    });
    colHeights[col] += height + pad;
  }

  return { rects, height: Math.max(240, ...colHeights) };
}

export function computeZoneCurve(
  from: LandscapeZoneRect,
  to: LandscapeZoneRect,
  bidirectionalOffset = 0,
): LandscapeCurve {
  const dx = to.centerX - from.centerX;
  const dy = to.centerY - from.centerY;
  const dist = Math.hypot(dx, dy) || 1;
  const nx = -dy / dist;
  const ny = dx / dist;
  const bend = Math.min(64, dist * 0.18) + bidirectionalOffset;
  const cx = (from.centerX + to.centerX) / 2 + nx * bend;
  const cy = (from.centerY + to.centerY) / 2 + ny * bend;

  return {
    from: from.path,
    to: to.path,
    path: `M ${from.centerX} ${from.centerY} Q ${Math.round(cx)} ${Math.round(cy)}, ${to.centerX} ${to.centerY}`,
    midX: Math.round(0.25 * from.centerX + 0.5 * cx + 0.25 * to.centerX),
    midY: Math.round(0.25 * from.centerY + 0.5 * cy + 0.25 * to.centerY),
  };
}
