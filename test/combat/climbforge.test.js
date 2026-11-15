// The climbing hands' forged frames (src/combat/climbForge.js): the frames against their catalogue and the forge's spec
// (tools/sprite-forge/specs/CLIMB.json), the law's open hand through holds and moves, and the draw wearing them, the
// paintings standing in when they are not there.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { readPng } from '../../tools/pngIO.mjs';
import { CLIMB_FORGE, CLIMB_FORGE_DIR, CLIMB_LAYERS, CLIMB_OUTFIT, climbForgeFiles, climbFrameAt, climbFrameBox, climbFrameFile, climbGarments, climbSetFiles } from '../../src/combat/climbForge.js';
import { ClimbHands, createClimbHands, GRIP_ART, REACH_ART } from '../../src/combat/climbHands.js';
import { RUN_SETS } from '../../src/combat/runForge.js';
import { fistRecordLook } from '../../src/combat/fistArmour.js';
import { snapForgeFrame } from '../../src/combat/forgeFrames.js';
import { frameToColor32 } from '../../src/combat/fpsWeapon.js';
import { ARMOR_MATERIAL } from '../../src/systems/armorMaterials.js';

const root = new URL('../../', import.meta.url);
const rd = (p) => readFileSync(new URL(p, root));
const spec = JSON.parse(rd('tools/sprite-forge/specs/CLIMB.json'));
const DT = 1 / 60;
const N = [0, 0, -1];
const at = (x, y = 1) => [x, y, 0];
const hang = (x = 0, extra = {}) => ({ mode: 'hang', classic: false, normal: N, lipY: 2.8, track: at(x), feet: at(x), grip: 1, move: null, ...extra });
const air = (p) => ({ mode: null, classic: false, normal: null, lipY: null, track: p, feet: p, grip: 1, move: null });
const lerp = (a, b, t) => a + (b - a) * t;
/** Each frame's open for each hand on the screen. A frame is a snapshot, or a move's `{ climb, mt }`: the motor's one
 *  move object, its clock set frame by frame. */
const drive = (law, frames) => frames.map((f) => {
  const c = f.climb ?? f;
  if (f.mt != null) c.move.t = f.mt;
  const o = law.update(DT, c, { yaw: 0, pitch: 0 });
  return Object.fromEntries(o.grips.map((g) => [g.side, g.open]));
});
const moveFrames = (m, dur, base) => {
  const obj = { ...m, t: 0, dur };
  const n = Math.round(dur / DT);
  return Array.from({ length: n }, (_, i) => { const t = (i + 1) / n; return { climb: { ...base(t), move: obj }, mt: t }; });
};

test('CLIMB-FORGE the frames: each series as its catalogue says, a layer a garment, each frame its painting\'s canvas grown by the pad, and the spec the same', () => {
  const arts = { grip: GRIP_ART, reach: REACH_ART };
  for (const [name, s] of Object.entries(CLIMB_FORGE)) {
    const art = arts[name];
    const [l, t, r, b] = s.pad;
    assert.deepEqual([s.w, s.h], [art.w + l + r, art.h + t + b], `${name}: the painting's canvas and its pad`);
    for (let k = 0; k < s.count; k++) {
      const drawn = CLIMB_LAYERS.map((layer) => {
        const png = readPng(rd(`public/${climbFrameFile(s, k, CLIMB_OUTFIT[layer])}`));
        assert.deepEqual([png.width, png.height], [s.w, s.h], `${CLIMB_OUTFIT[layer]}/${name}-${k}`);
        let on = 0;
        for (let i = 3; i < png.data.length; i += 4) on += png.data[i] > 0 ? 1 : 0;
        return on;
      });
      assert.ok(drawn.every((on) => on > 0.04 * s.w * s.h), `${name}-${k}: each garment draws its part (${drawn})`);
      assert.ok(drawn[0] + drawn[1] > 0.15 * s.w * s.h, `${name}-${k} draws an arm`);
    }
    const rec = spec.records.find((x) => x.series?.name === name);
    assert.ok(rec, `${name}: a spec record renders it`);
    assert.equal(rec.picture, `public/${art.file}`);
    assert.deepEqual(rec.canvas, [art.w, art.h]);
    assert.equal(rec.series.frames, s.count);
    assert.deepEqual(rec.series.pad, [...s.pad]);
    const [x, y] = rec.screen;
    assert.ok(x - l >= 0 && y - t >= 0 && x + art.w + r <= 320 && y + art.h + b <= 200, `${name}: rendered whole on the eye's screen`);
  }
  const series = (garment) => [
    ...Array.from({ length: CLIMB_FORGE.grip.count }, (_, k) => `${CLIMB_FORGE_DIR}${garment}/grip-${k}.png`),
    ...Array.from({ length: CLIMB_FORGE.reach.count }, (_, k) => `${CLIMB_FORGE_DIR}${garment}/reach-${k}.png`),
  ];
  assert.deepEqual(CLIMB_LAYERS, ['arm', 'hand'], 'the arm\'s garment under the hand\'s');
  assert.deepEqual(climbForgeFiles(), [...series(CLIMB_OUTFIT.arm), ...series(CLIMB_OUTFIT.hand)]);
  assert.deepEqual(climbForgeFiles({ arm: 'mail', hand: 'plate' }), [...series('mail'), ...series('plate')], 'armour is a garment more');
});

