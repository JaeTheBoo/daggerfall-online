// The forge's layer strips shipped as WebP by a production build:
//
//   W1  the address a strip is fetched from: its WebP only where the build sets the flag, every other studio path as named
//   W2  the decode names its Blob by the bytes' signature, PNG, WebP or JPEG
//   W3  the build's swap, and its refusal of a cache that does not match the strips it would ship, before it swaps any
//   W4  the encoder and the build agree: what the encoder caches, the build ships; a changed strip is encoded again, a
//       gone one leaves the cache
//   W5  the deploy encodes into a cache it keeps between runs, then builds with it; the next release only where its tree
//       has the encoder
//
// The pictures are the test's own: no game data.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { writePng } from '../../../tools/pngIO.mjs';
import { FORGE_WEBP, servedStudioPath } from '../../../src/systems/studioArt/forgeWebp.js';
import { STUDIO_DIR, studioUrl } from '../../../src/systems/studioArt/studioArt.js';
import { LAYER_DIR, layerPath } from '../../../src/systems/studioArt/forgeLayers.js';
import { decodePng, pictureType } from '../../../src/systems/textureReplacement.js';
import { forgeWebp, forgeWebpPlan, FORGE_WEBP_CACHE, FORGE_WEBP_MANIFEST } from '../../../scripts/forgeWebp.mjs';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..', '..', '..');
const read = (path) => readFileSync(join(ROOT, path), 'utf8');
/** A 2 x 1 lossless WebP, a clear texel beside an opaque one. */
const WEBP = Uint8Array.from(Buffer.from('UklGRiAAAABXRUJQVlA4TBQAAAAvAQAAEA9wCo8reNRj/4NDBSL6Hw==', 'base64'));
const png = (seed) => writePng({ width: 3, height: 2, data: Uint8Array.from({ length: 24 }, (_, i) => (i * 37 + seed) & 255) });
const sha = (bytes) => createHash('sha256').update(bytes).digest('hex');
const pillow = spawnSync('python3', ['-I', '-c', 'import PIL']).status === 0;

