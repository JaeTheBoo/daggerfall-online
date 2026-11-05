// The fists' and the kicks' armour in first person: tools/sprite-forge/fparmour.py renders WEAPON10.CIF's frames once
// an armour set, each set's gauntlets over the punching arm and its boots over the kicking leg, and the fists wear the
// set of what is worn (src/combat/fistArmour.js) - a punch the gauntlets', a kick the boots' - in the set's colours.
//
//   - the folder: each set has a frame for each of the file's frames, at its size, edges hard, each its own picture;
//     a plate or chain set's plate and mail polished in its own colours, never the grey the dye recolours
//   - the read: the worn gauntlets' and boots' sets, by template and material, from the equip table's slots
//   - the look: a kick the boots' set, a punch the gauntlets', none dyed; nothing worn the frames as they were
//   - the studio: a set's frame is a first-person frame of its own; the forge's frames are asked a set a record
//   - (ARENA2) the loader asks each record the set it shows and wears its picture undyed
//
// The pictures the tests make are their own (tools/pngIO.mjs): no game data.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { readPng } from '../../tools/pngIO.mjs';
import { forgeCifFile } from '../../src/systems/studioArt/studioArt.js';
import { forgeBitmaps } from '../../src/combat/forgeFrames.js';
import { WEAPON_TYPES, loadFpsWeaponArt, frameToColor32 } from '../../src/combat/fpsWeapon.js';
import { snapForgeFrame } from '../../src/combat/forgeFrames.js';
import { DFPalette } from '../../src/formats/dfPalette.js';
import { EQUIP_SLOTS } from '../../src/systems/equip.js';
import { ARMOR_MATERIAL } from '../../src/systems/armorMaterials.js';
import {
  armourSetOf, fistArmourOf, fistArmourKey, fistRecordLook, KICK_RECORDS, GAUNTLETS_TEMPLATE, BOOTS_TEMPLATE,
} from '../../src/combat/fistArmour.js';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const folder = join(root, 'public/art/studio/forge/WEAPON10');
const spec = JSON.parse(readFileSync(join(root, 'tools/sprite-forge/specs/WEAPON10.json'), 'utf8'));
const ARENA2 = process.env.ARENA2_PATH;
const SETS = ['Leather', 'Chain', 'Iron', 'Steel', 'Silver', 'Elven', 'Dwarven', 'Mithril', 'Adamantium', 'Ebony',
  'Orcish', 'Daedric'];
const PLATE = SETS.slice(2);
const frames = spec.records.flatMap((rec, r) => Array.from({ length: rec.frames }, (_, f) => ({ r, f, rec })));
const png = (name) => readPng(readFileSync(join(folder, `${name}.png`)));
const grey = (d, i) => d[i] === d[i + 1] && d[i + 1] === d[i + 2];
const piece = (templateIndex, material) => ({ templateIndex, material });

test('FA1: each armour set has its own frame for each of the fists\' frames, at its size, hard-edged; plate in its own colours', () => {
  const names = new Set(readdirSync(folder));
  /** @type {Record<string, number[]>} */
  const mean = {};
  for (const set of SETS) {
    let differs = 0, plateGrey = 0, bootGrey = 0;
    const sum = [0, 0, 0, 0];
    for (const { r, f, rec } of frames) {
      const at = `${spec.archive}_${r}-${f}_${set}`;
      assert.ok(names.has(`${at}.png`), `${at} is in the folder`);
      const p = png(at), shared = png(`${spec.archive}_${r}-${f}`);
      assert.deepEqual([p.width, p.height], rec.canvas, at);
      let opaque = 0;
      for (let i = 0; i < p.data.length; i += 4) {
        assert.ok(p.data[i + 3] === 0 || p.data[i + 3] === 255, `${at}: alpha ${p.data[i + 3]}`);
        if (!p.data[i + 3]) continue;
        opaque++;
        if (grey(p.data, i)) (rec.part === 'boot' ? bootGrey++ : plateGrey++);
        if (rec.part !== 'boot') for (let c = 0; c < 3; c++) sum[c] += p.data[i + c];
        if (rec.part !== 'boot') sum[3]++;
      }
      assert.ok(opaque > 40, `${at} draws`);
      if (p.data.some((v, i) => v !== shared.data[i])) differs++;
    }
    assert.ok(differs > frames.length / 2, `${set}: its frames are its own (${differs} of ${frames.length} differ)`);
    if (set !== 'Leather') {   // a leather set's sleeve is the bare arm's linen
      assert.equal(plateGrey, 0, `${set}: its gauntlets are in its own colours, never the grey the dye recolours`);
      assert.equal(bootGrey, 0, `${set}: its boots too`);
    }
    mean[set] = sum.slice(0, 3).map((v) => v / sum[3]);
  }
  for (const a of PLATE) {   // each plate set's colours its own: no two sets' gauntlets alike
    for (const b of PLATE.filter((x) => x > a)) {
      const d = Math.hypot(...mean[a].map((v, c) => v - mean[b][c]));
      assert.ok(d > 4, `${a} and ${b}: their gauntlets' colours apart (${d.toFixed(1)})`);
    }
  }
});

