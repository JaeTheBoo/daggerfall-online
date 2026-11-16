// The sprite forge's class sprites: each forged archive (a spec in tools/sprite-forge/specs: TEXTURE.488 and 487 the
// medium fighters, 482 and 481 the archers, 399 the City Watch) rendered from the forge's own 3D fighter, worn through the studio and snapped
// to the player's palette.
//
//   - the spec: a class sprite's table - walk, attack, hurt, idle (and a fighter's bow) in five views - and the
//     body, outfit and weapon the forge dresses it in
//   - the folder: no class archive keeps frames of its own - the game composes them from the bodies' layers
//   - the install: a forge picture is snapped to the player's palette as it decodes; another artist's is worn as drawn
//   - the snap: grain 0 snaps only - a colour goes to one palette colour wherever it sits
//   - the reference tool writes outside the repo only: the outlines it takes are game data
//   - the fit: one adjustment a frame, of the kinds a pose takes, within bounds
//   - the colour: every tint a finite positive factor, every grade curve rising within 0-255
//   - (ARENA2) each spec's canvases and frame counts are its archive's own
//
// The install test's pictures are its own, written by tools/pngIO.mjs: no game data.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { writePng, readPng } from '../../../tools/pngIO.mjs';
import { setValue } from '../../../src/systems/settings/settings.js';
import {
  clearVendorTextures, clearTextureReplacements, decodedTexture, preloadTextureArchive, setBundleTextures,
  setTextureDeriveContext,
} from '../../../src/systems/textureReplacement.js';
import {
  installStudioArt, studioUrl, _resetStudioArt, STUDIO_INDEX, isForgeRender, FORGE_FOLDER,
} from '../../../src/systems/studioArt/studioArt.js';
import { FORGE_MOVES_ARCHIVE } from '../../../src/systems/studioArt/forgeMoves.js';
import { dfLook, setDfLookPalette } from '../../../src/world/dfLook.js';
import { TextureFile, texName } from '../../../src/formats/textureFile.js';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..', '..');
const SPECS = join(root, 'tools/sprite-forge/specs');
/** Every forged archive's spec: its own table, beside its fitted tables (`<archive>-fit.json` and the like). */
const specs = readdirSync(SPECS).filter((f) => /^\d+\.json$/.test(f)).sort()
  .map((f) => JSON.parse(readFileSync(join(SPECS, f), 'utf8')));
/** A spec's table: its fit and shape its own, its colours (tint, grade) those of the archive whose it wears. */
const table = (spec, kind) => JSON.parse(readFileSync(join(SPECS, `${['colour', 'grade'].includes(kind) ? spec.colours ?? spec.archive : spec.archive}-${kind}.json`), 'utf8'));
const ARENA2 = process.env.ARENA2_PATH;
/** A class sprite archive's layout by its record count: each animation's frames, five views a row. A fighter's (25)
 *  ends in its bow; the City Watch's (20) has none, and its attack is a frame shorter. */
const LAYOUTS = {
  25: [['walk', 4], ['attack', 6], ['hurt', 1], ['idle', 1], ['bow', 4]],
  20: [['walk', 4], ['attack', 5], ['hurt', 1], ['idle', 1]],
};
const KEYED = { walk: 4, attack: 6, hurt: 1, idle: 1, bow: 4, spell: 4 };   // the forge's keyed frames an animation (poses.py)
/** A mage's (486, 485): its attack and spell where a fighter's bow is. The woman's spell is a frame longer, its last
 *  pose held (its `keys`), so a record's frames are its own. */
const MAGE = [['walk', 4], ['attack', 6], ['hurt', 1], ['idle', 1], ['spell', 4]];
/** The forge's outfits, read from model.py, so a spec cannot name one the forge would not build. */
const OUTFITS = readFileSync(join(root, 'tools/sprite-forge/model.py'), 'utf8').match(/^OUTFITS = \(([^)]*)\)/m)[1]
  .match(/'[^']+'/g).map((q) => q.slice(1, -1));

