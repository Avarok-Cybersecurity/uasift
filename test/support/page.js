'use strict';
// Runs `body` in a fresh Node process whose `window` is installed by `prelude` before the package
// loads: the parser takes window.navigator when it loads, as 2.0.11 does, so a page has to exist
// first. `body` sees `UAParser` and returns a JSON-able value (or a Promise of one).

const { spawnSync } = require('node:child_process');

function inPage(prelude, body) {
  const source = `${prelude};\nconst UAParser = require('@avarok/uasift');\n` +
    `Promise.resolve((() => { ${body} })()).then((v) => process.stdout.write(JSON.stringify(v)));`;
  const run = spawnSync(process.execPath, ['-e', source], { cwd: __dirname, encoding: 'utf8' });
  if (run.status !== 0) throw new Error(`page process failed: ${run.stderr}`);
  return JSON.parse(run.stdout);
}

module.exports = { inPage };
