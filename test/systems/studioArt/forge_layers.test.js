// The forge's layers (tools/sprite-forge/layers.py, src/systems/studioArt/forgeLayers.js): every animation on the bare
// male and female body, and each piece of gear and each weapon alone over the same frames with each pixel's depth. A
// class archive's look names its body, its gear and its weapon, and its records are composed from the layers.
//
//   - the index: every look's layers drawn in every animation it plays, its records the class archive's own
//   - the folder: a colour strip and a depth strip for each layer and animation, a row a view, a cell a keyed frame
//   - the names: a strip's path read back to its body, layer and animation, and nothing else read as one
//   - the stack: the nearest surface wins at each pixel; the cell's root lands on the record's place; a keyed frame
//   - the install: a look whose strips are all listed paints its archive's records and its own archive's, which stand
//     by the class records' scale
//   - the order: a layer drawn nearer by its order where layers meet (armour over the clothes it lies on, a cloak
//     over the armour), never over what lies farther than that in front of it; armour by its cover over what is
//     worn under it, on the torso and wherever it lies over the bare body; a beast's tail under what is worn within
//     its reach and under a drape from the side round to the back; what is worn over the bare body across a seam,
//     never at a form's edge; a
//     worn weapon over a cloak or a skirt wherever it lies over the body, never through it
//   - the dye: a dyeable layer's grey laid on its dye's clothing ramp by brightness, its other colours kept; an
//     armour's grey laid on its metal's ramp
//   - (the real layers) a look's frame composed on its record's canvas, standing on its last row
//
// The pictures the tests make are their own (tools/pngIO.mjs): no game data.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, existsSync, readdirSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { writePng, readPng } from '../../../tools/pngIO.mjs';
import LOOKS from '../../../src/systems/studioArt/forgeLooks.json' with { type: 'json' };
import { forgeLayerFile, layerPath, layersOf, layerCellOf, lookCell, composeFrame, forgeLookEntries, dyeRamp, LAYER_DIR, PART, ordersMeet, coverWeighs, TAIL_UNDER, SEAM_REACH, seamMeets, formEdges } from '../../../src/systems/studioArt/forgeLayers.js';
import { DYE_COLORS, DYE_TARGETS, getDyeColorTable } from '../../../src/characters/dyes.js';
import { FORGE_MOVES_ARCHIVE, FORGE_MOVES_SCALE, hasForgeMove } from '../../../src/systems/studioArt/forgeMoves.js';
import { installStudioArt, studioUrl, _resetStudioArt, STUDIO_INDEX, studioPaints } from '../../../src/systems/studioArt/studioArt.js';
import { setValue } from '../../../src/systems/settings/settings.js';
import { clearVendorTextures, clearTextureReplacements, setBundleTextures, setTextureDeriveContext, preloadTextureArchive, vendorTextureStandIn, decodedTexture } from '../../../src/systems/textureReplacement.js';
import { setDfLookPalette } from '../../../src/world/dfLook.js';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..', '..');
const SPECS = join(root, 'tools/sprite-forge/specs');
const STUDIO = join(root, 'public/art/studio');
const OWN = [...readFileSync(join(root, 'tools/sprite-forge/poses.py'), 'utf8').match(/^OWN = \{([^}]*)\}/m)[1]
  .matchAll(/'(\w+)': (\d+)/g)].map((m) => [m[1], Number(m[2])]);

/** An index of the test's own: one body with two layers in one animation of two keyed frames, cells 4 x 3. */
const TINY = {
  bodies: { male: { anims: { idle: { frames: 2, cell: [4, 3], root: [2, 2] } }, layers: { body: ['idle'], helm: ['idle'], axe: ['idle'] } } },
  looks: { 488: { body: 'male', gear: ['helm'], weapon: 'axe', records: [{ anim: 'idle', view: 0, frames: 2, canvas: [3, 3], place: [1, 2], keys: [1, 0] }], own: [{ anim: 'idle', view: 1, frames: 1 }] } },
};
/** A strip of the test's own, 5 views x `cols` cells of 4 x 3: each texel `fill(view, col, x, y)` -> [r, g, b, a]. */
function tinyStrip(cols, fill) {
  const w = 4 * cols, h = 3 * 5, data = new Uint8Array(w * h * 4);
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) data.set(fill(Math.floor(y / 3), Math.floor(x / 4), x % 4, y % 3), (y * w + x) * 4);
  return { width: w, height: h, data };
}
const depth = (d) => [d >> 8, d & 255, 0, 255];
const STRIPS = {
  // the body everywhere, far; the helm only in its cell's top row, near; the axe on the cell's right column, nearer still
  [layerPath('male', 'body', 'idle')]: tinyStrip(2, (v, f) => [10 + v, 20 + f, 30, 255]),
  [layerPath('male', 'body', 'idle', true)]: tinyStrip(2, () => depth(30000)),
  [layerPath('male', 'helm', 'idle')]: tinyStrip(2, (v, f, x, y) => (y === 0 ? [200, 200, 200, 255] : [0, 0, 0, 0])),
  [layerPath('male', 'helm', 'idle', true)]: tinyStrip(2, (v, f, x, y) => (y === 0 ? depth(20000) : [0, 0, 0, 0])),
  [layerPath('male', 'axe', 'idle')]: tinyStrip(2, (v, f, x) => (x === 3 ? [90, 90, 90, 255] : [0, 0, 0, 0])),
  [layerPath('male', 'axe', 'idle', true)]: tinyStrip(2, (v, f, x) => (x === 3 ? depth(40000) : [0, 0, 0, 0])),
};

