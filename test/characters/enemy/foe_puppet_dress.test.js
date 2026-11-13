// A peer's copy of a street foe is drawn in its owner's kit: the record's `lw` dresses its sprite as the owner's own
// foe is dressed - the same pieces, clothes and race - and dresses it again when the kit or the weapon changes. It
// holds none of the kit: a copy drops nothing.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { makeEnemyEntity } from '../../../src/characters/enemy/enemyEntity.js';
import { ENEMY_BASICS } from '../../../src/characters/enemy/enemyBasics.js';
import { equipEnemy } from '../../../src/scenes/hostCombat.js';
import { foeSpriteDress, foeWireLook, applyWireLook } from '../../../src/characters/foeBodies.js';
import { dressedLook, dressedKey } from '../../../src/systems/studioArt/forgeDressed.js';
import { forgeRaceOf } from '../../../src/systems/studioArt/forgeRaces.js';
import { RACES } from '../../../src/systems/races.js';
import { puppetEntity, puppetGear, wieldForgedWeapon, standingTexture } from '../../../src/characters/enemy/foeWeapon.js';
import { DRESSED_ARCHIVE } from '../../../src/systems/studioArt/forgeMoves.js';

const career = { strength: 50, intelligence: 50, willpower: 50, agility: 50, endurance: 50, personality: 50, speed: 50, luck: 50, hitPointsPerLevel: 8 };
const settle = async () => { for (let i = 0; i < 5; i++) await new Promise((r) => setTimeout(r, 0)); };
let seed = 11;
const rolls = () => ((seed = (seed * 1103515245 + 12345) >>> 0) / 4294967296);
/** The owner's foe and a peer's copy of it, stood off the owner's record. */
function pair(mt) {
  const own = { entity: makeEnemyEntity(mt, ENEMY_BASICS[mt], career, 14, rolls), mobileType: mt, seq: 3, ai: { feet: [4, 0, 9] } };
  equipEnemy(own.entity, mt, 14, rolls);
  const entity = makeEnemyEntity(mt, ENEMY_BASICS[mt], career, 14, rolls);
  puppetEntity(entity);
  const copy = { entity, mobileType: mt, seq: 3, _mwWire: 'kit', batch: { archive: ENEMY_BASICS[mt].maleTexture } };
  const lk = foeWireLook(own);
  const w = own.entity.weapon ? [own.entity.weapon.templateIndex, own.entity.weapon.material | 0] : null;
  return { own, copy, record: { ls: lk.seed, ...lk.kit, w } };
}
const lookOf = (/** @type {number} */ mt, /** @type {any} */ dress) => {
  const base = ENEMY_BASICS[mt].maleTexture;
  return dress && dressedLook(base, dress.slots, { race: forgeRaceOf(RACES[/** @type {keyof typeof RACES} */ (dress.race)]), face: dress.faceIndex });
};

test('PD1: a copy\'s sprite is dressed off its owner\'s kit as its owner\'s own is - the same pieces, clothes, race and face - and the copy holds none of it', () => {
  for (const mt of [144, 145, 141, 128]) {
    const { own, copy, record } = pair(mt);
    applyWireLook(copy, record);
    const mine = foeSpriteDress(own.entity, 'male'), theirs = foeSpriteDress(copy.entity, 'male', copy._mwWornWire);
    assert.equal(theirs?.race, mine?.race, `${mt}: the same race`);
    assert.equal(theirs?.faceIndex, mine?.faceIndex, `${mt}: the same face, so the same hair`);
    const a = lookOf(mt, mine), b = lookOf(mt, theirs);
    assert.ok(a && b, `${mt}: a look`);
    assert.equal(dressedKey(b), dressedKey(a), `${mt}: the same look`);
    assert.notEqual(dressedKey(lookOf(mt, foeSpriteDress(copy.entity, 'male'))), dressedKey(a), `${mt}: its own empty table is another look`);
    assert.deepEqual(copy.entity.items, [], 'it carries no loot');
  }
});

test('PD2: a copy is dressed when its owner\'s kit comes, again when the kit or the weapon changes, never twice for one; never at its stand', async () => {
  const { copy, record } = pair(144);
  /** @type {any[][]} */
  const dressed = [];
  const getTexture = async () => ({});
  const dress = (/** @type {number} */ base, /** @type {any} */ e, /** @type {any} */ worn) => { dressed.push(worn); return DRESSED_ARCHIVE + 2 * dressed.length; };
  const base = copy.batch.archive;
  assert.equal(wieldForgedWeapon(copy.batch, copy.entity, getTexture, () => true, () => DRESSED_ARCHIVE), copy.batch);
  await settle();
  assert.equal(copy.batch.archive, base, 'no kit yet: its class look');
  assert.equal(await standingTexture(base, copy.entity, async (a) => ({ a }), () => true, () => { throw new Error('dressed at its stand'); }).then((t) => t.a), base);
  puppetGear(copy, {}, getTexture, { composes: () => true, dress });
  assert.equal(dressed.length, 0, 'no kit on the record: nothing dressed');
  applyWireLook(copy, record);
  puppetGear(copy, record, getTexture, { composes: () => true, dress });
  await settle();
  assert.equal(dressed.length, 1);
  assert.equal(dressed[0], copy._mwWornWire, 'dressed in the owner\'s kit');
  assert.equal(copy.batch.archive, DRESSED_ARCHIVE + 2, 'drawn from it once loaded');
  puppetGear(copy, record, getTexture, { composes: () => true, dress });
  assert.equal(dressed.length, 1, 'the same kit: dressed once');
  puppetGear(copy, { ...record, w: [113, 7] }, getTexture, { composes: () => true, dress });
  await settle();
  assert.equal(dressed.length, 2, 'a new weapon');
  assert.equal(copy.entity.weapon.templateIndex, 113);
  const kit = record.lw.map((/** @type {number[]} */ p) => [...p]);
  kit[0][3] = (kit[0][3] + 1) % 10;
  applyWireLook(copy, { ...record, lw: kit });
  puppetGear(copy, { ...record, lw: kit, w: [113, 7] }, getTexture, { composes: () => true, dress });
  await settle();
  assert.equal(dressed.length, 3, 'a new kit');
  assert.equal(copy.batch.archive, DRESSED_ARCHIVE + 6);
  puppetGear(copy, { ...record, lw: kit, w: [113, 7] }, getTexture, { composes: () => true, dress: () => null });
  assert.equal(dressed.length, 3);
  assert.deepEqual(copy.entity.items, [], 'still no loot');
});

test('PD9: a copy\'s kit lands while the copy breathes or runs: its own moves\' archive is its look, and the dress is kept', async () => {
  const entity = { items: [] };
  puppetEntity(entity);
  const batch = { archive: 488 };
  const getTexture = (archive) => new Promise((done) => setTimeout(() => done({ archive }), 5));
  const dressing = { composes: () => true, dress: () => DRESSED_ARCHIVE };
  wieldForgedWeapon(batch, entity, getTexture, dressing.composes, dressing.dress);
  const foe = { batch, entity, _mwWornWire: [], _mwWornWireKey: 'kit' };
  batch.archive = 39488;   // mid-breath: the class archive's own moves
  puppetGear(foe, {}, getTexture, dressing);
  batch.archive = 488;   // it swings: the class archive again
  await new Promise((done) => setTimeout(done, 30));
  assert.equal(batch.archive, DRESSED_ARCHIVE, 'dressed in its owner\'s kit');
});
