import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { FluidFittingsError, load, STATUS } from "../../wasm/js/fluid-fittings.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import {
  bend_rounded,
  change_k_basis,
  k_from_pressure_drop,
  pressure_drop,
} from "../src/functions.ts";

await test("Given no engine, when accessed, then initialization fails", (): void => {
  assert.throws((): void => {
    engine();
  }, /engine/i);
});

const wasmPath = process.env.RICEMATH_FLUID_FITTINGS_WASM;
assert.ok(wasmPath, "RICEMATH_FLUID_FITTINGS_WASM must name the wasm module");
const module = await load(await readFile(wasmPath));
setEngine(module);

await test(
  "Given wasm f64, when dispatched, then all four results have identical bits",
  (): void => {
    assert.equal(engine(), module);
    for (const v of [0, -2, 2]) {
      assert.ok(Object.is(pressure_drop(0.5, 1000, v), module.f64.pressureDrop(0.5, 1000, v)));
    }
    for (const k of [0, 0.75, 1e100]) {
      assert.ok(Object.is(change_k_basis(k, 0.1, 0.2), module.f64.changeKBasis(k, 0.1, 0.2)));
    }
    for (const v of [-2, 2]) {
      assert.ok(
        Object.is(k_from_pressure_drop(1000, 1000, v), module.f64.kFromPressureDrop(1000, 1000, v)),
      );
    }
    for (const angle of [0.001, 90, 180]) {
      assert.ok(
        Object.is(
          bend_rounded(0.1, 0.2, angle, 0.02),
          module.f64.bendRounded(0.1, 0.2, angle, 0.02),
        ),
      );
    }
  },
);

await test(
  "Given invalid inputs or overflow, when called, then Excel receives NUM errors",
  (): void => {
    assert.throws((): void => {
      pressure_drop(1, 0, 2);
    }, /#NUM!.*rho/);
    assert.throws((): void => {
      k_from_pressure_drop(1, 1000, 0);
    }, /#NUM!.*v/);
    assert.throws((): void => {
      change_k_basis(1, Number.NaN, 1);
    }, /#NUM!.*d1/);
    assert.throws((): void => {
      bend_rounded(1, 1, 181, 0.02);
    }, /#NUM!.*angle/);
    assert.throws((): void => {
      pressure_drop(Number.MAX_VALUE, 1000, 2);
    }, /#NUM!/);
  },
);

await test(
  "Given wrapper failures, when mapped, then the factory receives the Excel code",
  (): void => {
    setErrorFactory((code, message): Error => new Error(`Excel factory ${code}: ${message}`));
    for (const status of [
      STATUS.INVALID_INPUT,
      STATUS.NO_VALUE,
      STATUS.NO_CONVERGENCE,
      STATUS.BAD_CALL,
    ]) {
      const code =
        status === STATUS.INVALID_INPUT || status === STATUS.NO_VALUE ? "#NUM!" : "#VALUE!";
      assert.throws(
        (): void => {
          call((): never => {
            throw new FluidFittingsError(status, "failure", "rho", "reason");
          });
        },
        new RegExp(`^Error: Excel factory ${code}.*rho.*reason`),
      );
    }
    const other = new TypeError("unrelated failure");
    assert.throws(
      (): void => {
        call((): never => {
          throw other;
        });
      },
      (error: unknown): boolean => error === other,
    );
    assert.equal(
      call((): boolean => true),
      true,
    );
  },
);

const gate = await readFile(new URL("../../tools/gate.sh", import.meta.url), "utf8");
const excelGate = gate.slice(gate.indexOf('JS_TOOLS="'));

await test(
  "Given missing tools, when Excel checks run, then they skip without changing files",
  (): void => {
    const files = [
      "package.json",
      "tsconfig.json",
      "eslint.config.mjs",
      "src/engine.ts",
      "src/functions.ts",
      "tests/dispatch.test.ts",
    ];
    const snapshot = (): string[] =>
      files.map((file): string => readFileSync(new URL(`../${file}`, import.meta.url), "utf8"));
    const before = snapshot();
    const output = execFileSync(
      "bash",
      [
        "-c",
        `
      set -euo pipefail
      step() { printf '\n== %s\n' "$*"; }
      have() { echo "SKIPPED: $1 is not installed"; return 1; }
      command() { return 1; }
      ${excelGate}
    `,
      ],
      { encoding: "utf8", env: { ...process.env, RICEMATH_JS_TOOLS: "/nonexistent-excel-tools" } },
    );
    for (const tool of ["tsc", "eslint", "prettier", "node"]) {
      assert.match(output, new RegExp(`SKIPPED: ${tool}`));
    }
    assert.ok(output.endsWith("GATE GREEN\n"));
    assert.deepEqual(snapshot(), before);
  },
);

await test(
  "Given malformed lint exceptions, when checked, then the file and line are reported",
  (): void => {
    const checker = /xargs -0 awk '([\s\S]*?)\n'/.exec(excelGate)?.[1];
    assert.ok(checker, "the gate must always check lint exceptions");
    const directive = "eslint" + "-disable";
    for (const comment of [
      `// ${directive}`,
      `// ${directive}-next-line -- reason`,
      `// ${directive}-next-line no-alert`,
    ]) {
      const result = spawnSync("awk", [checker, "/dev/stdin"], {
        input: `${comment}\n`,
        encoding: "utf8",
      });
      assert.notEqual(result.status, 0);
      assert.match(result.stdout, /\/dev\/stdin:1:/);
    }
    const valid = spawnSync("awk", [checker, "/dev/stdin"], {
      input: `// ${directive}-next-line no-alert -- explanation\n`,
      encoding: "utf8",
    });
    assert.equal(valid.status, 0);
  },
);