test('FL1: every look stacks layers its body draws in each animation it plays, and its records are its class archive\'s own', () => {
  assert.deepEqual(Object.keys(LOOKS.looks).sort(), ['399', '481', '482', '485', '486', '487', '488']);
  const STAFF = { walk: 'walk_staff', idle: 'idle_staff', hurt: 'hurt_staff', attack: 'attack_staff' };   // the mage's
  for (const [num, look] of Object.entries(LOOKS.looks)) {
    const body = LOOKS.bodies[look.body];
    assert.ok(body, `${num}: its body`);
    const spec = JSON.parse(readFileSync(join(SPECS, `${num}.json`), 'utf8'));
    assert.equal(look.records.length, spec.records.length, `${num}: a record each of its archive's`);
    look.records.forEach((rec, r) => {
      const want = spec.records[r];
      const anim = look.weapon === 'staff' ? STAFF[want.anim] ?? want.anim : want.anim === 'attack' ? `attack_${look.weapon}` : want.anim;
      assert.equal(rec.anim, anim, `${num} ${r}`);
      assert.deepEqual([rec.view, rec.frames, rec.canvas, rec.place], [want.view, want.frames, want.canvas, want.place], `${num} ${r}`);
      // an animation is its keyed frames in order; a record shorter or longer than it (the guard's attack, the woman
      // mage's spell) picks by its keys
      const other = rec.frames !== body.anims[rec.anim].frames;
      assert.deepEqual(rec.keys, other ? want.keys : undefined, `${num} ${r}: keys ${other ? 'picked' : 'none'}`);
      assert.ok((rec.keys ?? []).every((k) => k < body.anims[rec.anim].frames), `${num} ${r}: its keys among the animation's`);
    });
    assert.deepEqual(look.own.map((o) => [o.anim, o.view, o.frames]), OWN.flatMap(([a, n]) => [0, 1, 2, 3, 4].map((v) => [a, v, n])), `${num}: the forge's own`);
    for (const anim of new Set([...look.records, ...look.own].map((r) => r.anim))) {
      assert.ok(body.anims[anim], `${num}: ${anim} drawn`);
      const layers = layersOf(look, anim);
      const gear = look.gear.filter((g) => g !== 'spark' || anim === 'spell');   // the spell's light, in the spell alone
      assert.deepEqual(layers, ['body', ...gear, anim === 'bow' ? 'bow' : look.weapon], `${num} ${anim}: every layer drawn`);
    }
  }
});

test('FL2: each body\'s folder holds a colour strip and a depth strip for each layer and animation, a row a view and a cell a keyed frame, hard-edged', () => {
  for (const [name, body] of Object.entries(LOOKS.bodies)) {
    const folder = join(STUDIO, LAYER_DIR, name);
    const want = Object.entries(body.layers).flatMap(([layer, anims]) => anims.flatMap((a) => [`${layer}_${a}.png`, `${layer}_${a}_z.png`]));
    assert.deepEqual(readdirSync(folder).sort(), want.sort(), name);
    for (const [layer, anims] of Object.entries(body.layers)) {
      for (const anim of anims) {
        const { frames } = body.anims[anim];
        const { cell } = layerCellOf(LOOKS, name, layer, anim);   // a beast's body: a cell of its own
        const c = readPng(readFileSync(join(folder, `${layer}_${anim}.png`)));
        const z = readPng(readFileSync(join(folder, `${layer}_${anim}_z.png`)));
        assert.deepEqual([c.width, c.height], [cell[0] * frames, cell[1] * 5], `${name} ${layer} ${anim}`);
        assert.deepEqual([z.width, z.height], [c.width, c.height], `${name} ${layer} ${anim} depth`);
        let drawn = 0;
        for (let i = 3; i < c.data.length; i += 4) {
          assert.ok(c.data[i] === 0 || c.data[i] === 255, `${name} ${layer} ${anim}: alpha ${c.data[i]}`);
          assert.equal(z.data[i], c.data[i], `${name} ${layer} ${anim}: a depth where it draws, none elsewhere`);
          if (c.data[i]) drawn++;
        }
        assert.ok(drawn > 0, `${name} ${layer} ${anim} draws`);
      }
    }
  }
});

test('FL3: a strip\'s path reads back to its body, layer and animation; nothing else does', () => {
  assert.deepEqual(forgeLayerFile('forge/layers/male/coif_neck_attack_axe_z.png'),
    { path: 'forge/layers/male/coif_neck_attack_axe_z.png', body: 'male', layer: 'coif_neck', anim: 'attack_axe', depth: true, key: 'forge-layer:male/coif_neck_attack_axe_z' });
  assert.equal(forgeLayerFile('forge/layers/male/body_walk.png')?.layer, 'body');
  for (const bad of ['forge/layers/male/body_dance.png', 'forge/layers/troll/body_walk.png', 'forge/layers/male/wings_walk.png',
    'forge/488/488_0-0.png', 'maya/layers/male/body_walk.png', 'forge/layers/male/body_walk.jpg']) {
    assert.equal(forgeLayerFile(bad), null, bad);
  }
  assert.equal(forgeLayerFile(layerPath('male', 'axe', 'idle'), TINY)?.anim, 'idle');
});

test('FL4: the nearest surface wins at each pixel, the cell\'s root on the record\'s place, the record\'s keys picking the column', async () => {
  const strip = async (p) => STRIPS[p] ?? null;
  const look = TINY.looks[488];
  // the canvas 3 x 3 with its place (1, 2): canvas x 0..2 is cell x 1..3, the cell's root (2, 2) on it
  const pic = await composeFrame(look, 'idle', 0, 1, [3, 3], [1, 2], strip, TINY);
  const at = (x, y) => [...pic.data.subarray((y * 3 + x) * 4, (y * 3 + x) * 4 + 4)];
  assert.deepEqual(at(0, 0), [200, 200, 200, 255], 'the helm over the body: it is nearer');
  assert.deepEqual(at(0, 1), [10, 21, 30, 255], 'the body under no helm, keyed frame 1\'s');
  assert.deepEqual(at(2, 1), [10, 21, 30, 255], 'the axe is behind the body here');
  assert.deepEqual(at(2, 0), [200, 200, 200, 255], 'the helm over the axe');
  const back = await composeFrame(look, 'idle', 4, 0, [3, 3], [1, 2], strip, TINY);
  assert.deepEqual([...back.data.subarray(4 * 4, 4 * 4 + 4)], [14, 20, 30, 255], 'view 4, keyed frame 0');
});

