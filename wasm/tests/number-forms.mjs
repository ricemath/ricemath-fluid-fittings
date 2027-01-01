// Number-form coverage and behavior, driven independently by the source list.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
import { load, FluidFittingsError } from '../js/fluid-fittings.js';

const m = await load(await readFile(process.argv[2]));
const root = new URL('../../', import.meta.url);
const lines = (await readFile(new URL('docs/number-forms.tsv', root), 'utf8')).trim().split('\n');
const columns = lines.shift().split('\t');
const rows = lines.map((line) => Object.fromEntries(line.split('\t').map((v, i) => [columns[i], v])));
const withdrawn = new Set((await readFile(new URL('docs/withdrawn.txt', root), 'utf8'))
  .split('\n').map((line) => line.split('\t')[0]).filter((name) => !name.includes('[')));
const page = await readFile(new URL('../js/README.md', import.meta.url), 'utf8');
const camel = (name) => name.replace(/_([a-z])/g, (_, c) => c.toUpperCase());
const plainArgs = (row) => !row.example || row.example === '()' ? [] : row.example.split(',').map((text) => {
  if (text.includes('::')) return 0; // Corner taps and Orifice(Corner) in the list.
  return Number(text.replace(/_f64|_/g, ''));
});
const fraction = (x) => {
  const [digits, exponent = '0'] = String(x).split('e');
  const places = (digits.split('.')[1] ?? '').length - Number(exponent);
  const num = BigInt(digits.replace('.', ''));
  return places >= 0 ? { num, den: 10n ** BigInt(places) } : { num: num * 10n ** BigInt(-places), den: 1n };
};

await test('Given the list, when coverage runs, then every form exists or has a page reason', () => {
  for (const row of rows) {
    if (withdrawn.has(row.function) || !m.functionNames.includes(row.function)) {
      assert.ok(page.includes(`\`${row.function}\``), row.function);
      continue;
    }
    const member = camel(row.function);
    for (const [column, ending] of [['f32', 'F32'], ['ratio', 'Ratio'], ['integer', 'I64']]) {
      assert.equal(typeof m.f64[member + ending], row[column] === '-' ? 'undefined' : 'function', member + ending);
    }
  }
});
for (const row of rows.filter((r) => m.functionNames.includes(r.function) && !withdrawn.has(r.function))) {
  const name = camel(row.function);
  const args = plainArgs(row);
  const isEnum = (i) => row.example.split(',')[i]?.includes('::');
  await test(`Given ${row.function} examples, when forms run, then they agree with plain calls`, () => {
    if (row.f32 !== '-') {
      assert.equal(m.f64[name + 'F32'](...args), m.f32[name](...args.map((x, i) => isEnum(i) ? x : Math.fround(x))));
    }
    if (row.ratio !== '-') {
      const ratios = args.map((x, i) => isEnum(i) ? x : fraction(x));
      assert.equal(m.f64[name + 'Ratio'](...ratios), m.f64[name](...args));
      const integers = args.map((x, i) => isEnum(i) ? x : BigInt(Math.ceil(x)));
      const mixed = ratios.map((x, i) => !isEnum(i) && Number.isInteger(args[i]) ? BigInt(args[i]) : x);
      assert.equal(m.f64[name + 'Ratio'](...mixed), m.f64[name](...args));
      const plain = () => m.f64[name](...integers.map((x) => Number(x)));
      let expected;
      let plainError;
      try { expected = plain(); } catch (error) { plainError = error; }
      if (plainError) {
        assert.ok(plainError instanceof FluidFittingsError);
        assert.throws(() => m.f64[name + 'I64'](...integers), FluidFittingsError);
      } else {
        assert.equal(m.f64[name + 'I64'](...integers), expected);
      }
      const i = args.findIndex((_, j) => !isEnum(j));
      if (i >= 0) {
        for (const bad of [9007199254740993n, { num: 1n, den: 0n }, 1n << 64n, { num: 1n << 64n, den: 1n }]) {
          const input = ratios.slice();
          input[i] = bad;
          assert.throws(() => m.f64[name + 'Ratio'](...input), FluidFittingsError);
        }
      }
    }
  });
}
await test('Given f32 overflow, when the form runs, then it reports an error', () => {
  assert.throws(() => m.f64.pressureDropF32(1e39, 1000, 2), FluidFittingsError);
  assert.throws(() => m.f64.pressureDropF32(1e30, 1000, 1e10), FluidFittingsError);
});

await test('Given large ratio parts, when converted, then rounding is once with ties to even', () => {
  const limit = 1n << 53n;
  const identity = (ratio) => m.f64.pressureDropRatio(ratio, 2n, 1n);
  assert.equal(identity({ num: limit + 1n, den: 1n }), Number(limit));
  assert.equal(identity({ num: limit + 3n, den: 1n }), Number(limit + 4n));
  assert.equal(identity({ num: limit + 1n, den: 3n }), Number((limit + 1n) / 3n));
  assert.equal(identity({ num: -limit - 3n, den: -1n }), Number(limit + 4n));
  assert.equal(identity({ num: (1n << 63n) - 1n, den: (1n << 63n) - 2n }), 1);
  assert.equal(identity({ num: -(1n << 63n), den: -(1n << 63n) }), 1);
  assert.equal(identity({ num: 0n, den: -1n }), 0);
  assert.equal(m.f64.pressureDropI64(limit + 2n, 2n, 1n), Number(limit + 2n));
  assert.equal(m.f64.pressureDropI64(0n, 2n, -(1n << 63n)), 0);
});
await test('Given malformed inputs, when a number form runs, then it reports the input name', () => {
  for (const bad of [1, null, {}, { num: 1n, den: 2 }, { num: 1n, den: -(1n << 63n) - 1n }]) {
    assert.throws(() => m.f64.pressureDropRatio(bad, 1000n, 2n),
      (error) => error instanceof FluidFittingsError && error.input === 'k');
  }
  assert.throws(() => m.f64.pressureDropI64({ num: 1n, den: 1n }, 1000n, 2n), FluidFittingsError);
  for (const bad of [1n, {}, NaN, Infinity, -Infinity]) {
    assert.throws(() => m.f64.pressureDropF32(bad, 1000, 2), FluidFittingsError);
  }
  assert.throws(() => m.f64.pressureDropF32(1), FluidFittingsError);
  assert.throws(() => m.f64.massFlowRatio(0n, 1n, 1n, 1n, 1n, 1n, 1n), FluidFittingsError);
  assert.equal(m.f32.pressureDropRatio(1n, 1000n, 2n), 2000);
  assert.equal(m.f32.pressureDropF32(1, 1000, 2), 2000);
});
