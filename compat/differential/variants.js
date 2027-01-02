'use strict';
// Generated inputs for the differential run: deterministic (seeded) variations of golden UAs and
// headers. Nothing here is copied from either implementation; the strings are recombined inputs.

function rng(seed) {
  let s = seed >>> 0;
  return () => {
    s = (s + 0x6d2b79f5) >>> 0;
    let t = s;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

const pick = (r, list) => list[Math.floor(r() * list.length)];

function tokens(ua) {
  return ua.split(/(?<=[ ;()])/);
}

function shuffle(r, ua) {
  const t = tokens(ua);
  for (let i = t.length - 1; i > 0; i--) {
    const j = Math.floor(r() * (i + 1));
    [t[i], t[j]] = [t[j], t[i]];
  }
  return t.join('');
}

function splice(r, a, b) {
  const ta = tokens(a);
  const tb = tokens(b);
  return ta.slice(0, Math.floor(r() * ta.length)).concat(tb.slice(Math.floor(r() * tb.length))).join('');
}

function truncate(r, ua) {
  return ua.slice(0, Math.floor(r() * (ua.length + 1)));
}

function recase(r, ua) {
  const mode = Math.floor(r() * 3);
  if (mode === 0) return ua.toUpperCase();
  if (mode === 1) return ua.toLowerCase();
  return [...ua].map((c) => (r() < 0.5 ? c.toUpperCase() : c.toLowerCase())).join('');
}

function pad(r, ua) {
  return pick(r, [' ', '  ', '\t', '\u00a0', '\u2028']) + ua + pick(r, ['', ' ', 'x'.repeat(520)]);
}

const MUTATORS = [shuffle, truncate, recase, pad];

/** `count` UA variants built from `uas` with seed `seed`. */
function uaVariants(uas, count, seed) {
  const r = rng(seed);
  const out = [];
  for (let i = 0; i < count; i++) {
    const a = pick(r, uas);
    out.push(r() < 0.3 ? splice(r, a, pick(r, uas)) : pick(r, MUTATORS)(r, a));
  }
  return out;
}

const HEADER_NAMES = ['sec-ch-ua', 'sec-ch-ua-full-version-list', 'sec-ch-ua-mobile', 'sec-ch-ua-model',
  'sec-ch-ua-platform', 'sec-ch-ua-platform-version', 'sec-ch-ua-arch', 'sec-ch-ua-bitness',
  'sec-ch-ua-form-factors'];

/** `count` random header records: values drawn from the golden header corpus, names re-cased,
 * some arrays, some missing, some junk. */
function headerVariants(records, uas, count, seed) {
  const r = rng(seed);
  const pool = {};
  for (const rec of records) {
    for (const [k, v] of Object.entries(rec)) (pool[k.toLowerCase()] ||= []).push(v);
  }
  const out = [];
  for (let i = 0; i < count; i++) {
    const h = {};
    if (r() < 0.9) h[r() < 0.5 ? 'user-agent' : 'User-Agent'] = pick(r, uas);
    for (const name of HEADER_NAMES) {
      if (r() < 0.5) continue;
      const values = pool[name] || ['""'];
      let v = pick(r, values);
      if (r() < 0.1) v = [v, pick(r, values)];
      if (r() < 0.05) v = pick(r, ['', '""', '?1', '"x86"', '"64"', 'not "quoted', '\\"esc\\"']);
      h[r() < 0.3 ? name.toUpperCase() : name] = v;
    }
    out.push(h);
  }
  return out;
}

module.exports = { uaVariants, headerVariants };
