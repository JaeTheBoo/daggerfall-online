// The forge's weapons and armour on the paper doll: every weapon template's doll records in both dolls (233 a woman's,
// 234 a man's) and every armour piece's records in every body (245-252) hold the forge's picture in each metal, named as
// the texture door asks by the metal's dye (a leather or chain piece by its set's name). Each is the whole piece with
// its place on the doll written in it (`oFFs`), so the doll draws it whole there and never cuts it to Daggerfall's box
// for the record. The pictures are the studio's, so they stand over a mod's and the classic's (studioArt.js).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { studioFile } from '../../../src/systems/studioArt/studioArt.js';
import { pngOffset } from '../../../src/formats/pngOffset.js';
import { DYE_COLORS, dyeToken } from '../../../src/characters/dyes.js';
import TEMPLATES from '../../../src/characters/itemTemplates.json' with { type: 'json' };
import { WEAPON_HANDS } from '../../../src/characters/equipRules.js';
import { GARMENTS_OF_TEMPLATE, garmentsOf } from '../../../src/systems/studioArt/forgeWardrobe.js';
import { isCloak, resolvePaperdollRecord } from '../../../src/characters/paperdoll/paperdollArt.js';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..', '..', '..');
const DIR = 'public/art/studio/forge/doll';
const FILES = new Set(readdirSync(join(ROOT, DIR)));
const WEAPONS = JSON.parse(readFileSync(join(ROOT, 'tools/sprite-forge/specs/doll-weapons.json'), 'utf8'));
const BODIES = JSON.parse(readFileSync(join(ROOT, 'tools/sprite-forge/specs/doll-bodies.json'), 'utf8'));
const METALS = ['Iron', 'Steel', 'Silver', 'Elven', 'Dwarven', 'Mithril', 'Adamantium', 'Ebony', 'Orcish', 'Daedric'];
/** The name the texture door asks a record by for a metal: its dye's token, or the bare name for an undyed one; a
 *  leather or chain piece by its set's (forgeDollAsk.js). `map` after it: a helm's `Mask`. */
const nameOf = (archive, record, metal, map = '') => {
  const token = metal === 'Leather' || metal === 'Chain' ? metal : metal ? dyeToken(DYE_COLORS[metal]) : '';
  return `${archive}_${record}-0${token ? `_${token}` : ''}${map ? `_${map}` : ''}.png`;
};
/** A PNG's width and height, off its header. */
const sizeOf = (file) => {
  const b = readFileSync(join(ROOT, DIR, file));
  return [b.readUInt32BE(16), b.readUInt32BE(20)];
};
/** Where a picture is drawn on the doll: its place and size, in the doll's own pixels, or null with no place. */
const rectOf = (file) => {
  const at = pngOffset(new Uint8Array(readFileSync(join(ROOT, DIR, file))));
  return at && [at.x, at.y, ...sizeOf(file)];
};
/** The doll's own frame (paperDoll.js PAPERDOLL_W x PAPERDOLL_H) and the reach past it a picture may stand. */
const FRAME = [110, 184], REACH = 24;
/** Whether a placed picture stands on the doll: within its frame and the reach round it, and never empty. */
const onDoll = ([x, y, w, h]) => w > 0 && h > 0 && x >= -REACH && y >= -REACH && x + w <= FRAME[0] + REACH && y + h <= FRAME[1] + REACH;

test('every weapon template\'s doll records, in both dolls and every metal, hold the forge\'s whole weapon, placed on the doll (mutants: a metal not rendered; a record\'s right hand missing; a picture with no place)', () => {
  const weapons = TEMPLATES.filter((t) => t.index >= 113 && t.index <= 130);
  assert.equal(weapons.length, 18);
  for (const t of weapons) {
    const records = [t.playerTextureRecord, ...(WEAPON_HANDS[t.index] === 'Either' ? [t.playerTextureRecord + 1] : [])];
    for (const archive of ['233', '234'])
      for (const record of records) {
        const fit = WEAPONS[archive]?.[record];
        assert.ok(fit, `${t.name}: ${archive}_${record} is fitted`);
        assert.equal(fit.template, t.index, `${archive}_${record} is the ${t.name}'s`);
        for (const metal of METALS) {
          const file = nameOf(archive, record, metal);
          assert.ok(FILES.has(file), `${t.name} in ${metal}: ${file}`);
          const rect = rectOf(file);
          assert.ok(rect && onDoll(rect), `${file}: placed on the doll (${rect})`);
        }
      }
  }
});

