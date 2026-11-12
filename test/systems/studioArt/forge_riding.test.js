// The sprite forge's horse and rider (tools/sprite-forge/horse.py, riding.py): the Morrowind lane's Courser whole, and
// the forge's body astride it, in the three mounted animations Eye of the Beholder's mount sets play.
//
//   - the model: the horse is the game's bake and pictures, its seat the game's; the rider's stirrups, reins and lean
//     are the game's saddle
//   - the animations: the mount tables' frames, standing, walking and galloping, drawn on both bodies
//   - the index: the horse drawn in the mounted animations alone, no weapon held or worn there, nothing that hangs
//   - the stack: the horse under any look in a mounted animation and in no other; depth alone between it and the rider
//   - (the real layers) the rider off the ground on the horse's back, the far leg behind the horse, the near one before
// FORGE_LOOKS and FORGE_STRIPS read a trial render's index and strips (layers.py --out <dir>) in place of the game's.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { readPng } from '../../../tools/pngIO.mjs';
import { layerPath, layersOf, lookCell, layerCellOf, composeFrame, mountedAnims, ordersMeet, HORSE_LAYER, LAYER_DIR, PART } from '../../../src/systems/studioArt/forgeLayers.js';
import * as seatPose from '../../../src/player/seatPose.js';
import { HORSE_SEAT, HORSE_SEAT_BONE } from '../../../src/world/horseRig.js';
import { HORSE_MODEL_URL, HORSE_PICTURE_URLS } from '../../../src/world/horseModel.js';
import { TABLE_FRAMES } from '../../../src/player/eyeOfTheBeholder/eotbBillboard.js';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..', '..');
const LOOKS = JSON.parse(readFileSync(process.env.FORGE_LOOKS || join(root, 'src/systems/studioArt/forgeLooks.json'), 'utf8'));
const stripPath = (path) => (process.env.FORGE_STRIPS
  ? join(process.env.FORGE_STRIPS, path.slice(LAYER_DIR.length + 1)) : join(root, 'public/art/studio', path));
const BODIES = ['male', 'female'];
const RIDING = readFileSync(join(root, 'tools/sprite-forge/riding.py'), 'utf8');
const HORSE = readFileSync(join(root, 'tools/sprite-forge/horse.py'), 'utf8');
const number = (src, name) => Number(new RegExp(`^${name} = ([\\d.]+)`, 'm').exec(src)?.[1]);
/** riding.py's RIDE, in order: [animation, frames]. */
const RIDE = [...RIDING.match(/^RIDE = \{([^}]*)\}/m)[1].matchAll(/'(\w+)': (\d+)/g)].map((m) => [m[1], Number(m[2])]);
/** A layer a rider does not hold: a weapon in hand, a bow, a staff, an instrument, a shield on the arm. The fists
 *  hold the reins. What is worn (a sheathed weapon, a slung shield, the quiver) and what hangs ride. */
const NOT_RIDDEN = /^(axe|sword|bow|staff|spark|lute|flute|recorder|tambourine)$|^(sword|axe|bow|staff|crossbow|dagger|mace|flail|warhammer|shield)_/;
/** What hangs: a garment's drapes over the body, over armour, and a cloak's clear of a full skirt. */
const HANGS = /_(drape|plated|skirted|plated_skirted)$/;

test('RD1: the horse is the Morrowind lane\'s bake and pictures, its seat the game\'s, and the saddle the game\'s', () => {
  const file = (url) => fileURLToPath(url);
  assert.ok(HORSE.includes("'courser.json'") && file(HORSE_MODEL_URL).endsWith(join('assets', 'horse', 'courser.json')), 'the bake');
  for (const [part, url] of Object.entries(HORSE_PICTURE_URLS)) {
    assert.ok(HORSE.includes(`'${part}': os.path.join(ASSETS, '${part}.png')`), `${part}: its picture`);
    assert.ok(existsSync(file(url)), `${part}: the game's picture is shipped`);
  }
  assert.deepEqual(/^SEAT = \(([^)]*)\)/m.exec(HORSE)[1].split(',').map(Number), [...HORSE_SEAT], 'the seat');
  assert.equal(/^SEAT_BONE = '(\w+)'/m.exec(HORSE)[1], HORSE_SEAT_BONE, 'the seat\'s bone');
  for (const name of ['STIRRUP_SIDE', 'STIRRUP_DROP', 'STIRRUP_AHEAD', 'REIN_AHEAD', 'REIN_UP', 'REIN_SIDE',
    'SADDLE_LEAN_GALLOP', 'SEAT_PELVIS_HEIGHT']) {
    assert.equal(number(RIDING, name), seatPose[name], name);
  }
});