test('FA2: the worn gauntlets\' and boots\' sets, by template and material, read without changing the table', () => {
  assert.equal(armourSetOf(piece(GAUNTLETS_TEMPLATE, ARMOR_MATERIAL.Leather), GAUNTLETS_TEMPLATE), 'Leather');
  assert.equal(armourSetOf(piece(GAUNTLETS_TEMPLATE, ARMOR_MATERIAL.Chain), GAUNTLETS_TEMPLATE), 'Chain');
  assert.equal(armourSetOf(piece(GAUNTLETS_TEMPLATE, ARMOR_MATERIAL.Chain2), GAUNTLETS_TEMPLATE), 'Chain');
  assert.equal(armourSetOf(piece(BOOTS_TEMPLATE, ARMOR_MATERIAL.Daedric), BOOTS_TEMPLATE), 'Daedric');
  assert.equal(armourSetOf(piece(BOOTS_TEMPLATE, ARMOR_MATERIAL.Iron), BOOTS_TEMPLATE), 'Iron');
  assert.equal(armourSetOf(piece(102, ARMOR_MATERIAL.Ebony), GAUNTLETS_TEMPLATE), null, 'a cuirass is no gauntlet');
  assert.equal(armourSetOf(piece(BOOTS_TEMPLATE, ARMOR_MATERIAL.Daedric + 1), BOOTS_TEMPLATE), null, 'past the sets');
  assert.equal(armourSetOf(null, BOOTS_TEMPLATE), null);
  const slots = [];
  slots[EQUIP_SLOTS.Gloves] = piece(GAUNTLETS_TEMPLATE, ARMOR_MATERIAL.Elven);
  slots[EQUIP_SLOTS.Feet] = piece(BOOTS_TEMPLATE, ARMOR_MATERIAL.Orcish);
  const before = JSON.stringify(slots);
  const worn = fistArmourOf(slots);
  assert.deepEqual([worn.hand, worn.foot], ['Elven', 'Orcish']);
  assert.equal(JSON.stringify(slots), before, 'the table is only read');
  assert.equal(fistArmourKey(worn), 'Elven/Orcish');
  assert.deepEqual(fistArmourOf(undefined), { hand: null, foot: null, handMaterial: null, footMaterial: null });
});

test('FA3: a kick shows the boots\' set, a punch the gauntlets\', none dyed; nothing worn, the frames as they were', () => {
  const slots = [];
  slots[EQUIP_SLOTS.Gloves] = piece(GAUNTLETS_TEMPLATE, ARMOR_MATERIAL.Daedric);
  slots[EQUIP_SLOTS.Feet] = piece(BOOTS_TEMPLATE, ARMOR_MATERIAL.Orcish);
  const worn = fistArmourOf(slots);
  spec.records.forEach((rec, r) => {
    const look = fistRecordLook(worn, r);
    const kick = rec.part === 'boot';
    assert.equal(KICK_RECORDS.includes(r), kick, `record ${r}: a kick is the spec's boot`);
    assert.deepEqual(look, { set: kick ? 'Orcish' : 'Daedric', dye: null }, `record ${r}`);
  });
  for (const material of Object.values(ARMOR_MATERIAL)) {   // every set in its own colours
    const own = [];
    own[EQUIP_SLOTS.Gloves] = piece(GAUNTLETS_TEMPLATE, material);
    const look = fistRecordLook(fistArmourOf(own), 2);
    if (look) assert.equal(look.dye, null, `${look.set}: undyed`);
  }
  const bare = fistArmourOf([]);
  assert.ok(spec.records.every((_, r) => fistRecordLook(bare, r) === null));
});

