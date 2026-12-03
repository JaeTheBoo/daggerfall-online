// A craft where the home has given the single pieces no id (`claims` off, so the home never stamps them): the judge's
// answer names only what the craft moved (net/realm/craftBook.js craftMoved). The pieces it never touched are no new
// ones, so a salvage beside more id-less singles than an answer may name is answered and laid
// (server/src/homeCrafts.js craftOnSave), and no single is laid a second time.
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
