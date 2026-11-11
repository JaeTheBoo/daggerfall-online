// A first-person record the forge grew past Daggerfall's box (tools/sprite-forge/fpgrow.py, a spec's `grown`): its
// pictures hold all the weapon draws there, and where the classic box lies in them (`box`, the PNG's `boXs`).
//
//   - the rule: grown pictures are drawn only with their whole record - every frame grown, one canvas, one box at the
//     classic frame's size - and a classic-sized one as it always was
//   - the draw: the box laid out as the classic frame is, in the plain rig and the Weapon Widget, its alignment, flip
//     and HUD lift alike, and the picture round it, its room mirrored with the frame
//   - the loader: a record wholly the forge's takes its canvas, place and box; the layers and the wear keep them
//   - the flail's swing: grown frames swing as their own, the idle wearing their place and box
//   - the studio: a PNG's `boXs` read beside its place
//
// The pictures and archives the tests make are their own (tools/pngIO.mjs).
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { crc32 } from 'node:zlib';
import { readPng, writePng } from '../../tools/pngIO.mjs';
import { oneCanvas, placeOf, placedRow, forgeBitmaps } from '../../src/combat/forgeFrames.js';
import { forgeSwayFrames, wearSway, FORGE_SWAY } from '../../src/combat/forgeSway.js';
import { WEAPON_TYPES, fpsWeaponQuad, recordPlace, getWeaponAnims, FLIP_STATES, STATE_INDEX } from '../../src/combat/fpsWeapon.js';
import { WEAPON_MATERIALS, WEAPONS } from '../../src/characters/weapons.js';
import { createWeaponWidget, readWidgetSettings, WEAPON_WIDGET_VENDOR } from '../../src/combat/weapon/weaponWidget.js';
import { createWeaponMachine, machineStep } from '../../src/characters/weaponStates.js';
import { modSettingsOf, _resetModSettings, setModSetting } from '../../src/systems/modSettings.js';
import { wearFrame } from '../../src/combat/weaponWear.js';
import { pngBox, pngOffset } from '../../src/formats/pngOffset.js';
import { installStudioArt, _resetStudioArt, studioUrl, STUDIO_INDEX, forgeWeaponPicture } from '../../src/systems/studioArt/studioArt.js';

/** A grey palette: index i is (i, i, i). */
const palette = { getRed: (i) => i, getGreen: (i) => i, getBlue: (i) => i, get: (i) => ({ r: i, g: i, b: i }) };
/** A forge picture of the test's own, RGBA: `w` x `h`, every texel grey `v`, at `place` with `box` where given. */
const pic = (w, h, v = 120, place = undefined, box = undefined) => ({
  width: w, height: h, data: Uint8Array.from({ length: w * h * 4 }, (_, i) => (i % 4 === 3 ? 255 : v)),
  ...(place ? { place } : {}), ...(box ? { box } : {}),
});

/** `p` as PNG bytes with its place (`oFFs`) and its box (`boXs`) written in after its header, as the forge writes them. */
function grownPng(p, [x, y], box) {
  const png = Buffer.from(writePng(p));
  const chunk = (type, body) => {
    const out = Buffer.alloc(12 + body.length);
    out.writeUInt32BE(body.length, 0);
    out.write(type, 4, 'latin1');
    body.copy(out, 8);
    out.writeUInt32BE(crc32(out.subarray(4, 8 + body.length)), 8 + body.length);
    return out;
  };
  const place = Buffer.alloc(9);
  place.writeInt32BE(x, 0);
  place.writeInt32BE(y, 4);
  const boxed = Buffer.alloc(16);
  box.forEach((v, i) => boxed.writeInt32BE(v, i * 4));
  return new Uint8Array(Buffer.concat([png.subarray(0, 33), chunk('oFFs', place), chunk('boXs', boxed), png.subarray(33)]));
}

