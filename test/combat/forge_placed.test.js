// A first-person record the forge drew on a canvas of its own (tools/sprite-forge/fpforge.py, a spec's `placed`: the
// sword's, at Diverse Weapons' sizes and places), and the left hand's twins of a layered weapon's layers.
//
//   - the rule: a placed picture is drawn only with its whole record - every frame placed, one size, one place -
//     and a classic-sized one as it always was
//   - the loader: a record wholly the forge's takes its canvas and place; a mod's frame keeps the classic box
//   - the draw: at its place, mirrored with the frame, under the HUD's lift, in the plain rig and the Weapon Widget,
//     whose motions move it from there
//   - the layers: the hand's and the weapon's on one canvas, the place carried; the left hand's twins asked apart
//     and mirrored with, the left one worn by its twin's map
//   - the studio: a frame's PNG place read in its decode; a layer's left twin is exactly its own layer's
//
// The pictures and archives the tests make are their own (tools/pngIO.mjs).
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { crc32 } from 'node:zlib';
import { readPng, writePng } from '../../tools/pngIO.mjs';
import { placedRow, rowPlace, forgeBitmaps, FORGE_DROP, forgeDropOf, FORGE_SHIFT, forgeShiftOf } from '../../src/combat/forgeFrames.js';
import { forgeLayerFrames } from '../../src/combat/handLayers.js';
import { WEAPON_TYPES, loadFpsWeaponArt, fpsWeaponQuad, recordPlace, getWeaponAnims, GENERAL_ANIMS, STATE_INDEX } from '../../src/combat/fpsWeapon.js';
import { WEAPON_MATERIALS, WEAPONS } from '../../src/characters/weapons.js';
import { createWeaponWidget, readWidgetSettings, WEAPON_WIDGET_VENDOR } from '../../src/combat/weapon/weaponWidget.js';
import { createWeaponMachine, machineStep } from '../../src/characters/weaponStates.js';
import { modSettingsOf, _resetModSettings, setModSetting } from '../../src/systems/modSettings.js';
import { wearFrame, weaponWearer } from '../../src/combat/weaponWear.js';
import {
  installStudioArt, _resetStudioArt, studioUrl, STUDIO_INDEX, forgeWeaponPicture, forgeLayerPicture,
} from '../../src/systems/studioArt/studioArt.js';

