// The forge's layer strips shipped as WebP by a production build:
//
//   W1  the address a strip is fetched from: its WebP only where the build sets the flag, every other studio path as named
//   W2  the decode names its Blob by the bytes' signature, PNG, WebP or JPEG
//   W3  the build's swap, and its refusal of a cache that does not match the strips it would ship, before it swaps any
//   W4  the encoder and the build agree: what the encoder caches, the build ships; a changed strip is encoded again, a
//       gone one leaves the cache
//   W5  the deploy encodes into a cache it keeps between runs, then builds with it; the next release only where its tree
//       has the encoder
//   W6  the build ships each strip once: a copy of another's bytes is left out and named in the listing, with the cache
//       and without it, and a cache that cannot answer a kept strip leaves the copies and the listing as they were
//   W7  the game fetches a copy from the strip kept in its place: the install, the viewer and every address read the
//       listing's copies; a dev listing has none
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
import { FORGE_WEBP, servedStudioPath, setStripCopies, stripCopiesOf } from '../../../src/systems/studioArt/forgeWebp.js';
import { STUDIO_DIR, STUDIO_INDEX, studioUrl, installStudioArt, studioForgeStrips, _resetStudioArt } from '../../../src/systems/studioArt/studioArt.js';
import { LAYER_DIR, layerPath, texelPath, forgeLayerPaths } from '../../../src/systems/studioArt/forgeLayers.js';
import { decodePng, pictureType } from '../../../src/systems/textureReplacement.js';
import {
  forgeWebp, forgeWebpPlan, listingWithCopies, stripCopies, stripHashes, FORGE_WEBP_CACHE, FORGE_WEBP_MANIFEST,
} from '../../../scripts/forgeWebp.mjs';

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
  // a copy is asked for as the strip kept in its place, as PNG or WebP; the kept strip and every other path as named
  const copies = new Map([[depth, layerPath('female', 'belt', 'walk', true)]]);
  assert.equal(servedStudioPath(depth, false, copies), `${LAYER_DIR}/female/belt_walk_z.png`);
  assert.equal(servedStudioPath(depth, true, copies), `${LAYER_DIR}/female/belt_walk_z.webp`);
  assert.equal(servedStudioPath(strip, true, copies), `${LAYER_DIR}/male/body_walk.webp`);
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

/** A built site's strips, its listing, and a cache that answers each strip: `layers` (dist's), `cache`, `index` (the
 *  listing's file), the strips' PNG bytes by path. `copies` adds strips to the site with another's bytes, copy to
 *  kept, which the cache does not hold. */
function fixture(t, { copies = {} } = {}) {
  const dir = mkdtempSync(join(tmpdir(), 'forge-webp-'));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const layers = join(dir, 'dist', STUDIO_DIR, LAYER_DIR), cache = join(dir, 'cache'), index = join(dir, 'dist', STUDIO_DIR, STUDIO_INDEX);
  const strips = { 'male/body_walk.png': png(3), 'male/body_walk_z.png': png(4), 'girl/belt_beg.png': png(5) };
  const files = {};
  for (const [rel, bytes] of Object.entries(strips)) {
    mkdirSync(dirname(join(layers, rel)), { recursive: true });
    writeFileSync(join(layers, rel), bytes);
    mkdirSync(dirname(join(cache, rel)), { recursive: true });
    writeFileSync(join(cache, rel.replace(/\.png$/, '.webp')), WEBP);
    files[rel] = { sha256: sha(bytes), webp: WEBP.length };
  }
  for (const [copy, kept] of Object.entries(copies)) {
    mkdirSync(dirname(join(layers, copy)), { recursive: true });
    writeFileSync(join(layers, copy), strips[kept]);
  }
  writeFileSync(join(cache, FORGE_WEBP_MANIFEST), JSON.stringify({ encoder: 'the test', files }));
  // a picture outside the strips: never swapped
  mkdirSync(join(dir, 'dist', STUDIO_DIR, 'forge', 'doll'), { recursive: true });
  writeFileSync(join(dir, 'dist', STUDIO_DIR, 'forge', 'doll', '233_0-0.png'), png(6));
  writeFileSync(index, `${JSON.stringify({ studio: 1, files: ['forge/doll/233_0-0.png'], layers: { missing: ['forge/layers/boy/body_walk.png'] } })}\n`);
  const build = ({ webp = true } = {}) => {
    const plugin = forgeWebp({ cache: webp ? cache : '' });
    plugin.configResolved({ root: dir, build: { outDir: 'dist' } });
    plugin.writeBundle();
  };
  const shipped = () => readdirSync(layers, { recursive: true }).map(String).filter((p) => /\.(png|webp)$/.test(p)).map((p) => p.split('\\').join('/')).sort();
  return { dir, layers, cache, index, strips, build, shipped };
}