test('W1 a strip is asked for as WebP only where the build ships WebP; every other studio path, and every path in dev and the tests, as the listing names it (mutants: every studio PNG mapped; the flag on by default)', () => {
  assert.equal(FORGE_WEBP, false, 'nothing set the flag here');
  const strip = layerPath('male', 'body', 'walk'), depth = layerPath('female', 'body', 'walk', true);
  assert.equal(servedStudioPath(strip), strip);
  assert.equal(servedStudioPath(strip, true), `${LAYER_DIR}/male/body_walk.webp`);
  assert.equal(servedStudioPath(depth, true), `${LAYER_DIR}/female/body_walk_z.webp`);
  for (const other of ['index.json', 'forge/doll/233_0-0.png', 'forge/WEAPON02/layers/WEAPON02.CIF_1-2_hand.png', 'trashBattery/38181_1-0.png',
    `${LAYER_DIR}/male/notes.txt`, 'forge/layersx/body_walk.png']) assert.equal(servedStudioPath(other, true), other, other);
  assert.equal(studioUrl(strip, 'http://site/'), `http://site/${STUDIO_DIR}/${LAYER_DIR}/male/body_walk.png`, 'the tests and dev fetch the PNG');
  // the flag the plugin defines is the one the game reads
  assert.deepEqual(forgeWebp({ cache: '/c' }).config(), { define: { 'import.meta.env.FORGE_WEBP': '"1"' } });
  assert.match(read('src/systems/studioArt/forgeWebp.js'), /export const FORGE_WEBP = import\.meta\.env\?\.FORGE_WEBP === '1';/);
  assert.match(read('src/systems/studioArt/studioArt.js'), /\$\{STUDIO_DIR\}\/\$\{servedStudioPath\(path\)/, 'every studio fetch goes through the one mapping');
});

test('W2 the decode names its Blob by the bytes\' signature - a PNG, a WebP, a JPEG - and a PNG when they name none (mutant: always image/png)', async (t) => {
  assert.equal(pictureType(png(1)), 'image/png');
  assert.equal(pictureType(WEBP), 'image/webp');
  assert.equal(pictureType(WEBP.slice().buffer), 'image/webp', 'an ArrayBuffer');
  assert.equal(pictureType(Uint8Array.from([0xff, 0xd8, 0xff, 0xe0, 0, 16])), 'image/jpeg');
  const padded = new Uint8Array(8 + WEBP.length);
  padded.set(WEBP, 8);
  assert.equal(pictureType(padded.subarray(8)), 'image/webp', 'a view reads from its own start');
  assert.equal(pictureType(padded), 'image/png');
  assert.equal(pictureType(Buffer.from('RIFF\0\0\0\0WAVEfmt ', 'latin1')), 'image/png', 'a RIFF that holds no WebP');
  assert.equal(pictureType(WEBP.subarray(0, 11)), 'image/png', 'cut short');
  assert.equal(pictureType(new Uint8Array(0)), 'image/png');

  const seen = [];
  const saved = { createImageBitmap: globalThis.createImageBitmap, OffscreenCanvas: globalThis.OffscreenCanvas };
  t.after(() => {
    for (const [key, value] of Object.entries(saved)) if (value === undefined) delete globalThis[key]; else globalThis[key] = value;
  });
  globalThis.createImageBitmap = async (blob) => { seen.push(blob.type); return { width: 1, height: 1, close() {} }; };
  globalThis.OffscreenCanvas = class {
    getContext() { return { drawImage() {}, getImageData: (x, y, w, h) => ({ width: w, height: h, data: new Uint8ClampedArray(w * h * 4) }) }; }
  };
  await decodePng(WEBP);
  await decodePng(png(2));
  assert.deepEqual(seen, ['image/webp', 'image/png']);
});

/** A built site's strips and a cache that answers each: `layers` (dist's), `cache`, the strips' PNG bytes by path. */
function fixture(t) {
  const dir = mkdtempSync(join(tmpdir(), 'forge-webp-'));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const layers = join(dir, 'dist', STUDIO_DIR, LAYER_DIR), cache = join(dir, 'cache');
  const strips = { 'male/body_walk.png': png(3), 'male/body_walk_z.png': png(4), 'girl/belt_beg.png': png(5) };
  const files = {};
  for (const [rel, bytes] of Object.entries(strips)) {
    mkdirSync(dirname(join(layers, rel)), { recursive: true });
    writeFileSync(join(layers, rel), bytes);
    mkdirSync(dirname(join(cache, rel)), { recursive: true });
    writeFileSync(join(cache, rel.replace(/\.png$/, '.webp')), WEBP);
    files[rel] = { sha256: sha(bytes), webp: WEBP.length };
  }
  writeFileSync(join(cache, FORGE_WEBP_MANIFEST), JSON.stringify({ encoder: 'the test', files }));
  // a picture outside the strips: never swapped
  mkdirSync(join(dir, 'dist', STUDIO_DIR, 'forge', 'doll'), { recursive: true });
  writeFileSync(join(dir, 'dist', STUDIO_DIR, 'forge', 'doll', '233_0-0.png'), png(6));
  const build = () => {
    const plugin = forgeWebp({ cache });
    plugin.configResolved({ root: dir, build: { outDir: 'dist' } });
    plugin.writeBundle();
  };
  const shipped = () => readdirSync(layers, { recursive: true }).map(String).filter((p) => /\.(png|webp)$/.test(p)).map((p) => p.split('\\').join('/')).sort();
  return { dir, layers, cache, strips, build, shipped };
}

test('W3 the build ships each strip\'s cached WebP in place of its PNG, and stops before it swaps any when the cache cannot answer a strip: one not in it, one made from other bytes, one missing or cut short, no manifest (mutants: a stale WebP shipped; the strips swapped up to the first problem)', (t) => {
  const env = process.env[FORGE_WEBP_CACHE];
  delete process.env[FORGE_WEBP_CACHE];
  t.after(() => { if (env !== undefined) process.env[FORGE_WEBP_CACHE] = env; });
  for (const plugin of [forgeWebp({ cache: '' }), forgeWebp()]) assert.deepEqual(Object.keys(plugin), ['name'], 'no cache named: the build ships the PNGs');
  assert.equal(forgeWebp({ cache: '/c' }).apply, 'build', 'never the dev server');
  assert.equal(FORGE_WEBP_CACHE, 'FORGE_WEBP_CACHE');

  const ok = fixture(t);
  ok.build();
  assert.deepEqual(ok.shipped(), ['girl/belt_beg.webp', 'male/body_walk.webp', 'male/body_walk_z.webp']);
  for (const rel of Object.keys(ok.strips)) assert.deepEqual(new Uint8Array(readFileSync(join(ok.layers, rel.replace(/\.png$/, '.webp')))), WEBP);
  assert.ok(existsSync(join(ok.dir, 'dist', STUDIO_DIR, 'forge', 'doll', '233_0-0.png')), 'a picture outside the strips stays');

  const pngs = ['girl/belt_beg.png', 'male/body_walk.png', 'male/body_walk_z.png'];
  const refused = (spoil, why) => {
    const f = fixture(t);
    spoil(f);
    assert.throws(() => f.build(), why);
    const left = f.shipped();
    assert.ok(left.every((p) => p.endsWith('.png')), `nothing swapped: ${left}`);
    assert.ok(pngs.every((p) => left.includes(p)), 'every PNG left as it was');
  };
  refused((f) => writeFileSync(join(f.layers, 'male/body_walk_z.png'), png(9)), /1 forge strips[\s\S]*male\/body_walk_z\.png: the cache's WebP was made from other bytes/);
  refused((f) => rmSync(join(f.cache, 'girl/belt_beg.webp')), /girl\/belt_beg\.png: the cache's WebP is missing or cut short/);
  refused((f) => writeFileSync(join(f.cache, 'girl/belt_beg.webp'), WEBP.subarray(0, 20)), /girl\/belt_beg\.png: the cache's WebP is missing or cut short/);
  refused((f) => {
    mkdirSync(join(f.layers, 'boy'));
    writeFileSync(join(f.layers, 'boy/body_walk.png'), png(7));
  }, /boy\/body_walk\.png: not in the cache/);
  refused((f) => rmSync(join(f.cache, FORGE_WEBP_MANIFEST)), /manifest\.json will not read/);

  // no strips at all: nothing to ask of the cache
  const empty = mkdtempSync(join(tmpdir(), 'forge-webp-empty-'));
  t.after(() => rmSync(empty, { recursive: true, force: true }));
  assert.deepEqual(forgeWebpPlan(join(empty, 'nothing'), join(empty, 'no-cache')), { swaps: [], problems: [] });
});

test('W4 what the encoder caches, the build ships; a strip changed is encoded again and one gone leaves the cache (mutants: a changed strip kept; a gone one left behind)', { skip: !pillow && 'no Pillow' }, (t) => {
  const f = fixture(t);
  const src = join(f.dir, 'src');
  for (const [rel, bytes] of Object.entries(f.strips)) {
    mkdirSync(dirname(join(src, rel)), { recursive: true });
    writeFileSync(join(src, rel), bytes);
  }
  rmSync(f.cache, { recursive: true });
  const encode = () => spawnSync('python3', ['-I', join(ROOT, 'tools/studioWebp.py'), '--cache', f.cache, '--src', src, '--jobs', '1'], { encoding: 'utf8' });
  let run = encode();
  assert.equal(run.status, 0, run.stderr);
  assert.match(run.stdout, /3 strips: [\d,]+ bytes as PNG, [\d,]+ bytes as WebP/);
  assert.match(run.stdout, /3 encoded, 0 kept, 0 removed/);
  run = encode();
  assert.match(run.stdout, /0 encoded, 3 kept, 0 removed/);
  writeFileSync(join(src, 'male/body_walk.png'), png(8));
  rmSync(join(src, 'girl/belt_beg.png'));
  run = encode();
  assert.match(run.stdout, /2 strips: [\s\S]*1 encoded, 1 kept, 1 removed/);
  assert.ok(!existsSync(join(f.cache, 'girl/belt_beg.webp')) && !existsSync(join(f.cache, 'girl')), 'the gone strip\'s WebP and its folder are cleared');
  const manifest = JSON.parse(readFileSync(join(f.cache, FORGE_WEBP_MANIFEST), 'utf8'));
  assert.deepEqual(Object.keys(manifest.files), ['male/body_walk.png', 'male/body_walk_z.png']);
  assert.equal(manifest.files['male/body_walk.png'].sha256, sha(png(8)));
  // the site the build would make from this tree: the changed strip, and the depth strip as it was
  writeFileSync(join(f.layers, 'male/body_walk.png'), png(8));
  rmSync(join(f.layers, 'girl'), { recursive: true });
  f.build();
  assert.deepEqual(f.shipped(), ['male/body_walk.webp', 'male/body_walk_z.webp']);
  assert.equal(pictureType(readFileSync(join(f.layers, 'male/body_walk.webp'))), 'image/webp');
  // and the encoder's WebP holds the PNG's texels, the clear ones' colour too
  const check = spawnSync('python3', ['-I', '-c', [
    'import sys', 'from PIL import Image',
    'a = Image.open(sys.argv[1]).convert("RGBA"); b = Image.open(sys.argv[2])',
    'print(b.mode == "RGBA" and a.tobytes() == b.tobytes())',
  ].join('\n'), join(src, 'male/body_walk.png'), join(f.layers, 'male/body_walk.webp')], { encoding: 'utf8' });
  assert.equal(check.stdout.trim(), 'True', check.stderr);
});

test('W5 the deploy encodes the production strips into a cache it keeps between runs and builds with it; the next release only where its tree has the encoder, and an older one builds its PNGs (mutants: the build without the cache; the next release asked for an encoder it lacks)', () => {
  const d = read('.github/workflows/deploy.yml');
  const site = d.slice(d.indexOf('\n  site:\n'), d.indexOf('\n  deploy:\n'));
  const at = (text) => {
    const i = site.indexOf(text);
    assert.ok(i >= 0, `the site job has ${text}`);
    return i;
  };
  const pin = /python3 -m pip install pillow==(\d+\.\d+\.\d+)\n/.exec(site);
  assert.ok(pin, 'Pillow pinned to one version');
  const order = [
    'uses: actions/setup-python@v5', 'pip install pillow==', '- name: Restore the production strips\' WebP cache',
    'run: python3 -I tools/studioWebp.py --cache "$RUNNER_TEMP/forge-webp-main"', '- name: Keep the production strips\' WebP cache',
    '- name: Build production', '- name: Assemble production site',
  ].map(at);
  assert.deepEqual([...order].sort((a, b) => a - b), order, 'set up, restored, encoded and kept before the build');
  assert.match(site, /key: forge-webp-main-\$\{\{ hashFiles\('production\/tools\/studioWebp\.py'\) \}\}-\$\{\{ steps\.webpkey\.outputs\.tree \}\}\n {10}restore-keys: forge-webp-main-\n/);
  assert.match(site, /git rev-parse -q --verify HEAD:public\/art\/studio\/forge\/layers/, 'named by the strips\' tree');
  assert.match(site, /- name: Build production\n {8}env:\n {10}FORGE_WEBP_CACHE: \$\{\{ runner\.temp \}\}\/forge-webp-main\n {8}run: npm run build\n/);
  assert.match(site, /if: steps\.next\.outcome == 'success' && hashFiles\('next\/tools\/studioWebp\.py'\) != ''\n/, 'the next release encodes only with its own encoder');
  assert.ok(at('- name: Encode the next release\'s strips as WebP') < at('- name: Build the next release, offline only'));
  assert.match(site, /FORGE_WEBP_CACHE: \$\{\{ steps\.nextwebp\.outcome == 'success' && format\('\{0\}\/forge-webp-next', runner\.temp\) \|\| '' \}\}\n/);
  assert.match(site, /site=\$\(du -sb site \| cut -f1\)\n[\s\S]*?echo "the site is/, 'the sizes are still logged');
  assert.match(read('vite.config.js'), /\n {2}plugins: \[forgeWebp\(\), /, 'the plugin is on the build');
  assert.match(read('tools/studioWebp.py'), /SAVE = dict\(lossless=True, quality=80, method=4, exact=True\)/, 'lossless, every texel kept');
});
