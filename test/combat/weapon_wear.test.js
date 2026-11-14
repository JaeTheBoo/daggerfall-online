// A weapon's wear in first person (src/combat/weaponWear.js): the forge's frame in hand shows its condition through the
// frame's wear map, and only through it.
//
//   - the tiers: the condition's word picks one, at its ladder's own boundaries, and each tier its reveal
//   - the pass: a scratch climbs the metal's ramp, a stain or chip by metal, a nick clears an edge, highlights dull past
//     Used; only the map's metal is touched, nothing at no wear, a texel outside the band stays outside it
//   - the left hand: its frame wears its right-hand twin's map in its own grid, so the draw's mirror mirrors both
//   - a missing map: no wear and no fetch, never an error
//   - the studio: a map's name is recognised beside its frame and in the dagger's layers, a hand's never
//   - the loader: the worn frames keyed by tier, the dagger's hand never worn, the flail's swing worn too
//   - the rig: a new tier is a new atlas, a point lost within one is not, and the last art is drawn while it loads
//   - (ARENA2) each look's colours are in the weapon palette, outside the metal band, light to dark
//
// The frames, maps, CIFs and palettes the tests make are their own: no game data.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, writeFileSync, readFileSync, rmSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { tmpdir } from 'node:os';
import { writePng, readPng } from '../../tools/pngIO.mjs';
import { studioListing, STUDIO_TREE } from '../../scripts/studioArtIndex.mjs';
import {
  WEAR_TIERS, WEAR_LOOKS, weaponWearTier, wearMark, wearFrame, weaponWearer, createWearHold,
} from '../../src/combat/weaponWear.js';
import {
  forgeWearFile, forgeWearPicture, forgeCifFile, forgeCifLayerFile, installStudioArt, studioUrl, _resetStudioArt,
  STUDIO_INDEX, FORGE_WEAR,
} from '../../src/systems/studioArt/studioArt.js';
import { conditionWord, conditionRung, CONDITION_WORDS } from '../../src/systems/item/itemInfo.js';
import { loadFpsWeaponArt, fpsWeaponQuad, WEAPON_TYPES } from '../../src/combat/fpsWeapon.js';
import { forgeSwayFrames, FORGE_SWAY } from '../../src/combat/forgeSway.js';
import { METAL_DYE_BAND } from '../../src/characters/dyes.js';
import { WEAPON_MATERIALS, WEAPONS } from '../../src/characters/weapons.js';
import { oklab } from '../../src/world/dfLook.js';
import { DFPalette } from '../../src/formats/dfPalette.js';
import { createWeaponRig } from '../../src/combat/weapon/weaponRig.js';
import { EQUIP_SLOTS } from '../../src/systems/equip.js';
import { resetToDefaults } from '../../src/systems/settings/settings.js';
import { _resetModSettings, setModSetting } from '../../src/systems/modSettings.js';

const ARENA2 = process.env.ARENA2_PATH;
const BAND = METAL_DYE_BAND;
/** An item at `current` of `max` condition. */
const at = (current, max = 100) => ({ currentCondition: current, maxCondition: max });

/** The test's own palette: the metal band grey from 220 down by 10, a red ramp from 224 down, a pale ramp from 2 down,
 *  every other index a colour of its own. */
const rgb = (i) => {
  if (i >= BAND && i < BAND + 16) return [220 - 10 * (i - BAND), 220 - 10 * (i - BAND), 220 - 10 * (i - BAND)];
  if (i >= 224) return [250 - 6 * (i - 224), 90 - 2 * (i - 224), 60 - (i - 224)];
  if (i >= 2 && i <= 15) return [255, 252 - 4 * (i - 2), 230 - 6 * (i - 2)];
  return [(i * 37) % 256, (i * 91) % 256, (i * 53) % 256];
};
const palette = {
  getRed: (i) => rgb(i)[0],
  getGreen: (i) => rgb(i)[1],
  getBlue: (i) => rgb(i)[2],
  get: (i) => ({ r: rgb(i)[0], g: rgb(i)[1], b: rgb(i)[2] }),
};
const lightness = (i) => oklab(...rgb(i))[0];

/** A frame of palette indices, `w` x `h`, every texel `index` but a clear border `border` texels wide. */
const frameOf = (w, h, index, border = 1) => ({
  width: w, height: h,
  data: Uint8Array.from({ length: w * h }, (_, t) => {
    const x = t % w, y = Math.floor(t / w);
    return x < border || y < border || x >= w - border || y >= h - border ? 0 : index;
  }),
});
/** A wear map, `w` x `h`: every texel metal and never worn, but those `marks` names (`'x,y'` -> [r, g, b, a]). */
const mapOf = (w, h, marks = {}) => {
  const data = new Uint8Array(w * h * 4).fill(255);
  for (const [xy, rgba] of Object.entries(marks)) {
    const [x, y] = xy.split(',').map(Number);
    data.set(rgba, (y * w + x) * 4);
  }
  return { width: w, height: h, data };
};
const texel = (bmp, x, y) => bmp.data[y * bmp.width + x];
/** The texels two frames of one size differ at, as `'x,y'`. */
const changed = (a, b) => [...a.data].flatMap((v, t) => (v === b.data[t] ? [] : [`${t % a.width},${Math.floor(t / a.width)}`]));