test('W3 the build ships each strip\'s cached WebP in place of its PNG, and stops before it swaps any when the cache cannot answer a strip: one not in it, one made from other bytes, one missing or cut short, no manifest (mutants: a stale WebP shipped; the strips swapped up to the first problem)', (t) => {
  const env = process.env[FORGE_WEBP_CACHE];
  delete process.env[FORGE_WEBP_CACHE];
  t.after(() => { if (env !== undefined) process.env[FORGE_WEBP_CACHE] = env; });
  for (const plugin of [forgeWebp({ cache: '' }), forgeWebp()]) {
    assert.equal(plugin.config, undefined, 'no cache named: no flag, and the build ships the PNGs');
    assert.equal(plugin.apply, 'build', 'and still leaves the copies out');
  }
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

/** The copies the build fixture adds: a colour, a depth, and two of one strip, one in another body's folder. */
const COPIES = { 'male/torso_walk.png': 'male/body_walk.png', 'male/torso_walk_z.png': 'male/body_walk_z.png',
  'girl/boots_beg.png': 'girl/belt_beg.png', 'male/cape_beg.png': 'girl/belt_beg.png' };
/** The listing's copies for COPIES: each kept strip with its copies, sorted. */
const LISTED_COPIES = { 'girl/belt_beg.png': ['girl/boots_beg.png', 'male/cape_beg.png'],
  'male/body_walk.png': ['male/torso_walk.png'], 'male/body_walk_z.png': ['male/torso_walk_z.png'] };

test('W6 the build ships each strip once: the first path in sorted order of each bytes keeps its file, the rest are left out and named in the listing, with the cache and without it; a cache that cannot answer a kept strip, or no listing, leaves every strip and the listing as they were (mutants: the last path kept; a copy left in; the listing not told; the copies removed before the cache is checked)', (t) => {
  const env = process.env[FORGE_WEBP_CACHE];
  delete process.env[FORGE_WEBP_CACHE];
  t.after(() => { if (env !== undefined) process.env[FORGE_WEBP_CACHE] = env; });
  // the rule, on hashes alone: sorted by path, whatever order they come in
  const { kept, copies } = stripCopies(new Map([['male/b.png', 'x'], ['male/a.png', 'x'], ['female/c.png', 'x'], ['male/d.png', 'y'],
    ['male/e_t.png', 't'], ['male/d_z.png', 'z'], ['male/e_z.png', 'z'], ['male/f_t.png', 't']]));
  assert.deepEqual([...kept.keys()], ['female/c.png', 'male/d.png', 'male/d_z.png', 'male/e_t.png']);
  assert.deepEqual(kept.get('male/d.png'), 'y');
  assert.deepEqual(copies, { 'female/c.png': ['male/a.png', 'male/b.png'], 'male/d_z.png': ['male/e_z.png'], 'male/e_t.png': ['male/f_t.png'] });
  assert.deepEqual(stripCopies(new Map([['male/a.png', 'x'], ['male/b.png', 'y']])).copies, {}, 'no two alike: no copies');

  const listing = (f) => JSON.parse(readFileSync(f.index, 'utf8'));
  const keptPngs = ['girl/belt_beg.png', 'male/body_walk.png', 'male/body_walk_z.png'];
  // without the cache: the kept strips ship as PNG, the copies are gone, and the listing names them
  const plain = fixture(t, { copies: COPIES });
  assert.deepEqual(stripHashes(plain.layers).get('male/torso_walk_z.png'), sha(plain.strips['male/body_walk_z.png']));
  plain.build({ webp: false });
  assert.deepEqual(plain.shipped(), keptPngs);
  for (const rel of keptPngs) assert.deepEqual(new Uint8Array(readFileSync(join(plain.layers, rel))), new Uint8Array(plain.strips[rel]), rel);
  assert.deepEqual(listing(plain), { studio: 1, files: ['forge/doll/233_0-0.png'],
    layers: { missing: ['forge/layers/boy/body_walk.png'], copies: LISTED_COPIES } }, 'the rest of the listing as it was');
  assert.ok(existsSync(join(plain.dir, 'dist', STUDIO_DIR, 'forge', 'doll', '233_0-0.png')), 'a picture outside the strips stays');
  assert.equal(listingWithCopies('{"studio":1,"files":[]}', { 'a.png': ['b.png'] }), '{"studio":1,"files":[],"layers":{"copies":{"a.png":["b.png"]}}}\n');

  // with the cache: the kept strips ship as WebP, and the cache need not hold a copy
  const webp = fixture(t, { copies: COPIES });
  webp.build();
  assert.deepEqual(webp.shipped(), ['girl/belt_beg.webp', 'male/body_walk.webp', 'male/body_walk_z.webp']);
  assert.deepEqual(listing(webp).layers.copies, LISTED_COPIES);

  // no copies: the listing is not written
  const none = fixture(t);
  const before = readFileSync(none.index, 'utf8');
  none.build({ webp: false });
  assert.equal(readFileSync(none.index, 'utf8'), before);
  assert.deepEqual(none.shipped(), keptPngs);

  // refused: nothing removed, nothing swapped, the listing as it was
  const untouched = (spoil, why) => {
    const f = fixture(t, { copies: COPIES });
    const text = readFileSync(f.index, 'utf8');
    spoil(f);
    assert.throws(() => f.build(), why);
    assert.deepEqual(f.shipped(), [...keptPngs, ...Object.keys(COPIES)].sort(), 'every strip left as it was');
    if (existsSync(f.index)) assert.equal(readFileSync(f.index, 'utf8'), text);
  };
  untouched((f) => rmSync(join(f.cache, 'male/body_walk.webp')), /male\/body_walk\.png: the cache's WebP is missing or cut short/);
  untouched((f) => rmSync(f.index), /4 forge strips are copies of another, and there is no studio listing to name them in/);
});

test('W7 the game asks for a copy at the strip kept in its place: every address, the install and the viewer read the listing\'s copies; a listing with none, as the dev server\'s, asks each strip itself (mutants: the copies never read; kept past a reset)', async (t) => {
  // the listing's table as studio paths, copy to kept; what is not a strip's name is passed over
  const table = stripCopiesOf({ 'male/body_walk.png': ['male/torso_walk.png', 7, 'male/notes.txt'], 'male/horse_ride_t.png': ['male/horse_trot_t.png'],
    'male/legs.txt': ['male/arms.png'], 'female/belt_walk.png': 'female/belt_run.png' });
  assert.deepEqual([...table], [[`${LAYER_DIR}/male/torso_walk.png`, `${LAYER_DIR}/male/body_walk.png`], [texelPath('male', 'trot'), texelPath('male', 'ride')]]);
  for (const nothing of [null, undefined, 3, 'male/a.png']) assert.equal(stripCopiesOf(nothing).size, 0);

  const root = 'http://site/';
  const [kept, copy, other] = forgeLayerPaths().filter((p) => p.startsWith(`${LAYER_DIR}/male/`)).slice(0, 3);
  const under = (path) => path.slice(LAYER_DIR.length + 1);
  t.after(() => _resetStudioArt());
  setStripCopies({ [under(kept)]: [under(copy)] });
  assert.equal(studioUrl(copy, root), studioUrl(kept, root));
  assert.equal(studioUrl(kept, root), `${root}${STUDIO_DIR}/${kept}`);
  setStripCopies(null);
  assert.equal(studioUrl(copy, root), `${root}${STUDIO_DIR}/${copy}`);

  // the install reads the listing's copies before it asks for any strip, and the reset forgets them
  const install = async (layers) => {
    _resetStudioArt();
    const asked = [];
    const fetch = async (url) => {
      asked.push(url);
      if (url === studioUrl(STUDIO_INDEX, root)) return new Response(JSON.stringify({ studio: 1, files: [], layers }), { status: 200 });
      if (url === `${root}${STUDIO_DIR}/${kept}` || url === `${root}${STUDIO_DIR}/${other}`) return new Response(png(1), { status: 200 });
      return new Response('not here', { status: 404 });
    };
    await installStudioArt({ fetch, root, decode: async (b) => ({ width: 3, height: 2, data: b }),
      standing: async () => ({ standingDoor: () => null, _resetStanding() {} }) });
    const strips = studioForgeStrips();
    assert.ok(strips.listed.has(copy) && strips.listed.has(kept), 'the copy is listed as shipped');
    return { asked, strips };
  };
  const built = await install({ only: [kept, copy, other], copies: { [under(kept)]: [under(copy)] } });
  assert.ok(await built.strips.strip(copy), 'the copy draws from the kept strip\'s file');
  assert.ok(await built.strips.strip(other), 'a strip with no copy from its own');
  assert.ok(!built.asked.includes(`${root}${STUDIO_DIR}/${copy}`), 'the copy\'s own file is never asked for');
  assert.ok(built.asked.includes(`${root}${STUDIO_DIR}/${kept}`));
  _resetStudioArt();
  assert.equal(studioUrl(copy, root), `${root}${STUDIO_DIR}/${copy}`, 'the reset forgets the copies');

  const dev = await install({ only: [kept, copy, other] });
  await assert.rejects(dev.strips.strip(copy), /would not load/, 'no copies listed: the copy is asked for as itself');
  assert.ok(dev.asked.includes(`${root}${STUDIO_DIR}/${copy}`));

  // the viewer reads the same listing as the game does, and resolves its strips through the same addresses
  const viewer = read('tools/forgeViewer/viewer.js');
  assert.match(viewer, /listed = new Set\(K\.forgeLayersListed\(index\.layers\)\);\n\s+setStripCopies\(index\.layers\?\.copies\);/);
  assert.match(viewer, /: studioUrl\(path\)\)/, 'a strip is fetched at its studio address');
});
