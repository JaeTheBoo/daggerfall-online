// Hair on the forge's bodies (src/systems/studioArt/forgeHair.js, forgeHairColours.json written by
// tools/sprite-forge/haircolours.mjs, the layers by tools/sprite-forge/hair.py).
//
//   - the table: each race's ten faces on each body, a style of that body and a colour, the Argonian's none; every
//     style a face wears; each body's styles the forge's own
//   - the colours: a ramp for every colour a face wears, darkest first, at even shares
//   - the choice: a face's style and colour, the same every time; a bald face, an Argonian, no race: none
//   - the cover: no hair under a helm or a hood up; a hood laid down under a helm still covers it
//   - the stack: the hair over the body (a Khajiit's own too), under the gear; only where the body draws it
//   - the colour: a hair texel's grey step takes its colour's ramp at that step; the body and gear keep theirs
//   - the look: its key holds its hair; it is whole only where its hair is drawn in every animation it plays
//   - the foe: its face is its seed's, its copy's the same, so a copy wears the same hair
//   - the strips: each hair layer the index lists is drawn in every animation its body draws, and never dyed
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import COLOURS from '../../../src/systems/studioArt/forgeHairColours.json' with { type: 'json' };
import LOOKS from '../../../src/systems/studioArt/forgeLooks.json' with { type: 'json' };
import { HAIR_STYLES, HAIR_COLOURS, HAIR_LAYERS, FACE_HAIR, FACES, forgeHairOf, hairCovered, hairRamp, hairRampOf, hairLayerOf } from '../../../src/systems/studioArt/forgeHair.js';
import { composeFrame, layerPath, layersOf } from '../../../src/systems/studioArt/forgeLayers.js';
import { dressedLook, dressedWhole, dressedKey } from '../../../src/systems/studioArt/forgeDressed.js';
import { FORGE_RACES } from '../../../src/systems/studioArt/forgeRaces.js';
import { foeSpriteDress } from '../../../src/characters/foeBodies.js';
import { makeEnemyEntity } from '../../../src/characters/enemy/enemyEntity.js';
import { ENEMY_BASICS } from '../../../src/characters/enemy/enemyBasics.js';
import { equipEnemy } from '../../../src/scenes/hostCombat.js';
import { EQUIP_SLOTS } from '../../../src/systems/equip.js';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..', '..');
const HAIR_PY = readFileSync(join(root, 'tools/sprite-forge/hair.py'), 'utf8');
const sum = (/** @type {number[]} */ c) => c[0] + c[1] + c[2];
const lum = (/** @type {number[]} */ c) => 0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2];
const WITH_HAIR = ['breton', 'redguard', 'nord', 'darkelf', 'highelf', 'woodelf', 'khajiit'];
const slotsOf = (/** @type {Record<number, any>} */ pieces) => Object.assign([], pieces);
const IRON_PLATE = 0x0200;
const helm = { templateIndex: 107, material: IRON_PLATE };
const hooded = { templateIndex: 154, material: 0, dye: 2, variant: 2 }, cloak = { templateIndex: 154, material: 0, dye: 2, variant: 0 };

test('HAIR1: each race\'s ten faces on each body wear a style of that body and a colour; the Argonian\'s none; every style is worn; the styles are the forge\'s own', () => {
  const py = /STYLES = \{'male': \(([^)]*)\), 'female': \(([^)]*)\)\}/.exec(HAIR_PY);
  assert.ok(py, 'hair.py STYLES');
  const names = (/** @type {string} */ list) => [...list.matchAll(/'([a-z]+)'/g)].map((m) => m[1]);
  assert.deepEqual([...HAIR_STYLES.male], names(py[1]), 'his styles are hair.py\'s');
  assert.deepEqual([...HAIR_STYLES.female], names(py[2]), 'hers are hair.py\'s');
  for (const body of ['male', 'female']) {
    assert.deepEqual(Object.keys(FACE_HAIR[body]), WITH_HAIR, body);
    const worn = new Set();
    for (const race of WITH_HAIR) {
      const faces = FACE_HAIR[body][race];
      assert.equal(faces.length, FACES, `${body} ${race}`);
      for (const entry of faces) {
        if (!entry) continue;
        const [style, colour] = entry.split(' ');
        assert.ok(HAIR_STYLES[body].includes(style), `${body} ${race}: ${style}`);
        assert.ok(HAIR_COLOURS.includes(colour), `${body} ${race}: ${colour}`);
        worn.add(style);
      }
    }
    assert.deepEqual([...worn].sort(), [...HAIR_STYLES[body]].sort(), `${body}: every style is a face's`);
  }
  assert.deepEqual(HAIR_LAYERS, ['hair_braid', 'hair_crop', 'hair_long', 'hair_short', 'hair_shoulder', 'hair_tails', 'hair_tied']);
  assert.equal(FACE_HAIR.male.argonian, undefined);
});

