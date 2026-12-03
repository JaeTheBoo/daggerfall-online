// A craft where the home has given the single pieces no id (`claims` off, so the home never stamps them): the judge's
// answer names only what the craft moved (net/realm/craftBook.js craftMoved). The pieces it never touched are no new
// ones, so a salvage beside more id-less singles than an answer may name is answered and laid
// (server/src/homeCrafts.js craftOnSave), and no single is laid a second time. On the page, a craft on a piece with
// no id runs there, as offline, since no act can name it (systems/item/craftAsk.js); a named piece is still asked.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { craftOnSave } from '../../server/src/homeCrafts.js';
import { craftRead, craftMoved, craftAnswerOk, CRAFT_PIECES_MOST } from '../../src/net/realm/craftBook.js';
import { stacks, countOf } from '../../src/net/realm/pieceBook.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { setPref, _resetForTests } from '../../src/systems/uiPrefs.js';
import * as LootRarity from '../../src/systems/loot/lootRarity.js';
import { welkyndShards, isWelkyndShard } from '../../src/systems/gate/gateSpoils.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { setActHome } from '../../src/systems/realmActs.js';
import { setHomeClaims } from '../../src/systems/homeClaims.js';
import { craftPresses, craftServed } from '../../src/systems/item/craftAsk.js';
import { setCraftDoor, craftDoorPresses, craftDoorServed } from '../../src/systems/item/craftDoor.js';
import { ItemMakerWindow } from '../../src/ui/item/itemMakerWindow.js';

const judgeContext = await judgeSetup({ arena2: null });
const pieceId = (/** @type {number} */ number) => number.toString(16).padStart(16, '0');
const seeded = (/** @type {number} */ seed) => () => {
  seed = (seed * 1103515245 + 12345) & 0x7fffffff;
  return (seed >>> 8) / 0x800000;
};
/** A known Magic or Rare longsword with the id `uid`. */
const graded = (/** @type {string} */ tier, /** @type {string} */ uid, seed = 1) =>
  Object.assign(LootRarity.applyRarity(createWeapon(120, 1), tier, seeded(seed)), { isIdentified: true, uid });
/** More plain daggers with no id than one craft's answer may name. */
const unnamedDaggers = () => Array.from({ length: CRAFT_PIECES_MOST + 8 }, () => createWeapon(113, 1));
const singlesWithNoId = (/** @type {any} */ save) => (save.items ?? []).filter((it) => !stacks(it) && !it.uid);
const shardsOf = (/** @type {any} */ save) => (save.items ?? []).filter(isWelkyndShard).reduce((total, it) => total + countOf(it), 0);

/** The save a character with `items` keeps, as the home holds it. */
function saveHolding(/** @type {any[]} */ items) {
  _resetForTests();
  setPref('lootRarity', true);
  const sheet = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }), { goldPieces: 100, items });
  return snapshotPlayer(sheet);
}

/** The judge's answer to act `kind` with arguments `args` on `save`, as the home asks it. */
function judged(/** @type {any} */ save, /** @type {string} */ kind, /** @type {any} */ args) {
  const body = JSON.stringify({ id: 'r0123456789abcdef0123', k: kind, a: { i: pieceId(900), r: 'c'.repeat(64), ...args }, save });
  return judgeBody(new TextEncoder().encode(body), /** @type {any} */ (judgeContext)).body;
}