test('F1: each spec is a class sprite\'s table - its animations in five views - the fighters, archers, guard and mages forged', () => {
  assert.deepEqual(specs.map((s) => s.archive), [399, 481, 482, 485, 486, 487, 488]);
  for (const spec of specs) {
    assert.ok(['male', 'female'].includes(spec.body ?? 'male'), `${spec.archive} body ${spec.body}`);
    assert.ok(OUTFITS.includes(spec.outfit ?? 'medium'), `${spec.archive} outfit ${spec.outfit}`);
    assert.ok(['axe', 'sword', 'staff'].includes(spec.weapon ?? 'axe'), `${spec.archive} weapon ${spec.weapon}`);
    const layout = spec.weapon === 'staff' ? MAGE : LAYOUTS[spec.records.length];
    assert.ok(layout, `${spec.archive}: ${spec.records.length} records`);
    spec.records.forEach((rec, r) => {
      const [anim, frames] = layout[Math.floor(r / 5)];
      const at = `${spec.archive} record ${r}`;
      assert.equal(rec.anim, anim, at);
      assert.equal(rec.view, r % 5, at);
      assert.equal(rec.frames, anim === 'spell' && rec.keys ? rec.keys.length : frames, at);   // her spell, a frame longer
      assert.ok(rec.canvas.every((n) => Number.isInteger(n) && n > 0), `${at} canvas`);
      assert.ok(rec.place.every(Number.isInteger), `${at} place`);
      if (rec.keys) {   // the keyed frame each of its frames takes
        assert.equal(rec.keys.length, rec.frames, `${at} keys`);
        assert.ok(rec.keys.every((k) => Number.isInteger(k) && k >= 0 && k < KEYED[anim]), `${at} keys ${rec.keys}`);
      }
    });
    if (spec.weapon !== 'staff') assert.equal(spec.records.reduce((n, rec) => n + rec.frames, 0), layout.reduce((n, [, f]) => n + 5 * f, 0), `${spec.archive}`);
  }
});

test('F2: no class archive keeps frames of its own: the game composes them from the bodies\' layers (forge_layers.test.js)', () => {
  const forge = join(root, 'public/art/studio', FORGE_FOLDER);
  // a creature's archive the beast forge draws whole (forge_beasts.test.js) is no class's, and nor is the archive of
  // its own moves beside it, where its spec draws any (beastforge.py `own`)
  const beastSpecs = join(root, 'tools/sprite-forge/beasts/specs');
  const beasts = new Set(readdirSync(beastSpecs).map((n) => /^(\d+)\.json$/.exec(n)?.[1]).filter(Boolean));
  const ownMoves = new Set([...beasts].filter((a) => JSON.parse(readFileSync(join(beastSpecs, `${a}.json`), 'utf8')).own?.length)
    .map((a) => String(FORGE_MOVES_ARCHIVE + Number(a))));
  for (const name of readdirSync(forge)) {
    assert.ok(!/^\d+$/.test(name) || beasts.has(name) || ownMoves.has(name), `forge/${name}: a class archive's frames, baked`);
  }
  for (const spec of specs) assert.ok(!spec.own, `${spec.archive}: its own animations are the bodies' now`);
});

/** A picture of the test's own: `w` x `h`, every texel `rgb`. */
const picture = (w, h, rgb) => writePng({ width: w, height: h, data: Uint8Array.from({ length: w * h * 4 }, (_, i) => (i % 4 === 3 ? 255 : rgb[i % 4])) });
/** A palette of the test's own: index i is (i, i, i) for the even indices, black for the odd ones. */
const greys = { getRed: (i) => (i % 2 ? 0 : i), getGreen: (i) => (i % 2 ? 0 : i), getBlue: (i) => (i % 2 ? 0 : i) };

test('F3: a forge picture is snapped to the player\'s palette as it decodes; another artist\'s is worn as drawn', async () => {
  const reset = () => {
    _resetStudioArt(); clearVendorTextures(); clearTextureReplacements(); setBundleTextures([]);
    setValue('Enhancements', 'AssetInjection', 'True');
    setTextureDeriveContext({ classicRgba: async () => null });
  };
  reset();
  setDfLookPalette(greys);
  try {
    assert.equal(isForgeRender('forge/488/488_0-0.png'), true);
    assert.equal(isForgeRender('maya/forge/488_0-0.png'), false, 'the artist is the first folder');
    const files = { 'forge/488/488_0-0.png': picture(4, 4, [91, 30, 30]), 'maya/488_1-0.png': picture(4, 4, [91, 30, 30]) };
    const fetch = async (url) => {
      if (url === studioUrl(STUDIO_INDEX)) return new Response(JSON.stringify({ studio: 1, files: Object.keys(files) }), { status: 200 });
      for (const [path, bytes] of Object.entries(files)) if (url === studioUrl(path)) return new Response(Uint8Array.from(bytes), { status: 200 });
      return new Response('not here', { status: 404 });
    };
    assert.equal(await installStudioArt({ fetch, decode: async (b) => readPng(b) }), 2);
    await preloadTextureArchive(488, { decode: async (b) => readPng(b) });
    const forged = decodedTexture(488, 0).colors;
    const drawn = decodedTexture(488, 1).colors;
    assert.deepEqual([...drawn.subarray(0, 3)], [91, 30, 30], 'another artist\'s picture as drawn');
    const [r, g, b] = forged.subarray(0, 3);
    assert.ok(r === g && g === b && r % 2 === 0, `the forge's snapped to a palette colour, not (${r}, ${g}, ${b})`);
    for (let i = 0; i < forged.length; i += 4) assert.equal(forged[i], r, `texel ${i / 4}: snapped, never grained`);
  } finally {
    setDfLookPalette(null);
    reset();
  }
});

