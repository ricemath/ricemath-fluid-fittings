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
  '# @ricemath/fluid-fittings, for JavaScript and TypeScript',
  '## Install',
  '## Quick start',
  '## Functions',
  '## Errors',
  '## Number types',
  '## Measured inputs',
  '## Accuracy',
  '## Release notes',
  '## Help',
  '## Technical notes',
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
    for (const l of linksOf(line)) if (!l.startsWith('https://') && !l.startsWith('#')) bad.push(`line ${i + 1} link is not https: ${l}`);
  });
  const heads = headingsOf(text);
  if (JSON.stringify(heads) !== JSON.stringify(SECTIONS)) bad.push(`sections are ${JSON.stringify(heads)}`);
  return bad;
};

const readme = readFileSync(join(JS, 'README.md'), 'utf8');

/** Pairs each js block with the text block that follows it directly.
 * @param {string} text @returns {{ section: string, code: string, expected: string[] }[]} */
const pairsOf = (text) => {
  const lines = text.split('\n');
  /** @type {{ lang: string, body: string, section: string }[]} */
  const blocks = [];
  let section = '';
  for (let i = 0; i < lines.length; i++) {
    if (/^## /.test(lines[i])) section = lines[i];
    const open = /^```(\w*)$/.exec(lines[i]);
    if (!open) continue;
    const start = i + 1;
    while (lines[i + 1] !== '```') i++;
    i++;
    blocks.push({ lang: open[1], body: lines.slice(start, i + 1).join('\n').replace(/\n?```$/, ''), section });
  }
  /** @type {{ section: string, code: string, expected: string[] }[]} */
  const out = [];
  blocks.forEach((b, i) => {
    const next = blocks[i + 1];
    if (b.lang === 'js' && next && next.lang === 'text') out.push({ section: b.section, code: b.body, expected: next.body.split('\n') });
  });
  return out;
};

/** Runs a program in a folder that holds the package, like node_modules after npm install.
 * @param {string} code @returns {string[]} */
const runInPackage = (code) => {
  const dir = mkdtempSync(join(tmpdir(), 'fluid-fittings-readme-'));
  try {
    const pkg = join(dir, 'node_modules', '@ricemath', 'fluid-fittings');
    mkdirSync(pkg, { recursive: true });
    for (const f of ['package.json', 'fluid-fittings.js', 'fluid-fittings.d.ts', 'number-forms.js', 'number-forms.d.ts']) copyFileSync(join(JS, f), join(pkg, f));
    copyFileSync(WASM, join(pkg, 'fluid-fittings.wasm'));
    writeFileSync(join(dir, 'example.mjs'), code);
    return execFileSync('node', ['example.mjs'], { cwd: dir, encoding: 'utf8' }).trimEnd().split('\n');
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
};

test('each Quick start program runs on the built package and prints the block after it', () => {
  const quick = pairsOf(readme).filter((p) => p.section === '## Quick start');
  assert.equal(quick.length, 2, 'one program with a result and one with an error');
  for (const p of quick) assert.deepEqual(runInPackage(p.code), p.expected);
});

test('each function example runs and prints the block after it', () => {
  const pairs = pairsOf(readme).filter((p) => p.section === '## Functions');
  const names = [...readme.matchAll(/^### `(\w+)`$/gm)].map((x) => x[1]);
  assert.ok(names.length >= 38, `only ${names.length} function sections`);
  const withdrawn = readme.split(/^### /m).slice(1).filter((s) => s.split('\n').slice(1, 4).join('\n').includes('**Withdrawn.**'));
  assert.equal(withdrawn.length, 8, 'eight withdrawn sections, which print no number');
  assert.equal(pairs.length, names.length - withdrawn.length, 'one example for each function section that is not withdrawn');
  const body = pairs.map((p) => `{\n${p.code}\n}`).join('\n');
  const program = `import { load } from '@ricemath/fluid-fittings';\nconst m = await load();\n${body}\n`;
  assert.deepEqual(runInPackage(program), pairs.flatMap((p) => p.expected));
});

test('each function section has all its parts', () => {
  const parts = ['In plain words', 'Call', 'Inputs', 'Result', 'Errors', 'Example', 'Method'];
  for (const sec of readme.split(/^### /m).slice(1)) {
    const body = sec.split(/^## /m)[0];
    for (const p of parts) assert.ok(body.includes(`- **${p}:**`), `${sec.split('\n')[0]} has no ${p}`);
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