test('WEAR the tiers follow the condition\'s word at its own boundaries: none from Slightly Used up, Used, Worn, then Battered and below', () => {
  assert.deepEqual(WEAR_TIERS.map((tier) => tier.reveal), [0, 48, 110, 180]);
  const pcts = [100, 76, 75, 61, 60, 41, 40, 16, 15, 6, 5, 2, 1, 0];
  assert.deepEqual(pcts.map((pct) => weaponWearTier(at(pct))), [0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 3, 3, 3, 3]);
  // the word and the tier read one ladder, at every percentage and on a pool past a hundred
  const tierOfWord = { [CONDITION_WORDS[4]]: 1, [CONDITION_WORDS[3]]: 2, [CONDITION_WORDS[2]]: 3, [CONDITION_WORDS[1]]: 3, [CONDITION_WORDS[0]]: 3 };
  for (const max of [100, 1600]) {
    for (let current = 0; current <= max; current += max / 100) {
      assert.equal(weaponWearTier(at(current, max)), tierOfWord[conditionWord(at(current, max))] ?? 0, `${current} of ${max}`);
    }
  }
  assert.equal(weaponWearTier(at(959, 1600)), 1, '59%, truncated as ConditionPercentage truncates');
  assert.equal(weaponWearTier(at(977, 1600)), 0, '61%');
  assert.equal(weaponWearTier(null), 0, 'no item');
  assert.equal(weaponWearTier({ currentCondition: 5, maxCondition: 0 }), 0, 'no maximum: no word, no wear');
  assert.equal(weaponWearTier(at(120)), 0, 'past its maximum: its card prints the number');
  assert.equal(conditionRung(at(120)), -1);
  assert.equal(conditionWord(at(120)), '120', 'the word as it was');
});

test('WEAR a scratch lifts a metal texel two steps up its band, shown once the tier\'s reveal passes its red', () => {
  const frame = frameOf(7, 7, BAND + 5);
  const map = mapOf(7, 7, { '3,3': [40, 255, 255, 255], '4,3': [100, 255, 255, 255], '2,3': [150, 255, 255, 255] });
  const used = wearFrame(frame, map, { tier: 1, metal: 'Iron', palette });
  assert.deepEqual(changed(frame, used), ['3,3']);
  assert.equal(texel(used, 3, 3), BAND + 3, 'the band two steps lighter: the dye takes it up the metal\'s own ramp');
  assert.equal(used.worn, 1);
  const worn = wearFrame(frame, map, { tier: 2, metal: 'Iron', palette });
  assert.equal(texel(worn, 4, 3), BAND + 3, '100 shows at Worn');
  assert.equal(texel(worn, 2, 3), BAND + 5, 'and 150 not yet');
  assert.equal(texel(wearFrame(frame, map, { tier: 3, metal: 'Iron', palette }), 2, 3), BAND + 3, '150 at Battered');
  assert.equal(texel(wearFrame(frameOf(5, 5, BAND + 1), mapOf(5, 5, { '2,2': [0, 255, 255, 255] }), { tier: 1, palette }), 2, 2), BAND,
    'never past the band\'s lightest');
  assert.equal(wearFrame(frame, map, { tier: 0, metal: 'Iron', palette }), frame, 'at no wear the frame as it came');
  assert.equal(frame.data[3 * 7 + 3], BAND + 5, 'and the frame asked of is never changed');
});

test('WEAR the green by metal: iron, steel and orcish rust brown, silver, elven, dwarven and mithril each their own tarnish, the dark metals chip darker', () => {
  const map = mapOf(7, 7, { '3,3': [255, 40, 255, 255] });
  for (const metal of ['Iron', 'Steel', 'Orcish', 'Silver', 'Elven', 'Dwarven', 'Mithril']) {
    const out = texel(wearFrame(frameOf(7, 7, BAND + 5), map, { tier: 1, metal, palette }), 3, 3);
    assert.ok(WEAR_LOOKS[metal].stain.includes(out), `${metal}: ${out}`);
    assert.ok(out < BAND || out >= BAND + 16, `${metal}: its stain outside the band, so no dye recolours it`);
  }
  assert.deepEqual(WEAR_LOOKS.Iron, WEAR_LOOKS.Steel);
  assert.deepEqual(WEAR_LOOKS.Iron, WEAR_LOOKS.Orcish);
  const stains = ['Iron', 'Silver', 'Elven', 'Dwarven', 'Mithril'].map((metal) => WEAR_LOOKS[metal].stain.join());
  assert.equal(new Set(stains).size, stains.length, 'each tarnish its own');
  // the stain's step follows the texel's own: a highlight takes its lightest, the darkest metal its darkest
  const lit = wearFrame(frameOf(7, 7, BAND), map, { tier: 1, metal: 'Iron', palette });
  const dark = wearFrame(frameOf(7, 7, BAND + 15), map, { tier: 1, metal: 'Iron', palette });
  assert.equal(texel(lit, 3, 3), WEAR_LOOKS.Iron.stain[0]);
  assert.equal(texel(dark, 3, 3), WEAR_LOOKS.Iron.stain.at(-1));
  for (const metal of ['Adamantium', 'Ebony', 'Daedric']) {
    assert.equal(texel(wearFrame(frameOf(7, 7, BAND + 5), map, { tier: 1, metal, palette }), 3, 3), BAND + 9, `${metal}: four steps darker, in the band`);
    assert.equal(texel(wearFrame(frameOf(7, 7, BAND + 14), map, { tier: 1, metal, palette }), 3, 3), BAND + 15, `${metal}: never past the band's darkest`);
  }
  assert.ok(WEAR_LOOKS.Iron.stain.includes(texel(wearFrame(frameOf(7, 7, BAND + 5), map, { tier: 1, metal: null, palette }), 3, 3)),
    'no metal: steel\'s rust');
});