/** An index of the test's own for the order and the dye: a body, a shirt over it, a cuirass a hair outside the shirt
 *  and a cloak a hair inside the cuirass, each a whole cell, one keyed frame. */
const LAYERED = {
  bodies: { male: { anims: { idle: { frames: 1, cell: [4, 3], root: [2, 2] } },
    layers: { body: ['idle'], shirt: ['idle'], cuirass: ['idle'], cloak: ['idle'] } } },
  depth: { base: -3, scale: 10000 },
  order: { shirt: 0.0045, cuirass: 0.02, cloak: 0.03 },
  dye: ['shirt', 'cloak'],
};
const layered = (layers) => {
  const S = {};
  for (const [name, d, rgb] of layers) {
    S[layerPath('male', name, 'idle')] = tinyStrip(1, () => [...rgb, 255]);
    S[layerPath('male', name, 'idle', true)] = tinyStrip(1, () => depth(d));
  }
  return async (p) => S[p] ?? null;
};

test('FL8: a layer is drawn nearer by its order where layers meet - armour over the clothes it lies on, a cloak over the armour - never over what is well in front of it', async () => {
  // depths in tenths of a millimetre, nearer smaller: the shirt 5 mm outside the cuirass, the cloak 5 mm inside it
  const meet = layered([['body', 30000, [10, 10, 10]], ['shirt', 29900, [120, 0, 0]], ['cuirass', 29950, [0, 0, 200]],
    ['cloak', 29900 + 50 + 50, [0, 150, 0]]]);
  const at0 = async (gear) => [...(await composeFrame({ body: 'male', gear, weapon: 'none' }, 'idle', 0, 0, [3, 3], [1, 2], meet, LAYERED)).data.subarray(0, 4)];
  assert.deepEqual(await at0(['shirt', 'cuirass']), [0, 0, 200, 255], 'the cuirass over the shirt poking 5 mm out of it');
  assert.deepEqual(await at0(['shirt', 'cuirass', 'cloak']), [0, 150, 0, 255], 'the cloak over the cuirass it dips into');
  assert.deepEqual(await at0(['shirt']), [120, 0, 0, 255], 'the shirt over the body under it');
  // an arm in front: a shirt's sleeve 4 cm nearer than the cuirass behind it stays in front
  const arm = layered([['body', 30000, [10, 10, 10]], ['shirt', 29500, [120, 0, 0]], ['cuirass', 29900, [0, 0, 200]]]);
  const pic = await composeFrame({ body: 'male', gear: ['shirt', 'cuirass'], weapon: 'none' }, 'idle', 0, 0, [3, 3], [1, 2], arm, LAYERED);
  assert.deepEqual([...pic.data.subarray(0, 4)], [120, 0, 0, 255]);
});

test('FL10: an order weighs only on one part of the body, or a drape over what it hangs over - never a cloak over an arm in front of it, nor a gauntlet under it', async () => {
  const at = (part) => (d) => [d >> 8, d & 255, part, 255];
  const strips = (layers) => {
    const S = {};
    for (const [name, d, rgb, part] of layers) {
      S[layerPath('male', name, 'idle')] = tinyStrip(1, () => [...rgb, 255]);
      S[layerPath('male', name, 'idle', true)] = tinyStrip(1, () => at(part)(d));
    }
    return async (p) => S[p] ?? null;
  };
  const top = async (S, gear) => [...(await composeFrame({ body: 'male', gear, weapon: 'none' }, 'idle', 0, 0, [3, 3], [1, 2], S, LAYERED)).data.subarray(0, 4)];
  // an arm (part 2) 1 cm in front of the cloak behind it, within the cloak's 3 cm order: the arm, as it lies
  const arm = strips([['body', 29900, [10, 10, 10], PART.armL], ['cloak', 30000, [0, 150, 0], PART.drape]]);
  assert.deepEqual(await top(arm, ['cloak']), [10, 10, 10, 255], 'the hand stays in front of the cloak');
  // the same depths on the leg (part 4): the robe hangs over it, its order weighs
  const leg = strips([['body', 29900, [10, 10, 10], 4], ['cloak', 30000, [0, 150, 0], PART.drape]]);
  assert.deepEqual(await top(leg, ['cloak']), [0, 150, 0, 255], 'what hangs lies over the leg it dips against');
  // one part, the cuirass's order over the shirt poking 5 mm out of it; two parts, the sleeve in front stays
  const same = strips([['body', 30000, [10, 10, 10], 1], ['shirt', 29900, [120, 0, 0], 1], ['cuirass', 29950, [0, 0, 200], 1]]);
  assert.deepEqual(await top(same, ['shirt', 'cuirass']), [0, 0, 200, 255]);
  const sleeve = strips([['body', 29910, [10, 10, 10], PART.armR], ['shirt', 29900, [120, 0, 0], PART.armR], ['cuirass', 29950, [0, 0, 200], 1]]);
  assert.deepEqual(await top(sleeve, ['shirt', 'cuirass']), [120, 0, 0, 255], 'an arm against the side is drawn as it lies');
  assert.equal(ordersMeet(PART.weapon, 1), false);
  assert.equal(ordersMeet(PART.none, PART.armL), true, 'a strip naming no part weighs as before');
});

