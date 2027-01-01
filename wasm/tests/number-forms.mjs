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