test('WEAR a nick clears a texel on the outline only, within the tier\'s reach; the frame\'s own edge is not an outline', () => {
  const frame = frameOf(7, 7, BAND + 5);
  const map = mapOf(7, 7, { '1,1': [255, 255, 40, 255], '2,2': [255, 255, 40, 255], '3,3': [255, 255, 0, 255] });
  const used = wearFrame(frame, map, { tier: 1, metal: 'Iron', palette });
  assert.equal(texel(used, 1, 1), 0, 'beside a clear texel: chipped');
  assert.equal(texel(used, 2, 2), BAND + 5, 'two in: past Used\'s reach of one');
  const worn = wearFrame(frame, map, { tier: 2, metal: 'Iron', palette });
  assert.equal(texel(worn, 2, 2), 0, 'Worn reaches two');
  assert.equal(texel(worn, 3, 3), BAND + 5, 'three in: never a hole in the blade');
  assert.equal(texel(worn, 3, 4), BAND + 5, 'beside a chipped texel is not on the outline: a nick never spreads');
  const whole = frameOf(5, 5, BAND + 5, 0);
  assert.equal(texel(wearFrame(whole, mapOf(5, 5, { '0,0': [255, 255, 0, 255] }), { tier: 3, palette }), 0, 0), BAND + 5,
    'a weapon cut by the screen\'s edge goes on past it');
});

test('WEAR only the map\'s metal is worn: a texel its alpha leaves out, wood or grip, and a clear texel stay as they are', () => {
  const frame = frameOf(7, 7, BAND + 5);
  frame.data[3 * 7 + 2] = 40;   // a wood texel the map leaves out
  const map = mapOf(7, 7, { '3,3': [0, 0, 0, 0], '2,3': [0, 0, 0, 0], '0,0': [0, 0, 0, 255], '1,1': [255, 255, 255, 127] });
  const battered = wearFrame(frame, map, { tier: 3, metal: 'Iron', palette });
  assert.equal(texel(battered, 3, 3), BAND + 5, 'no metal: never worn');
  assert.equal(texel(battered, 2, 3), 40);
  assert.equal(texel(battered, 0, 0), 0, 'a clear texel stays clear');
  assert.equal(texel(battered, 1, 1), BAND + 5, 'below half alpha is no metal');
  assert.equal(texel(battered, 4, 4), BAND + 5, 'metal worn by nothing but the dulling, which leaves a mid step');
  assert.equal(wearFrame(frame, mapOf(6, 7), { tier: 3, palette }), frame, 'a map of another size: none');
  assert.equal(wearFrame(frame, null, { tier: 3, palette }), frame, 'no map: none');
});

test('WEAR past Used the brightest steps dull: Worn loses the lightest, Battered the two lightest; a lower step keeps its own', () => {
  const steps = (tier, step) => texel(wearFrame(frameOf(5, 5, BAND + step), mapOf(5, 5), { tier, metal: 'Iron', palette }), 2, 2) - BAND;
  assert.deepEqual([0, 1, 2, 5].map((step) => steps(1, step)), [0, 1, 2, 5], 'Used: none');
  assert.deepEqual([0, 1, 2, 5].map((step) => steps(2, step)), [1, 1, 2, 5]);
  assert.deepEqual([0, 1, 2, 5].map((step) => steps(3, step)), [2, 2, 2, 5]);
});

