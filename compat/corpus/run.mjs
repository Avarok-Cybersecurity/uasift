#!/usr/bin/env node
// Compares uasift with ua-parser-js 2.0.11, called as a black box, on user agents that were not
// an input of the specification: two MIT-licensed test collections, minus every string that is
// also in docs/spec/golden. Fails when a result differs for a user agent that is not listed in
// differences.json, and when a listed one no longer differs.
//
//   node compat/corpus/run.mjs <work directory> [--write]

import fs from 'node:fs';
import { createRequire } from 'node:module';
import { SOURCES, userAgents } from './fetch.mjs';

const require = createRequire(import.meta.url);
const golden = require('../../test/support/golden.js');
const oracle = createRequire(new URL('../oracle/package.json', import.meta.url))('ua-parser-js');
const ours = require('@avarok/uasift');

const LIST = new URL('./differences.json', import.meta.url);
const [work, write] = process.argv.slice(2);
if (!work) throw new Error('usage: node compat/corpus/run.mjs <work directory> [--write]');

const seen = new Set(['core.jsonl.gz', 'extensions.jsonl.gz'].flatMap((f) => golden.lines(f).map((l) => l.ua)));
const fields = ({ browser, cpu, device, engine, os }) => ({ browser, cpu, device, engine, os });

function differing(ua) {
  const want = fields(oracle(ua));
  const got = fields(ours(ua));
  const out = {};
  for (const part of Object.keys(want)) {
    for (const key of Object.keys(want[part])) {
      if (want[part][key] !== got[part][key]) {
        out[`${part}.${key}`] = [want[part][key] ?? null, got[part][key] ?? null];
      }
    }
  }
  return Object.keys(out).length === 0 ? undefined : out;
}

const found = {};
let total = 0;
for (const source of SOURCES) {
  const uas = userAgents(source, work).filter((ua) => !seen.has(ua));
  let differ = 0;
  for (const ua of uas) {
    const d = differing(ua);
    if (d) {
      differ += 1;
      found[ua] = d;
    }
    seen.add(ua);
  }
  total += uas.length;
  console.log(`${source.repo}@${source.commit.slice(0, 7)}: ${uas.length - differ}/${uas.length} user agents give the same result`);
}
const count = Object.keys(found).length;
console.log(`unseen user agents: ${total - count}/${total} the same (${((100 * (total - count)) / total).toFixed(2)} %)`);

const text = `${JSON.stringify(found, null, 2)}\n`;
if (write === '--write') {
  fs.writeFileSync(LIST, text);
} else if (text !== fs.readFileSync(LIST, 'utf8')) {
  const listed = JSON.parse(fs.readFileSync(LIST, 'utf8'));
  for (const ua of new Set([...Object.keys(listed), ...Object.keys(found)])) {
    if (JSON.stringify(listed[ua]) !== JSON.stringify(found[ua])) {
      console.error(`not as listed: ${JSON.stringify(ua)}\n  listed ${JSON.stringify(listed[ua])}\n  found  ${JSON.stringify(found[ua])}`);
    }
  }
  process.exit(1);
}
