// The owner's short swords: a metal the owner modelled a short sword for draws it for the Shortsword and the Wakazashi,
// on the body (`sword_orcish_short`), in the hand (the sword's layers' `OrcishShort` make) and on the doll, where its
// other blades draw its long sword. The forge's tables and the game's agree on which blades and metals.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import LOOKS from '../../../src/systems/studioArt/forgeLooks.json' with { type: 'json' };
import {
  SHORT_BLADES, SHORT_SWORD_METALS, SHORT_MAKE, isShortSword, swordMake, shortSwordLayer,
} from '../../../src/systems/studioArt/forgeShortSwords.js';
import { heldWeaponLayer } from '../../../src/systems/studioArt/forgeDressed.js';
import { forgeCifLayerFile } from '../../../src/systems/studioArt/studioArt.js';
import { layerPath } from '../../../src/systems/studioArt/forgeLayers.js';
import { BLOW_STROKES, blowMove } from '../../../src/systems/studioArt/forgeMoves.js';
import { onTheMove } from '../../../src/systems/studioArt/forgeOnTheMove.js';
import { WEAPONS } from '../../../src/characters/weapons.js';
import { MATERIAL_NAMES } from '../../../src/systems/item/itemInfo.js';
import { WEAPON_TYPES, loadFpsWeaponArt } from '../../../src/combat/fpsWeapon.js';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..', '..');
const FORGE = join(root, 'tools', 'sprite-forge');
const ORCISH = MATERIAL_NAMES.indexOf('Orcish');
const IRON = MATERIAL_NAMES.indexOf('Iron');
const sword = (templateIndex, material) => ({ templateIndex, material });

test('FS1: the Shortsword and the Wakazashi of a metal with a short sword draw it; every other blade and metal its long sword', () => {
  assert.deepEqual([...SHORT_BLADES], [WEAPONS.Shortsword, WEAPONS.Wakazashi]);
  assert.ok(isShortSword(sword(WEAPONS.Shortsword, ORCISH), 'Orcish'));
  assert.ok(isShortSword(sword(WEAPONS.Wakazashi, ORCISH), 'orcish'), 'its name in either case');
  for (const t of [WEAPONS.Dagger, WEAPONS.Tanto, WEAPONS.Broadsword, WEAPONS.Saber, WEAPONS.Longsword, WEAPONS.Katana, WEAPONS.Claymore, WEAPONS.Dai_Katana]) {
    assert.ok(!isShortSword(sword(t, ORCISH), 'Orcish'), `template ${t} is no short blade`);
  }
  assert.ok(!isShortSword(sword(WEAPONS.Shortsword, IRON), 'Iron'), 'iron has no short sword of its own');
  assert.ok(!isShortSword(null, 'Orcish') && !isShortSword(sword(WEAPONS.Shortsword, ORCISH), null));
  assert.equal(swordMake(sword(WEAPONS.Shortsword, ORCISH), 'Orcish'), `Orcish${SHORT_MAKE}`);
  assert.equal(swordMake(sword(WEAPONS.Longsword, ORCISH), 'Orcish'), 'Orcish');
  assert.equal(swordMake(sword(WEAPONS.Shortsword, IRON), 'Iron'), 'Iron');
  assert.equal(swordMake(sword(WEAPONS.Shortsword, ORCISH), null), null);
  assert.equal(shortSwordLayer(sword(WEAPONS.Wakazashi, ORCISH), 'orcish'), 'sword_orcish_short');
  assert.equal(shortSwordLayer(sword(WEAPONS.Longsword, ORCISH), 'orcish'), null);
});

test('FS2: a dressed look holds a short blade as its metal\'s short sword where the body draws it, else as its long sword', () => {
  const drawn = { sword: ['idle'], sword_orcish: ['idle'], sword_orcish_short: ['idle'], sword_iron: ['idle'] };
  assert.equal(heldWeaponLayer(sword(WEAPONS.Shortsword, ORCISH), drawn), 'sword_orcish_short');
  assert.equal(heldWeaponLayer(sword(WEAPONS.Wakazashi, ORCISH), drawn), 'sword_orcish_short');
  assert.equal(heldWeaponLayer(sword(WEAPONS.Longsword, ORCISH), drawn), 'sword_orcish');
  assert.equal(heldWeaponLayer(sword(WEAPONS.Shortsword, IRON), drawn), 'sword_iron');
  const { sword_orcish_short: _, ...older } = drawn;
  assert.equal(heldWeaponLayer(sword(WEAPONS.Shortsword, ORCISH), older), 'sword_orcish', 'a body without it: the long sword');
});

test('FS3: the studio reads the short sword\'s first-person layers by their make, the left hand\'s too', () => {
  const at = (name) => forgeCifLayerFile(`forge/WEAPON04/layers/${name}`);
  assert.equal(at('WEAPON04.CIF_1-2_weapon_OrcishShort.png')?.look, 'OrcishShort');
  assert.equal(at('WEAPON04.CIF_1-2_weapon_OrcishShortLeft_z.png')?.look, 'OrcishShortLeft');
  assert.equal(at('WEAPON04.CIF_1-2_weapon_IronShort.png'), null, 'no metal but the owner\'s has a short make');
});