test('HAIR2: every colour a face wears has a ramp of its race\'s or its body\'s, sixteen colours darkest first', () => {
  assert.equal(COLOURS.shares, 16);
  for (const body of ['male', 'female']) {
    for (const race of WITH_HAIR) {
      for (const entry of FACE_HAIR[body][race]) {
        if (!entry) continue;
        const colour = entry.split(' ')[1];
        const ramp = hairRamp(body, race, colour);
        assert.ok(ramp, `${body} ${race} ${colour}`);
        assert.equal(ramp.length, 16);
        assert.ok(ramp.every((c, k) => c.every((v) => v >= 0 && v <= 255) && (!k || lum(c) >= lum(ramp[k - 1]) - 1)), `${body} ${race} ${colour}: darkest first`);
      }
    }
  }
  const black = hairRamp('male', 'breton', 'black'), blond = hairRamp('male', 'nord', 'blond');
  assert.ok(sum(black[8]) < sum(blond[8]), 'black darker than blond');
  assert.ok(blond[12][0] > blond[12][2] + 40, 'blond is yellow');
  assert.deepEqual(hairRamp('male', 'redguard', 'teal', { bodies: { male: { '*': { teal: [[1, 2, 3]] } } } }), [[1, 2, 3]], 'the body\'s own where the race has none');
  assert.equal(hairRamp('male', 'nord', 'mauve'), null);
});

test('HAIR3: a face picks its style and colour, the same every time; a bald face, an Argonian, no race, no body: none', () => {
  assert.deepEqual(forgeHairOf('male', 'breton', 0), { layer: 'hair_crop', colour: 'grey' });
  assert.deepEqual(forgeHairOf('male', 'nord', 4), { layer: 'hair_tied', colour: 'blond' });
  assert.deepEqual(forgeHairOf('female', 'redguard', 0), { layer: 'hair_braid', colour: 'brown' });
  assert.deepEqual(forgeHairOf('female', 'breton', 4), { layer: 'hair_tails', colour: 'brown' });
  assert.deepEqual(forgeHairOf('female', 'khajiit', 9), { layer: 'hair_short', colour: 'red' }, 'a Khajiit\'s mane');
  assert.deepEqual(forgeHairOf('male', 'breton', 10), forgeHairOf('male', 'breton', 0), 'past the ten, round again');
  assert.deepEqual(forgeHairOf('male', 'breton', -1), forgeHairOf('male', 'breton', 9));
  assert.deepEqual(forgeHairOf('male', 'breton', null), forgeHairOf('male', 'breton', 0), 'no face: the first');
  assert.equal(forgeHairOf('male', 'nord', 2), null, 'the bald Nord');
  assert.equal(forgeHairOf('female', 'argonian', 3), null);
  assert.equal(forgeHairOf('male', null, 3), null);
  assert.equal(forgeHairOf('child', 'breton', 3), null);
  for (const race of Object.values(FORGE_RACES)) {
    for (let face = 0; face < FACES; face++) assert.deepEqual(forgeHairOf('female', race, face), forgeHairOf('female', race, face));
  }
  assert.equal(hairLayerOf('long'), 'hair_long');
});

/** An index of the test's own: one body in two animations, its hair styles drawn in both, a helm and cloaks. */
const TINY = {
  bodies: { male: { anims: { idle: { frames: 1, cell: [2, 1], root: [1, 0] }, walk: { frames: 1, cell: [2, 1], root: [1, 0] } },
    layers: { body: ['idle', 'walk'], body_khajiit: ['idle', 'walk'], hair_crop: ['idle', 'walk'], hair_shoulder: ['idle', 'walk'], hair_tied: ['idle'],
      helm_iron: ['idle', 'walk'], face_iron: ['idle', 'walk'], casual_cloak: ['idle', 'walk'], casual_cloak_hooded: ['idle', 'walk'], axe: ['idle', 'walk'] } } },
  looks: { 488: { body: 'male', gear: [], weapon: 'axe', records: [{ anim: 'idle', view: 0, frames: 1, canvas: [2, 1], place: [1, 0] }], own: [{ anim: 'walk', view: 0, frames: 1 }] } },
  dye: [], metal: ['helm_iron'],
};

