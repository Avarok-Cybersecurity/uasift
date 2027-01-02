'use strict';
// Reads the golden files of docs/spec/golden and compares results with them field for field:
// a key whose value is undefined is left out, so a missing key differs from an empty string.

const fs = require('node:fs');
const path = require('node:path');
const zlib = require('node:zlib');

const GOLDEN = path.join(__dirname, '..', '..', 'docs', 'spec', 'golden');

function lines(name) {
  const text = zlib.gunzipSync(fs.readFileSync(path.join(GOLDEN, name))).toString('utf8');
  return text.split('\n').filter((l) => l !== '').map((l) => JSON.parse(l));
}

/** The own enumerable keys of `obj` whose values are not undefined, as a plain object. */
function defined(obj) {
  const out = {};
  for (const key of Object.keys(obj)) if (obj[key] !== undefined) out[key] = obj[key];
  return out;
}

/** The five components of a result in the golden `out` shape. */
function shape(result) {
  return {
    browser: defined(result.browser),
    engine: defined(result.engine),
    os: defined(result.os),
    device: defined(result.device),
    cpu: defined(result.cpu),
  };
}

function same(a, b) {
  return JSON.stringify(sorted(a)) === JSON.stringify(sorted(b));
}

function sorted(v) {
  if (v === null || typeof v !== 'object' || Array.isArray(v)) return v;
  const out = {};
  for (const key of Object.keys(v).sort()) out[key] = sorted(v[key]);
  return out;
}

/** Runs `check(line)` (returning the actual value) over every line, collecting differences. */
function replay(all, expected, check) {
  const failures = [];
  for (const line of all) {
    let actual;
    try {
      actual = check(line);
    } catch (err) {
      actual = `threw ${err && err.message}`;
    }
    if (!same(actual, expected(line))) failures.push({ line, actual });
  }
  return failures;
}

function report(name, total, failures) {
  const shown = failures.slice(0, 15).map((f) =>
    `  ${JSON.stringify(f.line).slice(0, 400)}\n    actual: ${JSON.stringify(f.actual)}`);
  return `${name}: ${total - failures.length}/${total} match\n${shown.join('\n')}`;
}

module.exports = { lines, defined, shape, replay, report, same };
