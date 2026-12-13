// A room's container rolls by the loot rates its terms name (`rs`, lootLevelGate.js lootRatesStamp), not the reader's
// own, so pages that hold different rates still agree on its base. The terms carry the stamp through every word. The
// rates here are made up (test/lootRates.mjs).
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { rollContainerBase, lootPlace } from '../../src/scenes/roomBaseRoll.js';
import {
  validRoomTerms,
  sameRoomTerms,
  roomTermsBeat,
  roomState,
  roomWord,
  claimWord,
  mergeRoomWord,
  validRoomWord,
} from '../../src/systems/roomLoot.js';
import { lootRatesStamp, NO_RATES_STAMP, setLootRates, onUnknownLootStamp } from '../../src/systems/loot/lootLevelGate.js';
import { STAND_IN_LOOT_RATES, clearLootRates } from '../lootRates.mjs';

test.afterEach(() => {
  clearLootRates();
  onUnknownLootStamp(null);
});

const DESECRATED_TEMPLE = 4;
const place = lootPlace({ location: { regionIndex: 17, mapTableData: { dungeonType: DESECRATED_TEMPLE } } });
const PILES = 200;
/** Each pile's base signature under `terms`. */
const signatures = (terms) =>
  Array.from({ length: PILES }, (_, i) => rollContainerBase(place, { pile: { stopKey: null } }, `room|loot:${i}`, terms).h);

test("a base rolls by the rates its terms name: alike whatever the reader has installed, unlike a mint with none (mutants: the terms' rates unread)", () => {
  setLootRates(STAND_IN_LOOT_RATES);
  const terms = { g: 1, lv: 1, n: 1, tm: 1, rs: lootRatesStamp(STAND_IN_LOOT_RATES) };
  const gated = signatures(terms);
  clearLootRates();
  assert.deepEqual(signatures(terms), gated, 'a reader with no rates installed rolls the stamp it held');
  const ungated = signatures({ ...terms, rs: NO_RATES_STAMP });
  assert.notDeepEqual(ungated, gated, 'the rates change the base');
  setLootRates(STAND_IN_LOOT_RATES);
  assert.deepEqual(signatures({ ...terms, rs: NO_RATES_STAMP }), ungated, 'a mint with none rolls ungated on a reader with rates');
});

test('a base whose stamp this reader never held is said to the listener, so a page can read the rates again', () => {
  const heard = [];
  onUnknownLootStamp((stamp) => heard.push(stamp));
  rollContainerBase(place, { pile: { stopKey: null } }, 'room|loot:0', { g: 1, lv: 1, n: 1, tm: 1, rs: 'zzz' });
  assert.ok(heard.length >= 1 && heard.every((stamp) => stamp === 'zzz'));
});

test('the terms keep their stamp through a check, a word, a claim and a merge, and two mints that differ only by it are two (mutants: the stamp dropped from a word)', () => {
  const stamp = lootRatesStamp(STAND_IN_LOOT_RATES);
  const terms = validRoomTerms({ g: 3, lv: 4, n: 1, tm: 9, rs: stamp });
  assert.deepEqual(terms, { g: 3, lv: 4, n: 1, tm: 9, rs: stamp });
  assert.deepEqual(validRoomTerms({ g: 3, lv: 4 }), { g: 3, lv: 4, n: 1, tm: 0 }, 'an older mint says none');
  assert.equal(validRoomTerms({ g: 3, lv: 4, rs: 'NOT A STAMP' }), null);
  assert.equal(sameRoomTerms(terms, { ...terms, rs: NO_RATES_STAMP }), false);
  assert.equal(sameRoomTerms(terms, { ...terms }), true);
  const other = { ...terms, rs: NO_RATES_STAMP };
  assert.notEqual(roomTermsBeat(terms, other), roomTermsBeat(other, terms), 'one of the two mints beats the other');
  const state = roomState(terms);
  const word = roomWord('loot:1', state, 'abc', { s: [], si: [] });
  assert.equal(word.rs, stamp);
  assert.equal(validRoomWord(word)?.rs, stamp, 'a word read off the wire keeps it');
  assert.equal(claimWord('loot:1', state, 'abc', [], []).rs, stamp);
  const { state: merged } = mergeRoomWord(null, word);
  assert.equal(merged.terms.rs, stamp);
  assert.equal(roomWord('loot:1', roomState({ g: 3, lv: 4, n: 1, tm: 9 }), 'abc', { s: [], si: [] }).rs, undefined, 'none said, none sent');
});
