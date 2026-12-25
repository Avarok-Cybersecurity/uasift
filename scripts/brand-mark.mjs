// Generates the uasift mark: long strings pass through a sieve of narrowing bars and one answer
// drops out below. Colours come from assets/palette.json (SSOT).
// Usage: node scripts/brand-mark.mjs   (writes assets/mark.svg and assets/mark-ondark.svg)
import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const ASSETS = new URL('../assets/', import.meta.url);
const BAR = 7;
const BARS = [
  [6, 8, 52],
  [14, 21, 36],
  [22, 34, 20],
];
const DROP = { cx: 32, cy: 52, r: 7 };

export function markBody(colors) {
  const bars = BARS.map(
    ([x, y, w]) => `<rect x="${x}" y="${y}" width="${w}" height="${BAR}" rx="${BAR / 2}" fill="${colors.ink}"/>`,
  );
  const drop = `<circle cx="${DROP.cx}" cy="${DROP.cy}" r="${DROP.r}" fill="${colors.dye}"/>`;
  return [...bars, drop].join('\n  ');
}

export function loadPalette() {
  return JSON.parse(readFileSync(new URL('palette.json', ASSETS), 'utf8'));
}

function markSvg(colors, name) {
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64" width="64" height="64" role="img" aria-label="${name}">
  <title>${name}</title>
  ${markBody(colors)}
</svg>
`;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const p = loadPalette();
  writeFileSync(new URL('mark.svg', ASSETS), markSvg(p.mark.light, p.name));
  writeFileSync(new URL('mark-ondark.svg', ASSETS), markSvg(p.mark.dark, p.name));
  console.log('wrote assets/mark.svg, assets/mark-ondark.svg');
}