test('HAIR4: no hair under a helm or a hood up; a hood laid down under a helm is the helm\'s; a cloak with no hood leaves it', () => {
  const bare = dressedLook(488, [], { race: 'breton', face: 1, looks: TINY });
  assert.deepEqual(bare.hair, { layer: 'hair_shoulder', colour: 'black' });
  assert.equal(dressedLook(488, slotsOf({ [EQUIP_SLOTS.Head]: helm }), { race: 'breton', face: 1, looks: TINY }).hair, undefined, 'under a helm');
  const hood = dressedLook(488, slotsOf({ [EQUIP_SLOTS.Cloak1]: hooded }), { race: 'breton', face: 1, looks: TINY });
  assert.ok(hood.gear.includes('casual_cloak_hooded'));
  assert.equal(hood.hair, undefined, 'under a hood');
  const down = dressedLook(488, slotsOf({ [EQUIP_SLOTS.Head]: helm, [EQUIP_SLOTS.Cloak1]: hooded }), { race: 'breton', face: 1, looks: TINY });
  assert.ok(down.gear.includes('casual_cloak') && !down.gear.includes('casual_cloak_hooded'), 'its hood down');
  assert.equal(down.hair, undefined, 'the helm covers it');
  assert.deepEqual(dressedLook(488, slotsOf({ [EQUIP_SLOTS.Cloak1]: cloak }), { race: 'breton', face: 1, looks: TINY }).hair, bare.hair, 'a cloak with no hood');
  assert.ok(hairCovered(['face_iron']) && hairCovered(['helm_steel']) && hairCovered(['plain_robes_hooded_drape']));
  assert.ok(hairCovered(['helm']) && hairCovered(['hood']) && hairCovered(['face_hooded']), 'a class\'s helm and hood');
  assert.ok(!hairCovered(['helmsman_cape', 'hoodie']), 'a name that only begins so');
  assert.ok(!hairCovered(['casual_cloak', 'casual_cloak_drape', 'boots']));
  assert.equal(dressedLook(488, [], { race: 'breton', face: 5, looks: TINY }).hair.layer, 'hair_crop');
  assert.equal(dressedLook(488, [], { race: 'nord', face: 2, looks: TINY }).hair, undefined, 'the bald Nord');
  assert.equal(dressedLook(488, [], { race: 'argonian', face: 1, looks: TINY }).hair, undefined, 'an Argonian');
  assert.equal(dressedLook(488, [], { face: 1, looks: TINY }).hair, undefined, 'no race');
  const none = { ...TINY, bodies: { male: { ...TINY.bodies.male, layers: { body: ['idle', 'walk'], axe: ['idle', 'walk'] } } } };
  assert.equal(dressedLook(488, [], { race: 'breton', face: 1, looks: none }).hair, undefined, 'not drawn on the body: none yet');
});

test('HAIR5: the hair is stacked over the body, a Khajiit\'s own too, under the gear; only where the body draws it', () => {
  const look = { body: 'male', gear: ['casual_cloak'], weapon: 'axe', race: 'nord', hair: { layer: 'hair_tied', colour: 'blond' } };
  assert.deepEqual(layersOf(look, 'idle', TINY), ['body', 'hair_tied', 'casual_cloak', 'axe']);
  assert.deepEqual(layersOf(look, 'walk', TINY), ['body', 'casual_cloak', 'axe'], 'not drawn there');
  assert.deepEqual(layersOf({ ...look, race: 'khajiit' }, 'idle', TINY), ['body_khajiit', 'hair_tied', 'casual_cloak', 'axe']);
  assert.deepEqual(layersOf({ ...look, hair: undefined }, 'idle', TINY), ['body', 'casual_cloak', 'axe']);
});

test('HAIR6: a hair texel\'s grey step takes its colour\'s ramp at that step as the frame is composed; the body and gear keep theirs', async () => {
  const looks = { bodies: { male: { anims: { idle: { frames: 1, cell: [3, 1], root: [1, 0] } }, layers: { body: ['idle'], hair_crop: ['idle'], helm_iron: ['idle'] } } } };
  const px = (/** @type {number[][]} */ cols) => ({ width: 3, height: 5, data: Uint8Array.from({ length: 60 }, (_, i) => cols[(i >> 2) % 3][i % 4]) });
  const steps = [3, 9, 15].map((k) => k * 16 + 8);
  const strips = {
    [layerPath('male', 'body', 'idle')]: px([[150, 110, 70, 255], [150, 110, 70, 255], [150, 110, 70, 255]]),
    [layerPath('male', 'body', 'idle', true)]: px([[0x80, 0, 6, 255], [0x80, 0, 6, 255], [0x80, 0, 6, 255]]),
    [layerPath('male', 'hair_crop', 'idle')]: px(steps.map((g) => [g, g, g, 255])),
    [layerPath('male', 'hair_crop', 'idle', true)]: px([[0x70, 0, 6, 255], [0x70, 0, 6, 255], [0x70, 0, 6, 255]]),
  };
  const strip = async (/** @type {string} */ p) => strips[p] ?? null;
  const look = { body: 'male', gear: [], weapon: 'none', hair: { layer: 'hair_crop', colour: 'red' }, race: null };
  const ramp = hairRamp('male', null, 'red');
  const pic = await composeFrame(look, 'idle', 0, 0, [3, 1], [1, 0], strip, looks);
  for (const [x, k] of [[0, 3], [1, 9], [2, 15]]) assert.deepEqual([...pic.data.subarray(x * 4, x * 4 + 3)], ramp[k], `step ${k}`);
  const nord = await composeFrame({ ...look, race: 'nord', hair: { layer: 'hair_crop', colour: 'blond' } }, 'idle', 0, 0, [3, 1], [1, 0], strip, looks);
  assert.deepEqual([...nord.data.subarray(4, 7)], hairRamp('male', 'nord', 'blond')[9], 'the race\'s own blond');
  const bald = await composeFrame({ ...look, hair: undefined }, 'idle', 0, 0, [3, 1], [1, 0], strip, looks);
  assert.deepEqual([...bald.data.subarray(0, 3)], [150, 110, 70], 'no hair: the body');
  assert.equal(hairRampOf(look, 'helm_iron'), null, 'only the hair layer');
  assert.equal(hairRampOf({ body: 'male', gear: [] }, 'hair_crop'), null, 'no hair on the look');
});

