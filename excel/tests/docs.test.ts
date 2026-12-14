import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { readFile } from "node:fs/promises";
import path from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { load } from "../../wasm/js/fluid-fittings.js";
import { setEngine } from "../src/engine.ts";
import * as fn from "../src/functions.ts";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");
const doc = readFileSync(path.join(root, "docs/excel.md"), "utf8");
const marker = "<!-- expected output of excel/examples/example.ts -->\n";

/** The lines of the fenced block of the given language that follows `from`. */
function block(language: string, from: number): string {
  const open = "```" + language + "\n";
  const start = doc.indexOf(open, from);
  assert.notEqual(start, -1, `no ${language} block`);
  const end = doc.indexOf("```\n", start + open.length);
  assert.notEqual(end, -1, `the ${language} block is not closed`);
  return doc.slice(start + open.length, end);
}

function exampleOutput(): string {
  const module = process.env.RICEMATH_FLUID_FITTINGS_WASM;
  assert.ok(module, "RICEMATH_FLUID_FITTINGS_WASM is not set");
  const result = spawnSync(
    "node",
    ["--experimental-strip-types", path.join(root, "excel/examples/example.ts"), module],
    { encoding: "utf8" },
  );
  assert.equal(result.status, 0, result.stderr);
  return result.stdout;
}

await test("Given the example, when it runs, then each output line equals the document", (): void => {
  const at = doc.indexOf(marker);
  assert.notEqual(at, -1, "the marker line is missing");
  const expected = block("text", at + marker.length).split("\n");
  const actual = exampleOutput().split("\n");
  const count = Math.max(expected.length, actual.length);
  for (let i = 0; i < count; i += 1) {
    assert.equal(actual[i], expected[i], `output line ${String(i + 1)} differs from docs/excel.md`);
  }
});

await test("Given the document, when the ts block is read, then it equals the example source", (): void => {
  const source = readFileSync(path.join(root, "excel/examples/example.ts"), "utf8");
  assert.equal(block("ts", 0), source);
});

await test("Given functions.json, when the document is read, then it names every id", (): void => {
  const json = JSON.parse(
    readFileSync(path.join(root, "excel/generated/functions.json"), "utf8"),
  ) as { functions: { id: string }[] };
  assert.equal(json.functions.length, 38);
  for (const { id } of json.functions) {
    assert.ok(doc.includes(`FLUIDFITTINGS.${id}\``), `the document lacks ${id}`);
  }
});

await test("Given the document, when read, then it has its sections and no TODO", (): void => {
  for (const title of ["Install", "Quick start", "Functions", "Errors", "Number types"]) {
    assert.ok(doc.includes(`\n## ${title}\n`), `section ${title} is missing`);
  }
  for (const title of ["Accuracy", "Release notes", "Help", "Technical notes"]) {
    assert.ok(doc.includes(`\n## ${title}\n`), `section ${title} is missing`);
  }
  for (const title of ["How it works", "Build and sideload", "Lint and tests", "Example"]) {
    assert.ok(doc.includes(`\n### ${title}\n`), `section ${title} is missing`);
  }
  assert.ok(doc.includes("owner steps"));
  assert.ok(doc.includes("<!-- user-page -->"));
  assert.ok(!doc.includes("TODO"));
});

await test("Given each function, when its section is read, then it has each part", (): void => {
  const parts = ["In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"];
  const ids = [...doc.matchAll(/^### `([A-Z0-9_]+)`$/gm)].map((m): string => m[1] ?? "");
  assert.equal(ids.length, 38);
  for (const id of ids) {
    const start = doc.indexOf(`### \`${id}\`\n`);
    const next = doc.indexOf("\n## ", start);
    const body = doc.slice(start, next === -1 ? undefined : next);
    for (const part of parts) {
      assert.ok(body.includes(`- **${part}:**`), `${id} has no ${part}`);
    }
  }
});

await test("Given each example block, when the formula is replayed, then it equals the page", async (): Promise<void> => {
  const module = process.env.RICEMATH_FLUID_FITTINGS_WASM;
  assert.ok(module, "RICEMATH_FLUID_FITTINGS_WASM is not set");
  setEngine(await load(await readFile(module)));
  const table = fn as unknown as Record<string, (...x: number[]) => number>;
  const found = [
    ...doc.matchAll(/<!-- example-check -->\n```text\n(.*)\n```\n```text\n(.*)\n```\n/g),
  ];
  assert.ok(found.length >= 40, "too few example blocks");
  for (const [, formula = "", expected = ""] of found) {
    const parsed = /^=FLUIDFITTINGS\.(\w+)\((.*)\)$/.exec(formula);
    assert.ok(parsed, `bad formula ${formula}`);
    const run = table[(parsed[1] ?? "").toLowerCase()];
    assert.ok(run, `no function for ${formula}`);
    const text = parsed[2] ?? "";
    const argv = text === "" ? [] : text.split(",").map(Number);
    let shown: string;
    try {
      shown = String(Number(run(...argv).toPrecision(12)));
    } catch (error) {
      assert.ok(error instanceof Error);
      assert.ok(expected.startsWith("#"), `${formula} failed: ${error.message}`);
      shown = error.message.slice(0, expected.length);
    }
    assert.equal(shown, expected, `${formula} differs from the page`);
  }
});
