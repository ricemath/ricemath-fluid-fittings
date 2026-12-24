import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const excel = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const tool = path.join(excel, "tools/addin.mjs");

function run(...args: string[]): { status: number | null; stderr: string } {
  const result = spawnSync("node", [tool, ...args], { encoding: "utf8" });
  return { status: result.status, stderr: result.stderr };
}

function copyExcel(): string {
  const dir = mkdtempSync(path.join(tmpdir(), "addin-"));
  for (const name of ["src", "generated", "package.json", "manifest.xml"]) {
    cpSync(path.join(excel, name), path.join(dir, name), { recursive: true });
  }
  return dir;
}

await test("functions.json matches the JSDoc and holds 74 functions", () => {
  assert.equal(run("functions-json", "--check").status, 0);
  const json = JSON.parse(readFileSync(path.join(excel, "generated/functions.json"), "utf8")) as {
    functions: unknown[];
  };
  assert.equal(json.functions.length, 74);
});

await test("one changed @param makes --check fail and name the function", () => {
  const dir = copyExcel();
  const file = path.join(dir, "src/functions.ts");
  const text = readFileSync(file, "utf8").replace(
    "@param k1 Dimensionless loss coefficient, finite and nonnegative.",
    "@param k1 A changed text.",
  );
  writeFileSync(file, text);
  const result = run("functions-json", "--check", "--root", dir);
  assert.notEqual(result.status, 0);
  assert.match(result.stderr, /CHANGE_K_BASIS/);
});

await test("a @param without text fails and names the function", () => {
  const dir = copyExcel();
  const file = path.join(dir, "src/functions.ts");
  writeFileSync(
    file,
    readFileSync(file, "utf8").replace(/@param d2 New diameter.*\n/, "@param d2\n"),
  );
  const result = run("functions-json", "--root", dir);
  assert.notEqual(result.status, 0);
  assert.match(result.stderr, /CHANGE_K_BASIS/);
});

await test("the manifest passes; a wrong namespace or a missing resource fails", () => {
  assert.equal(run("check-manifest").status, 0);
  const dir = copyExcel();
  const file = path.join(dir, "manifest.xml");
  const original = readFileSync(file, "utf8");
  writeFileSync(file, original.replace('DefaultValue="FLUIDFITTINGS"', 'DefaultValue="OTHER"'));
  assert.notEqual(run("check-manifest", file, "--root", dir).status, 0);
  writeFileSync(file, original.replace("excel/src/register.js", "excel/src/missing.js"));
  assert.match(run("check-manifest", file, "--root", dir).stderr, /missing\.js/);
});

await test("the map of register.ts holds every id of functions.json and no other", () => {
  const json = JSON.parse(readFileSync(path.join(excel, "generated/functions.json"), "utf8")) as {
    functions: { id: string }[];
  };
  const source = readFileSync(path.join(excel, "src/register.ts"), "utf8");
  const mapped = [...source.matchAll(/\["([A-Z0-9_]+)",\s*(?:fn|un)\./g)].map((m) => m[1]);
  assert.deepEqual([...mapped].sort(), json.functions.map((f) => f.id).sort());
});
