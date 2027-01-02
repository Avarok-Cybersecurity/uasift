'use strict';
// Header lookup (spec 01 §7, 08 §2.1): names match case-insensitively, the last spelling in
// property order wins, an array is joined with ", ", and undefined, null and [] are absent. A
// WHATWG Headers instance is asked by name (the platform has already joined duplicates).

const env = require('./env.js');

const NAMES = [
  'user-agent',
  'sec-ch-ua',
  'sec-ch-ua-full-version-list',
  'sec-ch-ua-mobile',
  'sec-ch-ua-model',
  'sec-ch-ua-platform',
  'sec-ch-ua-platform-version',
  'sec-ch-ua-arch',
  'sec-ch-ua-bitness',
  'sec-ch-ua-form-factors',
];
const WANTED = new Set(NAMES);

function normaliseValue(value) {
  if (value === undefined || value === null) return undefined;
  if (Array.isArray(value)) return value.length === 0 ? undefined : value.join(', ');
  return value;
}

/** The headers the interface reads, keyed by lower-case name; absent names are left out. An
 * input that is not an object (`null`, a number) gives an empty record. */
function readHeaders(headers) {
  const out = {};
  if (headers === null || typeof headers !== 'object') return out;
  if (env.isHeadersInstance(headers)) {
    for (const name of NAMES) {
      const v = headers.get(name);
      if (v !== null) out[name] = v;
    }
    return out;
  }
  for (const key in headers) {
    const lower = typeof key === 'string' ? key.toLowerCase() : key;
    if (!WANTED.has(lower)) continue;
    const v = normaliseValue(headers[key]);
    if (v === undefined) delete out[lower];
    else out[lower] = v;
  }
  return out;
}

module.exports = { readHeaders, NAMES };
