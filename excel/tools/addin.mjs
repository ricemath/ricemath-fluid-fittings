// Add-in tool: functions.json from the JSDoc, manifest check, and the add-in build.
import { spawnSync } from "node:child_process";
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  readFileSync,
  readdirSync,
  writeFileSync,
} from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const WASM = "ricemath_fluid_fittings_wasm.wasm";
const BASE = "https://localhost:3000/";
// The files the build writes, relative to the output folder.
const BUILT = new Set([
  "excel/src/functions.html",
  "excel/src/register.js",
  `excel/src/${WASM}`,
  "excel/generated/functions.json",
  "excel/manifest.xml",
]);

function fail(message) {
  console.error(`addin: ${message}`);
  process.exit(1);
}

function parseFunctions(root) {
  const dir = path.join(root, "src");
  const found = [];
  for (const file of readdirSync(dir)
    .filter((f) => f.endsWith(".ts"))
    .sort()) {
    const text = readFileSync(path.join(dir, file), "utf8");
    for (const [, body] of text.matchAll(/\/\*\*([\s\S]*?)\*\//g)) {
      if (!body.includes("@customfunction")) continue;
      const lines = body.split("\n").map((l) => l.replace(/^\s*\* ?/, "").trim());
      const tagged = lines.findIndex((l) => l.startsWith("@"));
      const description = lines.slice(0, tagged).join(" ").trim();
      const id = /@customfunction\s+(\S+)/.exec(body)?.[1] ?? "";
      if (!description) fail(`${id}: the description is missing`);
      const parameters = [];
      for (const line of lines.filter((l) => l.startsWith("@param "))) {
        const [, name, note] = /^@param\s+(\S+)\s*(.*)$/.exec(line) ?? [];
        if (!note) fail(`${id}: the @param ${name} has no text`);
        parameters.push({ name, description: note, type: "number", dimensionality: "scalar" });
      }
      found.push({
        id,
        name: id,
        description,
        parameters,
        result: id.endsWith("_U")
          ? { type: "any", dimensionality: "matrix" }
          : { type: "number", dimensionality: "scalar" },
      });
    }
  }
  return found;
}

function functionsJson(root, check) {
  const target = path.join(root, "generated/functions.json");
  const text = `${JSON.stringify({ functions: parseFunctions(root) }, null, 2)}\n`;
  if (!check) {
    mkdirSync(path.dirname(target), { recursive: true });
    writeFileSync(target, text);
    return;
  }
  const have = existsSync(target) ? readFileSync(target, "utf8").split("\n") : [];
  const want = text.split("\n");
  const at = want.findIndex((line, i) => line !== have[i]);
  if (at >= 0 || have.length !== want.length) {
    const i = Math.max(at, 0);
    // Name the function that owns the first differing line.
    const owner = want.slice(0, i + 1).findLast((l) => l.includes('"id"')) ?? "";
    fail(`functions.json differs at line ${String(i + 1)} (${owner.trim()}): ${want[i] ?? ""}`);
  }
}

function checkManifest(root, file) {
  const xml = readFileSync(file, "utf8");
  const stack = [];
  for (const [, close, tag, rest] of xml
    .replace(/<!--[\s\S]*?-->/g, "")
    .matchAll(/<(\/?)([\w:]+)([^>]*)>/g)) {
    if (close) {
      if (stack.pop() !== tag) fail(`manifest is not well formed at </${tag}>`);
    } else if (!rest.endsWith("/")) stack.push(tag);
  }
  if (stack.length > 0) fail("manifest is not well formed: unclosed tags");
  const id = /<Id>([^<]*)<\/Id>/.exec(xml)?.[1] ?? "";
  if (!/^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i.test(id))
    fail("Id is not a GUID");
  if (!/id="Functions\.Namespace"\s+DefaultValue="FLUIDFITTINGS"/.test(xml))
    fail("namespace is not FLUIDFITTINGS");
  const pkg = JSON.parse(readFileSync(path.join(root, "package.json"), "utf8"));
  if (/<Version>([^<]*)<\/Version>/.exec(xml)?.[1] !== `${pkg.version}.0`)
    fail("Version is not package.json version plus .0");
  for (const [, url] of xml.matchAll(/(?:DefaultValue|Url)="(https:\/\/localhost:3000\/[^"]*)"/g)) {
    if (!BUILT.has(url.slice(BASE.length))) fail(`resource ${url} is not a file the build writes`);
  }
}

function run(cmd, args) {
  const result = spawnSync(cmd, args, { stdio: "inherit" });
  if (result.status !== 0) fail(`${cmd} failed`);
}

function build(root, out) {
  const repo = path.dirname(root);
  functionsJson(root, true);
  checkManifest(root, path.join(root, "manifest.xml"));
  run("tsc", ["-p", path.join(root, "tsconfig.json"), "--outDir", out, "--rootDir", repo]);
  const put = (from, to) => {
    mkdirSync(path.dirname(path.join(out, to)), { recursive: true });
    copyFileSync(from, path.join(out, to));
  };
  put(path.join(repo, "wasm/js/fluid-fittings.js"), "wasm/js/fluid-fittings.js");
  const wasm = path.join(repo, "target/wasm", WASM);
  if (existsSync(wasm)) put(wasm, `excel/src/${WASM}`);
  else console.log(`SKIPPED: ${wasm} is not built; the module is not copied`);
  put(path.join(root, "src/functions.html"), "excel/src/functions.html");
  put(path.join(root, "generated/functions.json"), "excel/generated/functions.json");
  put(path.join(root, "manifest.xml"), "excel/manifest.xml");
  for (const file of BUILT) {
    if (file.endsWith(".wasm") && !existsSync(wasm)) continue;
    if (!existsSync(path.join(out, file))) fail(`build file missing: ${file}`);
  }
}

const [command, ...rest] = process.argv.slice(2);
const at = rest.indexOf("--root");
const root = at >= 0 ? path.resolve(rest.splice(at, 2)[1] ?? "") : path.dirname(here);
if (command === "functions-json") functionsJson(root, rest.includes("--check"));
else if (command === "check-manifest")
  checkManifest(root, rest[0] ?? path.join(root, "manifest.xml"));
else if (command === "build" && rest[0]) build(root, path.resolve(rest[0]));
else fail("usage: functions-json [--check] | check-manifest [file] | build <out> [--root <excel>]");