test('WEAR a metal in the forge\'s own colours wears in the palette and outside the band: a scratch lighter, a chip darker, a highlight dulled, each its own hue', () => {
  const hueGap = (a, b) => { const [, a1, b1] = oklab(...rgb(a)), [, a2, b2] = oklab(...rgb(b)); return Math.hypot(a1 - a2, b1 - b2); };
  const red = 240;
  const scratch = texel(wearFrame(frameOf(5, 5, red), mapOf(5, 5, { '2,2': [0, 255, 255, 255] }), { tier: 1, metal: 'Daedric', palette }), 2, 2);
  assert.ok(lightness(scratch) > lightness(red) && hueGap(scratch, red) < 0.05, `lighter, its own hue: ${scratch}`);
  const chip = texel(wearFrame(frameOf(5, 5, red), mapOf(5, 5, { '2,2': [255, 0, 255, 255] }), { tier: 1, metal: 'Daedric', palette }), 2, 2);
  assert.ok(lightness(chip) < lightness(red) && hueGap(chip, red) < 0.05, `darker, its own hue: ${chip}`);
  const pale = 2;
  const dulled = texel(wearFrame(frameOf(5, 5, pale), mapOf(5, 5), { tier: 3, metal: 'Elven', palette }), 2, 2);
  assert.ok(lightness(dulled) < lightness(pale) && hueGap(dulled, pale) < 0.05, `a highlight brighter than the band's third step dulls: ${dulled}`);
  for (const out of [scratch, chip, dulled]) assert.ok(out && (out < BAND || out >= BAND + 16), `${out}: never into the band, where the dye would take it`);
  assert.equal(texel(wearFrame(frameOf(5, 5, red), mapOf(5, 5), { tier: 3, metal: 'Daedric', palette }), 2, 2), red, 'a dark own colour has no highlight to lose');
});

test('WEAR the left hand\'s frame wears its right-hand twin\'s map in its own grid; the draw\'s mirror mirrors both', async () => {
  const asked = [];
  const map = mapOf(6, 5, { '1,2': [0, 255, 255, 255] });
  const ask = async (file, record, frame, metal, how) => { asked.push([file, record, frame, metal, !!how?.exact]); return map; };
  const wearer = weaponWearer('WEAPON04.CIF', palette, { tier: 1, metal: 'Iron', ask });
  const right = await wearer.worn(frameOf(6, 5, BAND + 5), 1, 2, 'Iron');
  const left = await wearer.worn(frameOf(6, 5, BAND + 5), 1, 2, 'IronLeft');
  const shared = await wearer.worn(frameOf(6, 5, BAND + 5), 1, 2, 'Left');
  assert.deepEqual(asked, [['WEAPON04.CIF', 1, 2, 'Iron', false], ['WEAPON04.CIF', 1, 2, 'Iron', false], ['WEAPON04.CIF', 1, 2, null, false]],
    'the twin\'s map, by the twin\'s own name and asked as the twin asks: a left frame is never asked a map of its own');
  assert.deepEqual(changed(frameOf(6, 5, BAND + 5), right), ['1,2']);
  assert.deepEqual(changed(frameOf(6, 5, BAND + 5), left), ['1,2'], 'the same texel, unmirrored: the left frame lies in the right\'s grid');
  assert.deepEqual(changed(frameOf(6, 5, BAND + 5), shared), ['1,2']);
  // drawn flipped, the frame's u runs from 1 to 0: its wear lands mirrored on the screen, with the weapon
  const art = { weaponType: WEAPON_TYPES.LongBlade, anims: [{ Record: 0, Alignment: 2, Offset: 0, NumFrames: 1 }],
    records: [{ width: 6, height: 5, frames: ['right'], mirrored: ['left'] }] };
  const q = fpsWeaponQuad({ width: 320, height: 200 }, art, 'Idle', 0, { flipHorizontal: true, offsetHeight: 0 });
  assert.deepEqual([q.tex, q.uv], ['left', { u0: 1, v0: 0, u1: 0, v1: 1 }]);
});

test('WEAR a missing map is no wear and never an error: none asked, none found, a fetch that fails', async () => {
  assert.equal(weaponWearer('WEAPON04.CIF', palette, { tier: 0 }), null, 'no wear: no wearer, nothing asked');
  assert.equal(weaponWearer('WEAPON04.CIF', null, { tier: 3 }), null, 'no palette: none');
  const frame = frameOf(5, 5, BAND + 5);
  for (const ask of [async () => null, async () => { throw new Error('gone'); }, () => { throw new Error('at once'); }]) {
    const out = await weaponWearer('WEAPON04.CIF', palette, { tier: 3, ask }).worn(frame, 0, 0, 'Iron');
    assert.equal(out, frame);
    assert.equal(out.worn, undefined, 'unmarked: its texture keeps its plain key');
  }
  const rows = [[frameOf(5, 5, BAND + 5), null], [null]];
  const asked = [];
  await weaponWearer('WEAPON04.CIF', palette, { tier: 2, ask: async (file, record, frame) => { asked.push(`${record}-${frame}`); return mapOf(5, 5, { '2,2': [0, 255, 255, 255] }); } })
    .wornRows(rows, () => 'Iron');
  assert.deepEqual(asked, ['0-0'], 'asked only where the forge drew a frame');
  assert.equal(rows[0][0].worn, 2, 'worn in place');
  assert.deepEqual([rows[0][1], rows[1][0]], [null, null]);
});