test('FL12: on the torso an armour piece is drawn over what is worn under it by its cover; on a limb only where it lies over the bare arm; never over a layer of higher order', async () => {
  const at = (part) => (d) => [d >> 8, d & 255, part, 255];
  const strips = (layers) => {
    const S = {};
    for (const [name, d, rgb, part] of layers) {
      S[layerPath('male', name, 'idle')] = tinyStrip(1, () => [...rgb, 255]);
      S[layerPath('male', name, 'idle', true)] = tinyStrip(1, () => at(part)(d));
    }
    return async (p) => S[p] ?? null;
  };
  const covered = { ...LAYERED, cover: { cuirass: 0.05 } };
  const top = async (S, gear, looks = covered) => [...(await composeFrame({ body: 'male', gear, weapon: 'none' }, 'idle', 0, 0, [3, 3], [1, 2], S, looks)).data.subarray(0, 4)];
  // a sash 4 cm out from the cuirass on the torso: past the cuirass's order, within its cover
  const sash = strips([['body', 30500, [10, 10, 10], PART.torso], ['shirt', 29600, [120, 0, 0], PART.torso], ['cuirass', 30000, [0, 0, 200], PART.torso]]);
  assert.deepEqual(await top(sash, ['shirt', 'cuirass']), [0, 0, 200, 255], 'the cuirass over the sash');
  assert.deepEqual(await top(sash, ['cuirass', 'shirt']), [0, 0, 200, 255], 'whichever is laid first');
  assert.deepEqual(await top(sash, ['shirt', 'cuirass'], LAYERED), [120, 0, 0, 255], 'no cover: the order alone');
  // a forearm's armour behind the upper arm, its sleeve 4 cm in front: the bare arm is nearer, so the order alone
  const arm = strips([['body', 29610, [10, 10, 10], PART.armL], ['shirt', 29600, [120, 0, 0], PART.armL], ['cuirass', 30000, [0, 0, 200], PART.armL]]);
  assert.deepEqual(await top(arm, ['shirt', 'cuirass']), [120, 0, 0, 255], 'a sleeve on the arm in front is drawn as its order says');
  const cloak = strips([['body', 30500, [10, 10, 10], PART.torso], ['cloak', 29700, [0, 150, 0], PART.torso], ['cuirass', 30000, [0, 0, 200], PART.torso]]);
  assert.deepEqual(await top(cloak, ['cuirass', 'cloak']), [0, 150, 0, 255], 'what is worn over the armour stays over it');
});

test('FL14: armour lies over what is worn under it on every part it lies over the bare body on, the two parts the same or not; where the bare body is nearer, as it lies', async () => {
  const at = (part) => (d) => [d >> 8, d & 255, part, 255];
  const strips = (layers, body = 'male') => {
    const S = {};
    for (const [name, d, rgb, part] of layers) {
      S[layerPath(body, name, 'idle')] = tinyStrip(1, () => [...rgb, 255]);
      S[layerPath(body, name, 'idle', true)] = tinyStrip(1, () => at(part)(d));
    }
    return async (p) => S[p] ?? null;
  };
  const looks = { ...LAYERED, cover: { cuirass: 0.05 } };
  const top = async (S, gear, L = looks, race) => [...(await composeFrame({ body: 'male', gear, weapon: 'none', race }, 'idle', 0, 0, [3, 3], [1, 2], S, L)).data.subarray(0, 4)];
  const cuirass = [0, 0, 200, 255], shirt = [120, 0, 0, 255];
  // a sleeve at the shoulder 1 cm out of the breastplate over the torso: the two name different parts on one spot
  const seam = strips([['body', 30500, [10, 10, 10], PART.torso], ['shirt', 29900, [120, 0, 0], PART.armR], ['cuirass', 30000, [0, 0, 200], PART.torso]]);
  assert.deepEqual(await top(seam, ['shirt', 'cuirass']), cuirass, 'the breastplate over the sleeve at the shoulder');
  assert.deepEqual(await top(seam, ['cuirass', 'shirt']), cuirass, 'whichever is laid first');
  // breeches on the thigh under a mail skirt cut from the hips; a shirt's long hem under the greaves
  const thigh = strips([['body', 30500, [10, 10, 10], PART.legL], ['shirt', 29950, [120, 0, 0], PART.legL], ['cuirass', 30000, [0, 0, 200], PART.torso]]);
  assert.deepEqual(await top(thigh, ['shirt', 'cuirass']), cuirass, 'the mail skirt over the breeches');
  const hem = strips([['body', 30500, [10, 10, 10], PART.legL], ['shirt', 29950, [120, 0, 0], PART.torso], ['cuirass', 30000, [0, 0, 200], PART.legL]]);
  assert.deepEqual(await top(hem, ['cuirass', 'shirt']), cuirass, 'the greaves over the hem');
  // its cover on a limb, where it lies over the bare arm
  const sleeve = strips([['body', 30500, [10, 10, 10], PART.armL], ['shirt', 29600, [120, 0, 0], PART.armL], ['cuirass', 30000, [0, 0, 200], PART.armL]]);
  assert.deepEqual(await top(sleeve, ['shirt', 'cuirass']), cuirass, 'the vambrace over the sleeve under it');
  // between the legs no body: a hem there lies under the mail skirt
  const between = strips([['shirt', 29950, [120, 0, 0], PART.torso], ['cuirass', 30000, [0, 0, 200], PART.legL]]);
  assert.deepEqual(await top(between, ['shirt', 'cuirass']), cuirass, 'no body there');
  // a forearm crossing the breastplate: the bare arm is nearer than the armour, so its sleeve is drawn as it lies
  const crossing = strips([['body', 29910, [10, 10, 10], PART.armR], ['shirt', 29900, [120, 0, 0], PART.armR], ['cuirass', 29950, [0, 0, 200], PART.torso]]);
  assert.deepEqual(await top(crossing, ['shirt', 'cuirass']), shirt, 'the sleeve on the forearm in front');
  assert.deepEqual(await top(crossing, ['cuirass', 'shirt']), shirt, 'whichever is laid first');
  // no cover: the order alone, the parts apart
  assert.deepEqual(await top(seam, ['shirt', 'cuirass'], LAYERED), shirt, 'no cover: depth alone');
  // a beast's own body is the bare body it reads: the Khajiit's forearm in front
  const beastLooks = { ...looks, bodies: { male: { ...LAYERED.bodies.male, layers: { ...LAYERED.bodies.male.layers, body_khajiit: ['idle'] } } } };
  const beast = strips([['body_khajiit', 29910, [10, 10, 10], PART.armR], ['shirt', 29900, [120, 0, 0], PART.armR], ['cuirass', 29950, [0, 0, 200], PART.torso]]);
  assert.deepEqual(await top(beast, ['shirt', 'cuirass'], beastLooks, 'khajiit'), shirt, 'the Khajiit\'s forearm in front');
  assert.equal(coverWeighs(PART.armR, PART.torso, 29950, 29910), false);
  assert.equal(coverWeighs(PART.torso, PART.armR, 30000, 30500), true);
  assert.equal(coverWeighs(PART.torso, PART.torso, 30000, 29000), true, 'on the torso always');
  assert.equal(coverWeighs(PART.torso, PART.drape, 30000, 30500), false, 'never over a drape');
  assert.equal(coverWeighs(PART.torso, PART.hair, 30000, 30500), false, 'nor hair');
});

