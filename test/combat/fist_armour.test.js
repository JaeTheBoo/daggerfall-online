// The fists' and the kicks' armour in first person: tools/sprite-forge/fparmour.py renders WEAPON10.CIF's frames once
// an armour set, each set's gauntlets over the punching arm and its boots over the kicking leg, and the fists wear the
// set of what is worn (src/combat/fistArmour.js) - a punch the gauntlets', a kick the boots' - dyed as the piece is.
//
//   - the folder: each set has a frame for each of the file's frames, at its size, edges hard; a plate set's plate and
//     its boots grey (the metal the dye recolours), elven's gold, dwarven's bronze and daedric's black their own and
//     never grey, each its own picture
//   - the read: the worn gauntlets' and boots' sets, by template and material, from the equip table's slots
//   - the look: a kick the boots' set and dye, a punch the gauntlets', nothing worn the frames as they were
//   - the studio: a set's frame is a first-person frame of its own; the forge's frames are asked a set a record
//   - (ARENA2) the loader asks each record the set it shows and dyes it by that piece's metal
//   - the guilds' sets (tools/sprite-forge/armour.py GUILDS): a frame for each of the file's frames, in their own
//     colours, never grey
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
import { WEAPON_TYPES, loadFpsWeaponArt } from '../../src/combat/fpsWeapon.js';
import { DFPalette } from '../../src/formats/dfPalette.js';
import { EQUIP_SLOTS } from '../../src/systems/equip.js';
import { ARMOR_MATERIAL } from '../../src/systems/armorMaterials.js';
import { armorDyeColor } from '../../src/systems/item/itemDye.js';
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
// the sets the forge draws in their own colours, never grey, so no dye touches them, by their hue: elven's gold,
// dwarven's bronze and daedric's black warm, adamantium's steel blue (tools/sprite-forge/armour.py ELVEN_GOLD,
// DWARVEN_BRONZE, DAEDRIC_BLACK, ADAMANTIUM_STEEL)
const OWN_COLOURS = { Elven: 'warm', Dwarven: 'warm', Daedric: 'warm', Adamantium: 'cool' };
const frames = spec.records.flatMap((rec, r) => Array.from({ length: rec.frames }, (_, f) => ({ r, f, rec })));
const png = (name) => readPng(readFileSync(join(folder, `${name}.png`)));
const grey = (d, i) => d[i] === d[i + 1] && d[i + 1] === d[i + 2];
const piece = (templateIndex, material) => ({ templateIndex, material });

test('FA1: each armour set has its own frame for each of the fists\' frames, at its size, hard-edged; plate is grey, but elven\'s, dwarven\'s, adamantium\'s and daedric\'s own colours', () => {
  const names = new Set(readdirSync(folder));
  for (const set of SETS) {
    let differs = 0, plateGrey = 0, bootGrey = 0, drawn = 0, warm = 0, cool = 0;
    for (const { r, f, rec } of frames) {
      const at = `${spec.archive}_${r}-${f}_${set}`;
      assert.ok(names.has(`${at}.png`), `${at} is in the folder`);
      const p = png(at), shared = png(`${spec.archive}_${r}-${f}`);
      assert.deepEqual([p.width, p.height], spec.grown ? rec.drawn.slice(2) : rec.canvas, at);   // grown round its box (fpgrow.py)
      let opaque = 0;
      for (let i = 0; i < p.data.length; i += 4) {
        assert.ok(p.data[i + 3] === 0 || p.data[i + 3] === 255, `${at}: alpha ${p.data[i + 3]}`);
        if (!p.data[i + 3]) continue;
        opaque++;
        if (p.data[i] > p.data[i + 2]) warm++;
        if (p.data[i + 2] > p.data[i]) cool++;
        if (grey(p.data, i)) (rec.part === 'boot' ? bootGrey++ : plateGrey++);
      }
      assert.ok(opaque > 40, `${at} draws`);
      drawn += opaque;
      if (p.data.some((v, i) => v !== shared.data[i])) differs++;
    }
    assert.ok(differs > frames.length / 2, `${set}: its frames are its own (${differs} of ${frames.length} differ)`);
    if (OWN_COLOURS[set]) {
      assert.equal(plateGrey + bootGrey, 0, `${set}: in its own colours, never grey, so no dye touches it`);
      const hued = OWN_COLOURS[set] === 'warm' ? warm : cool;
      assert.ok(hued > 0.95 * drawn, `${set}: ${OWN_COLOURS[set]}, its trim and its cloth too (${hued} of ${drawn})`);
    } else if (PLATE.includes(set)) {
      assert.ok(plateGrey > 1000, `${set}: its gauntlets' plate is grey, the metal the dye recolours (${plateGrey})`);
      assert.ok(bootGrey > 1000, `${set}: its boots' plate is grey too (${bootGrey})`);
    }
  }
});