/** A grey palette: index i is (i, i, i). */
const palette = { getRed: (i) => i, getGreen: (i) => i, getBlue: (i) => i, get: (i) => ({ r: i, g: i, b: i }) };
/** A forge picture of the test's own, RGBA: `w` x `h`, every texel grey `v`, at `place` where given. */
const pic = (w, h, v = 120, place = undefined) => ({
  width: w, height: h, data: Uint8Array.from({ length: w * h * 4 }, (_, i) => (i % 4 === 3 ? 255 : v)),
  ...(place ? { place } : {}),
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
const uploader = () => {
  const uploads = new Map();
  return { uploads, renderer: { uploadTexture: (kind, key, c32) => { uploads.set(key, c32); return key; } } };
};

/** `p` as PNG bytes with its place written in (an `oFFs` chunk after its header), as the forge writes it. */
function placedPng(p, x, y) {
  const png = Buffer.from(writePng(p));
  const body = Buffer.alloc(9);
  body.writeInt32BE(x, 0);
  body.writeInt32BE(y, 4);
  const chunk = Buffer.alloc(21);
  chunk.writeUInt32BE(9, 0);
  chunk.write('oFFs', 4, 'latin1');
  body.copy(chunk, 8);
  chunk.writeUInt32BE(crc32(chunk.subarray(4, 17)), 17);
  return new Uint8Array(Buffer.concat([png.subarray(0, 33), chunk, png.subarray(33)]));
}

test('PL1: a placed picture is drawn only with its whole record, at one size and place; a classic-sized one as it was', () => {
  const size = { width: 6, height: 5 };
  const a = pic(9, 7, 120, [100, 50]), b = pic(9, 7, 120, [100, 50]);
  assert.deepEqual(placedRow([a, b], size), [a, b], 'every frame placed alike: the record is the forge\'s canvas');
  assert.deepEqual(rowPlace([a, b]), [100, 50]);
  assert.deepEqual(placedRow([a, null], size), [null, null], 'a frame missing: no placed frame, the classic ones');
  assert.deepEqual(placedRow([a, pic(9, 7, 120, [101, 50])], size), [null, null], 'two places: none');
  assert.deepEqual(placedRow([a, pic(8, 7, 120, [100, 50])], size), [null, null], 'two sizes: none');
  const classic = pic(6, 5);
  assert.deepEqual(placedRow([a, classic], size), [null, classic], 'beside a classic frame a placed one is dropped');
  assert.deepEqual(placedRow([a, pic(7, 5)], size), [null, null], 'and an unplaced one of another size is none');
  assert.deepEqual(placedRow([classic, pic(7, 5)], size), [classic, null], 'unplaced, only the classic size');
  assert.equal(rowPlace([classic, classic]), null, 'a classic record has no place');
});

test('PL2: the forge\'s frames of a placed record keep their place, read back to palette indices', async () => {
  const shape = { recordCount: 2, getFrameCount: (r) => (r ? 2 : 1), getSize: () => ({ width: 6, height: 5 }) };
  const ask = async (file, r) => (r === 1 ? pic(9, 7, 120, [100, 50]) : pic(6, 5));
  const out = await forgeBitmaps('WEAPON04.CIF', shape, palette, ask);
  assert.deepEqual(out[1].map((f) => [f.width, f.height, f.place]), [[9, 7, [100, 50]], [9, 7, [100, 50]]]);
  assert.equal(out[0][0].place, undefined, 'the classic-sized idle as it was');
  const half = await forgeBitmaps('WEAPON04.CIF', shape, palette, async (file, r, f) => (r === 1 && f === 1 ? null : ask(file, r)));
  assert.deepEqual(half[1], [null, null], 'a record placed in part: the classic frames');
});

test('PL3: a record wholly the forge\'s takes its canvas and place; a mod\'s frame in it keeps the classic box', async () => {
  const bytes = async () => cifBytes([6, 5], 6, [6, 5], 2);
  const forgeImage = async (file, record) => (record === 1 ? pic(9, 7, 120, [100, 50]) : null);
  const load = async (customImage) => {
    const { renderer } = uploader();
    return loadFpsWeaponArt(bytes, palette, renderer, WEAPON_TYPES.LongBlade, WEAPON_MATERIALS.Steel, null,
      { customImage, forgeImage, forgeLayer: async () => null, forgeFirst: false });
  };
  const art = await load(async () => null);
  // a strike of the long blade stands where the forge placed it: only its rest is drawn lower (PL3b)
  assert.deepEqual([art.records[1].width, art.records[1].height, art.records[1].place], [9, 7, [100, 50]]);
  assert.deepEqual([art.records[0].width, art.records[0].height, art.records[0].place], [6, 5, undefined], 'the classic idle');
  const modded = await load(async (name) => (name.includes('_1-1') ? { width: 6, height: 5, colors: new Uint32Array(30) } : null));
  assert.deepEqual([modded.records[1].width, modded.records[1].height, modded.records[1].place], [6, 5, undefined],
    'a mod\'s frame: the classic box, and the forge\'s placed frame gives way');
  assert.ok(!modded.records[1].frames[0].includes(':forge:'), 'its other frame the classic one, not the forge\'s placed one');
  assert.equal(recordPlace(1, [null], [null], [pic(9, 7, 120, [1, 2])])?.width, 9);
  assert.equal(recordPlace(1, [{}], [null], [pic(9, 7, 120, [1, 2])]), null, 'a mod\'s frame in it: no place');
  assert.equal(recordPlace(1, [null, null], [pic(9, 7, 120, [1, 2]), null], [null, pic(9, 7, 120, [1, 3])]), null,
    'its layered frame and its frame at two places: none');
});

test('PL4: a placed record is drawn at its place, under the HUD\'s lift, mirrored with its frame', () => {
  const anims = getWeaponAnims(WEAPON_TYPES.LongBlade);
  const rec = { width: 120, height: 172, place: [200, 28], frames: ['right'], mirrored: ['left'] };
  const art = { weaponType: WEAPON_TYPES.LongBlade, anims, records: [rec] };
  const canvas = { width: 640, height: 400 };
  const q = fpsWeaponQuad(canvas, art, 'Idle', 0, { flipHorizontal: false, offsetHeight: 10 });
  assert.deepEqual(q.rect, { x: 400, y: 46, w: 240, h: 344 }, 'its place scaled, lifted by the HUD');
  assert.equal(q.tex, 'right');
  const flipped = fpsWeaponQuad(canvas, art, 'Idle', 0, { flipHorizontal: true, offsetHeight: 0 });
  assert.deepEqual(flipped.rect, { x: 0, y: 56, w: 240, h: 344 }, 'mirrored across the screen');
  assert.equal(flipped.tex, 'left', 'the frame lit for the left hand');
  assert.deepEqual(flipped.uv, { u0: 1, v0: 0, u1: 0, v1: 1 });
  const strike = { weaponType: WEAPON_TYPES.LongBlade, anims, records: [rec, rec, rec, { ...rec, place: [0, 101] }] };
  const left = fpsWeaponQuad(canvas, strike, 'StrikeLeft', 0, { flipHorizontal: true, offsetHeight: 0 });
  assert.equal(left.rect.x, 0, 'a strike the left hand does not mirror stays at its place');
  assert.equal(left.uv, undefined);
});

test('PL5: a layered record placed: both layers on one canvas, the place carried; the left twins asked apart', async () => {
  const shape = { recordCount: 1, getFrameCount: () => 2, getSize: () => ({ width: 6, height: 5 }) };
  const z = (w, h, place) => ({ width: w, height: h, data: Uint8Array.from({ length: w * h * 4 }, (_, i) => (i % 4 === 3 ? 255 : i % 4 === 0 ? 1 : 0)), place });
  const asked = [];
  const ask = async (file, r, f, layer, look, how) => {
    asked.push(`${f} ${layer} ${how?.left ? 'left' : 'right'}`);
    const at = layer === 'weapon' && f === 1 && how?.left ? [101, 50] : [100, 50];
    return { colour: pic(9, 7, layer === 'hand' ? 90 : 160, at), depth: z(9, 7, at) };
  };
  const toColor32 = (bmp) => ({ width: bmp.width, height: bmp.height, colors: new Uint32Array(bmp.width * bmp.height).fill(7) });
  const right = await forgeLayerFrames('WEAPON04.CIF', shape, palette, { hand: null, metal: null, handDye: null, weaponDye: null, toColor32, ask });
  assert.deepEqual(right[0].map((f) => [f.width, f.height, f.place]), [[9, 7, [100, 50]], [9, 7, [100, 50]]]);
  const left = await forgeLayerFrames('WEAPON04.CIF', shape, palette, { hand: null, metal: null, handDye: null, weaponDye: null, toColor32, ask, left: true });
  assert.deepEqual(left[0], [null, null], 'a left weapon layer off its hand\'s canvas: no left frame in that record');
  assert.ok(asked.includes('0 hand left') && asked.includes('0 weapon left'), 'the left twins asked as the left hand\'s');
});

test('PL6: a laid frame is mirrored with its left twin where the forge made one on its canvas', async () => {
  const bytes = async () => cifBytes([6, 5], 1, [6, 5], 2);
  const z = (v) => ({ width: 6, height: 5, data: Uint8Array.from({ length: 6 * 5 * 4 }, (_, i) => (i % 4 === 0 ? v : i % 4 === 3 ? 255 : 0)) });
  const forgeLayer = async (file, r, f, layer, look, how) => (r === 0 && !how?.left ? null
    : { colour: pic(6, 5, how?.left ? 200 : 100), depth: z(layer === 'hand' ? 2 : 1) });
  const { uploads, renderer } = uploader();
  const art = await loadFpsWeaponArt(bytes, palette, renderer, WEAPON_TYPES.Dagger, WEAPON_MATERIALS.Steel, null,
    { customImage: async () => null, forgeImage: async () => null, forgeLayer, hand: null });
  const rec = art.records[1];
  assert.equal(rec.mirrored[0], `${rec.frames[0]}:left`, 'the left twin keyed beside its frame');
  assert.notDeepEqual(uploads.get(rec.mirrored[0]).colors, uploads.get(rec.frames[0]).colors, 'lit for the left hand');
  assert.equal(art.records[0].mirrored, undefined, 'no laid frame: no twin');
});

test('PL7: a worn frame keeps its place; a left layer is worn by its twin layer\'s map', async () => {
  const frame = { width: 2, height: 1, data: Uint8Array.from([5, 5]), place: [3, 4] };
  const map = { width: 2, height: 1, data: Uint8Array.from([0, 255, 255, 255, 0, 255, 255, 255]) };
  const worn = wearFrame(frame, map, { tier: 3, palette: { getRed: (i) => i * 10, getGreen: (i) => i * 10, getBlue: (i) => i * 10 } });
  assert.deepEqual(worn.place, [3, 4]);
  const asked = [];
  const wearer = weaponWearer('WEAPON04.CIF', palette, { tier: 2, ask: async (...a) => { asked.push(a.slice(3)); return null; } });
  await wearer.worn(frame, 1, 2, 'IronLeft', { layer: true });
  await wearer.worn(frame, 1, 2, 'Iron', { layer: true });
  assert.deepEqual(asked, [['Iron', { layer: true }], ['Iron', { layer: true }]], 'its right twin\'s layer map, asked as the twin asks');
  // steel has no layer of its own: the shared layer's map, the right hand's and the left's alike
  const shared = async (file, record, frame, set, how) => (how?.exact ? null : map);
  const steel = weaponWearer('WEAPON04.CIF', palette, { tier: 3, ask: shared });
  const right = await steel.worn(frame, 1, 2, 'Steel', { layer: true }), left = await steel.worn(frame, 1, 2, 'SteelLeft', { layer: true });
  assert.notDeepEqual(right.data, frame.data, 'the right hand worn');
  assert.deepEqual(left.data, right.data, 'the left hand worn as the right');
});

test('PL8: the studio reads a frame\'s PNG place, and serves a layer\'s left twin as exactly its own layer\'s', async () => {
  _resetStudioArt();
  try {
    const p = pic(3, 2);
    const files = {
      'forge/WEAPON04/WEAPON04.CIF_1-0.png': placedPng(p, 160, 46),
      'forge/WEAPON04/layers/WEAPON04.CIF_1-0_hand_Iron.png': placedPng(p, 160, 46),
      'forge/WEAPON04/layers/WEAPON04.CIF_1-0_hand_Iron_z.png': placedPng(p, 160, 46),
      'forge/WEAPON04/layers/WEAPON04.CIF_1-0_hand_IronLeft.png': placedPng(pic(3, 2, 200), 160, 46),
      'forge/WEAPON04/layers/WEAPON04.CIF_1-0_hand_IronLeft_z.png': placedPng(p, 160, 46),
      'forge/WEAPON04/layers/WEAPON04.CIF_1-0_hand.png': placedPng(p, 160, 46),
      'forge/WEAPON04/layers/WEAPON04.CIF_1-0_hand_z.png': placedPng(p, 160, 46),
      'forge/WEAPON04/layers/WEAPON04.CIF_1-0_hand_Left.png': placedPng(pic(3, 2, 30), 160, 46),
      'forge/WEAPON04/layers/WEAPON04.CIF_1-0_hand_Left_z.png': placedPng(p, 160, 46),
      'forge/WEAPON04/layers/WEAPON04.CIF_1-0_weapon.png': placedPng(p, 160, 46),
      'forge/WEAPON04/layers/WEAPON04.CIF_1-0_weapon_z.png': placedPng(p, 160, 46),
    };
    const fetch = async (url) => {
      if (url === studioUrl(STUDIO_INDEX)) return new Response(JSON.stringify({ studio: 1, files: Object.keys(files) }), { status: 200 });
      for (const [path, bytes] of Object.entries(files)) if (url === studioUrl(path)) return new Response(Uint8Array.from(bytes), { status: 200 });
      return new Response('not here', { status: 404 });
    };
    await installStudioArt({ fetch, decode: async (b) => readPng(b) });
    assert.deepEqual((await forgeWeaponPicture('WEAPON04.CIF', 1, 0)).place, [160, 46], 'its PNG\'s place');
    const iron = await forgeLayerPicture('WEAPON04.CIF', 1, 0, 'hand', 'Iron', { left: true });
    assert.equal(iron.colour.data[0], 200, 'iron gauntlets: their own left twin');
    assert.deepEqual(iron.colour.place, [160, 46]);
    const glass = await forgeLayerPicture('WEAPON04.CIF', 1, 0, 'hand', 'Daedric', { left: true });
    assert.equal(glass.colour.data[0], 30, 'a set with no layer of its own: the shared hand\'s left twin');
    assert.equal(await forgeLayerPicture('WEAPON04.CIF', 1, 0, 'weapon', null, { left: true }), null, 'no left twin made: none, never the right one');
    assert.equal((await forgeLayerPicture('WEAPON04.CIF', 1, 0, 'weapon', null)).colour.data[0], 120, 'the right one as ever');
  } finally {
    _resetStudioArt();
  }
});

test('PL9: the Weapon Widget draws a placed record at its place, as the plain rig does, and an aligned one as ever', () => {
  _resetModSettings();
  setModSetting('diverse-weapons', 'WeaponWidgetPreset', false);
  const base = modSettingsOf(WEAPON_WIDGET_VENDOR);
  const still = { ...base, 'Modules.Bob': false, 'Modules.Inertia': false, 'Modules.Step': false, 'Modules.Offset': false };
  const widget = createWeaponWidget({ settings: () => readWidgetSettings(() => still), audio: { playOneShot: () => {} }, rolls: () => 0,
    missEffect: null, envHit: null, handedness: () => false, bowDrawback: () => true });
  const machine = createWeaponMachine(false, false);
  const draws = [];
  const canvas = { width: 640, height: 400 };
  const renderer = { drawScreenQuad: (tex, rect) => draws.push({ tex, rect: { ...rect } }), uploadTexture: () => 'up' };
  const records = Array.from({ length: 7 }, (_, r) => ({ width: 60, height: 86, frames: Array.from({ length: r ? 5 : 1 }, (_, f) => `t${r}${f}`) }));
  // on the screen's foot, as the widget holds every sprite, but off the idle's right alignment (which would be [200, 28]):
  // only its own place draws it there
  records[0] = { width: 120, height: 172, place: [150, 28], frames: ['idle'] };
  const ctx = {
    renderer, canvas, entity: null, art: { weaponType: WEAPON_TYPES.LongBlade, anims: GENERAL_ANIMS, records },
    weapon: { templateIndex: WEAPONS.Longsword, group: 'Weapons', name: 'Longsword' }, weaponType: WEAPON_TYPES.LongBlade,
    material: WEAPON_MATERIALS.Steel, machine, sheathed: false, usingRightHand: true, equipCountdown: 0, shown: true,
    castPlaying: false, spellArmed: false, thirdPerson: false, reach: 2.5,
    motion: { grounded: true, crouching: false, riding: false, standing: true, speedRatio: 0, baseSpeed: 4, localVel: [0, 0, 0] },
    look: [0, 0], swingHeld: false, cursorActive: false, camera: () => ({ pos: [0, 1, 0], forward: [0, 0, 1] }), activateStarted: () => false,
  };
  machineStep(machine, 0.05, 50);
  widget.lateUpdate(0.05, ctx);
  widget.draw(renderer, canvas);
  widget.endOfFrame();
  assert.equal(widget._w.weaponState, STATE_INDEX.Idle);
  const quad = fpsWeaponQuad(canvas, ctx.art, 'Idle', 0, { flipHorizontal: false, offsetHeight: widget._w.weaponOffsetHeight });
  assert.deepEqual(draws.at(-1).rect, quad.rect, 'where the plain rig draws it');
  assert.deepEqual([draws.at(-1).rect.w, draws.at(-1).rect.h], [240, 344], 'at its own canvas, the screen\'s scale');
  assert.equal(draws.at(-1).rect.x, 300, 'at its own place, not the idle\'s right alignment');
});

test('PL10: the Weapon Widget\'s bob moves a placed record as it moves an aligned one', () => {
  /** The idle's rect each tick of two seconds' walk, Bob on, the other motions off: placed, or aligned as ever. */
  const walk = (place) => {
    _resetModSettings();
    setModSetting('diverse-weapons', 'WeaponWidgetPreset', false);
    const settings = { ...modSettingsOf(WEAPON_WIDGET_VENDOR), 'Modules.Inertia': false, 'Modules.Step': false, 'Modules.Offset': false };
    const widget = createWeaponWidget({ settings: () => readWidgetSettings(() => settings), audio: { playOneShot: () => {} },
      rolls: () => 0, missEffect: null, envHit: null, handedness: () => false, bowDrawback: () => true });
    const machine = createWeaponMachine(false, false);
    const rects = [];
    const renderer = { drawScreenQuad: (tex, rect) => rects.push({ ...rect }), uploadTexture: () => 'up' };
    const records = Array.from({ length: 7 }, (_, r) => ({ width: 60, height: 86, frames: Array.from({ length: r ? 5 : 1 }, (_, f) => `t${r}${f}`) }));
    records[0] = { width: 148, height: 200, ...(place ? { place } : {}), frames: ['idle'] };
    const ctx = {
      renderer, canvas: { width: 640, height: 400 }, entity: null, art: { weaponType: WEAPON_TYPES.LongBlade, anims: GENERAL_ANIMS, records },
      weapon: { templateIndex: WEAPONS.Longsword, group: 'Weapons', name: 'Longsword' }, weaponType: WEAPON_TYPES.LongBlade,
      material: WEAPON_MATERIALS.Steel, machine, sheathed: false, usingRightHand: true, equipCountdown: 0, shown: true,
      castPlaying: false, spellArmed: false, thirdPerson: false, reach: 2.5,
      motion: { grounded: true, crouching: false, riding: false, standing: false, speedRatio: 1, baseSpeed: 4, localVel: [0, 0, 4] },
      look: [0, 0], swingHeld: false, cursorActive: false, camera: () => ({ pos: [0, 1, 0], forward: [0, 0, 1] }), activateStarted: () => false,
    };
    for (let tick = 1; tick <= 40; tick++) {
      machineStep(machine, 0.05, 50 * tick);
      widget.lateUpdate(0.05, ctx);
      widget.draw(renderer, ctx.canvas);
      widget.endOfFrame();
    }
    return rects.map((r) => [r.x - rects[0].x, r.y - rects[0].y]);
  };
  const placed = walk([172, 0]), aligned = walk(null);
  assert.ok(placed.some(([dx, dy]) => Math.abs(dx) > 1 && Math.abs(dy) > 1), 'the walk bobs it');
  placed.forEach(([dx, dy], tick) => {
    assert.ok(Math.abs(dx - aligned[tick][0]) < 1e-9 && Math.abs(dy - aligned[tick][1]) < 1e-9, `tick ${tick}: as the aligned sprite bobs`);
  });
});

test('PL11: a mod\'s frame answers before a forge frame at the classic size, and the forge\'s frames fill the rest', async () => {
  const bytes = async () => cifBytes([6, 5], 6, [6, 5], 2);
  const forgeImage = async () => pic(6, 5, 90);   // every frame the forge's, at the classic size, unplaced
  const modded = { width: 6, height: 5, colors: new Uint32Array(30).fill(0xff0000ff) };
  const { renderer, uploads } = uploader();
  const art = await loadFpsWeaponArt(bytes, palette, renderer, WEAPON_TYPES.LongBlade, WEAPON_MATERIALS.Steel, null,
    { customImage: async (name) => (name.includes('_1-1') ? modded : null), forgeImage, forgeLayer: async () => null, forgeFirst: false });
  assert.match(art.records[1].frames[1], /^fpw:WEAPON04\.CIF_1-1/, 'the mod\'s frame');
  assert.equal(uploads.get(art.records[1].frames[1]).colors, modded.colors, 'the mod\'s pixels, over the forge\'s');
  assert.match(art.records[1].frames[0], /^fpw:forge:/, 'beside it the forge\'s');
  assert.deepEqual([art.records[1].width, art.records[1].height, art.records[1].place], [6, 5, undefined], 'in the classic box');
});

test('PL3b: the long blade is drawn 60 pixels below its forged place, enchanted or plain; every other weapon where the forge placed it (mutants: no drop; the drop on every weapon; the drop on every record)', async () => {
  assert.equal(forgeDropOf('WEAPON04.CIF'), 60);
  assert.equal(forgeDropOf('weapon04.cif'), 60, 'the file asked in any case');
  assert.equal(forgeDropOf('WEAPO104.CIF'), 60);
  for (const file of ['WEAPON01.CIF', 'WEAPON02.CIF', 'WEAPON05.CIF', 'WEAPON06.CIF', 'WEAPON07.CIF', 'WEAPON08.CIF', 'WEAPON09.CIF', 'WEAPON10.CIF', null]) {
    assert.equal(forgeDropOf(file), 0, `${file}: where it was forged`);
  }
  const bytes = async () => cifBytes([6, 5], 6, [6, 5], 2);
  const forgeImage = async (file, record) => (record === 1 ? pic(9, 7, 120, [100, 50]) : null);
  const { renderer } = uploader();
  const mace = await loadFpsWeaponArt(bytes, palette, renderer, WEAPON_TYPES.Mace, WEAPON_MATERIALS.Steel, null,
    { customImage: async () => null, forgeImage, forgeLayer: async () => null, forgeFirst: false });
  assert.deepEqual(mace.records[1].place, [100, 50], 'a mace stands where it was forged');
  const blade = await loadFpsWeaponArt(bytes, palette, renderer, WEAPON_TYPES.LongBlade, WEAPON_MATERIALS.Steel, null,
    { customImage: async () => null, forgeImage: async () => pic(9, 7, 120, [100, 50]), forgeLayer: async () => null, forgeFirst: false });
  assert.deepEqual(blade.records[0].place, [100 + FORGE_SHIFT['WEAPON04.CIF'], 50 + FORGE_DROP['WEAPON04.CIF']], 'the long blade at rest, drawn lower and to the right');
  assert.deepEqual([forgeShiftOf('weapon04.cif'), forgeShiftOf('WEAPO104.CIF'), forgeShiftOf('WEAPON05.CIF')], [40, 40, 0], 'the long blade alone');
  assert.deepEqual(blade.records[1].place, [100, 50], 'its strike where it was forged: lowered as far, it leaves the screen');
});