test('RD2: the mounted animations are the mount tables\' standing, walking and galloping, drawn on both bodies', () => {
  assert.deepEqual(RIDE, [['horseidle', TABLE_FRAMES.IdleHorse], ['horsewalk', TABLE_FRAMES.MoveHorse],
    ['horsegallop', TABLE_FRAMES.GallopHorse]]);
  for (const body of BODIES) {
    assert.deepEqual(mountedAnims(body, LOOKS), Object.fromEntries(RIDE), body);
    for (const [anim, frames] of RIDE) assert.equal(LOOKS.bodies[body].anims[anim].frames, frames, `${body} ${anim}`);
  }
});

test('RD3: the horse is drawn in the mounted animations alone, under the body, with nothing in hand', () => {
  const ridden = new Set(RIDE.map(([a]) => a));
  for (const body of BODIES) {
    const drawn = LOOKS.bodies[body].layers;
    assert.deepEqual(drawn[HORSE_LAYER], [...ridden], `${body}: the horse`);
    for (const anim of ridden) assert.ok(drawn.body.includes(anim), `${body} ${anim}: the body`);
    for (const [layer, anims] of Object.entries(drawn)) {
      if (NOT_RIDDEN.test(layer)) assert.ok(!anims.some((a) => ridden.has(a)), `${body} ${layer}: not on horseback`);
    }
    assert.ok(!LOOKS.dye?.includes(HORSE_LAYER) && !LOOKS.metal?.includes(HORSE_LAYER), `${body}: the horse undyed`);
  }
});

test('RD9: what hangs rides - every drape drawn in the walk is drawn in each mounted animation, hung over the horse (drape.py hang)', () => {
  const ridden = RIDE.map(([a]) => a);
  for (const body of BODIES) {
    const missing = Object.entries(LOOKS.bodies[body].layers)
      .filter(([layer, anims]) => HANGS.test(layer) && anims.includes('walk') && !ridden.every((a) => anims.includes(a)))
      .map(([layer]) => layer);
    assert.deepEqual(missing, [], `${body}: drapes not drawn mounted`);
  }
});

test('RD4: any look stacks the horse in a mounted animation and in no other, without its weapon', () => {
  for (const num of Object.keys(LOOKS.looks)) {
    const look = LOOKS.looks[num];
    const ridden = layersOf(look, 'horsewalk', LOOKS);
    assert.equal(ridden.at(-1), HORSE_LAYER, `${num}: the horse`);
    assert.ok(!ridden.includes(look.weapon), `${num}: no weapon on horseback`);
    assert.ok(!layersOf(look, 'walk', LOOKS).includes(HORSE_LAYER), `${num}: no horse on foot`);
    const { cell } = lookCell(look, 'horsewalk', LOOKS);
    const own = LOOKS.bodies[look.body].anims.horsewalk.cell;
    assert.ok(cell[0] >= own[0] && cell[1] >= own[1], `${num}: the canvas holds the horse`);
  }
});

test('RD8: the horse is graded onto Daggerfall\'s town horse, its coat and its mane, channel for channel at the grade\'s shares', () => {
  const grade = JSON.parse(readFileSync(join(root, 'tools/sprite-forge/specs/HORSE-grade.json'), 'utf8'));
  assert.deepEqual(Object.keys(grade).sort(), ['horse', 'horsehair'], 'the layer\'s raster classes: the coat and the mane');
  for (const [part, { rgb }] of Object.entries(grade)) {
    assert.equal(rgb.length, 3, part);
    for (const [mine, theirs] of rgb) {
      assert.equal(mine.length, 7, `${part}: the grade's seven shares`);
      assert.equal(theirs.length, 7, part);
      assert.ok(mine.every((v, i) => i === 0 || v > mine[i - 1]), `${part}: its own brightness strictly rising`);
      assert.ok(theirs.every((v) => v >= 0 && v <= 255), `${part}: the reference's a colour`);
    }
  }
  assert.match(readFileSync(join(root, 'tools/sprite-forge/layers.py'), 'utf8'), /if os\.path\.exists\(riding\.HORSE_GRADE\):[^\n]*\n\s+forge\.GRADE\.update\(json\.load\(open\(riding\.HORSE_GRADE\)\)\)/, 'laid on the horse\'s layer');
});

test('RD5: the horse is no part of the rider: no layer\'s order reaches over it, nor its over one', () => {
  for (const part of Object.values(PART)) {
    assert.equal(ordersMeet(PART.horse, part), false, `horse over ${part}`);
    assert.equal(ordersMeet(part, PART.horse), false, `${part} over the horse`);
  }
});

