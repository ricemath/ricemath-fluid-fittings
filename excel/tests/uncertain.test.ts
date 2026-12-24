import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/fluid-fittings.js";
import { setEngine } from "../src/engine.ts";
import * as plain from "../src/functions.ts";
import * as un from "../src/uncertain.ts";

const wasmPath = process.env["RICEMATH_FLUID_FITTINGS_WASM"];
assert.ok(wasmPath, "RICEMATH_FLUID_FITTINGS_WASM must name the wasm module");
setEngine(await load(await readFile(wasmPath)));

type Fn = (...args: number[]) => unknown;
const plainFns = plain as unknown as Record<string, Fn>;
const uncertainFns = un as unknown as Record<string, Fn>;
const table = readFileSync(
  new URL("../../tests/data/uncertain_reference.tsv", import.meta.url),
  "utf8",
)
  .split("\n")
  .filter((line) => line !== "" && !line.startsWith("#"))
  .map((line) => line.split("\t"));
const near = (a: number, b: number): boolean =>
  Math.abs(a - b) <= 1e-9 * Math.max(Math.abs(a), Math.abs(b), 1e-300);

await test("Given the reference table, when the _U functions run, then value and std_dev agree", () => {
  let checked = 0;
  for (const row of table) {
    const name = row[0] ?? "";
    const fn = uncertainFns[`${name}_u`];
    const base = plainFns[name];
    if (fn === undefined || base === undefined) continue;
    const x: number[] = [];
    const g: number[] = [];
    for (let i = 2; i + 1 < row.length; i += 2) {
      x.push(Number(row[i]));
      g.push(Number(row[i + 1]));
    }
    const sd = x.map((v, i) => (i % 2 === 0 ? 0.001 * Math.abs(v) : 0));
    const out = fn(...x, ...sd) as (number | string)[][];
    assert.equal(out.length, 1);
    const cells = out[0] ?? [];
    assert.ok(Object.is(cells[0], base(...x)), `${name}: value bits`);
    assert.ok(near(Number(cells[0]), Number(row[1])), `${name}: reference value`);
    let variance = 0;
    g.forEach((gi, i) => {
      variance += (gi * (sd[i] ?? 0)) ** 2;
    });
    const want = Math.sqrt(variance);
    assert.ok(Math.abs(Number(cells[1]) - want) <= 1e-9 * want + 1e-300, `${name}: std_dev`);
    assert.equal(typeof cells[2], "string");
    checked += 1;
  }
  assert.ok(checked > 20);
});

await test("Given empty deviations, when a _U function runs, then std_dev is 0", () => {
  const out = un.change_k_basis_u(0.5, 0.1, 0.05, 0, 0, 0);
  assert.deepEqual(out, [[0.03125, 0, ""]]);
});

await test("Given a negative deviation, when a _U function runs, then it is refused naming std_dev", () => {
  assert.throws(() => un.change_k_basis_u(0.5, 0.1, 0.05, 0, -1, 0), /std_dev|stdDev/);
});

await test("Given an input near its limit, when a _U function runs, then the note holds near_limit", () => {
  const out = un.change_k_basis_u(0.5, 0.1, 0.05, 0, 0.06, 0);
  assert.match(String(out[0]?.[2]), /near_limit: d1/);
});

await test("Given an integer code, when the _U function runs, then the code has no deviation", () => {
  const out = un.orifice_coefficient_u(0.1, 0.05, 100000, 0, 0, 0, 0);
  assert.ok(Object.is(out[0]?.[0], plain.orifice_coefficient(0.1, 0.05, 100000, 0)));
});

await test("Given the example of docs/excel.md, when it runs, then the row is as printed", () => {
  const out = un.change_k_basis_u(0.5, 0.1, 0.05, 0, 0.001, 0);
  assert.equal(out[0]?.[0], 0.03125);
  assert.ok(Math.abs(Number(out[0]?.[1]) - 0.00125) < 1e-12);
  assert.equal(out[0]?.[2], "");
});