test('salvage beside more id-less singles than an answer names: answered with the pieces out and the shards in, laid at the home, and no single laid twice (mutants: every id-less single counted as made)', () => {
  const save = saveHolding([...unnamedDaggers(), graded('magic', pieceId(1), 5), graded('rare', pieceId(2), 9), welkyndShards(1)]);
  const daggersBefore = singlesWithNoId(save).length;
  assert.ok(daggersBefore > CRAFT_PIECES_MOST, 'more than one answer may name');
  const answer = judged(save, 'salvage', { u: [pieceId(1), pieceId(2)] });
  assert.equal(answer.ok, true, JSON.stringify(answer).slice(0, 200));
  assert.ok(craftAnswerOk(answer.pc), 'an answer the relay believes');
  assert.deepEqual(answer.pc.x?.slice().sort(), [pieceId(1), pieceId(2)], 'the two salvaged pieces out');
  assert.equal(answer.pc.n, undefined, 'no piece made: the daggers were there before');
  const laid = craftOnSave(save, answer.pc);
  assert.ok(laid, 'the home lays it');
  assert.equal(save.items.some((it) => it.uid === pieceId(1) || it.uid === pieceId(2)), false, 'both gone from the save');
  assert.equal(shardsOf(save), 5, "one held, and a Magic's one and a Rare's three");
  assert.equal(singlesWithNoId(save).length, daggersBefore, 'every dagger once, none doubled');
});

test('craftMoved: an id-less single counts as made only past as many of its record as the lists held before (mutants: an id-less copy the craft made taken for one held)', () => {
  const dagger = createWeapon(113, 1);
  const target = { items: [structuredClone(dagger), structuredClone(dagger), graded('rare', pieceId(3), 4)] };
  const before = craftRead(target);
  target.items.splice(2, 1);
  assert.deepEqual(craftMoved(before, target), { x: [pieceId(3)] }, 'only the piece the craft took out');
  target.items.push(structuredClone(dagger));
  const moved = craftMoved(before, target);
  assert.deepEqual(moved?.x, [pieceId(3)]);
  assert.equal(moved?.n?.length, 1, 'a third dagger is one made');
});

/**
 * A character holding `items` and 100,000 gold, playing through a home whose boot told `claims`, with the craft door
 * the realm's host sets. The home's session keeps the kind of each act it is asked and refuses it.
 * @param {any[]} items @param {string | undefined} claims
 */
function playingThroughHome(items, claims) {
  _resetForTests();
  setPref('lootRarity', true);
  const me = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }), { goldPieces: 100_000, items });
  /** @type {string[]} */
  const asked = [];
  const session = {
    act: async (/** @type {string} */ kind, /** @type {any} */ _args, /** @type {any} */ settled) => {
      asked.push(kind);
      return settled({ ok: false, why: 'test' }, false);
    },
  };
  setActHome(session, me);
  setHomeClaims(session, claims);
  setCraftDoor({ served: craftServed, presses: craftPresses });
  return { me, asked };
}
const leaveHome = () => {
  setActHome(null);
  setHomeClaims(null, undefined);
  setCraftDoor(null);
};
/** A Magic longsword found since the last save: graded, with no id yet. */
const foundMagic = (/** @type {number} */ seed) => {
  const it = graded('magic', pieceId(0), seed);
  delete it.uid;
  return it;
};
const shardsHeld = (/** @type {any} */ entity) => shardsOf({ items: entity.items });

test("claims off: a plain piece with no id is imbued on the page, and the realm is not asked; a piece with an id still is (mutants: the page's imbue never run; every piece's imbue run on the page)", async (t) => {
  t.after(leaveHome);
  const plain = createWeapon(120, 1);
  const named = graded('magic', pieceId(7), 3);
  const { me, asked } = playingThroughHome([plain, named, welkyndShards(20)], undefined);
  const presses = craftDoorPresses({ payer: () => me });
  const done = await presses.imbue(plain);
  assert.equal(done.ok, true, JSON.stringify(done));
  assert.equal(plain.rarity, 'magic', 'the plain longsword is Magic now');
  assert.equal(me.goldPieces, 100_000 - 2_500, "the Magic imbue's gold");
  assert.equal(shardsHeld(me), 18, "and its two shards, off the page's own pack");
  assert.deepEqual(asked, [], 'the realm was not asked');
  const realm = await presses.imbue(named);
  assert.equal(realm.ok, false, 'the home refused it, as this one refuses every act');
  assert.deepEqual(asked, ['imbue'], 'a piece with an id is asked of the realm');
  assert.equal(named.rarity, 'magic', 'and the page did not roll it');
});