test('GR1: grown pictures are drawn only with their whole record, on one canvas, round a box of the classic size', () => {
  const size = { width: 6, height: 5 };
  const a = pic(10, 9, 120, [-2, -4], [2, 4, 6, 5]), b = pic(10, 9, 90, [-2, -4], [2, 4, 6, 5]);
  assert.deepEqual(placedRow([a, b], size), [a, b], 'every frame grown alike');
  assert.deepEqual(placedRow([a, pic(10, 9, 120, [-2, -4], [3, 4, 6, 5])], size), [null, null], 'the box in two places: none');
  assert.deepEqual(placedRow([a, pic(10, 9, 120, [-2, -4])], size), [null, null], 'one grown, one placed: none');
  assert.deepEqual(placedRow([pic(10, 9, 120, [-2, -4], [2, 4, 5, 5]), pic(10, 9, 120, [-2, -4], [2, 4, 5, 5])], size),
    [null, null], 'a box not the classic frame\'s size: another record\'s, none');
  const classic = pic(6, 5);
  assert.deepEqual(placedRow([a, classic], size), [null, classic], 'beside a classic frame a grown one is dropped');
  assert.ok(oneCanvas(a, b) && !oneCanvas(a, { ...b, box: [2, 3, 6, 5] }) && !oneCanvas(a, null));
  assert.deepEqual(placeOf(a), { place: [-2, -4], box: [2, 4, 6, 5] });
  assert.deepEqual(placeOf(pic(9, 7, 1, [3, 4])), { place: [3, 4] }, 'a placed one: its place alone');
  assert.deepEqual(placeOf(classic), {});
  assert.deepEqual(recordPlace(1, [null, null], [null, null], [a, b]), { width: 10, height: 9, at: [-2, -4], box: [2, 4, 6, 5] });
  assert.equal(recordPlace(1, [null, null], [null, null], [a, { ...b, box: [1, 4, 6, 5] }]), null, 'two boxes: no place');
});

test('GR2: the plain rig lays a grown record\'s box out as the classic frame, in every state, flipped or not, and draws round it', () => {
  const canvas = { width: 640, height: 400 }, sx = 2, sy = 2;
  const types = ['Staff', 'Dagger', 'LongBlade', 'Mace', 'Flail', 'Warhammer', 'Battleaxe', 'Melee'];
  let checked = 0;
  for (const type of types) {
    const anims = getWeaponAnims(WEAPON_TYPES[type]);
    for (const state of Object.keys(STATE_INDEX)) {
      const anim = anims[STATE_INDEX[state]];
      if (!anim || anim.Record == null) continue;
      const [bw, bh] = [37 + anim.Record * 11, 60 + anim.Record * 9];
      const box = [7, 12, bw, bh];
      const [w, h] = [bw + 7 + 30, bh + 12];   // room left, above and right; none below: the screen's foot
      const records = [];
      records[anim.Record] = { width: bw, height: bh, frames: ['classic'] };
      const classic = { weaponType: WEAPON_TYPES[type], anims, records: [...records] };
      records[anim.Record] = { width: w, height: h, place: [0, 0], box, frames: ['grown'], mirrored: ['left'] };
      const grown = { weaponType: WEAPON_TYPES[type], anims, records };
      for (const flipHorizontal of [false, true]) {
        for (const offsetHeight of [0, 16]) {
          const at = `${type} ${state} ${flipHorizontal ? 'flipped' : ''} lifted ${offsetHeight}`;
          const c = fpsWeaponQuad(canvas, classic, state, 0, { flipHorizontal, offsetHeight });
          const g = fpsWeaponQuad(canvas, grown, state, 0, { flipHorizontal, offsetHeight });
          if (!c || !g) continue;
          const mirrored = flipHorizontal && FLIP_STATES.includes(state);
          const boxX = g.rect.x + (mirrored ? w - box[0] - bw : box[0]) * sx;
          assert.ok(Math.abs(boxX - c.rect.x) < 1e-9, `${at}: the box where the classic frame is (${boxX} against ${c.rect.x})`);
          assert.ok(Math.abs(g.rect.y + box[1] * sy - c.rect.y) < 1e-9, `${at}: on the classic frame's row`);
          assert.deepEqual([g.rect.w, g.rect.h], [w * sx, h * sy], `${at}: the whole picture`);
          assert.equal(g.rect.y + g.rect.h, c.rect.y + c.rect.h, `${at}: one foot`);
          assert.deepEqual(g.uv, c.uv, `${at}: mirrored as the classic frame`);
          assert.equal(g.tex, mirrored ? 'left' : 'grown', `${at}: the left hand's twin where it mirrors`);
          checked++;
        }
      }
    }
  }
  assert.ok(checked > 150, `${checked} draws`);
});

