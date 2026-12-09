// The shell's turn of Chromium's GPU caches (app/lib/gpuCacheTurn.cjs): they are deleted before they open only when
// together they have grown past a limit, never for an update alone - most updates change no shader, and a launch on
// kept programs waits half as long as one on none. Driven on a temp userData; the shell's wiring is pinned by source
// (it runs in Electron), as GPU-CACHE's is.
//
//   SEC1  under the limit every cache is kept       SEC2  past it they are all cleared, and the next launch keeps its own
//   SEC3  the size is every file of every cache     SEC4  missing folders and a userData not made yet are fine
//   SEC5  an rm that throws is logged, never thrown, and the next launch tries again
//   SEC6  main.cjs turns the cache once, by the one instance, before ready, with no version handed
//   SEC7  the limit is half of what the shell lets the cache grow to
import { test, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import { join, basename } from 'node:path';
import { tmpdir } from 'node:os';
import { createRequire } from 'node:module';

const require = createRequire(import.meta.url);
const { CACHE_DIRS, GPU_CACHE_TURN_BYTES, gpuCacheBytes, turnGpuCache } = require('../../app/lib/gpuCacheTurn.cjs');

const roots = [];
afterEach(() => { while (roots.length) fs.rmSync(roots.pop(), { recursive: true, force: true }); });
/** A userData folder holding every cache, `each` bytes of kept programs in it: half at its top, half a folder down. */
function userData(each = 8) {
  const root = fs.mkdtempSync(join(tmpdir(), 'cacheturn-'));
  roots.push(root);
  for (const d of CACHE_DIRS) {
    fs.mkdirSync(join(root, d, 'index-dir'), { recursive: true });
    fs.writeFileSync(join(root, d, 'data_1'), 'k'.repeat(each / 2));
    fs.writeFileSync(join(root, d, 'index-dir', 'the-real-index'), 'k'.repeat(each / 2));
  }
  return root;
}
const present = (root) => CACHE_DIRS.filter((d) => fs.existsSync(join(root, d)));
const quiet = () => {};

test('SEC0: the caches named are every one Electron 45 opens under userData, and the names older builds left', () => {
  for (const d of ['GPUCache', 'DawnWebGPUCache', 'DawnGraphiteCache', 'ShaderCache', 'GrShaderCache', 'GPUPersistentCache']) assert.ok(CACHE_DIRS.includes(d), d);
});

test('SEC1: under the limit every cache is kept, launch after launch - an update alone clears nothing', () => {
  const root = userData(8);
  const total = 8 * CACHE_DIRS.length;
  for (let launch = 0; launch < 3; launch++) {
    assert.deepEqual(turnGpuCache({ userData: root, limit: total + 1, log: quiet }), { turned: false, bytes: total, failed: [] });
    assert.deepEqual(present(root), CACHE_DIRS);
  }
  assert.equal(fs.readFileSync(join(root, CACHE_DIRS[0], 'data_1'), 'utf8'), 'kkkk');
  // at the limit itself: kept
  assert.equal(turnGpuCache({ userData: root, limit: total, log: quiet }).turned, false);
  assert.deepEqual(present(root), CACHE_DIRS);
  // and the shell's own limit, far above a game's programs, keeps them
  assert.deepEqual(turnGpuCache({ userData: root, log: quiet }), { turned: false, bytes: total, failed: [] });
  assert.deepEqual(fs.readdirSync(root).sort(), [...CACHE_DIRS].sort(), 'nothing written beside them: no record is kept');
});

test('SEC2: past the limit every cache is cleared; the next launch keeps what that one compiled', () => {
  const root = userData(8);
  const total = 8 * CACHE_DIRS.length;
  assert.deepEqual(turnGpuCache({ userData: root, limit: total - 1, log: quiet }), { turned: true, bytes: total, failed: [] });
  assert.deepEqual(present(root), []);
  assert.deepEqual(fs.readdirSync(root), [], 'nothing is left and nothing is written');
  fs.mkdirSync(join(root, 'GPUCache'));
  fs.writeFileSync(join(root, 'GPUCache', 'data_1'), 'new');
  assert.deepEqual(turnGpuCache({ userData: root, limit: total - 1, log: quiet }), { turned: false, bytes: 3, failed: [] });
  assert.ok(fs.existsSync(join(root, 'GPUCache', 'data_1')), 'the new programs are kept');
});

test('SEC2b: what else lives in userData is never touched, and never counted', () => {
  const root = userData(8);
  fs.mkdirSync(join(root, 'Saves', 'SAVE0'), { recursive: true });
  fs.writeFileSync(join(root, 'Saves', 'SAVE0', 'SAVETREE.DAT'), 'x'.repeat(5000));
  fs.writeFileSync(join(root, 'config.json'), '{}');
  assert.equal(gpuCacheBytes(root), 8 * CACHE_DIRS.length, 'a save is no cache');
  assert.equal(turnGpuCache({ userData: root, limit: 8 * CACHE_DIRS.length, log: quiet }).turned, false);
  turnGpuCache({ userData: root, limit: 1, log: quiet });
  assert.deepEqual(present(root), []);
  assert.ok(fs.existsSync(join(root, 'Saves', 'SAVE0', 'SAVETREE.DAT')) && fs.existsSync(join(root, 'config.json')));
});

test('SEC3: the size is every file of every cache named, its folders\' files with it', () => {
  const root = fs.mkdtempSync(join(tmpdir(), 'cacheturn-'));
  roots.push(root);
  assert.equal(gpuCacheBytes(root), 0);
  fs.mkdirSync(join(root, 'GPUCache', 'a', 'b'), { recursive: true });
  fs.writeFileSync(join(root, 'GPUCache', 'data_0'), 'x'.repeat(100));
  fs.writeFileSync(join(root, 'GPUCache', 'a', 'f_000001'), 'x'.repeat(30));
  fs.writeFileSync(join(root, 'GPUCache', 'a', 'b', 'f_000002'), 'x'.repeat(7));
  assert.equal(gpuCacheBytes(root), 137);
  fs.mkdirSync(join(root, 'ShaderCache'));
  fs.writeFileSync(join(root, 'ShaderCache', 'data_1'), 'x'.repeat(1000));
  assert.equal(gpuCacheBytes(root), 1137, 'the caches together');
  fs.mkdirSync(join(root, 'Code Cache'));
  fs.writeFileSync(join(root, 'Code Cache', 'js'), 'x'.repeat(9999));
  assert.equal(gpuCacheBytes(root), 1137, 'a folder that is not one of them is not counted');
  assert.equal(turnGpuCache({ userData: root, limit: 1137, log: quiet }).turned, false, 'at the limit: kept');
  assert.deepEqual(turnGpuCache({ userData: root, limit: 1136, log: quiet }), { turned: true, bytes: 1137, failed: [] }, 'a byte over: turned');
  assert.ok(fs.existsSync(join(root, 'Code Cache', 'js')));
});

test('SEC4: missing folders and a userData not made yet are fine: nothing counted, nothing turned, nothing thrown', () => {
  const root = fs.mkdtempSync(join(tmpdir(), 'cacheturn-'));
  roots.push(root);
  assert.deepEqual(turnGpuCache({ userData: root, limit: 0, log: quiet }), { turned: false, bytes: 0, failed: [] });
  const fresh = join(root, 'not-yet');
  assert.deepEqual(turnGpuCache({ userData: fresh, limit: 0, log: quiet }), { turned: false, bytes: 0, failed: [] });
  assert.equal(fs.existsSync(fresh), false, 'and the folder is not made');
  // a file that cannot be read is passed over, the rest counted
  const some = userData(8);
  const blind = { ...fs, statSync: (p, o) => { if (basename(p) === 'data_1') throw new Error('EACCES'); return fs.statSync(p, o); } };
  assert.equal(gpuCacheBytes(some, blind), 4 * CACHE_DIRS.length);
});

test('SEC5: an rm that throws (a file held open) is logged, never thrown out, and the next launch tries again', () => {
  const root = userData(8);
  const logged = [];
  const locked = { ...fs, rmSync: (p, o) => { if (basename(p) === 'GPUCache') throw new Error('EBUSY: resource busy or locked'); return fs.rmSync(p, o); } };
  const did = turnGpuCache({ userData: root, limit: 8, fs: locked, log: (...a) => logged.push(a.join(' ')) });
  assert.deepEqual(did, { turned: false, bytes: 8 * CACHE_DIRS.length, failed: ['GPUCache'] });
  assert.deepEqual(present(root), ['GPUCache'], 'the others are cleared all the same');
  assert.equal(logged.length, 1);
  assert.match(logged[0], /^\[gpu\] GPUCache could not be cleared.*EBUSY/);
  // the held folder still stands past the limit: the next launch, the file let go, clears it
  assert.deepEqual(turnGpuCache({ userData: root, limit: 7, log: quiet }), { turned: true, bytes: 8, failed: [] });
  assert.deepEqual(present(root), []);
});

test('SEC6: main.cjs opens the game store and turns the cache once, by the one instance, before ready - no version handed', () => {
  const main = fs.readFileSync(new URL('../../app/main.cjs', import.meta.url), 'utf8').replace(/^\s*\/\/.*$/gm, '');
  const wire = "\nif (isSingleInstance) { openGame(); turnGpuCache({ userData: app.getPath('userData') }); }";
  assert.equal(main.split(wire).length, 2, 'wired once, as written');
  assert.equal([...main.matchAll(/turnGpuCache\(/g)].length, 1);
  const at = main.indexOf(wire);
  assert.ok(at > main.indexOf('\nconst isSingleInstance = app.requestSingleInstanceLock();'), 'after the lock - a second instance never clears under the first');
  assert.ok(at < main.indexOf('\napp.whenReady()'), 'before ready, before Chromium opens the caches');
});

test('SEC7: the limit is half of what the shell lets the program cache grow to - below it, so the turn comes before Chromium\'s own eviction', () => {
  const main = fs.readFileSync(new URL('../../app/main.cjs', import.meta.url), 'utf8');
  const kb = /\nconst GPU_CACHE_KB = (\d+) \* (\d+);\n/.exec(main);
  assert.ok(kb, 'the shell\'s cache size, as it writes it');
  assert.equal(GPU_CACHE_TURN_BYTES, (Number(kb[1]) * Number(kb[2]) * 1024) / 2);
  assert.equal(GPU_CACHE_TURN_BYTES, 64 * 1024 * 1024);
});
