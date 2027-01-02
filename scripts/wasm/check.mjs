// node scripts/wasm/check.mjs: every recorded user agent parsed inside WebAssembly gives the same
// result as on the computer, and the module needs nothing from outside. What the computer gets is
// compared with the recording by crates/uasift/tests/golden.rs.
import { execFileSync } from 'node:child_process';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const golden = createRequire(import.meta.url)('../../test/support/golden.js');
const corpus = join(here, 'target', 'corpus.txt');
const uas = golden.lines('core.jsonl.gz').map((l) => l.ua).filter((ua) => !/[\r\n]/.test(ua));
mkdirSync(dirname(corpus), { recursive: true });
writeFileSync(corpus, uas.join('\n'));

const cargo = (args) => execFileSync('cargo', args, {
  cwd: here,
  encoding: 'utf8',
  env: { ...process.env, UASIFT_CORPUS: corpus },
  stdio: ['ignore', 'pipe', 'inherit'],
});
cargo(['build', '--release', '--locked', '--lib', '--target', 'wasm32-unknown-unknown']);
const wasm = new WebAssembly.Module(readFileSync(join(here, 'target/wasm32-unknown-unknown/release/uasift_wasm_check.wasm')));
const imports = WebAssembly.Module.imports(wasm);
if (imports.length > 0) throw new Error(`the module asks for ${JSON.stringify(imports)}`);
const inside = BigInt.asUintN(64, new WebAssembly.Instance(wasm).exports.uasift_digest());
const outside = BigInt(cargo(['run', '--release', '--quiet', '--locked']).trim());
if (inside !== outside) throw new Error(`WebAssembly got ${inside}, the computer ${outside}`);
console.log(`wasm: ${uas.length} user agents with the same results as on the computer, no imports`);