test('F4: grain 0 snaps only - one colour goes to one palette colour wherever it sits', () => {
  setDfLookPalette(greys);
  try {
    const w = 16, h = 16;
    const data = Uint8Array.from({ length: w * h * 4 }, (_, i) => (i % 4 === 3 ? 255 : [121, 120, 119][i % 4]));
    const out = dfLook({ width: w, height: h, data }, 1234, 0).data;
    for (let i = 0; i < out.length; i += 4) assert.deepEqual([...out.subarray(i, i + 4)], [...out.subarray(0, 4)], `texel ${i / 4}`);
    const grained = dfLook({ width: w, height: h, data }, 1234).data;
    assert.ok(grained.some((v, i) => i % 4 !== 3 && v !== out[i]), 'the default still grains');
  } finally { setDfLookPalette(null); }
});

test('F5: the reference tool will not write its outlines into the repo', () => {
  let code = 0, said = '';
  try {
    execFileSync(process.execPath, [join(root, 'tools/sprite-forge/reference.mjs'), '488', join(root, 'ref.json')], {
      env: { ...process.env, ARENA2_PATH: '/nowhere' }, stdio: 'pipe',
    });
  } catch (e) { code = e.status; said = String(e.stderr); }
  assert.equal(code, 2);
  assert.match(said, /outside the repo/);
});

test('F7: each fit holds one adjustment a frame its spec names - joint turns, the body\'s turn, the grip, the draw - none past its bounds', () => {
  for (const spec of specs) {
    const fit = table(spec, 'fit');
    const want = spec.records.flatMap((rec) => Array.from({ length: rec.frames }, (_, f) => `${rec.anim}:${rec.view}:${f}`));
    assert.deepEqual(Object.keys(fit).sort(), [...new Set(want)].sort(), `${spec.archive}`);
    for (const [key, adj] of Object.entries(fit)) {
      const at = `${spec.archive} ${key}`;
      for (const kind of Object.keys(adj)) assert.ok(['rot', 'turn', 'roll', 'slide', 'elbow_L', 'elbow_R', 'grip', 'haft', 'fist', 'head', 'draw', 'hand'].includes(kind), `${at}: ${kind}`);
      if ('turn' in adj) assert.ok(Math.abs(adj.turn) <= 90, `${at}: turn ${adj.turn}`);
      for (const [joint, r] of Object.entries(adj.rot ?? {})) {
        assert.equal(r.length, 3, `${at} ${joint}`);
        for (const v of r) assert.ok(Math.abs(v) <= 75, `${at} ${joint}: ${v} degrees`);
      }
      for (const kind of ['grip', 'fist', 'head', 'hand']) for (const v of adj[kind] ?? []) assert.ok(Math.abs(v) <= 0.5, `${at} ${kind}: ${v} m`);
      if ('draw' in adj) assert.ok(Math.abs(adj.draw) <= 1, `${at}: draw ${adj.draw} m`);
    }
  }
});

test('F8: the colour tables - each tint three finite positive factors, each grade curve rising within 0-255', () => {
  for (const spec of specs) {
    for (const [name, f] of Object.entries(table(spec, 'colour'))) {
      assert.equal(f.length, 3, `${spec.archive} ${name}`);
      for (const v of f) assert.ok(Number.isFinite(v) && v > 0, `${spec.archive} ${name}: ${v}`);
    }
    const grade = table(spec, 'grade');
    assert.ok(Object.keys(grade).length > 0, `${spec.archive}`);
    for (const [name, g] of Object.entries(grade)) {
      const at = `${spec.archive} ${name}`;
      const curves = g.rgb ?? [g.lum];
      assert.ok(curves.length === 3 || (g.lum && curves.length === 1), at);
      for (const [src, dst] of curves) {
        assert.equal(src.length, dst.length, at);
        for (const side of [src, dst]) {
          for (let i = 0; i < side.length; i++) {
            assert.ok(side[i] >= 0 && side[i] <= 255, `${at}: ${side[i]}`);
            if (i) assert.ok(side[i] >= side[i - 1], `${at}: falls at ${i}`);
          }
        }
      }
    }
  }
});

test('F6 (ARENA2): each spec\'s canvases and frame counts are its archive\'s own', { skip: !ARENA2 && 'ARENA2_PATH is not set' }, () => {
  for (const spec of specs) {
    const tf = new TextureFile();
    tf.load(new Uint8Array(readFileSync(join(ARENA2, texName(spec.archive)))), texName(spec.archive));
    assert.equal(tf.recordCount, spec.records.length, `${spec.archive}`);
    spec.records.forEach((rec, r) => {
      assert.equal(tf.getFrameCount(r), rec.frames, `${spec.archive} record ${r}`);
      const { width, height } = tf.getSize(r);
      assert.deepEqual([width, height], rec.canvas, `${spec.archive} record ${r}`);
    });
  }
});
