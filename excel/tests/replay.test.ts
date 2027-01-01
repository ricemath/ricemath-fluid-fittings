import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/fluid-fittings.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bitFields, fixtures, fromBits, results, toBits, withdrawn } from "./lib/fixtures.ts";

// Excel cells cannot carry bigint inputs; the custom-function metadata exposes double precision.
// Keep the plain coverage strict while accounting explicitly for generated number forms.
const numberFormReason = (member: string): boolean => /(?:F32|Ratio|I64)$/.test(member);

function requireBindings(members: readonly string[], bindings: object): void {
  for (const member of members) {
    if (numberFormReason(member)) continue;
    const name = Object.keys(bindings).find(
      (key): boolean => key.replaceAll("_", "") === member.toLowerCase(),
    );
    assert.ok(name, `missing custom function for f64 member: ${member}`);
    assert.equal(typeof Reflect.get(bindings, name), "function", member);
  }
}

async function checkCoverage(module: Awaited<ReturnType<typeof load>>): Promise<void> {
  requireBindings(
    Object.keys(module.f64).filter((member): boolean => member !== "call"),
    functions,
  );
  const docs = await readFile(new URL("../src/functions.ts", import.meta.url), "utf8");
  const ids = [...docs.matchAll(/@customfunction (\w+)/g)].map((match): string => match[1] ?? "");
  assert.equal(ids.length, module.functionNames.length);
  for (const name of module.functionNames) {
    assert.equal(ids.filter((id): boolean => id === name.toUpperCase()).length, 1, name);
    const member = Object.keys(module.f64).find(
      (key): boolean => key.toLowerCase() === name.replaceAll("_", ""),
    );
    assert.ok(member, `missing f64 member: ${name}`);
  }
  assert.equal(
    Object.keys(module.f64).filter(
      (member): boolean => member !== "call" && !numberFormReason(member),
    ).length,
    module.functionNames.length,
  );
}

await test("Given a missing custom function, when coverage runs, then it fails with the member name", (): void => {
  assert.throws((): void => {
    requireBindings(["massFlow"], {});
  }, /missing custom function for f64 member: massFlow/);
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
  await checkCoverage(module);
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
    assert.equal(typeof binding, "function", `missing custom function: ${name}`);
    const invoke = (): unknown =>
      Reflect.apply(
        binding as (...args: number[]) => number,
        undefined,
        bitFields(args).map(fromBits),
      );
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
  const { whole } = withdrawn();
  for (const name of module.functionNames) {
    assert.ok(covered.has(name) || whole.has(name), `no replay rows: ${name}`);
  }
  const absent = module.functionNames.filter(
    (name): boolean => whole.has(name) && !covered.has(name),
  );
  assert.equal(covered.size + absent.length, Object.keys(functions).length);
  assert.equal(replayed, rows.length);
  assert.ok(replayed > 0);
  t.diagnostic(
    `Replayed all ${String(replayed)} f64 lines across ${String(covered.size)} functions`,
  );
});
