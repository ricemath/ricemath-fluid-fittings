import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/fluid-fittings.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { toBits, withdrawn } from "./lib/fixtures.ts";

const cases: [string, string, number[]][] = [
  ["long_radius_nozzle_coefficient", "longRadiusNozzleCoefficient", [0.1, 0.05, 1000000.0]],
  ["venturi_nozzle_coefficient", "venturiNozzleCoefficient", [0.1, 0.05]],
  ["nozzle_expansibility", "nozzleExpansibility", [0.1, 0.05, 1e5, 9e4, 1.4]],
  ["orifice_coefficient", "orificeCoefficient", [0.1, 0.05, 1000000.0, 2]],
  ["orifice_expansibility", "orificeExpansibility", [0.1, 0.05, 1e5, 9e4, 1.4]],
  ["orifice_pressure_loss", "orificePressureLoss", [0.1, 0.05, 0.6, 1000]],
  ["orifice_loss_coefficient", "orificeLossCoefficient", [0.1, 0.05, 0.6]],
  ["orifice_quarter_circle_coefficient", "orificeQuarterCircleCoefficient", [0.1, 0.05]],
  ["orifice_coefficient_from_loss", "orificeCoefficientFromLoss", [0.1, 0.05, 10]],
  ["mass_flow", "massFlow", [5, 0.1, 0.05, 100, 998, 0.001, 1]],
  ["differential_pressure", "differentialPressure", [0, 0.1, 0.05, 1, 998, 0.001, 1]],
  ["cv_to_kv", "cvToKv", [1]],
  ["kv_to_cv", "kvToCv", [1]],
  ["k_to_kv", "kToKv", [1, 0.1]],
  ["kv_to_k", "kvToK", [1, 0.1]],
  ["k_to_cv", "kToCv", [1, 0.1]],
  ["cv_to_k", "cvToK", [1, 0.1]],
];

await test("Given part 3, when exports are inspected, then all 17 bindings exist", (): void => {
  for (const [name] of cases) assert.equal(typeof Reflect.get(functions, name), "function", name);
});

const wasmPath = process.env.RICEMATH_FLUID_FITTINGS_WASM;
assert.ok(wasmPath, "RICEMATH_FLUID_FITTINGS_WASM must name the wasm module");
const module = await load(await readFile(wasmPath));
setEngine(module);

const { whole: withdrawnWhole } = withdrawn();

for (const [name, member, input] of cases) {
  // mass_flow is called here with meter code 5, a withdrawn nozzle meter.
  const gone = withdrawnWhole.has(name) || name === "mass_flow";
  await test(`Given two valid inputs, when ${name} runs, then wrapper bits match`, (): void => {
    const binding: unknown = Reflect.get(functions, name);
    const reference: unknown = Reflect.get(module.f64, member);
    assert.equal(typeof binding, "function", name);
    assert.equal(typeof reference, "function", member);
    const second = [...input];
    const index = name === "mass_flow" || name === "differential_pressure" ? 1 : 0;
    second[index] = (second[index] ?? 0) * 1.1;
    if (gone) {
      // A withdrawn function gives the error for every input (docs/WITHDRAWN.md).
      for (const args of [input, second]) {
        assert.throws(
          (): unknown =>
            Reflect.apply(binding as (...args: number[]) => number, undefined, args),
          /#NUM!.*withdrawn/,
          name,
        );
        assert.throws(
          (): unknown =>
            Reflect.apply(reference as (...args: number[]) => number, undefined, args),
          /withdrawn/,
          member,
        );
      }
      return;
    }
    if (name.endsWith("expansibility")) second[3] = second[2] ?? 0;
    if (name === "orifice_pressure_loss") second[3] = 0;
    for (const args of [input, second]) {
      const actual: unknown = Reflect.apply(
        binding as (...args: number[]) => number,
        undefined,
        args,
      );
      const expected: unknown = Reflect.apply(
        reference as (...args: number[]) => number,
        undefined,
        args,
      );
      assert.equal(typeof actual, "number");
      assert.equal(toBits(actual as number), toBits(expected as number), name);
    }
  });
}

await test("Given invalid module inputs, when called, then Excel receives NUM errors", (): void => {
  for (const [name, args, field] of [
    ["long_radius_nozzle_coefficient", [0.1, 0.1, 1e6], "withdrawn"],
    ["orifice_loss_coefficient", [0.1, 0.05, -1], "c"],
    ["mass_flow", [0, 0.1, 0.05, 100, 998, 1e-3, 0], "epsilon"],
    ["cv_to_kv", [-1], "withdrawn"],
  ] as const) {
    const binding: unknown = Reflect.get(functions, name);
    assert.equal(typeof binding, "function", name);
    assert.throws(
      (): unknown => Reflect.apply(binding as (...args: number[]) => number, undefined, [...args]),
      new RegExp(`#NUM!.*${field}`),
      name,
    );
  }
});

await test("Given invalid enum codes, when called, then finite whole ranges are enforced", (): void => {
  for (const code of [NaN, Infinity, -1, 0.5, 6, 2 ** 32]) {
    for (const [name, args] of [
      ["orifice_coefficient", [0.1, 0.05, 1e6, code]],
      ["mass_flow", [code, 0.1, 0.05, 100, 998, 1e-3, 1]],
      ["differential_pressure", [code, 0.1, 0.05, 1, 998, 1e-3, 1]],
    ] as const) {
      const binding: unknown = Reflect.get(functions, name);
      assert.equal(typeof binding, "function", name);
      assert.throws(
        (): unknown =>
          Reflect.apply(binding as (...args: number[]) => number, undefined, [...args]),
        /#NUM!/,
        `${name}: ${String(code)}`,
      );
    }
  }
});