test('CLIMB-FORGE a frame by how open the hand is, and its box the painting\'s grown by the pad, mirrored with the hand', () => {
  const s = CLIMB_FORGE.grip;
  assert.deepEqual([climbFrameAt(s, 0), climbFrameAt(s, 1), climbFrameAt(s, -3), climbFrameAt(s, 9), climbFrameAt(s, NaN)], [0, s.count - 1, 0, s.count - 1, 0]);
  const b = { x: 10, y: 50, w: GRIP_ART.w * 2, h: GRIP_ART.h * 2, flip: false };
  const [l, t, r, d] = s.pad;
  assert.deepEqual(climbFrameBox(b, GRIP_ART, s), { ...b, x: 10 - 2 * l, y: 50 - 2 * t, w: (GRIP_ART.w + l + r) * 2, h: (GRIP_ART.h + t + d) * 2 });
  const m = climbFrameBox({ ...b, flip: true }, GRIP_ART, s);
  assert.equal(m.x, 10 - 2 * r, 'the right hand is the left mirrored: so is its pad');
});

test('CLIMB-FORGE the law: a still hang holds the stone, a shimmy\'s reaching hand opens and closes on the next, a catch closes on the hold', () => {
  const law = new ClimbHands();
  let o = {};
  for (let i = 0; i < 120; i++) o = drive(law, [hang(0)])[0];
  assert.deepEqual(o, { L: 0, R: 0 }, 'hanging still: both on the stone');
  const shimmy = drive(law, Array.from({ length: 150 }, (_, i) => hang(i * 0.012)));
  const peak = Math.max(...shimmy.map((f) => Math.max(f.L ?? 0, f.R ?? 0)));
  assert.ok(peak > 0.8, `a reaching hand opens (${peak.toFixed(2)})`);
  assert.ok(shimmy.some((f) => f.L > 0.5) && shimmy.some((f) => f.R > 0.5), 'each in turn');
  for (let i = 0; i < 120; i++) o = drive(law, [hang(150 * 0.012)])[0];
  assert.deepEqual(o, { L: 0, R: 0 }, 'stopped: closed on the stone again');
  const c = drive(new ClimbHands(), moveFrames({ kind: 'catch', from: [0, 0.8, 0.3], up: at(0), to: at(0), split: 1, hang: { normal: N, lipY: 2.8 } }, 0.5, (t) => air([0, lerp(0.8, 1, t), 0])));
  const seen = c.filter((f) => f.L != null);
  assert.ok(seen.length > 5 && seen[0].L > 0.6, `a catch comes up open (${seen[0]?.L?.toFixed(2)})`);
  assert.ok(seen.at(-1).L < 0.1, `and closes on the hold (${seen.at(-1).L.toFixed(2)})`);
});

