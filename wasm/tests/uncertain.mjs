// Tests of the measured inputs of the JavaScript wrapper (records of `{ value, stdDev }`).
// Usage: node uncertain.mjs <module.wasm>. Standard library only.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
import { FluidFittingsError, load } from '../js/fluid-fittings.js';

const wasmPath = process.argv[2] ?? process.env.RICEMATH_FLUID_FITTINGS_WASM;
assert.ok(wasmPath, 'set RICEMATH_FLUID_FITTINGS_WASM to the module path');
const { f64 } = await load(await readFile(wasmPath));
const reference = (await readFile(new URL('../../tests/data/uncertain_reference.tsv', import.meta.url), 'utf8'))
  .split('\n')
  .filter((line) => line !== '' && !line.startsWith('#'))
  .map((line) => line.split('\t'));
const member = (name) => name.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase());
const near = (a, b) => Math.abs(a - b) <= 1e-9 * Math.max(Math.abs(a), Math.abs(b), 1e-300);

test('scenario JavaScript reference calculations', () => {
  assert.ok(reference.length > 30);
  for (const row of reference) {
    const name = row[0];
    const x = [];
    const g = [];
    for (let i = 2; i + 1 < row.length; i += 2) {
      x.push(Number(row[i]));
      g.push(Number(row[i + 1]));
    }
    const plain = f64[member(name)](...x);
    const records = x.map((v, i) => ({ value: v, stdDev: i % 2 === 0 ? 0.001 * Math.abs(v) : 0 }));
    const r = f64[member(name)](...records);
    assert.equal(Object.is(r.value, plain), true, `${name}: value bits`);
    assert.ok(near(r.value, Number(row[1])), `${name}: reference value`);
    let variance = 0;
    g.forEach((gi, i) => {
      assert.ok(near(r.gradient[i], gi) || Math.abs(r.gradient[i] - gi) < 1e-12, `${name}: gradient ${i}`);
      variance += (r.gradient[i] * records[i].stdDev) ** 2;
    });
    assert.ok(Math.abs(r.stdDev - Math.sqrt(variance)) <= 1e-9 * Math.sqrt(variance) + 1e-300, `${name}: variance`);
    const exact = f64[member(name)](...x.map((value) => ({ value, stdDev: 0 })));
    assert.equal(exact.stdDev, 0);
    assert.equal(exact.gradient.length, x.length);
  }
});

test('scenario Plain JavaScript compatibility', () => {
  assert.equal(f64.changeKBasis(0.5, 0.1, 0.05), 0.03125);
  assert.equal(typeof f64.changeKBasis(0.5, 0.1, 0.05), 'number');
  assert.equal(f64.changeKBasis('0.5', 0.1, 0.05), 0.03125);
  assert.throws(() => f64.changeKBasis(0.5, -1, 0.05), (e) => e instanceof FluidFittingsError && e.input === 'd1');
  assert.throws(() => f64.changeKBasis(0.5, 0.1), (e) => e instanceof FluidFittingsError && e.status === 100);
  assert.equal(f64.entranceSharp(), f64.call('entrance_sharp', []));
  // A mixed call equals the plain call in the value.
  assert.equal(f64.changeKBasis(0.5, { value: 0.1, stdDev: 0 }, 0.05).value, 0.03125);
});

test('scenario JavaScript input errors', () => {
  assert.throws(
    () => f64.changeKBasis(0.5, { value: 0.1, std_dev: 0.001 }, 0.05),
    (e) => e instanceof FluidFittingsError && /correlation/.test(e.reason),
  );
  for (const bad of [-1, Infinity, NaN]) {
    assert.throws(
      () => f64.changeKBasis(0.5, { value: 0.1, stdDev: bad }, 0.05),
      (e) => e instanceof FluidFittingsError && e.input === 'std_dev' && e.status === 513,
    );
  }
  assert.throws(
    () => f64.changeKBasis(0.5, { value: -1, stdDev: 0 }, 0.05),
    (e) => e instanceof FluidFittingsError && e.input === 'd1' && /greater than 0/.test(e.reason),
  );
});

test('scenario JavaScript input limits', () => {
  const seen = [];
  const original = console.warn;
  console.warn = (text) => seen.push(text);
  try {
    const r = f64.changeKBasis({ value: 0.5, stdDev: 0.4 }, 0.1, 0.05);
    assert.equal(r.value, 0.03125);
    assert.deepEqual(r.warnings, ['near_limit: k1']);
    assert.deepEqual(seen, ['near_limit: k1']);
    assert.equal(r.gradient.length, 3);
  } finally {
    console.warn = original;
  }
});

test('scenario JavaScript jumps', () => {
  // A seam within two deviations with a step larger than 0.01 u: the only output is unavailable.
  assert.throws(
    () => f64.diffuserConical(0.05, 0.1, { value: 20, stdDev: 0.5 }, 0.02),
    (e) => e instanceof FluidFittingsError && e.code === 'no_value' && e.reason.length > 0,
  );
  // The same call away from the seam works.
  const r = f64.diffuserConical(0.05, { value: 0.1, stdDev: 0.005 }, 20, 0.02);
  assert.ok(Number.isFinite(r.stdDev) && r.gradient.length === 4);
});

test('scenario JavaScript corners: enum arguments stay plain and the gradient is complete', () => {
  const r = f64.massFlow(0, { value: 0.1, stdDev: 0.0005 }, 0.05, 1e4, 998, 1e-3, 0.99);
  assert.equal(r.gradient.length, 6);
  assert.ok(r.stdDev > 0);
  const c = f64.orificeCoefficient({ value: 0.1, stdDev: 0.0005 }, 0.05, 1e5, 0);
  assert.equal(c.gradient.length, 3);
  assert.throws(() => f64.orificeCoefficient({ value: 0.1, stdDev: 0.0005 }, 0.05, 1e5, 9), FluidFittingsError);
});