test('FL15: a beast\'s tail lies under what is worn on the body within TAIL_UNDER, and under a drape from the side round to the back; never under a sleeve', async () => {
  const at = (part) => (d) => [d >> 8, d & 255, part, 255];
  const strips = (layers) => {
    const S = {};
    for (const [name, d, rgb, part] of layers) {
      S[layerPath('male', name, 'idle')] = tinyStrip(1, () => [...rgb, 255]);
      S[layerPath('male', name, 'idle', true)] = tinyStrip(1, () => at(part)(d));
    }
    return async (p) => S[p] ?? null;
  };
  const looks = { ...LAYERED, bodies: { male: { ...LAYERED.bodies.male, layers: { ...LAYERED.bodies.male.layers, body_khajiit: ['idle'] } } } };
  const top = async (S, gear, view = 0, race = 'khajiit') => [...(await composeFrame({ body: 'male', gear, weapon: 'none', race }, 'idle', view, 0, [3, 3], [1, 2], S, looks)).data.subarray(0, 4)];
  const tail = (d) => ['body_khajiit', d, [10, 10, 10], PART.drape];
  const reach = TAIL_UNDER * 10000;
  // the shirt over the small of the back, the tail's root standing out of it: under it within its reach
  const root = strips([tail(30000 - reach + 50), ['shirt', 30000, [120, 0, 0], PART.torso]]);
  assert.deepEqual(await top(root, ['shirt']), [120, 0, 0, 255], 'the root under the shirt');
  const out = strips([tail(30000 - reach - 50), ['shirt', 30000, [120, 0, 0], PART.torso]]);
  assert.deepEqual(await top(out, ['shirt']), [10, 10, 10, 255], 'past its reach the tail is seen leaving it');
  const sleeve = strips([tail(29900), ['shirt', 30000, [120, 0, 0], PART.armL]]);
  assert.deepEqual(await top(sleeve, ['shirt']), [10, 10, 10, 255], 'a sleeve behind the tail stays behind');
  // a cloak behind the tail: seen from behind it covers it, however far out; from ahead, as they lie
  const cloak = strips([tail(28000), ['cloak', 30000, [0, 150, 0], PART.drape]]);
  assert.deepEqual(await top(cloak, ['cloak'], 4), [0, 150, 0, 255], 'from behind, the tail under the cloak');
  assert.deepEqual(await top(cloak, ['cloak'], 0), [10, 10, 10, 255], 'from ahead, the tail inside the cloak');
});

test('FL16: a layer worn on the body lies over the bare body across a seam as on its own part, by SEAM_REACH at the least, never within two texels of a form\'s edge', async () => {
  const at = (part) => (d) => [d >> 8, d & 255, part, 255];
  const strips = (layers) => {
    const S = {};
    for (const [name, d, rgb, part] of layers) {
      S[layerPath('male', name, 'idle')] = tinyStrip(1, typeof d === 'number' ? () => [...rgb, 255] : (v, f, x, y) => (d(x, y) ? [...rgb, 255] : [0, 0, 0, 0]));
      S[layerPath('male', name, 'idle', true)] = tinyStrip(1, typeof d === 'number' ? () => at(part)(d) : (v, f, x, y) => (d(x, y) ? at(part)(d(x, y)) : [0, 0, 0, 0]));
    }
    return async (p) => S[p] ?? null;
  };
  const top = async (S, gear, x = 0, y = 0) => { const pic = await composeFrame({ body: 'male', gear, weapon: 'none' }, 'idle', 0, 0, [3, 3], [1, 2], S, LAYERED); return [...pic.data.subarray((y * 3 + x) * 4, (y * 3 + x) * 4 + 4)]; };
  // the shoulder (the arm's skin) through a shirt's torso at the seam: the shirt over it within SEAM_REACH
  const seam = (d) => strips([['body', 30000 - d, [10, 10, 10], PART.armR], ['shirt', 30000, [120, 0, 0], PART.torso]]);
  assert.deepEqual(await top(seam(SEAM_REACH * 10000 - 10), ['shirt']), [120, 0, 0, 255]);
  assert.deepEqual(await top(seam(SEAM_REACH * 10000 + 10), ['shirt']), [10, 10, 10, 255], 'past it, the skin');
  // a calf 1 mm through a boot's foot (a leg and its foot): the boot; a hand through the thigh's cloth (no seam): the hand
  const ankle = strips([['body', 29990, [10, 10, 10], PART.legL], ['shirt', 30000, [120, 0, 0], PART.footL]]);
  assert.deepEqual(await top(ankle, ['shirt']), [120, 0, 0, 255]);
  const hand = strips([['body', 29990, [10, 10, 10], PART.armL], ['shirt', 30000, [120, 0, 0], PART.legL]]);
  assert.deepEqual(await top(hand, ['shirt']), [10, 10, 10, 255], 'no seam between an arm and a leg');
  // an arm's edge in front of the torso: the body behind it 5 cm beside it, so the shirt there stays behind
  const edge = strips([['body', (x) => (x === 1 ? 29990 : 30500), [10, 10, 10], PART.armR], ['shirt', 30000, [120, 0, 0], PART.torso]]);
  assert.deepEqual(await top(edge, ['shirt']), [10, 10, 10, 255], 'a form\'s edge');
  // a row: the body 8 cm behind at the second texel, so the first and third are edges, and the texels beside them
  const edges = formEdges(Int32Array.from([100, 900, 100, 100, 100, 100, 0x7fffffff]), 7, 1, 350);
  assert.deepEqual([...edges], [1, 1, 1, 1, 0, 0, 0], 'within two texels of one with the body 3.5 cm behind beside it');
  assert.equal(seamMeets(PART.torso, PART.armL, true, false), true);
  assert.equal(seamMeets(PART.torso, PART.armL, false, false), false, 'only against the bare body');
  assert.equal(seamMeets(PART.torso, PART.armL, true, true), false, 'never at a form\'s edge');
  assert.equal(seamMeets(PART.armL, PART.legL, true, false), false);
  assert.equal(seamMeets(PART.legR, PART.footR, true, false), true);
  assert.equal(seamMeets(PART.legR, PART.footL, true, false), false);
  assert.equal(seamMeets(PART.torso, PART.drape, true, false), false);
});