test('CLIMB-FORGE the law: a mantle\'s hands pressed flat on the top, and the reaching arm feeling for a hold', () => {
  const law = new ClimbHands();
  for (let i = 0; i < 60; i++) law.update(DT, hang(0), { yaw: 0, pitch: 0 });
  const m = drive(law, moveFrames({ kind: 'mantle', from: at(0), up: [0, 2.85, 0], to: [0, 2.8, -0.5], split: 0.6, exit: null }, 0.9, (t) => hang(0, { track: [0, lerp(1, 2.8, t), lerp(0, -0.5, t)] })));
  const press = m.filter((f) => f.L != null).map((f) => f.L);
  assert.ok(press[0] < 0.2, 'on the edge through the rise');
  assert.ok(Math.max(...press) > 0.8, 'pressed flat on the top');
  const look = new ClimbHands();
  const flex = [];
  for (let i = 0; i < 240; i++) {
    const o = look.update(DT, hang(0), { yaw: 85 * Math.PI / 180, pitch: 0 });
    if (o.reach) flex.push(o.reach.flex);
  }
  assert.ok(flex.length > 100 && flex.every((f) => f >= 0 && f <= 1));
  assert.ok(look.open.R > 0.95 && look.open.L < 0.05, `looked right: the right hand let go, open (${look.open.R.toFixed(2)}), the left on the stone`);
  assert.ok(Math.max(...flex.slice(-120)) - Math.min(...flex.slice(-120)) > 0.3, 'its fingers flex as it feels for a hold');
});

/** A renderer and the pictures by name: a forged frame or a painting, at its own size; `none` files fail. */
function rig(none = () => false, forge = true) {
  const quads = [], asked = [];
  const renderer = { uploadTexture: (_k, key, img) => ({ key, img }), drawScreenQuad: (tex, rect, uv) => quads.push({ tex, rect, uv }) };
  const size = (f) => (f.startsWith(CLIMB_FORGE_DIR) ? (f.includes('grip') ? CLIMB_FORGE.grip : CLIMB_FORGE.reach) : f.includes('grip') ? GRIP_ART : REACH_ART);
  const hands = createClimbHands({
    renderer,
    fetchBytes: async (f) => { asked.push(f); if (none(f)) throw new Error('none'); return f; },
    decode: async (f) => { const s = size(f); return { width: s.w, height: s.h, data: new Uint8Array(s.w * s.h * 4) }; },
    forge,
  });
  return { hands, quads, asked };
}

test('CLIMB-FORGE the draw: each hand its forged frame once the series is in, its box the painting\'s grown by the pad, mirrored for the right', async () => {
  const { hands, quads } = rig();
  const canvas = { width: 640, height: 400 };
  for (let i = 0; i < 90; i++) hands.update(DT, hang(0), { yaw: 0, pitch: 0 });
  hands.draw(canvas);
  await new Promise((r) => setTimeout(r, 0));
  quads.length = 0;
  assert.equal(hands.draw(canvas), true);
  const layered = (k) => [`climbhands:art/climb/linen/grip-${k}.png`, `climbhands:art/climb/gauntlet/grip-${k}.png`];
  assert.deepEqual(quads.map((q) => q.tex.key), [...layered(0), ...layered(0)], 'both closed on the stone, the sleeve under the gauntlet');
  const near = (a, b) => Math.abs(a - b) < 1e-9;
  hands.law.out.grips.forEach((g, i) => {
    const box = climbFrameBox(g, GRIP_ART, CLIMB_FORGE.grip);
    for (const q of [quads[2 * i].rect, quads[2 * i + 1].rect]) {
      assert.ok(near(q.x, box.x * 2) && near(q.y, box.y * 2) && near(q.w, box.w * 2) && near(q.h, box.h * 2), `${g.side}: the painting's box grown by the pad`);
    }
    assert.ok(near(box.w / box.h, CLIMB_FORGE.grip.w / CLIMB_FORGE.grip.h), 'at the frame\'s own aspect');
  });
  assert.equal(quads[0].uv, undefined, 'the left as forged');
  assert.deepEqual(quads[3].uv, { u0: 1, v0: 0, u1: 0, v1: 1 }, 'the right its mirror');
  for (let i = 0; i < 40; i++) hands.update(DT, hang(i * 0.012), { yaw: 0, pitch: 0 });
  quads.length = 0;
  hands.draw(canvas);
  const open = hands.law.out.grips.map((g) => climbFrameAt(CLIMB_FORGE.grip, g.open));
  assert.deepEqual(quads.map((q) => q.tex.key), open.flatMap(layered), 'each its own frame by how open it is');
  assert.ok(open.some((k) => k > 0), 'a hand reaching mid-shimmy');
  hands.wear({ hand: 'plate' });
  quads.length = 0;
  hands.draw(canvas);
  await new Promise((r) => setTimeout(r, 0));
  quads.length = 0;
  hands.draw(canvas);
  assert.ok(quads.length && quads.every((q) => !q.tex.key.includes('gauntlet')), 'armour worn: its own layer, the sleeve kept');
  assert.ok(quads.some((q) => q.tex.key.includes('/plate/')) && quads.some((q) => q.tex.key.includes('/linen/')));
});