/** The Weapon Widget's idle rect over two records 0: the classic frame and the grown one, motions off. */
function widgetIdle(record, left) {
  _resetModSettings();
  setModSetting('diverse-weapons', 'WeaponWidgetPreset', false);
  const still = { ...modSettingsOf(WEAPON_WIDGET_VENDOR), 'Modules.Bob': false, 'Modules.Inertia': false, 'Modules.Step': false, 'Modules.Offset': false };
  const widget = createWeaponWidget({ settings: () => readWidgetSettings(() => still), audio: { playOneShot: () => {} }, rolls: () => 0,
    missEffect: null, envHit: null, handedness: () => left, bowDrawback: () => true });
  const machine = createWeaponMachine(false, false);
  const draws = [];
  const renderer = { drawScreenQuad: (tex, rect, uv) => draws.push({ tex, rect: { ...rect }, uv }), uploadTexture: () => 'up' };
  const records = Array.from({ length: 7 }, (_, r) => ({ width: 60, height: 86, frames: Array.from({ length: r ? 5 : 1 }, (_, f) => `t${r}${f}`) }));
  records[0] = record;
  const canvas = { width: 640, height: 400 };
  const ctx = {
    renderer, canvas, entity: null, art: { weaponType: WEAPON_TYPES.Mace, anims: getWeaponAnims(WEAPON_TYPES.Mace), records },
    weapon: { templateIndex: WEAPONS.Mace, group: 'Weapons', name: 'Mace' }, weaponType: WEAPON_TYPES.Mace,
    material: WEAPON_MATERIALS.Iron, machine, sheathed: false, usingRightHand: true, equipCountdown: 0, shown: true,
    castPlaying: false, spellArmed: false, thirdPerson: false, reach: 2.5,
    motion: { grounded: true, crouching: false, riding: false, standing: true, speedRatio: 0, baseSpeed: 4, localVel: [0, 0, 0] },
    look: [0, 0], swingHeld: false, cursorActive: false, camera: () => ({ pos: [0, 1, 0], forward: [0, 0, 1] }), activateStarted: () => false,
  };
  machineStep(machine, 0.05, 50);
  widget.lateUpdate(0.05, ctx);
  widget.draw(renderer, canvas);
  widget.endOfFrame();
  return draws.at(-1);
}

test('GR3: the Weapon Widget lays a grown idle\'s box where it lays the classic idle, either hand, and draws round it', () => {
  const box = [9, 20, 81, 79], w = 81 + 9 + 40, h = 79 + 20;
  for (const left of [false, true]) {
    const classic = widgetIdle({ width: 81, height: 79, frames: ['classic'] }, left);
    assert.equal(classic.uv.u0, left ? 1 : 0, 'the left-handed idle drawn mirrored');
    const grown = widgetIdle({ width: w, height: h, place: [0, 0], box, frames: ['grown'], mirrored: ['twin'] }, left);
    const boxX = grown.rect.x + (left ? w - box[0] - box[2] : box[0]) * 2;
    assert.ok(Math.abs(boxX - classic.rect.x) < 1e-9, `${left ? 'left' : 'right'}: the box where the classic idle is`);
    assert.ok(Math.abs(grown.rect.y + box[1] * 2 - classic.rect.y) < 1e-9, 'on its row');
    assert.deepEqual([grown.rect.w, grown.rect.h], [w * 2, h * 2]);
    assert.deepEqual(grown.uv, classic.uv, 'mirrored as the classic idle');
    assert.equal(grown.tex, left ? 'twin' : 'grown');
  }
});