test('claims on or log: a piece with no id waits for the id the home gives it, as before (mutants: a home that names pieces taken for one that does not)', async (t) => {
  t.after(leaveHome);
  for (const claims of ['on', 'log']) {
    const plain = createWeapon(120, 1);
    const { me, asked } = playingThroughHome([plain, welkyndShards(20)], claims);
    const done = await craftDoorPresses({ payer: () => me }).imbue(plain);
    assert.equal(done.ok, false, claims);
    assert.match(done.text, /does not hold one of those pieces/, claims);
    assert.equal(plain.rarity, undefined, `${claims}: nothing rolled on the page`);
    assert.deepEqual(asked, [], `${claims}: nor asked of the realm`);
  }
});

test('claims off: a salvage breaks the pieces with no id on the page and asks the realm for the named ones (mutants: the pieces with no id refused as gone)', async (t) => {
  t.after(leaveHome);
  const found = foundMagic(5);
  const named = graded('rare', pieceId(8), 9);
  const { me, asked } = playingThroughHome([found, named, welkyndShards(1)], undefined);
  const done = await craftDoorPresses({ payer: () => me }).salvageAll([found, named]);
  assert.equal(done.count, 1, JSON.stringify(done));
  assert.equal(done.shards, 1, "a Magic's one shard");
  assert.equal(me.items.includes(found), false, 'the found piece is broken on the page');
  assert.equal(shardsHeld(me), 2);
  assert.deepEqual(asked, ['salvage'], 'the named Rare is asked of the realm');
  assert.deepEqual(done.refused.map((/** @type {any} */ r) => [r.item, r.reason]), [[named, 'realm']], 'which refused it here');
});

test("the door per piece: under claims off a single with no id is the page's craft, a named one or a stack the realm's; the Item Maker keeps its own enchant for it (mutants: the piece not passed to the door)", (t) => {
  t.after(leaveHome);
  const plain = createWeapon(120, 1);
  const named = graded('magic', pieceId(9), 4);
  const stack = welkyndShards(3);
  playingThroughHome([plain, named, stack], undefined);
  assert.equal(craftDoorServed(), true, 'crafts go through the home');
  assert.equal(craftDoorServed(plain), false, 'but not a piece no act can name');
  assert.equal(craftDoorServed(named), true);
  assert.equal(craftDoorServed(stack), true, 'a stack is named by its key');
  const own = { payer: () => null, enchant: null };
  assert.equal(craftDoorPresses(own, plain), own, "the Item Maker's own presses for the plain piece");
  assert.equal(typeof craftDoorPresses(own, named).enchant, 'function', "and the realm's enchant for the named one");
  setHomeClaims({}, 'on');
  assert.equal(craftDoorServed(plain), true, 'a home that names pieces is asked for every one');
});

test("claims off: the Item Maker enchants a plain piece with no id on the page, as offline, and the realm is not asked (mutants: the window's piece not passed to the door)", async (t) => {
  t.after(leaveHome);
  const plain = createWeapon(120, 1);
  const { me, asked } = playingThroughHome([plain], undefined);
  const icons = { getTexture: async () => ({ recordCount: 0 }), uploadRecord: () => {}, textures: new Map() };
  const maker = new ItemMakerWindow({ packItems: () => me.items, player: me, entity: me, icons });
  maker._selectItem(plain);
  maker.selectingPowers = true;
  maker._pickPrimary('FeatherWeight');
  maker.selectingPowers = false;
  maker._pickSecondary('BadReactionsFrom', 1);
  maker._enchant();
  assert.ok((plain.enchantments ?? []).length >= 2, 'the rows laid at once, on the page');
  assert.ok(me.goldPieces < 100_000, 'and paid from the page\'s purse');
  assert.deepEqual(asked, [], 'the realm was not asked');
  assert.equal(maker.selected, null, 'the window clears as its own enchant does');
});
