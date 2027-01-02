// Draws one horizontal grouped-bar chart (log scale) as SVG text. A bar whose value is null is
// drawn as the words "n/a" (the library has no such call), never left out silently.
const esc = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');

/**
 * groups: [{ label, bars: [{ series, value }] }]; series: [{ id, label }]; colors: one per
 * series; theme: { surface, text, muted, grid }; fmt: value -> text. Returns { svg, alt }.
 */
export function barChart({ title, subtitle, groups, series, colors, theme: t, fmt }) {
  const W = 900, left = 210, right = 110, top = 70, barH = 14, gap = 3, groupGap = 18, legendW = 170;
  const values = groups.flatMap((g) => g.bars.map((b) => b.value)).filter((v) => v !== null);
  if (values.length === 0) throw new Error(`chart "${title}" has no values`);
  const lo = Math.pow(10, Math.floor(Math.log10(Math.min(...values))));
  const hi = Math.pow(10, Math.ceil(Math.log10(Math.max(...values))) + (Math.max(...values) === lo ? 1 : 0));
  const x = (v) => left + ((Math.log10(v) - Math.log10(lo)) / (Math.log10(hi) - Math.log10(lo))) * (W - left - right);
  const groupH = series.length * (barH + gap) + groupGap;
  const legendRows = Math.ceil(series.length / Math.floor((W - left) / legendW));
  const H = top + groups.length * groupH + 34 + legendRows * 18;
  const axisY = top + groups.length * groupH;
  const out = [];
  out.push(`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${W} ${H}" width="${W}" height="${H}" role="img" aria-label="${esc(title)}">`);
  out.push(`<rect width="${W}" height="${H}" fill="${t.surface}"/>`);
  out.push(`<g font-family="ui-sans-serif, -apple-system, 'Segoe UI', Helvetica, Arial, sans-serif">`);
  out.push(`<text x="20" y="30" font-size="18" font-weight="600" fill="${t.text}">${esc(title)}</text>`);
  out.push(`<text x="20" y="52" font-size="13" fill="${t.muted}">${esc(subtitle)}</text>`);
  for (let p = Math.log10(lo); p <= Math.log10(hi); p++) {
    const gx = x(Math.pow(10, p)).toFixed(1);
    out.push(`<line x1="${gx}" y1="${top - 6}" x2="${gx}" y2="${axisY - groupGap + 6}" stroke="${t.grid}"/>`);
    out.push(`<text x="${gx}" y="${axisY + 4}" font-size="11" text-anchor="middle" fill="${t.muted}">${esc(fmt(Math.pow(10, p)))}</text>`);
  }
  const alt = [];
  groups.forEach((g, gi) => {
    const y0 = top + gi * groupH;
    out.push(`<text x="${left - 10}" y="${y0 + (series.length * (barH + gap)) / 2 + 4}" font-size="13" text-anchor="end" fill="${t.text}">${esc(g.label)}</text>`);
    series.forEach((s, si) => {
      const bar = g.bars.find((b) => b.series === s.id);
      if (bar === undefined) throw new Error(`chart "${title}": ${g.label} has no bar for ${s.id}`);
      const y = y0 + si * (barH + gap);
      if (bar.value === null) {
        out.push(`<text x="${left + 4}" y="${y + barH - 3}" font-size="11" fill="${t.muted}">n/a</text>`);
        alt.push(`${g.label} ${s.label} n/a`);
        return;
      }
      const w = Math.max(1, x(bar.value) - left);
      out.push(`<rect x="${left}" y="${y}" width="${w.toFixed(1)}" height="${barH}" rx="2" fill="${colors[si]}"/>`);
      out.push(`<text x="${(left + w + 6).toFixed(1)}" y="${y + barH - 3}" font-size="11" fill="${t.muted}">${esc(fmt(bar.value))}</text>`);
      alt.push(`${g.label} ${s.label} ${fmt(bar.value)}`);
    });
  });
  const perRow = Math.floor((W - left) / legendW);
  series.forEach((s, si) => {
    const lx = left + (si % perRow) * legendW;
    const ly = axisY + 24 + Math.floor(si / perRow) * 18;
    out.push(`<rect x="${lx}" y="${ly - 9}" width="10" height="10" rx="2" fill="${colors[si]}"/>`);
    out.push(`<text x="${lx + 14}" y="${ly}" font-size="11" fill="${t.text}">${esc(s.label)}</text>`);
  });
  out.push('</g></svg>');
  return { svg: `${out.join('\n')}\n`, alt: alt.join('; ') };
}