test('WEAR the studio names a map beside its frame, a metal\'s, a bow layer\'s and the dagger\'s weapon layer\'s; never a left hand\'s or a hand\'s', () => {
  assert.equal(FORGE_WEAR, '_wear');
  assert.deepEqual(forgeWearFile('forge/WEAPON04/WEAPON04.CIF_1-2_wear.png'),
    { path: 'forge/WEAPON04/WEAPON04.CIF_1-2_wear.png', file: 'WEAPON04.CIF', record: 1, frame: 2, metal: null, key: 'WEAPON04.CIF_1-2_wear' });
  assert.equal(forgeWearFile('forge/WEAPON04/WEAPON04.CIF_1-2_Daedric_wear.png').key, 'WEAPON04.CIF_1-2_Daedric_wear');
  assert.equal(forgeWearFile('forge/WEAPON09/WEAPON09.CIF_0-3_LongIron_wear.png').key, 'WEAPON09.CIF_0-3_LongIron_wear');
  assert.equal(forgeWearFile('forge/WEAPON06/WEAPON06.CIF_7-4_wear.png').key, 'WEAPON06.CIF_7-4_wear', 'a swing\'s frame');
  assert.equal(forgeWearFile('forge/WEAPON02/layers/WEAPON02.CIF_1-2_weapon_Daedric_wear.png').key, 'WEAPON02.CIF_1-2:weapon_Daedric_wear');
  assert.equal(forgeWearFile('forge/WEAPON02/layers/WEAPON02.CIF_1-2_weapon_wear.png').key, 'WEAPON02.CIF_1-2:weapon_wear');
  for (const none of ['forge/WEAPON04/WEAPON04.CIF_1-2_Left_wear.png', 'forge/WEAPON04/WEAPON04.CIF_1-2_IronLeft_wear.png',
    'forge/WEAPON02/layers/WEAPON02.CIF_1-2_hand_Daedric_wear.png', 'forge/WEAPON02/layers/WEAPON02.CIF_1-2_weapon_z_wear.png',
    'forge/WEAPON04/WEAPON04.CIF_1-2_WEAR.png', 'forge/WEAPON04/WEAPON04.CIF_1-2_Gold_wear.png', 'maya/WEAPON04.CIF_1-2_wear.png',
    'forge/WEAPON04/WEAPON04.CIF_1-2.png']) assert.equal(forgeWearFile(none), null, none);
  // a map is no frame and no layer, so it never stands in for one or counts as one
  for (const name of ['forge/WEAPON04/WEAPON04.CIF_1-2_wear.png', 'forge/WEAPON04/WEAPON04.CIF_1-2_Daedric_wear.png',
    'forge/WEAPON02/layers/WEAPON02.CIF_1-2_weapon_Daedric_wear.png']) {
    assert.equal(forgeCifFile(name), null, name);
    assert.equal(forgeCifLayerFile(name), null, name);
  }
  // the folder's check lists a map with no problem, a key of its own beside its frame's
  const root = mkdtempSync(join(tmpdir(), 'weapon-wear-'));
  try {
    const dir = join(root, STUDIO_TREE);
    const put = (path) => { mkdirSync(dirname(join(dir, path)), { recursive: true }); writeFileSync(join(dir, path), writePng(mapOf(2, 2))); };
    mkdirSync(dir, { recursive: true });
    writeFileSync(join(dir, 'artists.json'), JSON.stringify({ artists: [{ folder: 'forge', name: 'forge', approved: 't' }] }));
    const paths = ['forge/WEAPON04/WEAPON04.CIF_1-2.png', 'forge/WEAPON04/WEAPON04.CIF_1-2_wear.png', 'forge/WEAPON04/WEAPON04.CIF_1-2_Iron_wear.png',
      'forge/WEAPON02/layers/WEAPON02.CIF_1-2_weapon_Iron_wear.png'];
    paths.forEach(put);
    const listing = studioListing(root);
    assert.deepEqual(listing.problems, []);
    assert.deepEqual(listing.files, [...paths].sort());
  } finally { rmSync(root, { recursive: true, force: true }); }
});