test('FL13: a worn weapon and a drape, the outer by order over the other: a weapon over a cloak or a skirt wherever it lies over the body, past its outline within its reach, never through the body; a cloak over a weapon however far out it rides, never from its far side', async () => {
  const at = (part) => (d) => [d >> 8, d & 255, part, 255];
  const strips = (layers) => {
    const S = {};
    for (const [name, d, rgb, part] of layers) {
      S[layerPath('male', name, 'idle')] = tinyStrip(1, () => [...rgb, 255]);
      S[layerPath('male', name, 'idle', true)] = tinyStrip(1, () => at(part)(d));
    }
    return async (p) => S[p] ?? null;
  };
  const looks = { ...LAYERED, bodies: { male: { ...LAYERED.bodies.male, layers: { ...LAYERED.bodies.male.layers,
    skirt: ['idle'], sheath: ['idle'], quiver: ['idle'] } } },
  order: { ...LAYERED.order, skirt: 0.02, sheath: 0.025, quiver: 0.035 }, under: { sheath: 0.2, quiver: 0.2 } };
  const top = async (S, gear, view = 0, L = looks) => [...(await composeFrame({ body: 'male', gear, weapon: 'none' }, 'idle', view, 0, [3, 3], [1, 2], S, L)).data.subarray(0, 4)];
  const cloak = [0, 150, 0, 255], sheath = [200, 200, 0, 255], quiver = [150, 80, 30, 255], skirt = [120, 0, 0, 255];
  const body = (d, part = PART.torso) => ['body', d, [10, 10, 10], part];
  // the quiver (its order over the cloak's) over the body, the cloak hung 12 or 42 cm out past it: the quiver
  for (const hang of [29000, 26000]) {
    const S = strips([body(32000), ['quiver', 30200, [150, 80, 30], PART.torso], ['cloak', hang, [0, 150, 0], PART.drape]]);
    assert.deepEqual(await top(S, ['cloak', 'quiver'], 4), quiver, `over a cloak hung ${(30200 - hang) / 100} cm out`);
    assert.deepEqual(await top(S, ['quiver', 'cloak'], 4), quiver, 'whichever is laid first');
  }
  // behind the body, never drawn through it
  const through = strips([body(29500), ['quiver', 30200, [150, 80, 30], PART.torso], ['cloak', 29000, [0, 150, 0], PART.drape]]);
  assert.deepEqual(await top(through, ['cloak', 'quiver']), cloak, 'behind the body: as they lie');
  // past the body's outline: within its reach
  const past = (hang) => strips([['quiver', 30200, [150, 80, 30], PART.torso], ['cloak', hang, [0, 150, 0], PART.drape]]);
  assert.deepEqual(await top(past(29000), ['cloak', 'quiver']), quiver, 'past the outline, a cloak 12 cm out');
  assert.deepEqual(await top(past(27000), ['cloak', 'quiver']), cloak, 'past the outline, a cloak 32 cm out');
  // a sheath over a skirt flared out past it over the body; behind the body, the skirt in front stays in front
  const skirted = strips([body(32000), ['sheath', 30200, [200, 200, 0], PART.torso], ['skirt', 29000, [120, 0, 0], PART.drape]]);
  assert.deepEqual(await top(skirted, ['sheath', 'skirt']), sheath, 'the sheath over the skirt');
  assert.deepEqual(await top(skirted, ['skirt', 'sheath']), sheath, 'whichever is laid first');
  const behind = strips([body(30000), ['sheath', 31000, [200, 200, 0], PART.torso], ['skirt', 28000, [120, 0, 0], PART.drape]]);
  assert.deepEqual(await top(behind, ['skirt', 'sheath']), skirt, 'a sheath behind the body stays behind');
  // a drape over a worn weapon (the cloak's order over the sheath's): it covers it however far out the weapon rides,
  // but never from its far side, seen past the body or with the body in front of it
  for (const out of [29000, 26000]) {
    const S = strips([body(32000), ['sheath', out, [200, 200, 0], PART.torso], ['cloak', 30200, [0, 150, 0], PART.drape]]);
    assert.deepEqual(await top(S, ['sheath', 'cloak']), cloak, `the cloak over a sheath ${(30200 - out) / 100} cm out`);
    assert.deepEqual(await top(S, ['cloak', 'sheath']), cloak, 'whichever is laid first');
  }
  const bare = strips([['sheath', 29000, [200, 200, 0], PART.torso], ['cloak', 30200, [0, 150, 0], PART.drape]]);
  assert.deepEqual(await top(bare, ['cloak', 'sheath']), sheath, 'no body under the cloak');
  assert.deepEqual(await top(bare, ['cloak', 'sheath'], 4), cloak, 'seen from behind, its edge past the body covers it');
  const front = strips([body(29500, PART.armL), ['sheath', 29000, [200, 200, 0], PART.torso], ['cloak', 30200, [0, 150, 0], PART.drape]]);
  assert.deepEqual(await top(front, ['sheath', 'cloak']), sheath, 'the body in front of the cloak');
  // no reach: the orders alone
  const plain = strips([body(32000), ['sheath', 29000, [200, 200, 0], PART.torso], ['cloak', 30200, [0, 150, 0], PART.drape]]);
  assert.deepEqual(await top(plain, ['sheath', 'cloak'], 0, { ...looks, under: {} }), sheath, 'no reach: the sheath 12 cm out stays out');
});

