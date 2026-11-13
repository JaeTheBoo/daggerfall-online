// The first-person sword (WEAPON04.CIF, tools/sprite-forge/fpsword.py): the whole sword in the fist, its hilt and hand
// in sight, fitted to Diverse Weapons' longsword (tools/sprite-forge/dwReference.mjs) and drawn on its own canvases.
//
//   - the spec: each record's canvas Diverse Weapons' longsword's, at the place its Weapon Widget preset draws it
//   - the poses: each strike turns the back of the hand to the eye, never the palm, as the eye sees its own hand on a
//     sword; the idle, set by hand, shows the fingers closed round the grip
//   - the frames: each frame every metal shares, its left hand's and its wear map, on its record's canvas at its place
//   - the layers: the hand bare and in every set, the sword in every metal, each with its depth and its left twin, on
//     the record's canvas at its place; the hilt and the hand in sight in the idle; each metal's sword its own, its
//     blade grey for the dye or in its own colours, its hilt in its own colours
//
// The poses and pictures are the forge's (tools/sprite-forge/specs/WEAPON04-fit.json, public/art/studio/forge/WEAPON04);
// the eye's arithmetic is fpstage.py's.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync, existsSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { readPng } from '../../tools/pngIO.mjs';
import { GENERAL_ANIMS, STATE_INDEX, NATIVE_W, NATIVE_H, ALIGN } from '../../src/combat/fpsWeapon.js';
import { pngOffset } from '../../src/formats/pngOffset.js';
import { forgeCifFile, forgeCifLayerFile, forgeWearFile } from '../../src/systems/studioArt/studioArt.js';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const forge = join(root, 'tools/sprite-forge');
const spec = JSON.parse(readFileSync(join(forge, 'specs/WEAPON04.json'), 'utf8'));
const fit = JSON.parse(readFileSync(join(forge, 'specs/WEAPON04-fit.json'), 'utf8'));
const shape = JSON.parse(readFileSync(join(forge, 'specs/WEAPON04-shape.json'), 'utf8'));
const source = readFileSync(join(forge, 'fpsword.py'), 'utf8');
/** fpsword.py's FACE: the least the palm turns away from the eye. */
const FACE = Number(/^FACE, FACE_PULL = ([\d.]+), [\d.]+$/m.exec(source)[1]);
/** Each record's canvas: the size of Diverse Weapons' steel longsword in that record (dwReference.mjs `dwName`), as
 *  literals, since the tree does not carry the mod's pictures. */
const DW_CANVAS = [[120, 172], [117, 154], [275, 154], [320, 99], [320, 99], [275, 154], [125, 100]];

test('SW1: each record\'s canvas is Diverse Weapons\' longsword\'s, where its Weapon Widget preset draws it', () => {
  assert.equal(spec.archive, 'WEAPON04.CIF');
  assert.equal(spec.weapon, 'sword');
  assert.ok(spec.placed, 'drawn on canvases of its own');
  assert.equal(spec.records.length, DW_CANVAS.length);
  spec.records.forEach((rec, r) => {
    const at = `record ${r}`;
    assert.ok(!('mirror' in rec), `${at}: drawn, never another's flipped (the right hand stays the right)`);
    assert.deepEqual(rec.canvas, DW_CANVAS[r], `${at}: the mod's size`);
    // the preset's TrueTextureSize draws it at its own size on the screen's foot; its VanillaAlignmentOverride sets a
    // strike down's and a strike up's inner edge on the screen's middle, every other the classic table's alignment
    const anim = GENERAL_ANIMS[STATE_INDEX[rec.state]];
    const [w, h] = rec.canvas;
    const x = ['StrikeDown', 'StrikeUp'].includes(rec.state) ? NATIVE_W / 2
      : anim.Alignment === ALIGN.Left ? NATIVE_W * anim.Offset : NATIVE_W * (1 - anim.Offset) - w;
    assert.deepEqual(rec.screen, [x, NATIVE_H - h], `${at}: where the preset draws it`);
    // its frames are cut to its canvas grown to all its pictures draw (fpgrow.py): never short, on its foot; a strike
    // within the screen, the idle on into its room past it, where the Weapon Widget's bob and inertia move it
    const [dx, dy, dw, dh] = rec.drawn;
    assert.ok(dx <= rec.screen[0] && dy <= rec.screen[1] && dx + dw >= rec.screen[0] + w && dy + dh === NATIVE_H, `${at}: drawn round it`);
    if (rec.state !== 'Idle') assert.ok(dx >= 0 && dy >= 0 && dx + dw <= NATIVE_W, `${at}: drawn on the screen`);
    else assert.ok(dy < 0 && dx + dw > NATIVE_W, `${at}: its point on past the screen's top, its hand past its side`);
  });
});

