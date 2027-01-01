// SVERIF binding contract. Rust supplies independent names, core bits and core errors on stdin.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { FluidFittingsError, load, STATUS } from '../js/fluid-fittings.js';
import { FORMS } from '../js/number-forms.js';

const precision = process.argv[2];
assert.ok(precision === 'f64' || precision === 'f32');
const lines = readFileSync(0, 'utf8').trimEnd().split('\n').map((s) => s.split('\t'));
const api = lines.filter((r) => r[0] === 'API');
const m = await load(readFileSync('target/wasm/ricemath_fluid_fittings_wasm.wasm'));
assert.equal(m.version, lines[0][1]);
assert.deepEqual([...m.functionNames].sort(), api.map((r) => r[1]).sort());
assert.deepEqual(STATUS, { OK: 0, INVALID_INPUT: 1, NO_VALUE: 2, NO_CONVERGENCE: 3,
  NULL_POINTER: 4, PANIC: 5, UNKNOWN_ERROR: 6, BAD_CALL: 100 });
const camel = (name) => name.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase());
const object = m[precision];
const numberForms = FORMS.flatMap((row) => [row.f32, row.ratio, row.integer].filter((name) => name !== undefined));
assert.deepEqual(Object.keys(object).sort(), ['call', ...api.map((r) => camel(r[1])), ...numberForms].sort());
const view = new DataView(new ArrayBuffer(8));
const bits = (v) => { view.setFloat64(0, v); return view.getBigUint64(0).toString(16).padStart(16, '0'); };
const kinds = ['ok', 'invalid_input', 'no_value', 'no_convergence'];
const fault = (call, status, field, reason) => {
  assert.throws(call, (e) => e instanceof FluidFittingsError && e.status === status &&
    e.code === (status === 100 ? 'bad_call' : kinds[status & 255]) &&
    e.input === field && (reason === undefined || e.reason === reason));
};
const seen = new Set();
let count = 0;
for (const [, name, raw, code, field, reason, want] of lines.filter((r) => r[0] === 'ROW')) {
  const args = raw ? raw.split(',').map(Number) : [];
  const status = Number(code);
  if (status === 0) {
    assert.equal(bits(object.call(name, args)), want, `${precision} ${name} call`);
    assert.equal(bits(object[camel(name)](...args)), want, `${precision} ${name} member`);
    const d = m.exports.rm_fluidfittings_wasm_error_ptr();
    assert.ok(new Uint8Array(m.exports.memory.buffer, d, 208).every((v) => v === 0));
  } else {
    seen.add(status & 255);
    fault(() => object.call(name, args), status, field, reason);
    assert.equal(m.exports.rm_fluidfittings_wasm_result_len(), 0);
    fault(() => object[camel(name)](...args), status, field, reason);
  }
  count += 1;
}
assert.deepEqual([...seen].sort(), [1, 2, 3]);
for (const [, name, argumentsText] of api) {
  const names = argumentsText ? argumentsText.split(' ') : [];
  fault(() => object.call(name, Array(names.length + 1).fill(1)), 100, '', 'wrong argument count');
  if (names.length) fault(() => object.call(name, []), 100, '', 'wrong argument count');
  for (let i = 0; i < names.length; i += 1) {
    if (!['meter', 'taps'].includes(names[i])) continue;
    const first = lines.find((r) => r[0] === 'ROW' && r[1] === name && r[3] === '0');
    assert.ok(first);
    for (const bad of [-1, names[i] === 'taps' ? 3 : 6, 1.5, NaN, Infinity]) {
      const args = first[2].split(',').map(Number);
      args[i] = bad;
      fault(() => object.call(name, args), 1 + 256 * (i + 1), names[i], undefined);
    }
  }
}
fault(() => object.call('missing', []), 100, '', 'unknown function name: missing');
const ex = m.exports;
assert.equal(ex.rm_fluidfittings_wasm_function_name(38), 0);
assert.equal(ex.rm_fluidfittings_wasm_args(16_777_217), 0);
const invoke = precision === 'f64' ? ex.rm_fluidfittings_wasm_call : ex.rm_fluidfittings_wasm_call_f32;
assert.equal(invoke(0), 100);
assert.equal(ex.rm_fluidfittings_wasm_result_len(), 0);
ex.rm_fluidfittings_wasm_args(0);
assert.equal(invoke(38), 100);
console.log(`SVERIF wasm ${precision}: ${count} rows; names, bits, boundaries and errors passed`);