test('FL9: a dyeable layer\'s grey is laid on its dye\'s clothing ramp by its brightness, a look\'s shade steps darker (lighter, negative); its other colours, and a layer not dyeable, keep theirs', async () => {
  // a palette of the test's own: every index its own colour, the clothing bands' runs each a ramp of one hue
  const pal = { getRed: (i) => (i * 37) & 255, getGreen: (i) => (i * 11) & 255, getBlue: (i) => i };
  setDfLookPalette(pal);
  try {
    const ramp = dyeRamp(DYE_COLORS.Red);
    const run = getDyeColorTable(DYE_COLORS.Red, DYE_TARGETS.Clothing);
    assert.equal(ramp.length, 16);
    assert.deepEqual(ramp.map((c) => c.join()).sort(), run.map((i) => [pal.getRed(i), pal.getGreen(i), pal.getBlue(i)].join()).sort());
    const sum = (c) => c[0] + c[1] + c[2];
    assert.ok(ramp.every((c, k) => !k || sum(c) >= sum(ramp[k - 1])), 'darkest first');
    const look = (gear, dyes) => ({ body: 'male', gear, weapon: 'none', dyes });
    const grey = layered([['body', 30000, [10, 10, 10]], ['shirt', 29000, [128, 128, 128]]]);
    const want = ramp[8];   // 128 of 256: the ramp's ninth step
    const got = await composeFrame(look(['shirt'], { shirt: DYE_COLORS.Red }), 'idle', 0, 0, [3, 3], [1, 2], grey, LAYERED);
    const palIndex = (c) => Array.from({ length: 256 }, (_, i) => i).find((i) => pal.getRed(i) === c[0] && pal.getGreen(i) === c[1] && pal.getBlue(i) === c[2]);
    assert.ok(run.includes(palIndex([...got.data.subarray(0, 3)])), 'a colour of the dye\'s own run');
    assert.deepEqual([...got.data.subarray(0, 3)], want);
    const shaded = (shade) => composeFrame({ ...look(['shirt'], { shirt: DYE_COLORS.Red }), shade: { shirt: shade } }, 'idle', 0, 0, [3, 3], [1, 2], grey, LAYERED);
    assert.deepEqual([...(await shaded(3)).data.subarray(0, 3)], ramp[5], 'a look\'s shade: three steps darker down the ramp');
    assert.deepEqual([...(await shaded(12)).data.subarray(0, 3)], ramp[0], 'never past its darkest');
    assert.deepEqual([...(await shaded(-2)).data.subarray(0, 3)], ramp[10], 'a negative shade: two steps up the ramp');
    assert.deepEqual([...(await shaded(-12)).data.subarray(0, 3)], ramp[15], 'never past its brightest');
    const tinted = layered([['body', 30000, [10, 10, 10]], ['shirt', 29000, [128, 90, 40]]]);
    const kept = await composeFrame(look(['shirt'], { shirt: DYE_COLORS.Red }), 'idle', 0, 0, [3, 3], [1, 2], tinted, LAYERED);
    const plain = await composeFrame(look(['shirt'], {}), 'idle', 0, 0, [3, 3], [1, 2], tinted, LAYERED);
    assert.deepEqual([...kept.data.subarray(0, 4)], [...plain.data.subarray(0, 4)], 'a buckle\'s gilt is no cloth');
    const off = { ...LAYERED, dye: [] };
    const undyed = await composeFrame(look(['shirt'], { shirt: DYE_COLORS.Red }), 'idle', 0, 0, [3, 3], [1, 2], grey, off);
    assert.notDeepEqual([...undyed.data.subarray(0, 3)], want, 'a layer the index does not name dyeable is never dyed');
  } finally {
    setDfLookPalette(null);
  }
});

test('FL11: an armour layer\'s grey is laid on its metal\'s ramp (the armour tables), a garment\'s on its clothing ramp', async () => {
  const pal = { getRed: (i) => (i * 37) & 255, getGreen: (i) => (i * 11) & 255, getBlue: (i) => i };
  setDfLookPalette(pal);
  try {
    const ramp = dyeRamp(DYE_COLORS.Daedric, undefined, DYE_TARGETS.WeaponsAndArmor);
    const run = getDyeColorTable(DYE_COLORS.Daedric, DYE_TARGETS.WeaponsAndArmor);
    assert.deepEqual(ramp.map((c) => c.join()).sort(), run.map((i) => [pal.getRed(i), pal.getGreen(i), pal.getBlue(i)].join()).sort());
    const sum = (c) => c[0] + c[1] + c[2];
    assert.ok(ramp.every((c, k) => !k || sum(c) >= sum(ramp[k - 1])), 'darkest first');
    const metal = { ...LAYERED, dye: [...LAYERED.dye, 'cuirass'], metal: ['cuirass'] };
    const grey = layered([['body', 30000, [10, 10, 10]], ['cuirass', 29000, [200, 200, 200]]]);
    const look = { body: 'male', gear: ['cuirass'], weapon: 'none', dyes: { cuirass: DYE_COLORS.Daedric } };
    const got = await composeFrame(look, 'idle', 0, 0, [3, 3], [1, 2], grey, metal);
    assert.deepEqual([...got.data.subarray(0, 3)], ramp[12], '200 of 256: the metal ramp\'s thirteenth step');
    const asCloth = await composeFrame(look, 'idle', 0, 0, [3, 3], [1, 2], grey, { ...metal, metal: [] });
    assert.deepEqual([...asCloth.data.subarray(0, 3)], dyeRamp(DYE_COLORS.Daedric)[12], 'a layer not named metal: the clothing ramp');
  } finally {
    setDfLookPalette(null);
  }
});