/** A Python table's names, read off its source (`'Orcish': {False: ..., True: ...}`). */
const pythonSource = (file) => readFileSync(join(FORGE, file), 'utf8');

test('FS4: the forge and the game name the same short blades, metals and make', () => {
  const gear = pythonSource('gear.py');
  const owned = [...gear.match(/^OWNER_SWORD = \{(.*)\}$/m)[1].matchAll(/'([A-Z][a-z]+)': \{[^}]*True: '([^']+)'/g)];
  assert.deepEqual(owned.map((m) => m[1]), [...SHORT_SWORD_METALS], 'gear.py OWNER_SWORD\'s short swords');
  for (const [, metal, name] of owned) assert.equal(name, `sword_${metal.toLowerCase()}_short`, 'its model\'s name');
  const doll = pythonSource('dollweapons.py').match(/^SHORT_BLADES = \(([^)]*)\)/m)[1];
  assert.deepEqual(doll.split(',').map((n) => Number(n.trim())).filter(Boolean), [...SHORT_BLADES], 'dollweapons.py SHORT_BLADES');
  assert.equal(pythonSource('fpsword.py').match(/^SHORT = '([A-Za-z]+)'/m)[1], SHORT_MAKE, 'fpsword.py SHORT');
  assert.ok(existsSync(join(FORGE, 'models', 'orcish_swords.blend')), 'the owner\'s models, cut for the forge');
});

test('FS5: every first-person frame of the sword has the short make\'s layers and map, and the doll its short blades\' records', () => {
  const spec = JSON.parse(readFileSync(join(FORGE, 'specs', 'WEAPON04.json'), 'utf8'));
  const dir = join(root, 'public', 'art', 'studio', 'forge', 'WEAPON04', 'layers');
  for (const [r, rec] of spec.records.entries()) {
    for (let f = 0; f < rec.frames; f++) {
      for (const make of [...SHORT_SWORD_METALS].map((m) => `${m}${SHORT_MAKE}`)) {
        for (const tail of ['', '_z', 'Left', 'Left_z', '_wear']) {
          const name = `WEAPON04.CIF_${r}-${f}_weapon_${make}${tail}.png`;
          assert.ok(existsSync(join(dir, name)), name);
        }
      }
    }
  }
  const doll = join(root, 'public', 'art', 'studio', 'forge', 'doll');
  const fits = JSON.parse(readFileSync(join(FORGE, 'specs', 'doll-weapons.json'), 'utf8'));
  for (const archive of [233, 234]) {
    for (const record of [19, 20, 26, 27]) {
      assert.ok(existsSync(join(doll, `${archive}_${record}-0_Orcish.png`)), `${archive}_${record}`);
      // the picture is the short sword only where the record is a short blade's and the renderer builds those short
      assert.ok(SHORT_BLADES.has(fits[archive][record].template), `${archive}_${record}: a short blade's record`);
    }
  }
  assert.match(pythonSource('dollrender.py'), /short=fit\.get\('template'\) in dollweapons\.SHORT_BLADES/, 'the doll builds a short blade short');
  assert.match(pythonSource('dollweapons.py'), /^SHORT_BLADES = \(116, 117\)/m);
});

test('FS6: both bodies draw each short sword in every animation they draw its metal\'s long sword in but a claymore\'s blows, standing or walking, its strips in the studio', () => {
  // a short sword is never held two-handed on its hilt (blows.py HOLDS_OF), standing or walking
  const hilt = new Set(BLOW_STROKES.flatMap((stroke) => [blowMove(stroke, 'hilt'), onTheMove(blowMove(stroke, 'hilt'))]));
  for (const [name, body] of Object.entries(LOOKS.bodies).filter(([n]) => n === 'male' || n === 'female')) {
    for (const metal of SHORT_SWORD_METALS) {
      const long = `sword_${metal.toLowerCase()}`, short = `${long}_short`;
      const longAnims = (body.layers[long] ?? []).filter((/** @type {string} */ anim) => !hilt.has(anim));
      assert.deepEqual([...(body.layers[short] ?? [])].sort(), [...longAnims].sort(), `${name} ${short}`);
      for (const anim of body.layers[short] ?? []) {
        for (const depth of [false, true]) assert.ok(existsSync(join(root, 'public/art/studio', layerPath(name, short, anim, depth))), `${name} ${short} ${anim}`);
      }
    }
  }
  for (const metal of SHORT_SWORD_METALS) {
    const short = `sword_${metal.toLowerCase()}_short`;
    assert.ok(!LOOKS.dye?.includes(short) && !LOOKS.metal?.includes(short), `${short} keeps its metal's colours`);
  }
});

/** A weapon CIF of the test's own (as test/combat/forge_placed.test.js makes one): a 6 x 5 idle, then six records of
 *  two blank 6 x 5 frames. */