const rendered = BODIES.every((body) => existsSync(stripPath(layerPath(body, HORSE_LAYER, 'horsewalk'))));
const depthAt = (z, i) => (z.data[i + 3] ? z.data[i] * 256 + z.data[i + 1] : Infinity);

test('RD6: (the real layers) the horse\'s every texel names it, and the rider sits off the ground on its back', { skip: !rendered && 'no mounted layers rendered' }, () => {
  for (const body of BODIES) {
    for (const [anim, frames] of RIDE) {
      // each strip in its own cell (a horse wider than the animation's has one of its own), its rows read from its root
      const H = layerCellOf(LOOKS, body, HORSE_LAYER, anim), B = layerCellOf(LOOKS, body, 'body', anim);
      const hz = readPng(readFileSync(stripPath(layerPath(body, HORSE_LAYER, anim, true))));
      const bz = readPng(readFileSync(stripPath(layerPath(body, 'body', anim, true))));
      for (let i = 0; i < hz.data.length; i += 4) if (hz.data[i + 3]) assert.equal(hz.data[i + 2], PART.horse, `${body} ${anim}: its part`);
      for (let view = 0; view < 5; view++) {
        for (let key = 0; key < frames; key++) {
          const low = (z, { cell }) => {
            for (let y = cell[1] - 1; y >= 0; y--) {
              for (let x = 0; x < cell[0]; x++) if (z.data[(((view * cell[1] + y) * z.width) + key * cell[0] + x) * 4 + 3]) return y;
            }
            return -1;
          };
          const feet = low(bz, B), hooves = low(hz, H);
          // a gallop lifts the horse 8 cm at most, and seen from ahead its near hooves stand below the root's row
          assert.ok(Math.abs(hooves - H.root[1]) <= 14, `${body} ${anim} ${view}:${key}: the hooves on the ground (${hooves - H.root[1]})`);
          // the stirrups hang under 1 m up: at the forge's 62 px a metre, the rider's feet stand well over the ground
          assert.ok(feet >= 0 && B.root[1] - feet > 40, `${body} ${anim} ${view}:${key}: the rider off the ground (${B.root[1] - feet})`);
        }
      }
    }
  }
});

test('RD7: (the real layers) seen from the side, the horse hides the far leg and the near leg is drawn over it', { skip: !rendered && 'no mounted layers rendered' }, async () => {
  const strip = async (p) => readPng(readFileSync(stripPath(p)));
  for (const body of BODIES) {
    const look = { body, gear: [], weapon: 'axe' };
    const { cell, root } = lookCell(look, 'horsewalk', LOOKS);
    const pic = await composeFrame(look, 'horsewalk', 2, 0, cell, root, strip, LOOKS);
    // the body's cell and the horse's own, each texel of the body's read against the horse's at the same place
    const B = layerCellOf(LOOKS, body, 'body', 'horsewalk'), H = layerCellOf(LOOKS, body, HORSE_LAYER, 'horsewalk');
    const [hc, hz, bc, bz] = await Promise.all([strip(layerPath(body, HORSE_LAYER, 'horsewalk')),
      strip(layerPath(body, HORSE_LAYER, 'horsewalk', true)), strip(layerPath(body, 'body', 'horsewalk')),
      strip(layerPath(body, 'body', 'horsewalk', true))]);
    let hidden = 0, over = 0;
    for (let y = 0; y < B.cell[1]; y++) {
      for (let x = 0; x < B.cell[0]; x++) {
        const hx = x + H.root[0] - B.root[0], hy = y + H.root[1] - B.root[1];
        if (hx < 0 || hy < 0 || hx >= H.cell[0] || hy >= H.cell[1]) continue;
        const sb = ((2 * B.cell[1] + y) * bc.width + x) * 4, sh = ((2 * H.cell[1] + hy) * hc.width + hx) * 4;
        const h = depthAt(hz, sh), b = depthAt(bz, sb);
        if (h === Infinity || b === Infinity) continue;
        const at = ((y + root[1] - B.root[1]) * pic.width + x + root[0] - B.root[0]) * 4;
        const [from, s] = h < b ? [hc, sh] : [bc, sb];
        assert.ok(pic.data[at + 3], `${body} ${x},${y}: drawn`);
        if (h < b) hidden++;
        else over++;
        assert.deepEqual([...pic.data.subarray(at, at + 3)], [...from.data.subarray(s, s + 3)], `${body} ${x},${y}: the nearer`);
      }
    }
    assert.ok(hidden > 20, `${body}: the far leg behind the horse (${hidden})`);
    assert.ok(over > 20, `${body}: the near leg over the horse (${over})`);
  }
});