/** Each armour piece's records by material family: leather's, the plate metals', chain's (dollarmour.py RECORDS). */
const PIECES = {
  boots: [[0], [1, 2], [1, 2]], cuirass: [[3], [4, 5, 6], [7]], gauntlets: [[8], [9], [9]],
  greaves: [[10, 11], [12, 13, 14, 15], [16]], pauldronL: [[17], [18, 19, 20], [21]], pauldronR: [[22], [23, 24, 25], [26]],
  helm: [[27, 28, 29, 30, 31, 32], [27, 28, 29, 30, 31, 32], [27, 28, 29, 30, 31, 32]], shield: [[], [33, 34, 35, 36], []],
};

test('every armour piece\'s doll records in every body hold the forge\'s whole piece, placed on the doll: the plate metals each by its dye (Silver the bare name), Leather and Chain by their sets\' names, and every helm its hair\'s mask at its own size and place (mutants: a body not rendered; a metal\'s cuirass missing; a leather record left classic; chain\'s gauntlets left to Silver\'s; a helm with no mask; a mask cut to another box)', () => {
  const archives = Object.keys(BODIES.boxes ?? {});
  assert.deepEqual(archives.sort(), ['245', '246', '247', '248', '249', '250', '251', '252']);
  for (const archive of archives) {
    for (const [piece, [leather, plate, chain]] of Object.entries(PIECES)) {
      const want = [...leather.map((r) => [r, 'Leather']), ...chain.map((r) => [r, 'Chain']), ...plate.flatMap((r) => METALS.map((m) => [r, m]))];
      for (const [record, metal] of want) {
        const file = nameOf(archive, record, metal);
        assert.ok(FILES.has(file), `${piece} ${metal}: ${file}`);
        const rect = rectOf(file);
        assert.ok(rect && onDoll(rect), `${file}: placed on the doll (${rect})`);
        if (piece !== 'helm') continue;
        const mask = nameOf(archive, record, metal, 'Mask');
        assert.ok(FILES.has(mask), `${piece} ${metal}: ${mask}`);
        assert.deepEqual(rectOf(mask), rect, `${mask}: its helm's size and place`);
      }
    }
  }
});

test('every clothing template\'s doll records in every body hold the forge\'s garments for that variant, placed on the doll, by the bare name the studio dyes for every dye; a cloak\'s inside too; a mask beside each record whose hood is up, at its size and place, and none past them (mutants: a body not rendered; a variant left classic; a cloak\'s inside missing; a hood with no mask; a mask on a bare head)', () => {
  let records = 0;
  for (const [index, lists] of Object.entries(GARMENTS_OF_TEMPLATE)) {
    const t = TEMPLATES.find((row) => row.index === Number(index));
    assert.ok(t && [235, 239].includes(t.playerTextureArchive), `${index}: a clothing template`);
    const variants = Math.max(1, t.variants);
    for (let morph = 0; morph < 4; morph++) {
      const archive = t.playerTextureArchive + morph;
      const want = Array.from({ length: variants }, (_, variant) => [resolvePaperdollRecord(t, variant), garmentsOf({ templateIndex: t.index, variant })]);
      if (isCloak(t)) want.push([t.playerTextureRecord, null]);   // its inside, drawn behind the body
      for (const [record, garments] of want) {
        const file = nameOf(archive, record, '');
        assert.ok(FILES.has(file), `${t.name} (${index}) record ${record}: ${file}`);
        const rect = rectOf(file);
        assert.ok(rect && onDoll(rect), `${file}: placed on the doll (${rect})`);
        const mask = nameOf(archive, record, '', 'Mask');
        const hood = !!garments?.some((g) => g.includes('hooded'));
        assert.equal(FILES.has(mask), hood, `${file}: ${hood ? 'its hood\'s mask' : 'no mask, its head bare'}`);
        if (hood) assert.deepEqual(rectOf(mask), rect, `${mask}: its picture's size and place`);
        records++;
      }
    }
  }
  assert.equal(records, 808, 'every clothing record of every body');
});

test('every doll picture is one the studio wears: a forge render keyed by its archive, record and dye, nothing else in the folder', () => {
  for (const file of FILES) {
    const e = studioFile(`forge/doll/${file}`);
    assert.ok(e, `${file} is a picture the studio reads`);
    assert.ok([233, 234, 235, 236, 237, 238, 239, 240, 241, 242, 245, 246, 247, 248, 249, 250, 251, 252].includes(e.archive), `${file}: a doll archive`);
    assert.equal(e.frame, 0);
  }
});

test('each fitted body stands on its doll: its outline covers most of the doll\'s (the fit\'s overlap)', () => {
  for (const g of ['male', 'female'])
    for (let m = 0; m < 4; m++) {
      const f = BODIES[`${g}:${m}`];
      assert.ok(f, `${g}:${m} is fitted`);
      assert.ok(f.iou >= 0.75, `${g}:${m} covers its doll (${f.iou})`);
    }
});
