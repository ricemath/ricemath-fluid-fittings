// Tests the npm package @ricemath/fluid-fittings from an `npm pack` tarball (node --test, offline).
// Runs wasm/build-npm.sh, packs wasm/js, extracts the tarball into a temporary node_modules folder,
// imports the package from there and compares a value of `load()` with the recorded fixture results.
// The fixture results come from RICEMATH_FLUID_FITTINGS_RESULTS, or from the fixture_results example.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtemp, mkdir, readFile, rm, stat } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, before, test } from 'node:test';
import { fileURLToPath, pathToFileURL } from 'node:url';

const ROOT = fileURLToPath(new URL('../../', import.meta.url));
const JS = join(ROOT, 'wasm', 'js');
const NAME = '@ricemath/fluid-fittings';

/** @type {string} */
let work = '';
/** @type {string} */
let tarball = '';
/** @type {string[]} */
let packed = [];
/** @type {string} */
let results = '';
/** @type {any} */
let pkg;

const view = new DataView(new ArrayBuffer(8));
/** @param {number} x @returns {string} */
const toBits = (x) => {
  view.setFloat64(0, x);
  return view.getBigUint64(0).toString(16).padStart(16, '0');
};
/** @param {string} h @returns {number} */
const fromBits = (h) => {
  view.setBigUint64(0, BigInt(`0x${h}`));
  return view.getFloat64(0);
};

before(async () => {
  execFileSync('bash', [join(ROOT, 'wasm', 'build-npm.sh')], { cwd: ROOT, stdio: ['ignore', 'ignore', 'inherit'] });
  work = await mkdtemp(join(tmpdir(), 'fluid-fittings-npm-'));
  const given = process.env.RICEMATH_FLUID_FITTINGS_RESULTS;
  results = given
    ? await readFile(given, 'utf8')
    : execFileSync(
        'cargo',
        ['run', '--quiet', '--release', '-p', 'ricemath-fluid-fittings-wasm', '--example', 'fixture_results'],
        { cwd: ROOT, encoding: 'utf8', maxBuffer: 1 << 28, stdio: ['ignore', 'pipe', 'inherit'] },
      );
  const out = execFileSync('npm', ['pack', '--json', '--pack-destination', work], {
    cwd: JS,
    encoding: 'utf8',
    stdio: ['ignore', 'pipe', 'inherit'],
  });
  const [info] = JSON.parse(out);
  tarball = join(work, info.filename);
  packed = info.files.map((/** @type {{path: string}} */ f) => f.path).sort();
  const target = join(work, 'node_modules', '@ricemath', 'fluid-fittings');
  await mkdir(target, { recursive: true });
  execFileSync('tar', ['-xzf', tarball, '-C', target, '--strip-components=1']);
  const require = createRequire(join(work, 'probe.js'));
  pkg = await import(pathToFileURL(require.resolve(NAME)).href);
});

after(async () => {
  if (work) await rm(work, { recursive: true, force: true });
});

test('build-npm.sh puts the module and the licence files into wasm/js', async () => {
  for (const f of ['fluid-fittings.wasm', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert.ok((await stat(join(JS, f))).size > 0, `${f} is empty`);
  }
  const ignored = execFileSync(
    'git',
    ['check-ignore', 'wasm/js/fluid-fittings.wasm', 'wasm/js/LICENSE-MIT', 'wasm/js/LICENSE-APACHE', 'wasm/js/NOTICE'],
    { cwd: ROOT, encoding: 'utf8' },
  );
  assert.equal(ignored.trim().split('\n').length, 4);
});

test('package.json: public, version of Cargo.toml, files list', async () => {
  const json = JSON.parse(await readFile(join(JS, 'package.json'), 'utf8'));
  const cargo = await readFile(join(ROOT, 'Cargo.toml'), 'utf8');
  const version = /^version\s*=\s*"([^"]+)"/m.exec(cargo)?.[1];
  assert.equal(json.name, NAME);
  assert.equal('private' in json, false);
  assert.equal(json.version, version);
  assert.deepEqual([...json.files].sort(), [
    'LICENSE-APACHE',
    'LICENSE-MIT',
    'NOTICE',
    'README.md',
    'fluid-fittings.d.ts',
    'fluid-fittings.js',
    'fluid-fittings.wasm',
    'number-forms.d.ts',
    'number-forms.js',
  ]);
  assert.deepEqual(json.publishConfig, { access: 'public' });
  assert.equal(json.repository.directory, 'wasm/js');
});

