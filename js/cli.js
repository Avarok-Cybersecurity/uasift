#!/usr/bin/env node
'use strict';
// The `ua-parser-js` command (spec 10): UAs as arguments, or one per line of an input file.

const fs = require('node:fs');
const path = require('node:path');
const readline = require('node:readline');
const { parseArgs } = require('node:util');
const UAParser = require('./index.js');
const { Bots, Emails, ExtraDevices, InApps, Vehicles } = require('./extensions.js');

const EXTENSIONS = [Bots, Emails, ExtraDevices, InApps, Vehicles];
const USAGE = [
  'Usage: npx ua-parser-js <string>',
  '   or  npx ua-parser-js --input-file <filepath> [--output-file <filepath>]',
  '-i, --input-file',
  '-o, --output-file',
].join('\n');

function fail(message) {
  process.stderr.write(`${message}\n`);
  process.exitCode = 1;
}

function argumentsMode(args) {
  const parser = new UAParser(EXTENSIONS);
  const results = args.map((ua) => parser.setUA(ua).getResult());
  process.stdout.write(`${JSON.stringify(results, null, 4)}\n`);
}

function options(args) {
  return parseArgs({
    args,
    options: {
      'input-file': { type: 'string', short: 'i' },
      'output-file': { type: 'string', short: 'o' },
    },
    strict: true,
    allowPositionals: false,
  }).values;
}

/** Relative paths resolve against this script's folder, as 2.0.11's do against its own. */
function resolveFromScript(p) {
  return path.resolve(__dirname, p);
}

async function fileMode(args) {
  let values;
  try {
    values = options(args);
  } catch (err) {
    return fail(`${err.name} [${err.code}]: ${err.message}`);
  }
  if (!values['input-file']) return fail('Input file must be present');
  const input = resolveFromScript(values['input-file']);
  if (!fs.existsSync(input)) return fail(`Input file not found: ${input}`);
  const started = process.hrtime.bigint();
  const parser = new UAParser(EXTENSIONS);
  const parts = [];
  const lines = readline.createInterface({ input: fs.createReadStream(input), crlfDelay: Infinity });
  for await (const line of lines) {
    parts.push(JSON.stringify(parser.setUA(line).getResult(), null, 4));
  }
  const text = `[\n${parts.join(',\n')}\n]`;
  if (values['output-file'] === undefined) {
    process.stdout.write(text);
    return undefined;
  }
  const output = resolveFromScript(values['output-file']);
  fs.writeFileSync(output, text);
  const ms = Number(process.hrtime.bigint() - started) / 1e6;
  process.stdout.write(['Done!', `Number of lines found: ${parts.length}`,
    `Task finished in: ${ms.toFixed(3)}ms`, `Output written to: ${output}`, ''].join('\n'));
  return undefined;
}

function main(args) {
  const first = args[0];
  if (first === undefined) return fail(USAGE);
  if (!first.startsWith('-')) return argumentsMode(args);
  if (first === '-h' || first === '--help') {
    process.stdout.write(`${USAGE}\n`);
    return undefined;
  }
  return fileMode(args).catch((err) => fail(`${err.name}: ${err.message}`));
}

main(process.argv.slice(2));