test('CLIMB-FORGE the draw: a series that will not load is never shown half, and the painting stands in', async () => {
  const { hands, quads, asked } = rig((f) => f === `${CLIMB_FORGE_DIR}gauntlet/grip-3.png`);
  const canvas = { width: 640, height: 400 };
  for (let i = 0; i < 90; i++) hands.update(DT, hang(0), { yaw: 0, pitch: 0 });
  hands.draw(canvas);
  await new Promise((r) => setTimeout(r, 0));
  quads.length = 0;
  hands.draw(canvas);
  assert.deepEqual(quads.map((q) => q.tex.key), ['climbhands:art/climb-grip.png', 'climbhands:art/climb-grip.png']);
  assert.equal(quads[0].rect.h, hands.law.out.grips[0].h * 2, 'in the painting\'s own box');
  const n = asked.length;
  hands.draw(canvas);
  await new Promise((r) => setTimeout(r, 0));
  assert.equal(asked.length, n, 'never asked for again');
});

test('CLIMB-FORGE the draw with the forge\'s art off: the paintings alone, no forged frame ever asked for (mutant: the switch unread)', async () => {
  const { hands, quads, asked } = rig(() => false, false);
  const canvas = { width: 640, height: 400 };
  for (let i = 0; i < 90; i++) hands.update(DT, hang(0), { yaw: 0, pitch: 0 });
  hands.draw(canvas);
  await new Promise((r) => setTimeout(r, 0));
  quads.length = 0;
  assert.equal(hands.draw(canvas), true);
  assert.deepEqual(quads.map((q) => q.tex.key), ['climbhands:art/climb-grip.png', 'climbhands:art/climb-grip.png']);
  assert.ok(asked.length && asked.every((f) => !f.startsWith(CLIMB_FORGE_DIR)), `the paintings asked for alone (${asked})`);
});

// ---- the gauntlets: each armour set's whole arm one layer (tools/sprite-forge/fparmset.py)

const iron = { hand: 'Iron', foot: null, handMaterial: ARMOR_MATERIAL.Iron, footMaterial: null };
const rgbAt = (i) => (i < 64 ? [i * 3, i * 2, i] : [i, i, i]);
const palette = { getRed: (i) => rgbAt(i)[0], getGreen: (i) => rgbAt(i)[1], getBlue: (i) => rgbAt(i)[2], get: (i) => ({ r: rgbAt(i)[0], g: rgbAt(i)[1], b: rgbAt(i)[2] }) };

test('CLIMB-FORGE-SETS every set the fists wear has both series of its arm, each frame its series\' canvas, edges hard', () => {
  assert.deepEqual(climbGarments(CLIMB_OUTFIT, 'Iron'), ['Iron'], 'the set\'s arm, one layer');
  assert.deepEqual(climbGarments(CLIMB_OUTFIT, null), ['linen', 'gauntlet']);
  for (const set of RUN_SETS) {
    const files = climbSetFiles(set);
    assert.equal(files.length, CLIMB_FORGE.grip.count + CLIMB_FORGE.reach.count);
    for (const file of files) {
      const p = readPng(rd(`public/${file}`));
      const s = file.includes('/grip-') ? CLIMB_FORGE.grip : CLIMB_FORGE.reach;
      assert.deepEqual([p.width, p.height], [s.w, s.h], file);
      let drawn = 0;
      for (let i = 3; i < p.data.length; i += 4) {
        assert.ok(p.data[i] === 0 || p.data[i] === 255, `${file}: half clear`);
        drawn += p.data[i] ? 1 : 0;
      }
      assert.ok(drawn > 0.1 * s.w * s.h, `${file}: an arm drawn (${drawn})`);
    }
  }
});

