// Tests wasm/js/README.md (the npm page): the Node example runs and prints what its comments say,
// the sections are in order, every link starts with https:// and no line names the old repository.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const ROOT = fileURLToPath(new URL('../../', import.meta.url));
const JS = join(ROOT, 'wasm', 'js');
const WASM =
  process.env.RICEMATH_FLUID_FITTINGS_WASM ?? join(ROOT, 'target', 'wasm', 'ricemath_fluid_fittings_wasm.wasm');
const OLD_NAME = 'ricemath-fluid-fittings' + '-rust';
const SECTIONS = [
  '# @ricemath/fluid-fittings',
  '## Install',
  '## Example (Node)',
  '## Example (browser)',
  '## Functions',
  '## Errors',
  '## Numbers and accuracy',
  '## Documentation',
  '## Licence',
];

/** @param {string} text @returns {string[]} */
const headingsOf = (text) => {
  let fenced = false;
  /** @type {string[]} */
  const out = [];
  for (const line of text.split('\n')) {
    if (line.startsWith('```')) fenced = !fenced;
    else if (!fenced && /^#{1,2} /.test(line)) out.push(line);
  }
  return out;
};

/** @param {string} line @returns {string[]} */
const linksOf = (line) => [...line.matchAll(/\]\(([^)]*)\)|<(\w+:[^>]*)>/g)].map((m) => m[1] ?? m[2]);

/** @param {string} text @returns {string[]} */
const problems = (text) => {
  /** @type {string[]} */
  const bad = [];
  text.split('\n').forEach((line, i) => {
    if (line.includes(OLD_NAME)) bad.push(`line ${i + 1} names the old repository: ${line}`);
    for (const l of linksOf(line)) if (!l.startsWith('https://')) bad.push(`line ${i + 1} link is not https: ${l}`);
  });
  const heads = headingsOf(text);
  if (JSON.stringify(heads) !== JSON.stringify(SECTIONS)) bad.push(`sections are ${JSON.stringify(heads)}`);
  return bad;
};

const readme = readFileSync(join(JS, 'README.md'), 'utf8');

test('first Node example runs on the built package and prints the commented output', () => {
  const start = readme.indexOf('## Example (Node)');
  const m = /```js\n([\s\S]*?)```/.exec(readme.slice(start));
  assert.ok(m, 'no js block in the Node example');
  const code = m[1];
  const expected = [...code.matchAll(/\/\/ prints: (.*)$/gm)].map((x) => x[1]);
  assert.ok(expected.length >= 2, 'the example needs expected output in comments');
  const dir = mkdtempSync(join(tmpdir(), 'fluid-fittings-readme-'));
  try {
    const pkg = join(dir, 'node_modules', '@ricemath', 'fluid-fittings');
    mkdirSync(pkg, { recursive: true });
    for (const f of ['package.json', 'fluid-fittings.js', 'fluid-fittings.d.ts']) copyFileSync(join(JS, f), join(pkg, f));
    copyFileSync(WASM, join(pkg, 'fluid-fittings.wasm'));
    writeFileSync(join(dir, 'example.mjs'), code);
    const out = execFileSync('node', ['example.mjs'], { cwd: dir, encoding: 'utf8' });
    assert.deepEqual(out.trim().split('\n'), expected);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test('sections are in order and every link starts with https://', () => {
  assert.deepEqual(problems(readme), []);
});

test('a line that names the old repository fails and is named', () => {
  const bad = problems(`${readme}\nSee ${OLD_NAME} here.\n`);
  const lineNo = readme.split('\n').length + 1;
  assert.ok(bad.some((p) => p.startsWith(`line ${lineNo} `) && p.includes(OLD_NAME)));
});