test('FL5: a look whose strips are all listed paints its archive\'s records and its own archive\'s, which stand by the class records\' scale; a look missing one paints nothing', async () => {
  const io = { bytes: async (p) => (STRIPS[p] ? writePng(STRIPS[p]) : null), decode: async (b) => readPng(b) };
  const entries = forgeLookEntries(Object.keys(STRIPS), io, TINY);
  assert.deepEqual(entries.map((e) => [e.archive, e.record, e.frame, !!e.standIn]), [[488, 0, 0, false], [488, 0, 1, false], [FORGE_MOVES_ARCHIVE + 488, 0, 0, true]]);
  const frame0 = await entries[0].build();
  assert.deepEqual([frame0.width, frame0.height], [3, 3], 'the record\'s canvas');
  assert.equal(frame0.data[(1 * 3) * 4 + 1], 21, 'record frame 0 takes keyed frame 1 (its keys)');
  const own = await entries[2].build();
  assert.deepEqual(own.scale, FORGE_MOVES_SCALE);
  assert.deepEqual([own.width, own.height], [4, 3], 'the own record is the animation\'s cell');
  assert.deepEqual(forgeLookEntries(Object.keys(STRIPS).filter((p) => !p.includes('helm')), io, TINY), [], 'a strip missing: the look waits');
});

test('FL6: the studio installs the looks its listing has the strips of: their records painted, the death found', async () => {
  const reset = () => {
    _resetStudioArt(); clearVendorTextures(); clearTextureReplacements(); setBundleTextures([]);
    setValue('Enhancements', 'AssetInjection', 'True');
    setTextureDeriveContext({ classicRgba: async () => null });
  };
  reset();
  setDfLookPalette(null);
  try {
    // the real index's 488 look, its strips the test's own stand-ins sized as its cells
    const look = LOOKS.looks[488];
    const files = [...new Set([...look.records, ...look.own].map((r) => r.anim))].flatMap((anim) =>
      layersOf(look, anim).flatMap((l) => [layerPath('male', l, anim), layerPath('male', l, anim, true)]));
    const stand = (p) => {
      const { anim, depth: z } = forgeLayerFile(p);
      const { frames, cell } = LOOKS.bodies.male.anims[anim];
      return writePng(tinyStripSized(cell[0] * frames, cell[1] * 5, z ? depth(100) : [120, 60, 30, 255]));
    };
    const fetch = async (url) => {
      if (url === studioUrl(STUDIO_INDEX)) return new Response(JSON.stringify({ studio: 1, files }), { status: 200 });
      const p = files.find((f) => url === studioUrl(f));
      return p ? new Response(Uint8Array.from(stand(p)), { status: 200 }) : new Response('not here', { status: 404 });
    };
    const n = await installStudioArt({ fetch, decode: async (b) => readPng(b) });
    const frames = look.records.reduce((k, r) => k + r.frames, 0) + look.own.reduce((k, r) => k + r.frames, 0);
    assert.equal(n, frames, 'every frame of the look registered');
    assert.equal(hasForgeMove(488, 'death', studioPaints()), true, 'its death is painted');
    await preloadTextureArchive(FORGE_MOVES_ARCHIVE + 488, { decode: async (b) => readPng(b) });
    const t = vendorTextureStandIn(FORGE_MOVES_ARCHIVE + 488);
    assert.equal(t.recordCount, look.own.length);
    assert.deepEqual(t.getScale(0), FORGE_MOVES_SCALE);
    const pic = decodedTexture(FORGE_MOVES_ARCHIVE + 488, 0, 0);
    // the canvas holds every layer the look stacks: the axe it drops in the death reaches under the body's cell
    assert.deepEqual([pic.width, pic.height], lookCell(look, 'death').cell);
  } finally {
    reset();
  }
});
/** A flat picture: `w` x `h`, every texel `rgba`. */
function tinyStripSized(w, h, rgba) {
  const data = new Uint8Array(w * h * 4);
  for (let i = 0; i < w * h; i++) data.set(rgba, i * 4);
  return { width: w, height: h, data };
}

test('FL7: a look\'s frame composed from the real layers fills its record\'s canvas and stands on its last row', { skip: !existsSync(join(STUDIO, LAYER_DIR, 'male')) && 'no layers rendered' }, async () => {
  const strip = async (p) => readPng(readFileSync(join(STUDIO, p)));
  for (const num of ['488', '482', '487']) {
    const look = LOOKS.looks[num];
    const rec = look.records.find((r) => r.anim === 'idle' && r.view === 0);
    const pic = await composeFrame(look, rec.anim, rec.view, 0, rec.canvas, rec.place, strip);
    assert.deepEqual([pic.width, pic.height], rec.canvas, num);
    let opaque = 0, last = 0;
    for (let i = 3; i < pic.data.length; i += 4) if (pic.data[i]) { opaque++; if (i >= (pic.height - 3) * pic.width * 4) last++; }
    assert.ok(opaque > 1500, `${num}: the body drawn (${opaque})`);
    assert.ok(last > 0, `${num}: its feet near the canvas's foot`);
  }
});