test('FA4: a set\'s frame is a first-person frame of its own, and the forge is asked a set a record', async () => {
  assert.equal(forgeCifFile('forge/WEAPON10/WEAPON10.CIF_2-3_Chain.png').metal, 'Chain');
  assert.equal(forgeCifFile('forge/WEAPON10/WEAPON10.CIF_2-3_Leather.png').key, 'WEAPON10.CIF_2-3_Leather');
  assert.equal(forgeCifFile('forge/WEAPON10/WEAPON10.CIF_2-3_Glass.png'), null, 'a set the forge does not make');
  const shape = { recordCount: 2, getFrameCount: () => 1, getSize: () => ({ width: 2, height: 2 }) };
  const asked = [];
  const ask = async (file, r, f, metal) => { asked.push(`${r}-${f} ${metal}`); return null; };
  await forgeBitmaps('WEAPON10.CIF', shape, null, ask, (r) => (r ? 'Ebony' : null));
  assert.deepEqual(asked.sort(), ['0-0 null', '1-0 Ebony']);
});

test('FA5 (ARENA2): the fists ask each record the set it shows, and wear its picture undyed', { skip: !ARENA2 && 'ARENA2_PATH is not set' }, async () => {
  const pal = new DFPalette();
  pal.load(new Uint8Array(readFileSync(join(ARENA2, 'ART_PAL.COL'))));
  const bytes = async (name) => new Uint8Array(readFileSync(join(ARENA2, name)));
  const slots = [];
  slots[EQUIP_SLOTS.Gloves] = piece(GAUNTLETS_TEMPLATE, ARMOR_MATERIAL.Daedric);
  slots[EQUIP_SLOTS.Feet] = piece(BOOTS_TEMPLATE, ARMOR_MATERIAL.Iron);
  const worn = fistArmourOf(slots);
  const asked = new Map();
  const tone = { Iron: [96, 94, 104, 255], Daedric: [120, 34, 26, 255] };   // each set's own colour; the plain frame grey
  const picture = (r, metal) => {
    const { canvas } = spec.records[r];
    const px = tone[metal] ?? [160, 160, 160, 255];
    return { width: canvas[0], height: canvas[1], data: Uint8Array.from({ length: canvas[0] * canvas[1] * 4 }, (_, i) => px[i % 4]) };
  };
  const forgeImage = async (file, r, f, metal) => { asked.set(r, metal); return picture(r, metal); };
  const keys = [];
  const renderer = { uploadTexture: (kind, key, c32) => { keys.push([key, c32]); return key; } };
  await loadFpsWeaponArt(bytes, pal, renderer, WEAPON_TYPES.Melee, 0, null,
    { customImage: async () => null, forgeImage, look: (r) => fistRecordLook(worn, r) });
  spec.records.forEach((rec, r) => assert.equal(asked.get(r), rec.part === 'boot' ? 'Iron' : 'Daedric', `record ${r}`));
  const c32 = (r) => keys.find(([k]) => k.endsWith(`:${r}:0`))[1];
  assert.notEqual(c32(1).colors[0], c32(2).colors[0], 'a kick in iron and a punch in daedric, each in its own colours');
  for (const r of [1, 2]) {
    const want = frameToColor32(snapForgeFrame(picture(r, r === 1 ? 'Iron' : 'Daedric'), pal), pal, null);
    assert.deepEqual(c32(r).colors, want.colors, `record ${r}: its set's picture, undyed`);
  }
  assert.ok(keys.every(([k]) => /:(Daedric|Iron):\d+:\d+$/.test(k)), 'each frame keyed by the set it shows');
  asked.clear();   // bare fists carry material 0, which names Iron: with nothing worn they ask for the plain frames
  await loadFpsWeaponArt(bytes, pal, renderer, WEAPON_TYPES.Melee, 0, null,
    { customImage: async () => null, forgeImage, look: (r) => fistRecordLook(fistArmourOf([]), r) });
  assert.deepEqual([...new Set(asked.values())], [null], 'nothing worn: the frames as they were');
});
