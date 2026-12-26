// Replays the native fixture results (`R` lines of examples/fixture_results.rs) through the module.
// Usage: node replay.mjs <module.wasm> <fixture_results.tsv>. Standard library only.
import { readFile } from 'node:fs/promises';
import { FluidFittingsError, load } from '../js/fluid-fittings.js';

const [wasmPath, resultsPath] = process.argv.slice(2);
if (!wasmPath || !resultsPath) {
  console.error('usage: node replay.mjs <module.wasm> <fixture_results.tsv>');
  process.exit(1);
}

const fail = (text) => {
  console.error(`wasm replay: ${text}`);
  process.exit(1);
};

const view = new DataView(new ArrayBuffer(8));
/** @param {bigint} bits @returns {number} */
const fromBits = (bits) => {
  view.setBigUint64(0, bits);
  return view.getFloat64(0);
};
/** @param {number} x @returns {string} */
const toBits = (x) => {
  view.setFloat64(0, x);
  return view.getBigUint64(0).toString(16).padStart(16, '0');
};

const module = await WebAssembly.compile(await readFile(wasmPath));
const imports = WebAssembly.Module.imports(module);
if (imports.length !== 0) fail(`the module has imports: ${JSON.stringify(imports)}`);
const m = await load(module);

const lines = (await readFile(resultsPath, 'utf8')).split('\n').filter((l) => l !== '');
const end = lines.pop() ?? '';
const declared = /^END (\d+)$/.exec(end);
if (!declared) fail(`the last line is not END <count>: ${end}`);

/** Calls one function and gives [status, results, detail] in the form of an R line. */
const outcome = (precision, name, args) => {
  try {
    const v = precision.call(name, args);
    return [0, Array.isArray(v) ? v.map(toBits).join(',') : toBits(v), '-'];
  } catch (e) {
    if (!(e instanceof FluidFittingsError)) throw e;
    return [e.status, '-', e.input === '' ? '-' : e.input];
  }
};

let rows = 0;
let differences = 0;
const seen = new Set();
const report = (text) => {
  differences += 1;
  if (differences <= 20) console.error(`wasm replay: ${text}`);
};
for (const line of lines) {
  const f = line.split('\t');
  if (f.length !== 8 || f[0] !== 'R') fail(`bad line: ${line}`);
  const [, type, number, label, args, results, status, detail] = f;
  const name = m.functionNames[Number(number)];
  if (name === undefined || (type !== 'f64' && type !== 'f32')) fail(`bad line: ${line}`);
  seen.add(Number(number));
  rows += 1;
  const list = args === '-' ? [] : args.split(',').map((h) => fromBits(BigInt(`0x${h}`)));
  const [s, r, d] = outcome(m[type], name, list);
  if (String(s) !== status || r !== results || d !== detail) {
    report(`${label} ${type} ${name}: native ${status} ${results} ${detail}; wasm ${s} ${r} ${d}`);
  }
}
if (differences > 0) fail(`${differences} rows differ`);
if (rows !== Number(declared[1])) fail(`${rows} lines, but ${end}`);
// A function that docs/withdrawn.txt names whole (no `[meters]` part) has no replayed line.
const withdrawn = new Set(
  (await readFile(new URL('../../docs/withdrawn.txt', import.meta.url), 'utf8'))
    .split('\n')
    .map((l) => l.split('\t')[0])
    .filter((e) => e !== '' && !e.includes('[')),
);
for (let i = 0; i < m.functionNames.length; i += 1) {
  if (!seen.has(i) && !withdrawn.has(m.functionNames[i])) fail(`function ${i} (${m.functionNames[i]}) has no line`);
}

// Three named members give the bits of `call`, and the same error.
const same = (a, b, what) => {
  if (toBits(a) !== toBits(b)) fail(`member ${what} differs from call`);
};
same(m.f64.cvToK(10, 0.1), m.f64.call('cv_to_k', [10, 0.1]), 'f64.cvToK');
same(m.f32.pressureDrop(0.5, 998, 2), m.f32.call('pressure_drop', [0.5, 998, 2]), 'f32.pressureDrop');
try {
  m.f64.kToKv(-1, 0.1);
  fail('member f64.kToKv(-1, 0.1) did not throw');
} catch (e) {
  if (!(e instanceof FluidFittingsError) || e.code !== 'no_value' || !e.reason.startsWith('withdrawn:')) {
    fail(`member f64.kToKv(-1, 0.1) gave ${e}`);
  }
}

console.log(`wasm replay: ${rows} fixture rows with equal bits`);