/** fpstage.py pose_matrix's turn: the part's +Y (its palm, fpdagger.py `_frame`) in camera space, and its root. */
function palmAndRoot(p, length, S = shape) {
  const CX = NATIVE_W / 2, CY = NATIVE_H / 2;
  const sub = (a, b) => a.map((v, i) => v - b[i]), dot = (a, b) => a.reduce((n, v, i) => n + v * b[i], 0);
  const scale = (a, k) => a.map((v) => v * k), norm = (a) => scale(a, 1 / Math.hypot(...a));
  const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
  const B = [(p.base[0] - CX) * p.depth / S.focal, p.depth, -(p.base[1] - CY) * p.depth / (S.focal * S.aspect)];
  const r = norm([(p.tip[0] - CX) / S.focal, 1, -(p.tip[1] - CY) / (S.focal * S.aspect)]);
  const rb = dot(r, B), disc = Math.max(0, rb * rb - dot(B, B) + length * length);
  const d = norm(sub(scale(r, rb + Math.sqrt(disc)), B));
  let w = cross(d, norm([B[0] + d[0] * length / 2, B[1] + d[1] * length / 2, B[2] + d[2] * length / 2]));
  w = Math.hypot(...w) < 1e-6 ? norm(cross(d, [0, 0, 1])) : norm(w);
  const a = (p.roll ?? 0) * Math.PI / 180;
  w = w.map((v, i) => v * Math.cos(a) + cross(d, w)[i] * Math.sin(a));
  return { palm: cross(d, w), root: B };
}

test('SW2: every strike turns the back of the hand to the eye, the palm away; the idle shows the fingers round the grip', () => {
  assert.ok(FACE > 0 && FACE < 1, `fpsword.py FACE ${FACE}`);
  const want = spec.records.flatMap((rec, r) => Array.from({ length: rec.frames }, (_, f) => `${r}:${f}`));
  assert.deepEqual(Object.keys(fit).sort(), want.sort(), 'one pose a frame');
  for (const [key, p] of Object.entries(fit)) {
    // the sword about a metre and a tenth from the fist's middle to its point (fpsword.py `length`): the turn read at
    // either end of that, so the test needs no mesh
    for (const length of [1.0, 1.2]) {
      const { palm, root: at } = palmAndRoot(p, length);
      const facing = palm.reduce((n, v, i) => n + v * at[i], 0) / Math.hypot(...at);
      if (key === '0:0') {   // the idle is set by hand: raised, its edge forward, the fingers closed round the grip in sight
        assert.ok(facing <= -FACE, `${key}: the palm turned ${facing.toFixed(2)} toward the eye (at least ${FACE})`);
        continue;
      }
      assert.ok(facing >= FACE - 0.05, `${key}: the palm turned ${facing.toFixed(2)} away from the eye (at least ${FACE})`);
    }
  }
});

const folder = join(root, 'public/art/studio/forge/WEAPON04');
const layers = join(folder, 'layers');
const frames = spec.records.flatMap((rec, r) => Array.from({ length: rec.frames }, (_, f) => ({ r, f, rec })));
/** A picture of the forge's, decoded, and its PNG's place. */
const placed = (path) => {
  const bytes = readFileSync(path);
  return { ...readPng(bytes), place: pngOffset(new Uint8Array(bytes)) };
};
const grey = (d, i) => d[i] === d[i + 1] && d[i + 1] === d[i + 2];
const SETS = ['Leather', 'Chain', 'Iron', 'Steel', 'Silver', 'Elven', 'Dwarven', 'Mithril', 'Adamantium', 'Ebony',
  'Orcish', 'Daedric', 'Thieves', 'Brotherhood', 'Mages', 'Fighters', 'Knights'];
const METALS = ['Iron', 'Silver', 'Elven', 'Dwarven', 'Mithril', 'Adamantium', 'Ebony', 'Orcish', 'Daedric'];
/** The blades graded in the forge's own colours (fpmetals.py `OWN` `colours`), so no dye touches them. */
const OWN_BLADES = ['Elven', 'Dwarven', 'Adamantium', 'Daedric'];
/** The hands drawn in their set's own colours, never grey (armour.py ELVEN_GOLD, DWARVEN_BRONZE, DAEDRIC_BLACK). */
const OWN_HANDS = ['Elven', 'Dwarven', 'Adamantium', 'Daedric'];