test('HAIR7: a look\'s key holds its hair; it is whole only where its hair is listed in every animation it plays', () => {
  const look = dressedLook(488, [], { race: 'breton', face: 1, looks: TINY });
  const other = dressedLook(488, [], { race: 'breton', face: 9, looks: TINY });
  assert.deepEqual(other.hair, look.hair, 'face 9 wears face 1\'s hair');
  assert.equal(dressedKey(other), dressedKey(look), 'the same hair: the same look');
  assert.notEqual(dressedKey(dressedLook(488, [], { race: 'breton', face: 0, looks: TINY })), dressedKey(look), 'another style');
  assert.notEqual(dressedKey({ ...look, hair: { ...look.hair, colour: 'red' } }), dressedKey(look), 'another colour');
  assert.notEqual(dressedKey({ ...look, hair: undefined }), dressedKey(look), 'bald');
  const listed = (/** @type {string[]} */ layers) => new Set(layers.flatMap((layer) => ['idle', 'walk'].flatMap((anim) => [layerPath('male', layer, anim), layerPath('male', layer, anim, true)])));
  assert.equal(dressedWhole(look, listed(['body', 'axe', 'hair_shoulder']), TINY), true);
  assert.equal(dressedWhole(look, listed(['body', 'axe']), TINY), false, 'its hair\'s strips missing');
  const tied = { ...look, hair: { layer: 'hair_tied', colour: 'black' } };
  assert.equal(dressedWhole(tied, listed(['body', 'axe', 'hair_tied']), TINY), false, 'its hair not drawn in the walk it plays');
});

test('HAIR8: a foe\'s face is its seed\'s, the same every time, so its hair is; foes differ', () => {
  let seed = 7;
  const rolls = () => ((seed = (seed * 1103515245 + 12345) >>> 0) / 4294967296);
  const career = { strength: 50, intelligence: 50, willpower: 50, agility: 50, endurance: 50, personality: 50, speed: 50, luck: 50, hitPointsPerLevel: 8 };
  const faces = new Set();
  for (const mobileType of [144, 145, 141, 128]) {
    for (const level of [3, 9, 15]) {
      const entity = makeEnemyEntity(mobileType, ENEMY_BASICS[mobileType], career, level, rolls);
      equipEnemy(entity, mobileType, level, rolls);
      const dress = foeSpriteDress(entity, 'male');
      assert.ok(dress && Number.isInteger(dress.faceIndex) && dress.faceIndex >= 0 && dress.faceIndex < FACES, `${mobileType}`);
      assert.deepEqual(foeSpriteDress(entity, 'male'), dress, 'the same foe, the same face');
      faces.add(dress.faceIndex);
    }
  }
  assert.ok(faces.size > 1, 'faces differ from foe to foe');
});

test('HAIR9: each hair layer the index lists is drawn in every animation its body draws, on both bodies, and never dyed', () => {
  for (const [body, own] of Object.entries(LOOKS.bodies)) {
    const anims = Object.keys(own.anims).filter((anim) => own.layers.body?.includes(anim));
    for (const layer of HAIR_LAYERS.filter((name) => own.layers[name])) {
      assert.deepEqual(own.layers[layer], anims, `${body} ${layer}`);
      assert.ok(HAIR_STYLES[body].map(hairLayerOf).includes(layer), `${body} ${layer}: one of its styles`);
    }
  }
  assert.ok(HAIR_LAYERS.every((layer) => !LOOKS.dye?.includes(layer) && !LOOKS.metal?.includes(layer)), 'its grey is its own colour\'s, no dye\'s');
});