/** The hands over the build's frames and paintings; `missing` files fail; every upload kept with its picture. */
function setRig(missing = () => false, pal = palette) {
  const quads = [], asked = [], uploads = new Map();
  const renderer = { uploadTexture: (_k, key, img) => (uploads.set(key, img), { key }), drawScreenQuad: (tex) => quads.push(tex.key) };
  const hands = createClimbHands({
    renderer,
    palette: () => pal,
    fetchBytes: async (f) => { asked.push(f); if (missing(f)) throw new Error('none'); return f; },
    decode: async (f) => readPng(rd(`public/${f}`)),
    forge: true,
  });
  for (let i = 0; i < 90; i++) hands.update(DT, hang(0), { yaw: 0, pitch: 0 });
  return { hands, quads, asked, uploads };
}
const settle = async (hands, armour, n = 3) => {
  for (let i = 0; i < n; i++) {
    hands.draw({ width: 640, height: 400 }, { armour, offsetHeight: 0 });
    await new Promise((r) => setTimeout(r, 0));
  }
};

test('CLIMB-FORGE-SETS both hands wear the gauntlets\' set once its every frame is in, else the bare garments, never a mix', async () => {
  const { hands, quads } = setRig();
  const dye = fistRecordLook(iron, 0).dye;
  hands.draw({ width: 640, height: 400 }, { armour: iron, offsetHeight: 0 });
  await settle(hands, iron);
  quads.length = 0;
  hands.draw({ width: 640, height: 400 }, { armour: iron, offsetHeight: 0 });
  assert.deepEqual(quads, [`climbhands:art/climb/Iron/grip-0.png#${dye}`, `climbhands:art/climb/Iron/grip-0.png#${dye}`], 'both closed on the stone, in iron');
  const gap = setRig((f) => f === `${CLIMB_FORGE_DIR}Iron/reach-2.png`);
  const warn = console.warn;
  console.warn = () => {};
  try {
    await settle(gap.hands, iron, 4);
  } finally {
    console.warn = warn;
  }
  gap.quads.length = 0;
  gap.hands.draw({ width: 640, height: 400 }, { armour: iron, offsetHeight: 0 });
  assert.deepEqual(gap.quads, ['linen/grip-0', 'gauntlet/grip-0', 'linen/grip-0', 'gauntlet/grip-0'].map((f) => `climbhands:art/climb/${f}.png`),
    'a frame of the set\'s reach missing: the bare garments, the grip too');
  const n = gap.asked.length;
  await settle(gap.hands, iron);
  assert.equal(gap.asked.length, n, 'never asked for again');
  const bare = setRig();
  await settle(bare.hands, null);
  bare.quads.length = 0;
  bare.hands.draw({ width: 640, height: 400 }, { offsetHeight: 0 });
  assert.ok(bare.quads.length === 4 && bare.quads.every((k) => !k.includes('/Iron/')), 'no gauntlets: the bare garments');
  assert.ok(bare.asked.every((f) => !f.includes('/Iron/')), 'and the set never asked for');
});

test('CLIMB-FORGE-SETS only the set\'s layer is snapped and dyed; the bare garments drawn as painted; no palette, no set', async () => {
  const { hands, uploads } = setRig();
  await settle(hands, iron);
  const dye = fistRecordLook(iron, 0).dye;
  const file = `${CLIMB_FORGE_DIR}Iron/grip-0.png`;
  const want = frameToColor32(snapForgeFrame(readPng(rd(`public/${file}`)), palette), palette, dye);
  assert.deepEqual(uploads.get(`climbhands:${file}#${dye}`).colors, want.colors, 'the set\'s arm dyed as the fists\' gauntlets');
  assert.notDeepEqual(want.colors, frameToColor32(snapForgeFrame(readPng(rd(`public/${file}`)), palette), palette, null).colors, 'and the dye shows');
  const bare = setRig();
  await settle(bare.hands, null);
  const linen = readPng(rd(`public/${CLIMB_FORGE_DIR}linen/grip-0.png`));
  assert.deepEqual([...bare.uploads.get(`climbhands:${CLIMB_FORGE_DIR}linen/grip-0.png`).colors], [...linen.data], 'the bare sleeve as painted');
  const blind = setRig(() => false, null);
  const warn = console.warn;
  console.warn = () => {};
  try {
    await settle(blind.hands, iron, 4);
  } finally {
    console.warn = warn;
  }
  blind.quads.length = 0;
  blind.hands.draw({ width: 640, height: 400 }, { armour: iron, offsetHeight: 0 });
  assert.ok(blind.quads.length === 4 && blind.quads.every((k) => !k.includes('/Iron/')), 'no palette to dye in: the bare garments');
});
