// Checks the names of wasm/js/fluid-fittings.d.ts against the module and the wrapper.
// Usage: node check-types.mjs <module.wasm>. Standard library only.
import { readFile } from 'node:fs/promises';

const wasmPath = process.argv[2];
if (!wasmPath) {
  console.error('usage: node check-types.mjs <module.wasm>');
  process.exit(1);
}
const here = new URL('../js/', import.meta.url);
const problems = [];
const sorted = (set) => [...set].sort();
/** Records a problem for each name that is in `a` and not in `b`. */
const missing = (a, b, from, to) => {
  for (const name of a) if (!b.has(name)) problems.push(`${name} is in ${from}, not in ${to}`);
};

const js = await readFile(new URL('fluid-fittings.js', here), 'utf8');
const dts = await readFile(new URL('fluid-fittings.d.ts', here), 'utf8');
const pkg = JSON.parse(await readFile(new URL('package.json', here), 'utf8'));

if (/^export\s*\{/m.test(js) || /^export\s+default\b/m.test(js)) {
  problems.push('fluid-fittings.js has `export {` or `export default`');
}
const jsNames = new Set(
  [...js.matchAll(/^export\s+(?:async\s+)?(?:const|let|var|class|function)\s+(\w+)/gm)].map((x) => x[1]),
);
const runtime = new Set(Object.keys(await import(new URL('fluid-fittings.js', here))));
missing(jsNames, runtime, 'the source of fluid-fittings.js', 'its exports');
missing(runtime, jsNames, 'the exports of fluid-fittings.js', 'its source');

const dtsNames = new Set(
  [...dts.matchAll(/^export\s+(?:declare\s+)?(?:const|let|var|class|function)\s+(\w+)/gm)].map((x) => x[1]),
);
missing(runtime, dtsNames, 'fluid-fittings.js', 'fluid-fittings.d.ts');
missing(dtsNames, runtime, 'fluid-fittings.d.ts', 'fluid-fittings.js');

const { load } = await import(new URL('fluid-fittings.js', here));
const m = await load(await readFile(wasmPath));
const block = /^export interface Functions(?: extends NumberForms)? \{\n([\s\S]*?)^\}/m.exec(dts);
if (!block) problems.push('fluid-fittings.d.ts has no interface Functions');
const forms = await readFile(new URL('number-forms.d.ts', here), 'utf8');
const declared = new Set([...((block?.[1] ?? '') + forms).matchAll(/^ {2}(\w+)\(/gm)].map((x) => x[1]));
const members = new Set(Object.keys(m.f64).filter((k) => k !== 'call'));
missing(members, declared, 'f64 of the module', 'Functions');
missing(declared, members, 'Functions', 'f64 of the module');
const singleMembers = new Set(Object.keys(m.f32).filter((k) => k !== 'call'));
missing(declared, singleMembers, 'Functions', 'f32 of the module');
missing(singleMembers, declared, 'f32 of the module', 'Functions');
if ([...declared].filter((name) => !/(F32|Ratio|I64)$/.test(name)).length !== m.functionNames.length) {
  problems.push(`Functions has ${declared.size} members, the module ${m.functionNames.length} functions`);
}
for (const key of ['dependencies', 'devDependencies', 'peerDependencies', 'optionalDependencies']) {
  if (pkg[key] !== undefined) problems.push(`package.json has ${key}`);
}
// The package is published to npm (wasm/build-npm.sh, .github/workflows/npm.yml).
if (pkg.private !== undefined) problems.push('package.json has "private"');
if (pkg.publishConfig?.access !== 'public') problems.push('package.json has no publishConfig.access "public"');
if (!Array.isArray(pkg.files) || !pkg.files.includes('fluid-fittings.wasm')) {
  problems.push('the "files" list of package.json does not name fluid-fittings.wasm');
}

if (problems.length > 0) {
  for (const p of problems.slice(0, 20)) console.error(`types check: ${p}`);
  process.exit(1);
}
console.log(
  `types check: ${sorted(runtime).length} value exports, ${declared.size} declared members match both precision objects`,
);
