// The user agents in two MIT-licensed test collections (sources.json), read from a shallow
// clone at the pinned commit. Neither was an input of docs/spec.

import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';

export const SOURCES = JSON.parse(fs.readFileSync(new URL('./sources.json', import.meta.url), 'utf8'));

const PHP_STRING = /'ua' => '((?:[^'\\]|\\.)*)'/g;
const YAML_HEADER = /(?:headers: |User-Agent: )('(?:[^']|'')*'|"(?:[^"\\]|\\.)*"|[^\n'"{][^\n]*)/gi;

const READERS = {
  '.php': (text) => [...text.matchAll(PHP_STRING)].map((m) => m[1].replace(/\\(['\\])/g, '$1')),
  '.yaml': (text) => [...text.matchAll(YAML_HEADER)].map((m) => unquote(m[1]).replace(/^User-Agent: /i, '')),
};

/** A YAML scalar; a double-quoted one that uses an escape JSON has not is kept as written. */
function unquote(scalar) {
  if (scalar.startsWith("'")) return scalar.slice(1, -1).replaceAll("''", "'");
  if (!scalar.startsWith('"')) return scalar;
  return /\\[^"\\/bfnrtu]/.test(scalar) ? scalar.slice(1, -1) : JSON.parse(scalar);
}

function filesBelow(dir) {
  return fs.readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const file = path.join(dir, entry.name);
    return entry.isDirectory() ? filesBelow(file) : [file];
  });
}

function clone(source, dir) {
  if (fs.existsSync(path.join(dir, '.git'))) return;
  fs.mkdirSync(dir, { recursive: true });
  const git = (...args) => execFileSync('git', ['-C', dir, ...args], { stdio: 'pipe' });
  git('init', '--quiet');
  git('fetch', '--quiet', '--depth', '1', `https://github.com/${source.repo}`, source.commit);
  git('checkout', '--quiet', 'FETCH_HEAD');
}

/** The distinct user agents of `source`, cloned below `work` unless it is there already. */
export function userAgents(source, work) {
  const dir = path.join(work, source.id);
  clone(source, dir);
  const found = filesBelow(path.join(dir, source.directory))
    .filter((file) => path.extname(file) in READERS)
    .flatMap((file) => READERS[path.extname(file)](fs.readFileSync(file, 'utf8')));
  if (found.length === 0) throw new Error(`${source.repo}: no user agents in ${source.directory}`);
  return [...new Set(found)];
}