// the guilds' own sets, outfits rather than metals: drawn in their own colours, so no dye touches them
const GUILD_SETS = ['Thieves', 'Brotherhood', 'Mages', 'Fighters', 'Knights'];

test('FA6: each guild\'s set has its own frame for each of the fists\' frames, at its size, hard-edged, never grey', () => {
  const names = new Set(readdirSync(folder));
  for (const set of GUILD_SETS) {
    let greys = 0, differs = 0;
    for (const { r, f, rec } of frames) {
      const at = `${spec.archive}_${r}-${f}_${set}`;
      assert.ok(names.has(`${at}.png`), `${at} is in the folder`);
      const p = png(at), shared = png(`${spec.archive}_${r}-${f}`);
      assert.deepEqual([p.width, p.height], spec.grown ? rec.drawn.slice(2) : rec.canvas, at);   // grown round its box (fpgrow.py)
      let opaque = 0;
      for (let i = 0; i < p.data.length; i += 4) {
        assert.ok(p.data[i + 3] === 0 || p.data[i + 3] === 255, `${at}: alpha ${p.data[i + 3]}`);
        if (!p.data[i + 3]) continue;
        opaque++;
        if (grey(p.data, i)) greys++;
      }
      assert.ok(opaque > 40, `${at} draws`);
      if (p.data.some((v, i) => v !== shared.data[i])) differs++;
    }
    assert.equal(greys, 0, `${set}: in its own colours, never grey, so no dye touches it`);
    assert.ok(differs > frames.length / 2, `${set}: its frames are its own (${differs} of ${frames.length} differ)`);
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

test('FA7: a guild\'s gauntlets and boots wear the guild\'s own set in first person, undyed, as third person draws them', () => {
  for (const guild of GUILD_SETS) {
    assert.equal(armourSetOf({ ...piece(GAUNTLETS_TEMPLATE, ARMOR_MATERIAL.Steel), set: guild }, GAUNTLETS_TEMPLATE), guild);
    assert.equal(armourSetOf({ ...piece(BOOTS_TEMPLATE, ARMOR_MATERIAL.Iron), set: guild.toLowerCase() }, BOOTS_TEMPLATE), guild, 'its name in any case');
  }
  assert.equal(armourSetOf({ ...piece(GAUNTLETS_TEMPLATE, ARMOR_MATERIAL.Elven), set: 'nobody' }, GAUNTLETS_TEMPLATE), 'Elven', 'no guild: its metal');
  const slots = [];
  slots[EQUIP_SLOTS.Gloves] = { ...piece(GAUNTLETS_TEMPLATE, ARMOR_MATERIAL.Steel), set: 'Knights' };
  assert.deepEqual(fistRecordLook(fistArmourOf(slots), 0), { set: 'Knights', dye: null }, 'its own colours');
  const drawn = readdirSync(join(root, 'public', 'art', 'studio', 'forge', 'WEAPON04', 'layers'));
  for (const guild of GUILD_SETS) assert.ok(drawn.some((f) => f.endsWith(`_hand_${guild}.png`)), `${guild}: its hands drawn`);
});

test('FA3: a kick shows the boots\' set and dye, a punch the gauntlets\'; nothing worn, the frames as they were', () => {
  const slots = [];
  slots[EQUIP_SLOTS.Gloves] = piece(GAUNTLETS_TEMPLATE, ARMOR_MATERIAL.Daedric);
  slots[EQUIP_SLOTS.Feet] = piece(BOOTS_TEMPLATE, ARMOR_MATERIAL.Orcish);
  const worn = fistArmourOf(slots);
  spec.records.forEach((rec, r) => {
    const look = fistRecordLook(worn, r);
    const kick = rec.part === 'boot';
    assert.equal(KICK_RECORDS.includes(r), kick, `record ${r}: a kick is the spec's boot`);
    assert.deepEqual(look, kick ? { set: 'Orcish', dye: armorDyeColor(ARMOR_MATERIAL.Orcish) }
      : { set: 'Daedric', dye: armorDyeColor(ARMOR_MATERIAL.Daedric) }, `record ${r}`);
  });
  for (const material of [ARMOR_MATERIAL.Leather, ARMOR_MATERIAL.Chain, ARMOR_MATERIAL.Steel]) {   // their own colours
    const own = [];
    own[EQUIP_SLOTS.Gloves] = piece(GAUNTLETS_TEMPLATE, material);
    assert.equal(fistRecordLook(fistArmourOf(own), 2).dye, null, `${material}: undyed`);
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

test('FA5 (ARENA2): the fists ask each record the set it shows, and dye it by that piece\'s metal', { skip: !ARENA2 && 'ARENA2_PATH is not set' }, async () => {
  const pal = new DFPalette();
  pal.load(new Uint8Array(readFileSync(join(ARENA2, 'ART_PAL.COL'))));
  const bytes = async (name) => new Uint8Array(readFileSync(join(ARENA2, name)));
  const slots = [];
  slots[EQUIP_SLOTS.Gloves] = piece(GAUNTLETS_TEMPLATE, ARMOR_MATERIAL.Daedric);
  slots[EQUIP_SLOTS.Feet] = piece(BOOTS_TEMPLATE, ARMOR_MATERIAL.Iron);
  const worn = fistArmourOf(slots);
  const asked = new Map(), lefts = new Map();   // the right hand's frame each record asks, and the left hand's
  const forgeImage = async (file, r, f, metal) => {
    if (String(metal ?? '').endsWith('Left')) lefts.set(r, [...new Set([...(lefts.get(r) ?? []), metal])]);
    else asked.set(r, metal);
    const { canvas } = spec.records[r];
    return { width: canvas[0], height: canvas[1], data: Uint8Array.from({ length: canvas[0] * canvas[1] * 4 }, () => 160) };
  };
  const keys = [];
  const renderer = { uploadTexture: (kind, key, c32) => { keys.push([key, c32]); return key; } };
  await loadFpsWeaponArt(bytes, pal, renderer, WEAPON_TYPES.Melee, 0, null,
    { customImage: async () => null, forgeImage, look: (r) => fistRecordLook(worn, r) });
  spec.records.forEach((rec, r) => assert.equal(asked.get(r), rec.part === 'boot' ? 'Iron' : 'Daedric', `record ${r}`));
  spec.records.forEach((rec, r) => assert.deepEqual(lefts.get(r), [rec.part === 'boot' ? 'IronLeft' : 'DaedricLeft', 'Left'],
    `record ${r}: the left hand's frame of its set, the shared one behind it`));
  const colour = (r) => keys.find(([k]) => k.endsWith(`:${r}:0`))[1].colors[0];
  assert.notEqual(colour(1), colour(2), 'a kick in iron and a punch in daedric are dyed apart');
  assert.ok(keys.every(([k]) => /:(Daedric|Iron):\d+:\d+(:left)?$/.test(k)), 'each frame keyed by the set it shows');
  assert.ok(keys.some(([k]) => k.endsWith(':left')), 'the left hand\'s frames baked beside them');
  asked.clear();   // bare fists carry material 0, which names Iron: with nothing worn they ask for the plain frames
  await loadFpsWeaponArt(bytes, pal, renderer, WEAPON_TYPES.Melee, 0, null,
    { customImage: async () => null, forgeImage, look: (r) => fistRecordLook(fistArmourOf([]), r) });
  assert.deepEqual([...new Set(asked.values())], [null], 'nothing worn: the frames as they were');
});
