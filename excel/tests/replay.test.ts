import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/fluid-fittings.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bitFields, fixtures, fromBits, results, toBits } from "./lib/fixtures.ts";

await test("Given this row, when exports are inspected, then all 21 bindings exist", (): void => {
  const names = [
    "change_k_basis",
    "pressure_drop",
    "k_from_pressure_drop",
    "bend_rounded",
    "bend_miter",
    "contraction_sudden",
    "contraction_rounded",
    "contraction_conical",
    "contraction_beveled",
    "diffuser_conical",
    "diffuser_curved",
    "diffuser_pipe_reducer",
    "entrance_sharp",
    "entrance_rounded",
    "entrance_angled",
    "entrance_beveled",
    "entrance_beveled_orifice",
    "entrance_distance",
    "exit_normal",
    "expansion_sudden",
    "isa_1932_nozzle_coefficient",
  ];
  for (const name of names) assert.equal(typeof Reflect.get(functions, name), "function", name);
});

await test("Given no results path, when results are read, then replay fails", (): void => {
  const previous = process.env.RICEMATH_FLUID_FITTINGS_RESULTS;
  delete process.env.RICEMATH_FLUID_FITTINGS_RESULTS;
  try {
    assert.throws(results, /RICEMATH_FLUID_FITTINGS_RESULTS/);
  } finally {
    if (previous !== undefined) process.env.RICEMATH_FLUID_FITTINGS_RESULTS = previous;
  }
});

await test("Given empty bit fields, when decoded, then no hex parsing is attempted", (): void => {
  assert.deepEqual(bitFields("-"), []);
  for (const value of [0, -0, Number.MIN_VALUE, Number.MAX_VALUE, Infinity, -Infinity]) {
    assert.ok(Object.is(fromBits(toBits(value)), value));
  }
});

await test("Given native fixture results, when bound functions run, then bits and Excel errors match", async (t): Promise<void> => {
  const rows = results();
  const source = fixtures();
  const wasmPath = process.env.RICEMATH_FLUID_FITTINGS_WASM;
  assert.ok(wasmPath, "RICEMATH_FLUID_FITTINGS_WASM must name the wasm module");
  const module = await load(await readFile(wasmPath));
  setEngine(module);
  setErrorFactory((code, message): Error => new Error(`${code}: ${message}`));
  let replayed = 0;
  let unbound = 0;
  const seen = new Set<string>();
  const covered = new Set<string>();
  for (const row of rows) {
    const [, , number, id, args, expected, status, field] = row;
    assert.ok(number && id && args && expected && status && field);
    assert.ok(!seen.has(id), `duplicate result ${id}`);
    seen.add(id);
    const fixture = source.get(id);
    assert.ok(fixture, id);
    const name = module.functionNames[Number(number)];
    assert.equal(name, fixture[0], id);
    assert.ok(name);
    const binding: unknown = Reflect.get(functions, name);
    if (typeof binding !== "function") {
      unbound += 1;
      continue;
    }
    const invoke = (): unknown => Reflect.apply(binding, undefined, bitFields(args).map(fromBits));
    if (Number(status) === 0) {
      assert.equal(bitFields(expected).length, 1, id);
      const value = invoke();
      assert.equal(typeof value, "number", id);
      assert.equal(toBits(value as number), expected, id);
    } else {
      const kind = Number(status) & 255;
      const code = kind === 1 || kind === 2 ? "#NUM!" : "#VALUE!";
      assert.throws(
        invoke,
        (error: unknown): boolean =>
          error instanceof Error &&
          error.message.startsWith(code) &&
          (field === "-" || error.message.includes(`(${field})`)),
        id,
      );
    }
    replayed += 1;
    covered.add(name);
  }
  assert.equal(
    seen.size,
    [...source.keys()].filter((id): boolean => !id.includes("_f32.tsv:")).length,
  );
  assert.equal(covered.size, Object.keys(functions).length);
  assert.ok(replayed > 0);
  t.diagnostic(
    `Replayed ${String(replayed)} f64 lines; ${String(unbound)} unbound f64 lines counted for part 3`,
  );
});