test('package.json: repository, homepage, bugs and version name the Cargo.toml repository', async () => {
  const json = JSON.parse(await readFile(join(JS, 'package.json'), 'utf8'));
  const cargo = await readFile(join(ROOT, 'Cargo.toml'), 'utf8');
  const repo = /^repository\s*=\s*"([^"]+)"/m.exec(cargo)?.[1];
  const version = /^version\s*=\s*"([^"]+)"/m.exec(cargo)?.[1];
  assert.ok(repo, 'Cargo.toml has no repository field');
  assert.equal(json.repository?.url, `git+${repo}.git`, 'field "repository.url" does not match Cargo.toml repository');
  assert.equal(json.repository?.directory, 'wasm/js', 'field "repository.directory" is not "wasm/js"');
  assert.ok(String(json.homepage ?? '').startsWith(repo), 'field "homepage" does not start with the Cargo.toml repository');
  assert.ok(String(json.bugs?.url ?? '').startsWith(repo), 'field "bugs.url" does not start with the Cargo.toml repository');
  assert.ok(Array.isArray(json.keywords) && json.keywords.length > 0, 'field "keywords" is missing or empty');
  assert.equal(json.version, version, 'field "version" does not equal the Cargo.toml version');
});

test('the tarball contains no file that names ricemath-fluid-fittings-rust', async () => {
  const unpacked = join(work, 'unpacked');
  await mkdir(unpacked, { recursive: true });
  execFileSync('tar', ['-xzf', tarball, '-C', unpacked]);
  const old = 'ricemath-fluid-fittings-rust';
  for (const f of packed) {
    const text = await readFile(join(unpacked, 'package', f), 'utf8').catch(() => '');
    assert.ok(!text.includes(old), `file "${f}" names ${old}`);
  }
});

test('the tarball holds the .wasm file and no file outside the files list', () => {
  const pkgJson = JSON.parse(execFileSync('tar', ['-xzOf', tarball, 'package/package.json'], { encoding: 'utf8' }));
  const allowed = new Set([...pkgJson.files, 'package.json']);
  assert.ok(packed.includes('fluid-fittings.wasm'), `no .wasm in ${packed.join(', ')}`);
  for (const f of packed) assert.ok(allowed.has(f), `file outside the files list: ${f}`);
  const listed = execFileSync('tar', ['-tzf', tarball], { encoding: 'utf8' }).trim().split('\n');
  assert.deepEqual(listed.map((l) => l.replace(/^package\//, '')).sort(), packed);
});

test('load() with no argument loads the packaged module; the value equals the fixture result', async () => {
  const m = await pkg.load();
  const line = results
    .split('\n')
    .map((l) => l.split('\t'))
    .find((f) => f[0] === 'R' && f[1] === 'f64' && m.functionNames[Number(f[2])] === 'cv_to_k' && f[6] === '0');
  assert.ok(line, 'no f64 cv_to_k line with status 0 in the fixture results');
  const args = line[4] === '-' ? [] : line[4].split(',').map(fromBits);
  assert.equal(toBits(m.f64.call('cv_to_k', args)), line[5]);
  assert.equal(toBits(m.f64.cvToK(...args)), line[5]);
});

test('load(bytes) still works from the installed package', async () => {
  const require = createRequire(join(work, 'probe.js'));
  const wasm = join(require.resolve(NAME), '..', 'fluid-fittings.wasm');
  const a = await pkg.load(await readFile(wasm));
  const b = await pkg.load();
  assert.equal(a.version, b.version);
  assert.deepEqual(a.functionNames, b.functionNames);
  assert.equal(toBits(a.f64.cvToK(10, 0.1)), toBits(b.f64.cvToK(10, 0.1)));
  assert.throws(() => a.f64.kToKv(-1, 0.1), pkg.FluidFittingsError);
});