test('SW3: each frame every metal shares, its left hand\'s and its wear map lie on their record\'s drawn rect, at its place', () => {
  for (const { r, f, rec } of frames) {
    for (const name of [`WEAPON04.CIF_${r}-${f}.png`, `WEAPON04.CIF_${r}-${f}_Left.png`]) {
      const at = `${name}`;
      assert.ok(forgeCifFile(`forge/WEAPON04/${name}`), `${at}: the studio's name`);
      const p = placed(join(folder, name));
      assert.deepEqual([p.width, p.height], rec.drawn.slice(2), at);
      assert.deepEqual(p.place, { x: rec.drawn[0], y: rec.drawn[1] }, `${at}: its place written in`);
      for (let i = 3; i < p.data.length; i += 4) assert.ok(p.data[i] === 0 || p.data[i] === 255, `${at}: alpha ${p.data[i]}`);
    }
    const wear = `WEAPON04.CIF_${r}-${f}_wear.png`;
    assert.ok(forgeWearFile(`forge/WEAPON04/${wear}`), wear);
    const w = readPng(readFileSync(join(folder, wear)));
    assert.deepEqual([w.width, w.height], rec.drawn.slice(2), wear);
  }
  const strays = readdirSync(folder).filter((n) => n.endsWith('.png') && !/^WEAPON04\.CIF_\d-\d(_Left|_wear)?\.png$/.test(n));
  assert.deepEqual(strays, [], 'no metal\'s whole frame: the metals are the layers\'');
});

test('SW4: every frame has its hand bare and in every set and its sword in every metal, each with its depth and its left twin, on the record\'s drawn rect at its place', () => {
  const looks = [['hand', null], ['weapon', null], ...SETS.map((set) => ['hand', set]), ...METALS.map((m) => ['weapon', m])];
  for (const { r, f, rec } of frames) {
    for (const [layer, look] of looks) {
      for (const left of [false, true]) {
        const tag = left ? `${look ?? ''}Left` : look;
        const name = `WEAPON04.CIF_${r}-${f}_${layer}${tag ? `_${tag}` : ''}`;
        assert.ok(forgeCifLayerFile(`forge/WEAPON04/layers/${name}.png`), `${name}: the studio's name`);
        assert.ok(existsSync(join(layers, `${name}.png`)) && existsSync(join(layers, `${name}_z.png`)), `${name} and its depth`);
        const p = placed(join(layers, `${name}.png`)), d = placed(join(layers, `${name}_z.png`));
        assert.deepEqual([p.width, p.height], rec.drawn.slice(2), name);
        assert.deepEqual([d.width, d.height], rec.drawn.slice(2), `${name}: its depth`);
        assert.deepEqual(p.place, { x: rec.drawn[0], y: rec.drawn[1] }, `${name}: its place`);
        assert.deepEqual(d.place, p.place, `${name}: its depth's place`);
        let greys = 0, drawn = 0;
        for (let i = 0; i < p.data.length; i += 4) {
          assert.ok(p.data[i + 3] === 0 || p.data[i + 3] === 255, `${name}: alpha ${p.data[i + 3]}`);
          assert.equal(d.data[i + 3], p.data[i + 3], `${name}: its depth drawn where it is, texel ${i / 4}`);
          if (!p.data[i + 3]) continue;
          drawn++;
          if (grey(p.data, i)) greys++;
        }
        if (layer === 'hand' && OWN_HANDS.includes(look) && drawn) assert.equal(greys, 0, `${name}: in its own colours, never grey`);
      }
    }
  }
});

test('SW5: the idle shows the hilt and the hand; each metal\'s sword is its own, its blade grey for the dye or in its own colours, its hilt in its own', () => {
  const read = (name) => readPng(readFileSync(join(layers, `${name}.png`)));
  const count = (p, keep) => { let n = 0; for (let i = 0; i < p.data.length; i += 4) if (p.data[i + 3] && keep(p.data, i)) n++; return n; };
  const hand = read('WEAPON04.CIF_0-0_hand');
  assert.ok(count(hand, () => true) > 600, 'the idle\'s fist in sight');
  const steel = read('WEAPON04.CIF_0-0_weapon');
  assert.ok(count(steel, grey) > 1000, 'its blade, grey for the dye');
  assert.ok(count(steel, (d, i) => !grey(d, i)) > 60, 'its hilt, in its own colours');
  for (const metal of METALS) {
    let differs = 0;
    for (const { r, f } of frames) {
      const own = read(`WEAPON04.CIF_${r}-${f}_weapon_${metal}`), shared = read(`WEAPON04.CIF_${r}-${f}_weapon`);
      if (own.data.some((v, i) => i % 4 === 3 && v !== shared.data[i])) differs++;
    }
    assert.ok(differs > frames.length / 2, `${metal}: its outline its own in ${differs} of ${frames.length} frames`);
    const idle = read(`WEAPON04.CIF_0-0_weapon_${metal}`);
    if (OWN_BLADES.includes(metal)) assert.equal(count(idle, grey), 0, `${metal}: in its own colours, none grey for the dye`);
    else assert.ok(count(idle, grey) > 1000, `${metal}: its blade grey for the dye`);
    assert.ok(count(idle, (d, i) => !grey(d, i)) > 60, `${metal}: its hilt in its own colours`);
  }
});