test('WEAR the studio serves the map of the frame the same ask draws, and fetches only a listed map, once', async () => {
  _resetStudioArt();
  try {
    const files = ['forge/WEAPON04/WEAPON04.CIF_0-0.png', 'forge/WEAPON04/WEAPON04.CIF_0-0_wear.png', 'forge/WEAPON04/WEAPON04.CIF_0-0_Iron.png',
      'forge/WEAPON04/WEAPON04.CIF_0-0_Iron_wear.png', 'forge/WEAPON04/WEAPON04.CIF_1-0_Iron.png', 'forge/WEAPON04/WEAPON04.CIF_1-0.png',
      'forge/WEAPON02/layers/WEAPON02.CIF_0-0_weapon.png', 'forge/WEAPON02/layers/WEAPON02.CIF_0-0_weapon_z.png',
      'forge/WEAPON02/layers/WEAPON02.CIF_0-0_weapon_wear.png', 'forge/WEAPON02/layers/WEAPON02.CIF_0-0_weapon_Iron.png',
      'forge/WEAPON02/layers/WEAPON02.CIF_0-0_weapon_Iron_z.png', 'forge/WEAPON02/layers/WEAPON02.CIF_0-0_weapon_Iron_wear.png'];
    const shade = (path) => (path.includes('Iron') ? 10 : 20);
    const fetched = [];
    const fetch = async (url) => {
      if (url === studioUrl(STUDIO_INDEX)) return new Response(JSON.stringify({ studio: 1, files }), { status: 200 });
      fetched.push(url);
      const path = files.find((p) => url === studioUrl(p));
      return path ? new Response(Uint8Array.from(writePng(mapOf(1, 1, { '0,0': [shade(path), 0, 0, 255] }))), { status: 200 }) : new Response('', { status: 404 });
    };
    await installStudioArt({ fetch, decode: async (bytes) => readPng(bytes) });
    const red = async (...ask) => (await forgeWearPicture(...ask))?.data[0] ?? null;
    assert.equal(await red('WEAPON04.CIF', 0, 0, 'Iron'), 10, 'the metal\'s own frame: its own map');
    assert.equal(await red('WEAPON04.CIF', 0, 0, 'Daedric'), 20, 'a metal the forge shaped no frame for wears the shared frame, and its map');
    assert.equal(await red('WEAPON04.CIF', 0, 0, 'Daedric', { exact: true }), null, 'exact: the metal\'s alone');
    assert.equal(await red('WEAPON04.CIF', 0, 0), 20);
    assert.equal(await red('WEAPON04.CIF', 1, 0, 'Iron'), null, 'the iron frame has no map: never the shared frame\'s, which lies elsewhere');
    assert.equal(await red('WEAPON04.CIF', 1, 0), null);
    assert.equal(await red('WEAPON02.CIF', 0, 0, 'Iron', { layer: true }), 10, 'the dagger\'s iron layer: its map');
    assert.equal(await red('WEAPON02.CIF', 0, 0, 'Daedric', { layer: true }), 20, 'no daedric layer: the shared layer\'s');
    assert.equal(await red('WEAPON04.CIF', 0, 0, 'Iron'), 10);
    assert.ok(fetched.every((url) => url.endsWith('_wear.png')), 'nothing but maps asked for');
    assert.equal(fetched.length, new Set(fetched).size, 'each map fetched once');
    assert.equal(fetched.length, 4);
  } finally {
    _resetStudioArt();
  }
  assert.equal(await forgeWearPicture('WEAPON04.CIF', 0, 0, 'Iron'), null, 'no listing: no map, and no wait');
});