test('GR4: the loader\'s rows keep a grown picture\'s place and box, snapped and worn', async () => {
  const shape = { recordCount: 2, getFrameCount: (r) => (r ? 2 : 1), getSize: () => ({ width: 6, height: 5 }) };
  const ask = async (file, r) => (r === 1 ? pic(10, 9, 120, [-2, -4], [2, 4, 6, 5]) : pic(6, 5));
  const out = await forgeBitmaps('WEAPON05.CIF', shape, palette, ask);
  assert.deepEqual(out[1].map((f) => [f.width, f.height, f.place, f.box]), [[10, 9, [-2, -4], [2, 4, 6, 5]], [10, 9, [-2, -4], [2, 4, 6, 5]]]);
  assert.equal(out[0][0].box, undefined, 'the classic idle as it was');
  const map = { width: 10, height: 9, data: Uint8Array.from({ length: 90 * 4 }, (_, i) => (i % 8 < 4 ? 0 : 255)) };
  const worn = wearFrame(out[1][0], map, { tier: 3, palette });
  assert.ok(worn !== out[1][0] && worn.worn === 3, 'worn');
  assert.deepEqual([worn.place, worn.box], [[-2, -4], [2, 4, 6, 5]], 'worn, still grown');
});

test('GR5: the flail\'s grown swing swings as its own, and the idle wears its place and box', async () => {
  const sway = FORGE_SWAY['WEAPON06.CIF'];
  const box = [5, 30, sway.width, sway.height];
  const grownAsk = async () => pic(sway.width + 40, sway.height + 30, 120, [180, 61], box);
  const bake = (bmp) => bmp;
  const swung = await forgeSwayFrames('WEAPON06.CIF', palette, bake, null, grownAsk);
  assert.deepEqual([swung.width, swung.height, swung.place, swung.box, swung.frames.length],
    [sway.width + 40, sway.height + 30, [180, 61], box, sway.frames]);
  const mixed = async (file, r, k) => (k === 3 ? pic(sway.width + 40, sway.height + 30, 120, [181, 61], box) : grownAsk());
  assert.equal(await forgeSwayFrames('WEAPON06.CIF', palette, bake, null, mixed), null, 'a frame on another canvas: no swing');
  const classic = await forgeSwayFrames('WEAPON06.CIF', palette, bake, null, async () => pic(sway.width, sway.height));
  assert.equal(classic.place, undefined, 'a classic swing as ever');
  const art = { records: [{ width: 87, height: 109, place: [1, 2], box: [3, 4, 87, 109], frames: ['idle'] }], sway: swung };
  wearSway(art, 0);
  assert.deepEqual([art.records[0].width, art.records[0].place, art.records[0].box], [sway.width + 40, [180, 61], box]);
  wearSway({ ...art, sway: classic }, 0);
  assert.deepEqual([art.records[0].width, art.records[0].place, art.records[0].box], [sway.width, undefined, undefined],
    'a classic swing: the idle neither placed nor grown');
});

test('GR6: a PNG\'s box is read beside its place, and the studio serves both', async () => {
  const bytes = grownPng(pic(3, 2), [-96, -32], [10, 40, 1, 1]);
  assert.deepEqual(pngOffset(bytes), { x: -96, y: -32 });
  assert.deepEqual(pngBox(bytes), { x: 10, y: 40, width: 1, height: 1 });
  assert.equal(pngBox(writePng(pic(3, 2))), null, 'no box chunk: none');
  _resetStudioArt();
  try {
    const files = { 'forge/WEAPON05/WEAPON05.CIF_1-0.png': bytes };
    const fetch = async (url) => {
      if (url === studioUrl(STUDIO_INDEX)) return new Response(JSON.stringify({ studio: 1, files: Object.keys(files) }), { status: 200 });
      for (const [path, b] of Object.entries(files)) if (url === studioUrl(path)) return new Response(Uint8Array.from(b), { status: 200 });
      return new Response('not here', { status: 404 });
    };
    await installStudioArt({ fetch, decode: async (b) => readPng(b) });
    const got = await forgeWeaponPicture('WEAPON05.CIF', 1, 0);
    assert.deepEqual([got.place, got.box], [[-96, -32], [10, 40, 1, 1]]);
  } finally {
    _resetStudioArt();
  }
});