function cifBytes() {
  const [w, h, frames] = [6, 5, 2];
  const parts = Array.from({ length: 6 }, () => {
    const head = 12 + 31 * 2 + 2, runs = Math.ceil((w * h) / 127) + 1;
    const bytes = new Uint8Array(head + runs * 2);
    const view = new DataView(bytes.buffer);
    view.setUint16(0, w, true);
    view.setUint16(2, h, true);
    for (let f = 0; f < frames; f++) view.setUint16(12 + f * 2, head, true);
    for (let k = 0; k < runs; k++) bytes[head + k * 2] = 255;
    view.setUint16(12 + 62, bytes.length, true);
    return bytes;
  });
  const wield = new Uint8Array(12 + w * h);
  const view = new DataView(wield.buffer);
  view.setUint16(4, w, true);
  view.setUint16(6, h, true);
  view.setUint16(10, w * h, true);
  wield.fill(1, 12);
  const all = [wield, ...parts];
  const out = new Uint8Array(all.reduce((n, part) => n + part.length, 0));
  let at = 0;
  for (const part of all) { out.set(part, at); at += part.length; }
  return out;
}

test('FS7: the first person asks a short blade\'s weapon layers by its make, either hand; its other blades by their metal', async () => {
  const palette = { getRed: (i) => i, getGreen: (i) => i, getBlue: (i) => i, get: (i) => ({ r: i, g: i, b: i }) };
  const renderer = { uploadTexture: (kind, key) => key };
  const asked = async (item) => {
    const looks = new Set();
    const forgeLayer = async (file, record, frame, layer, look, { left = false } = {}) => {
      if (layer === 'weapon') looks.add(`${look}${left ? ':left' : ''}`);
      return null;
    };
    await loadFpsWeaponArt(async () => cifBytes(), palette, renderer, WEAPON_TYPES.LongBlade, item.material, item,
      { forgeLayer, forgeImage: async () => null, customImage: async () => null, hand: null, forgeFirst: false });
    return [...looks].sort();
  };
  assert.deepEqual(await asked(sword(WEAPONS.Shortsword, ORCISH)), ['OrcishShort', 'OrcishShort:left']);
  assert.deepEqual(await asked(sword(WEAPONS.Longsword, ORCISH)), ['Orcish', 'Orcish:left']);
  assert.deepEqual(await asked(sword(WEAPONS.Shortsword, IRON)), ['Iron', 'Iron:left']);
});

const ARENA2 = process.env.ARENA2_PATH;
test('FS8 (ARENA2): a short sword\'s laid frames are keyed apart from its metal\'s long sword\'s, so neither shows the other\'s', { skip: !ARENA2 && 'ARENA2_PATH is not set' }, async () => {
  const { readForgePng } = await import('../../forgePng.mjs');
  const { DFPalette } = await import('../../../src/formats/dfPalette.js');
  const pal = new DFPalette();
  pal.load(new Uint8Array(readFileSync(join(ARENA2, 'ART_PAL.COL'))));
  const folder = join(root, 'public/art/studio/forge/WEAPON04/layers');
  const name = (r, f, layer, look, left, z) => `WEAPON04.CIF_${r}-${f}_${layer}${look ? `_${look}` : ''}${left ? (look ? 'Left' : '_Left') : ''}${z ? '_z' : ''}.png`;
  const forgeLayer = async (file, r, f, layer, look, { left = false } = {}) => {
    const at = [look, null].find((l) => existsSync(join(folder, name(r, f, layer, l, left))));
    return at === undefined ? null : { colour: readForgePng(readFileSync(join(folder, name(r, f, layer, at, left)))), depth: readForgePng(readFileSync(join(folder, name(r, f, layer, at, left, true)))) };
  };
  const uploads = new Map();
  const renderer = { uploadTexture: (kind, key, c32) => { if (!uploads.has(key)) uploads.set(key, c32); return key; } };
  const art = (t) => loadFpsWeaponArt(async (n) => new Uint8Array(readFileSync(join(ARENA2, n))), pal, renderer, WEAPON_TYPES.LongBlade, ORCISH, sword(t, ORCISH),
    { customImage: async () => null, forgeImage: async () => null, hand: null, forgeLayer, forgeFirst: false });
  const long = (await art(WEAPONS.Longsword)).records[1].frames[2];
  const short = (await art(WEAPONS.Shortsword)).records[1].frames[2];
  assert.equal(long, `fpw:layers:WEAPON04.CIF:${ORCISH}::1:2`, 'the long sword keyed as every metal is');
  assert.equal(short, `fpw:layers:WEAPON04.CIF:${ORCISH}:OrcishShort::1:2`);
  assert.notDeepEqual(uploads.get(short).colors, uploads.get(long).colors, 'each its own picture');
  assert.equal((await art(WEAPONS.Wakazashi)).records[1].frames[2], short, 'a Wakazashi the short sword');
});