/** A weapon CIF of the test's own: the idle record `idle` ([w, h]), then `records` of `frames` frames each, `w` x `h`. */
function cifBytes(idle, records, [w, h], frames) {
  const parts = Array.from({ length: records }, () => {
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
  const wield = new Uint8Array(12 + idle[0] * idle[1]);
  const view = new DataView(wield.buffer);
  view.setUint16(4, idle[0], true);
  view.setUint16(6, idle[1], true);
  view.setUint16(10, idle[0] * idle[1], true);
  wield.fill(1, 12);
  const all = [wield, ...parts];
  const out = new Uint8Array(all.reduce((n, part) => n + part.length, 0));
  let offset = 0;
  for (const part of all) { out.set(part, offset); offset += part.length; }
  return out;
}
/** A forge picture of the test's own, RGBA: `w` x `h`, grey `v` inside a clear border a texel wide. */
const pictureOf = (w, h, v) => ({
  width: w, height: h,
  data: Uint8Array.from({ length: w * h * 4 }, (_, i) => {
    const t = i >> 2, x = t % w, y = Math.floor(t / w);
    if (x < 1 || y < 1 || x >= w - 1 || y >= h - 1) return 0;
    return i % 4 === 3 ? 255 : v;
  }),
});
/** The loader's renderer: each upload kept by its key. */
const uploader = () => {
  const uploads = new Map();
  return { uploads, renderer: { uploadTexture: (kind, key, c32) => { uploads.set(key, c32); return key; } } };
};
const colourAt = (c32, x, y) => c32.colors[y * c32.width + x];

test('WEAR the loader wears the forge\'s frames by tier, each worn texture keyed apart; at no wear nothing is asked and every key is the old one', async () => {
  const bytes = async () => cifBytes([6, 5], 1, [6, 5], 2);
  const forgeImage = async (file, record, frame, metal) => (metal === 'Iron' || metal === 'IronLeft' ? pictureOf(6, 5, 160) : null);
  const asked = [];
  const wearImage = async (file, record, frame, metal, how) => {
    asked.push(`${record}-${frame}:${metal}:${!!how?.exact}`);
    return record === 1 && frame === 1 ? null : mapOf(6, 5, { '2,2': [0, 255, 255, 255] });
  };
  const load = async (wear) => {
    const { uploads, renderer } = uploader();
    const art = await loadFpsWeaponArt(bytes, palette, renderer, WEAPON_TYPES.LongBlade, WEAPON_MATERIALS.Iron, null,
      { customImage: async () => null, forgeImage, forgeLayer: async () => null, wearImage, wear });
    return { art, uploads };
  };
  const plain = await load(0);
  assert.deepEqual(asked, [], 'no wear: no map asked');
  assert.equal(plain.art.records[0].frames[0], `fpw:forge:WEAPON04.CIF:${WEAPON_MATERIALS.Iron}:0:0`);
  assert.equal(plain.art.records[0].mirrored[0], `${plain.art.records[0].frames[0]}:left`);
  const worn = await load(2);
  assert.deepEqual(asked.filter((a) => a.startsWith('0-0')).sort(), ['0-0:Iron:false', '0-0:Iron:true'], 'the right frame\'s map, and its twin\'s for the left');
  const key = worn.art.records[0].frames[0];
  assert.equal(key, `fpw:forge:WEAPON04.CIF:${WEAPON_MATERIALS.Iron}:0:0${wearMark(2)}`);
  assert.equal(worn.art.records[0].mirrored[0], `${key}:left`, 'the left twin keyed with it');
  assert.notEqual(colourAt(worn.uploads.get(key), 2, 2), colourAt(plain.uploads.get(plain.art.records[0].frames[0]), 2, 2), 'the scratch, dyed');
  assert.equal(colourAt(worn.uploads.get(key), 3, 2), colourAt(plain.uploads.get(plain.art.records[0].frames[0]), 3, 2), 'and only there (Worn dulls the lightest step, not this one)');
  assert.equal(worn.art.records[1].frames[1], `fpw:forge:WEAPON04.CIF:${WEAPON_MATERIALS.Iron}:1:1`, 'a frame without a map keeps its plain key');
  assert.notEqual(wearMark(1), wearMark(2));
  assert.notEqual(wearMark(2), wearMark(3));
  assert.equal(wearMark(0), '', 'no wear: the key it always had');
});

test('WEAR the dagger\'s layers: the weapon worn by its own layer\'s map, the hand never', async () => {
  const bytes = async () => cifBytes([6, 5], 1, [6, 5], 2);
  const depth = (v) => ({ width: 6, height: 5, data: Uint8Array.from({ length: 6 * 5 * 4 }, (_, i) => (i % 4 === 0 ? v : 0)) });
  // the hand over the blade's last row (nearer the eye) and below it
  const handPicture = { width: 6, height: 5, data: Uint8Array.from({ length: 6 * 5 * 4 }, (_, i) => (Math.floor((i >> 2) / 6) >= 3 ? (i % 4 === 3 ? 255 : 120) : 0)) };
  const forgeLayer = async (file, record, frame, layer) => (layer === 'hand' ? { colour: handPicture, depth: depth(1) } : { colour: pictureOf(6, 5, 160), depth: depth(2) });
  const asked = [];
  const wearImage = async (file, record, frame, metal, how) => {
    asked.push([metal, how]);
    return mapOf(6, 5, { '2,2': [0, 255, 255, 255], '2,3': [0, 0, 0, 255], '2,4': [0, 0, 0, 255] });
  };
  const load = async (wear) => {
    const { uploads, renderer } = uploader();
    const art = await loadFpsWeaponArt(bytes, palette, renderer, WEAPON_TYPES.Dagger, WEAPON_MATERIALS.Iron, null,
      { customImage: async () => null, forgeImage: async () => null, forgeLayer, hand: null, wearImage, wear });
    return { key: art.records[0].frames[0], c32: uploads.get(art.records[0].frames[0]) };
  };
  const plain = await load(0), worn = await load(3);
  assert.deepEqual(asked[0], ['Iron', { layer: true }], 'the weapon layer\'s map, by its metal');
  assert.equal(worn.key, `fpw:layers:WEAPON02.CIF:${WEAPON_MATERIALS.Iron}::0:0${wearMark(3)}`);
  assert.notEqual(colourAt(worn.c32, 2, 2), colourAt(plain.c32, 2, 2), 'the blade scratched');
  assert.equal(colourAt(worn.c32, 2, 3), colourAt(plain.c32, 2, 3), 'the hand over the blade untouched, whatever the map says there');
  assert.equal(colourAt(worn.c32, 2, 4), colourAt(plain.c32, 2, 4), 'and the hand alone');
});

test('WEAR the flail\'s swing is worn with its idle: each swing frame by its own map, as the record it stands as', async () => {
  const sway = FORGE_SWAY['WEAPON06.CIF'];
  const asks = [];
  const out = await forgeSwayFrames('WEAPON06.CIF', palette, (bmp, k) => `${k}:${bmp.worn ?? 0}`, 'Iron',
    async () => pictureOf(sway.width, sway.height, 160),
    async (bmp, record, frame) => { asks.push(`${record}-${frame}`); return { ...bmp, worn: 3 }; });
  assert.deepEqual(asks, Array.from({ length: sway.frames }, (_, k) => `${sway.record}-${k}`));
  assert.deepEqual(out.frames, Array.from({ length: sway.frames }, (_, k) => `${k}:3`));
  const unworn = await forgeSwayFrames('WEAPON06.CIF', palette, (bmp, k) => `${k}:${bmp.worn ?? 0}`, 'Iron', async () => pictureOf(sway.width, sway.height, 160));
  assert.equal(unworn.frames[0], '0:0', 'no wear: the swing as it was');
});

test('WEAR a weapon\'s art is held across a change of its wear: the new art once it is in, the last one until then, never another weapon\'s', () => {
  const hold = createWearHold();
  assert.equal(hold('sword', null), null, 'nothing drawn yet: nothing to hold');
  assert.equal(hold('sword', 'pristine'), 'pristine');
  assert.equal(hold('sword', null), 'pristine', 'its new wear loading');
  assert.equal(hold('sword', 'used'), 'used');
  assert.equal(hold('axe', null), null, 'another weapon is never handed the sword\'s');
});

const DT = 1 / 60;
const tick = () => new Promise((resolve) => setTimeout(resolve, 0));

test('WEAR the rig loads a weapon\'s art again when its tier changes, never for a point within one, and draws the last art while it loads', async () => {
  resetToDefaults();
  _resetModSettings();
  setModSetting('weapon-widget', 'Enabled', false);
  const sword = { name: 'Longsword', group: 'Weapons', templateIndex: WEAPONS.Longsword, material: 0, currentCondition: 100, maxCondition: 100 };
  const loads = [];
  const quads = [];
  const cif = cifBytes([40, 30], 6, [60, 40], 5);
  const rig = createWeaponRig({
    renderer: { uploadTexture: (kind, key) => key, drawScreenQuad: (tex) => quads.push(tex) },
    canvas: { width: 320, height: 200, clientWidth: 320, clientHeight: 200 },
    entity: { items: [], equip: { slots: { [EQUIP_SLOTS.RightHand]: sword } }, stats: { speed: 50, strength: 50, agility: 50 } },
    audio: { playOneShot() {} },
    palette,
    fetchBytes: async (name) => { if (name === 'WEAPON04.CIF') loads.push(sword.currentCondition); return cif; },
  });
  rig.toggleSheath();
  const settle = async (frames = 6) => { for (let i = 0; i < frames; i++) { rig.frame(DT); rig.draw(); await tick(); } };
  await settle(60);
  assert.deepEqual(loads, [100], 'equipped: one load');
  sword.currentCondition = 62;
  await settle();
  assert.deepEqual(loads, [100], 'a point lost within a tier is no new atlas');
  sword.currentCondition = 60;
  quads.length = 0;
  rig.frame(DT);
  rig.draw();
  assert.ok(quads.some((tex) => String(tex).includes('WEAPON04.CIF')), `the frame the tier changes still draws the sword, in its last art (${quads})`);
  await settle();
  assert.deepEqual(loads, [100, 60], 'Used: loaded again');
  sword.currentCondition = 41;
  await settle();
  sword.currentCondition = 40;
  await settle();
  assert.deepEqual(loads, [100, 60, 40], 'Worn: again');
  sword.currentCondition = 100;
  await settle();
  assert.deepEqual(loads, [100, 60, 40], 'repaired: its unworn art, already loaded');
});

test('WEAR (ARENA2) each look\'s stain is in the weapon palette, outside the metal band, light to dark, and coloured as its metal\'s wear', { skip: !ARENA2 && 'ARENA2_PATH is not set' }, () => {
  const pal = new DFPalette();
  pal.load(new Uint8Array(readFileSync(join(ARENA2, 'ART_PAL.COL'))), 'ART_PAL.COL');
  const colour = (i) => [pal.getRed(i), pal.getGreen(i), pal.getBlue(i)];
  const hue = (i) => { const [, a, b] = oklab(...colour(i)); return { a, b, chroma: Math.hypot(a, b) }; };
  for (const [metal, look] of Object.entries(WEAR_LOOKS)) {
    if (!('stain' in look)) {
      assert.ok(look.chip > 0, `${metal}: chips darker`);
      continue;
    }
    const steps = look.stain.map((i) => oklab(...colour(i))[0]);
    assert.ok(look.stain.every((i) => i > 0 && i < 256 && (i < BAND || i >= BAND + 16)), `${metal}: in the palette, outside the band`);
    assert.ok(steps.every((l, k) => !k || l < steps[k - 1]), `${metal}: light to dark`);
  }
  const all = (metal, test) => WEAR_LOOKS[metal].stain.every((i) => test(colour(i), hue(i)));
  assert.ok(all('Iron', ([r, g, b]) => r > g && g > b), 'rust: red over green over blue');
  assert.ok(all('Dwarven', ([r, g, b]) => g > r && b > r), 'verdigris: green-blue');
  assert.ok(all('Mithril', ([r, g, b], { b: yellowBlue }) => b > r && yellowBlue < 0), 'mithril: a grey-blue');
  assert.ok(all('Elven', ([r, g, b]) => r >= g && g >= b), 'elven: a brown');
  const silverDarkest = Math.min(...[80, 81, 82, 83, 84, 85, 86, 87, 88].map((i) => oklab(...colour(i))[0]));
  assert.ok(WEAR_LOOKS.Silver.stain.every((i) => oklab(...colour(i))[0] < silverDarkest), 'silver\'s tarnish darker than any silver');
  assert.ok(all('Mithril', (_, { chroma }) => chroma < 0.06), 'mithril\'s dull: little colour');
});
