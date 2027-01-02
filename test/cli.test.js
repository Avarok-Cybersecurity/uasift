'use strict';
// spec 10: the command-line program, run as a child process.

const test = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { spawnSync } = require('node:child_process');

const CLI = path.join(__dirname, '..', 'js', 'cli.js');
const run = (...args) => spawnSync(process.execPath, [CLI, ...args], { encoding: 'utf8' });

const USAGE = 'Usage: npx ua-parser-js <string>\n' +
  '   or  npx ua-parser-js --input-file <filepath> [--output-file <filepath>]\n' +
  '-i, --input-file\n-o, --output-file\n';

function tmp(name, text) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'uasift-cli-'));
  const file = path.join(dir, name);
  if (text !== undefined) fs.writeFileSync(file, text);
  return { dir, file };
}

test('arguments mode: every argument is a UA, printed with a 4-space indent', () => {
  const out = run('curl/8.0', '-h', '  lead', ' ');
  assert.strictEqual(out.status, 0);
  const parsed = JSON.parse(out.stdout);
  assert.deepStrictEqual(parsed.map((r) => r.ua), ['curl/8.0', '-h', 'lead', '']);
  assert.deepStrictEqual(parsed[0].browser, { name: 'curl', version: '8.0', major: '8', type: 'cli' });
  assert.ok(out.stdout.startsWith('[\n    {\n        "ua": "curl/8.0",'));
  assert.ok(out.stdout.endsWith(']\n'));
});

test('arguments mode uses Bots, Emails, ExtraDevices, InApps and Vehicles', () => {
  const [bot, mail] = JSON.parse(run('Googlebot/2.1', 'Thunderbird/115.0').stdout);
  assert.strictEqual(bot.browser.type, 'crawler');
  assert.strictEqual(mail.browser.type, 'email');
});

test('help prints the four usage lines and exits 0', () => {
  for (const flag of ['-h', '--help']) {
    const out = run(flag, 'ignored');
    assert.strictEqual(out.status, 0);
    assert.strictEqual(out.stdout, USAGE);
  }
});

test('no argument exits 1', () => {
  assert.strictEqual(run().status, 1);
});

test('file mode: option errors are Node parseArgs errors on stderr, exit 1', () => {
  const cases = [
    [['-x'], "TypeError [ERR_PARSE_ARGS_UNKNOWN_OPTION]: Unknown option '-x'"],
    [['--version'], "TypeError [ERR_PARSE_ARGS_UNKNOWN_OPTION]: Unknown option '--version'"],
    [['-i', 'a', 'pos'], "TypeError [ERR_PARSE_ARGS_UNEXPECTED_POSITIONAL]: Unexpected argument 'pos'. This command does not take positional arguments"],
    [['-i'], "TypeError [ERR_PARSE_ARGS_INVALID_OPTION_VALUE]: Option '-i, --input-file <value>' argument missing"],
  ];
  for (const [args, first] of cases) {
    const out = run(...args);
    assert.strictEqual(out.status, 1, args.join(' '));
    assert.ok(out.stderr.startsWith(first), out.stderr);
  }
});

test('file mode: missing and absent input files', () => {
  const none = run('-o', '/dev/null');
  assert.strictEqual(none.status, 1);
  assert.strictEqual(none.stderr, 'Input file must be present\n');
  const empty = run('--input-file=');
  assert.strictEqual(empty.stderr, 'Input file must be present\n');
  const { file } = tmp('absent.txt');
  const gone = run('-i', file);
  assert.strictEqual(gone.status, 1);
  assert.strictEqual(gone.stderr, `Input file not found: ${file}\n`);
});

test('file mode: readline lines, the bracketed output with no final newline', () => {
  const { file } = tmp('in.txt', 'curl/1\r\n\nx\rlast');
  const out = run('-i', file);
  assert.strictEqual(out.status, 0);
  assert.deepStrictEqual(JSON.parse(out.stdout).map((r) => r.ua), ['curl/1', '', 'x', 'last']);
  assert.ok(out.stdout.startsWith('[\n{\n    "ua": "curl/1",'));
  assert.ok(out.stdout.endsWith('}\n]'));
  const blank = tmp('empty.txt', '');
  assert.strictEqual(run('-i', blank.file).stdout, '[\n\n]');
  const trailing = tmp('t.txt', 'x\n\n');
  assert.strictEqual(JSON.parse(run('-i', trailing.file).stdout).length, 2);
});

test('file mode with -o: the same bytes to the file, four lines on stdout', () => {
  const { dir, file } = tmp('in.txt', 'curl/1\nwget/1.2\n');
  const outFile = path.join(dir, 'out.json');
  const out = run('-i', file, '--output-file', outFile, '-o', outFile);
  assert.strictEqual(out.status, 0);
  const lines = out.stdout.split('\n');
  assert.strictEqual(lines[0], 'Done!');
  assert.strictEqual(lines[1], 'Number of lines found: 2');
  assert.match(lines[2], /^Task finished in: \d+\.\d{3}ms$/);
  assert.strictEqual(lines[3], `Output written to: ${outFile}`);
  assert.strictEqual(fs.readFileSync(outFile, 'utf8'), run('-i', file).stdout);
});

test('file mode: a directory as input fails', () => {
  const { dir } = tmp('x');
  assert.notStrictEqual(run('-i', dir).status, 0);
});

test('relative paths resolve against the script folder, not the working directory', () => {
  const name = `uasift-cli-rel-${process.pid}.txt`;
  const beside = path.join(path.dirname(CLI), name);
  fs.writeFileSync(beside, 'curl/1\n');
  try {
    const out = spawnSync(process.execPath, [CLI, '-i', name], { encoding: 'utf8', cwd: os.tmpdir() });
    assert.strictEqual(out.status, 0, out.stderr);
    assert.strictEqual(JSON.parse(out.stdout)[0].ua, 'curl/1');
  } finally {
    fs.rmSync(beside);
  }
});
