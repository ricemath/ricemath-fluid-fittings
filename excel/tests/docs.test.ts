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
  for (const title of ["Status", "Functions", "Errors", "How it works", "Build and sideload"]) {
    assert.ok(doc.includes(`\n## ${title}\n`), `section ${title} is missing`);
  }
  for (const title of ["Lint and tests", "Example"]) {
    assert.ok(doc.includes(`\n## ${title}\n`), `section ${title} is missing`);
  }
  assert.ok(doc.includes("owner steps"));
  assert.ok(!doc.includes("TODO"));
});
