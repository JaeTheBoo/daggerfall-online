// The quest book (src/net/realm/questBook.js): what a home keeps of the quests its character took, and what each pays.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  questBookOf, questBookSeeded, questFrameOk, takeRefused, questTaken, questGoldLeft, questGoldPaid, questPieceProved,
  questEnded, questKeyOf, questKeyParts, questWholeKey, questDiceName, guildRankHeld, questsAdopted, QUEST_SEED_BACK,
  QUEST_TAKES_MAX, QUEST_GOLD_FACTOR, QUEST_OLD, QUEST_RANK_MOST, QUEST_POWER_MOST, questKilled, questStepsDone, questSeated,
} from '../../src/net/realm/questBook.js';
import { claimsWorked, CLAIM_KINDS } from '../../src/net/realm/claimBook.js';
import { heldOf, newHeld } from '../../src/net/realm/heldClock.js';
import { OUTCOME_GOLD_MAX } from '../../src/systems/questlines/qlRewards.js';
import { MAX_POWER } from '../../src/systems/faction/factionRep.js';
import { RANK_REQ_REPUTATION } from '../../src/systems/guild/guildFactions.js';

const SEED = '00000000000000aa';
const fresh = () => questBookSeeded(null, () => SEED);
const id = (n) => n.toString(16).padStart(16, '0');

test('quest book: its numbers are the game\'s own', () => {
  assert.equal(QUEST_GOLD_FACTOR, 1, 'what the script minted: the questlines\' outcome over it is the page\'s word');
  assert.ok(OUTCOME_GOLD_MAX > QUEST_GOLD_FACTOR);
  assert.equal(QUEST_POWER_MOST, MAX_POWER);
  assert.equal(QUEST_RANK_MOST, RANK_REQ_REPUTATION.length - 1, 'the top rank');
});

test('quest book: the book keeps a seed, a number and takes, and rides the held clock', () => {
  assert.equal(questBookOf(null), null);
  assert.equal(questBookOf({ sd: 'nope', n: -1, t: [{ s: 'bad name!' }] }), null);
  const b = fresh();
  assert.deepEqual(b, { sd: SEED, n: 0 });
  assert.deepEqual(questBookSeeded({ sd: SEED, n: 7 }, () => 'ffffffffffffffff'), { sd: SEED, n: 7 }, 'a seed it has stands');
  const taken = questTaken(b, { s: 'M0B00Y16', n: 0, at: 40, gold: { _gold_: 600 }, prints: { _magic_: ['p1abc', 1] } });
  assert.deepEqual(taken, { sd: SEED, n: 1, t: [{ s: 'M0B00Y16', n: 0, at: 40, g: [['_gold_', 600, 0]], p: [['_magic_', 'p1abc', 1]] }] });
  assert.deepEqual(heldOf({ ...newHeld(), qb: taken })?.qb, taken);
  assert.equal(heldOf({ ...newHeld(), qb: { sd: 5 } })?.qb, undefined, 'a book it cannot read is left out, and the clock still reads');
  // a key and the dice's name
  assert.equal(questKeyOf('M0B00Y16', 3, '_gold_'), 'M0B00Y16|3|_gold_');
  assert.deepEqual(questKeyParts('M0B00Y16|3|_gold_'), { s: 'M0B00Y16', n: 3, sym: '_gold_' });
  assert.deepEqual(questKeyParts(`A|${QUEST_OLD}|*`), { s: 'A', n: QUEST_OLD, sym: '*' });
  for (const bad of ['', 'M0B00Y16', 'a|b|c', 'a|1', null, 7]) assert.equal(questKeyParts(bad), null, String(bad));
  assert.equal(questDiceName(SEED, 3, 'M0B00Y16', '_gold_'), `quest|${SEED}|3|M0B00Y16|_gold_`);
});

test('quest book: a quest is taken on the roll the book is at, once', () => {
  assert.equal(takeRefused(null, 'A', 0), 'seed');
  let b = { ...fresh(), n: 5 };
  assert.equal(takeRefused(b, 'A', 5), null);
  assert.equal(takeRefused(b, 'A', 5 - QUEST_SEED_BACK), null, 'a quest parsed a little before another was taken');
  assert.equal(takeRefused(b, 'A', 5 - QUEST_SEED_BACK - 1), 'stale');
  assert.equal(takeRefused(b, 'A', 6), 'stale', 'a roll the book is not at yet');
  b = questTaken(b, { s: 'A', n: 5, at: 0 });
  assert.equal(b.n, 6);
  assert.equal(takeRefused(b, 'A', 6), 'held', 'a script taken and not ended');
  assert.equal(takeRefused(b, 'B', 5), null, 'another script parsed on the same roll');
  b = questEnded(b, 'A');
  assert.deepEqual([b.t, b.dn], [undefined, ['A|5']]);
  assert.equal(takeRefused(b, 'A', 5), 'again', 'that roll of it was taken');
  assert.equal(takeRefused(b, 'A', 6), null, 'the next roll of it is a new quest');
  assert.deepEqual(questEnded(b, 'never'), b, 'ending what was not taken changes nothing');
  let full = fresh();
  for (let i = 0; i < QUEST_TAKES_MAX; i++) full = questTaken(full, { s: `Q${i}`, n: full.n, at: 0 });
  assert.equal(takeRefused(full, 'ONE_MORE', full.n), 'full');
});

test('quest book: gold is paid out of its take, as it was minted and no further', () => {
  let b = questTaken(fresh(), { s: 'A', n: 0, at: 0, gold: { _gold_: 600, _other_: 200 } });
  const key = questKeyOf('A', 0, '_gold_');
  assert.equal(questGoldLeft(b, key), 600, 'what was minted');
  assert.equal(questGoldLeft(b, questKeyOf('A', 0, '_none_')), 0);
  assert.equal(questGoldLeft(b, questKeyOf('A', 1, '_gold_')), 0, 'another roll is another quest');
  assert.equal(questGoldLeft(b, questKeyOf('B', 0, '_gold_')), 0);
  assert.equal(questGoldLeft(b, 'nonsense'), 0);
  // a settling of how the quest ended pays what is left of a reward it began to pay, never past the mint
  assert.equal(questGoldLeft(b, questKeyOf('A', 0, '*')), 0);
  b = questGoldPaid(b, key, 250);
  assert.equal(questGoldLeft(b, key), 350);
  assert.equal(questGoldLeft(b, questKeyOf('A', 0, '*')), 350);
  b = questGoldPaid(b, key, 9999);
  assert.deepEqual([questGoldLeft(b, key), questGoldLeft(b, questKeyOf('A', 0, '*')), questGoldLeft(b, questKeyOf('A', 0, '_other_'))], [0, 0, 200], 'never past what is left');
  assert.equal(b.t[0].g[0][2], 600);
  // through the gain door: the claim is cut to what is left, and the book moves by what was paid
  const held = { ...newHeld(), seconds: 100, qb: questTaken(fresh(), { s: 'A', n: 0, at: 0, gold: { _gold_: 600 } }) };
  const w = claimsWorked(held, null, [{ i: id(1), k: 'quest', key, c: 900 }, { i: id(2), k: 'quest', key, c: 700 }, { i: id(3), k: 'quest', c: 50 }, { i: id(4), k: 'quest', key: 'B|0|_gold_', c: 50 }], { level: 3 });
  assert.deepEqual(w.rs.map((r) => [r.c, r.why]), [[600, 'cap'], [0, 'cap'], [0, 'cap'], [0, 'cap']]);
  assert.deepEqual([w.c, questGoldLeft(w.held.qb, key), w.flags], [600, 0, { cap: 4 }]);
  // where the home only watches, the page's word is paid and counted, and the take still moves by what it held
  const log = claimsWorked(held, null, [{ i: id(1), k: 'quest', key, c: 5000 }], { level: 3, log: true });
  assert.deepEqual([log.c, questGoldLeft(log.held.qb, key), log.flags], [5000, 0, { 'log-cap': 1 }]);
  assert.equal(CLAIM_KINDS.quest.cap(1, {}), 0, 'a quest\'s gold with no take pays nothing');
  assert.equal('questbig' in CLAIM_KINDS, false);
});

test('quest book: a quest pays the moment the server holds its steps: the kill, the questor\'s seat, the place, the piece', () => {
  const key = questKeyOf('A', 0, '_gold_');
  const HALL = 'interior:m4326545.132107';
  const steps = { _gold_: [['k16', 'q']], _magic_: [['k16']] };
  const giant = questTaken(fresh(), { s: 'A', n: 0, at: 10, gold: { _gold_: 400 }, steps, room: HALL });
  assert.deepEqual([giant.t[0].fo, giant.t[0].tr, giant.t[0].st], [[16], HALL, steps], 'the kinds its steps name, its seat');
  const claim = [{ i: id(1), k: 'quest', key, c: 400 }];
  const paid = (/** @type {any} */ qb, /** @type {string[]} */ rooms) => claimsWorked({ ...newHeld(), seconds: 99_999, qb }, null, claim, { level: 3, rooms });
  // no giant slain: however long it stands, the claim is kept on its take, and nothing of it is spent
  const before = paid(giant, [HALL]);
  assert.deepEqual([before.c, before.rs, before.flags], [0, [{ i: id(1), c: 0, why: 'kept' }], { 'quest-steps': 1 }]);
  assert.deepEqual(before.held.qb.t[0].kc, [[id(1), '_gold_', 400]]);
  assert.equal(questGoldLeft(before.held.qb, key), 400);
  // the giant slain, the gold is the questor's to pay: away from the hall it waits, back in it it is paid at once
  const slain = questKilled(giant, 16);
  assert.deepEqual(slain?.t?.[0].kt, [16]);
  assert.equal(paid(slain, ['dungeon:m187853213']).c, 0);
  assert.equal(paid(slain, [HALL]).c, 400);
  assert.equal(questStepsDone(slain?.t?.[0] ?? null, '_magic_', []), true, 'the giant\'s piece is the kill\'s');
  // a kill of another kind is no step of it; one of its kind is one take's
  assert.equal(questKilled(giant, 3)?.t?.[0].kt, undefined);
  const both = questTaken(giant, { s: 'B', n: 1, at: 20, steps: { _gold_: [['k16']] } });
  assert.deepEqual(questKilled(both, 16)?.t?.map((t) => t.kt), [[16], undefined], 'two takes open, one giant is one take\'s');
  // a place and a piece: a dungeon sat in since the take, another building than the questor's, the piece packed
  const errand = questTaken(fresh(), { s: 'C', n: 0, at: 10, gold: { _gold_: 50 }, prints: { _letter_: ['p', 1] }, steps: { _gold_: [['d', 'i:_letter_'], ['b']] }, room: HALL });
  const done = (/** @type {any} */ b) => questStepsDone(b?.t?.[0] ?? null, '_gold_', []);
  assert.equal(done(errand), false);
  assert.equal(done(questSeated(errand, HALL)), false, 'the questor\'s own hall is no other building');
  assert.equal(done(questSeated(errand, 'interior:m4326545.66833')), true);
  const delved = questSeated(errand, 'dungeon:m187853213');
  assert.equal(done(delved), false, 'the letter is not packed yet');
  assert.equal(done(questPieceProved(delved, questKeyOf('C', 0, '_letter_'), 'p').book), true);
  // a script whose steps were not read pays once a foe it names is slain, or at once where it names none
  const plain = questTaken(fresh(), { s: 'D', n: 0, at: 0, foes: [16] });
  assert.equal(questStepsDone(plain.t?.[0] ?? null, '_gold_', []), false);
  assert.equal(questStepsDone(questKilled(plain, 16)?.t?.[0] ?? null, '_gold_', []), true);
  assert.equal(questStepsDone(questTaken(fresh(), { s: 'E', n: 0, at: 0 }).t?.[0] ?? null, '_gold_', []), true);
  // where the home only watches the gold is paid and the steps counted; a quest from before the book stands
  const log = claimsWorked({ ...newHeld(), seconds: 11, qb: giant }, null, claim, { level: 3, log: true, rooms: [] });
  assert.deepEqual([log.c, log.flags], [400, { 'log-quest-steps': 1 }]);
  assert.equal(questStepsDone({ s: 'F', n: QUEST_OLD, at: 0, fo: [16] }, '_gold_', []), true);
  assert.equal(questStepsDone(null, '_gold_', []), true);
  // steps out of their shape are none the book keeps
  assert.equal(questTaken(fresh(), { s: 'G', n: 0, at: 0, steps: { _gold_: [['x9']] } }).t?.[0].st, undefined);
});

test('quest book: a piece is proved by its take, once', () => {
  let b = questTaken(fresh(), { s: 'A', n: 0, at: 0, prints: { _magic_: ['p1abc', 1], _potion_: ['p9zzz', 3] } });
  const key = questKeyOf('A', 0, '_magic_');
  assert.equal(questPieceProved(b, key, 'pOTHER').ok, false, 'not the piece the judge minted');
  assert.equal(questPieceProved(b, questKeyOf('A', 1, '_magic_'), 'p1abc').ok, false);
  const v = questPieceProved(b, key, 'p1abc');
  assert.deepEqual([v.ok, v.many], [true, 1]);
  b = v.book;
  assert.equal(questPieceProved(b, key, 'p1abc').ok, false, 'once');
  assert.deepEqual([questPieceProved(b, questKeyOf('A', 0, '_potion_'), 'p9zzz').ok, questPieceProved(b, questKeyOf('A', 0, '_potion_'), 'p9zzz').many], [true, 3]);
});

test('quest book: the frames, and the rank a page says held to the save the home holds', () => {
  assert.ok(questFrameOk({ q: 1, k: 'take', s: 'M0B00Y16', n: 0, f: 0, rp: 1000 }));
  assert.ok(questFrameOk({ q: 1, k: 'take', s: 'M0B00Y16', n: 4, f: 41, rp: 800, g: { gg: 10, rk: 9, pw: 100 } }));
  assert.ok(questFrameOk({ q: 2, k: 'end', s: 'M0B00Y16' }));
  for (const bad of [{ q: 1, k: 'take', s: 'M0B00Y16', n: -1, f: 0, rp: 0 }, { q: 1, k: 'take', s: 'x y', n: 0, f: 0, rp: 0 }, { q: 1, k: 'take', s: 'A', n: 0, f: 0, rp: 99_999 },
    { q: 1, k: 'take', s: 'A', n: 0, f: 0, rp: 0, g: { gg: 1, rk: 10, pw: 5 } }, { q: 1, k: 'take', s: 'A', n: 0, f: 0, rp: 0, g: { gg: 1, rk: 1, pw: 101 } }, { q: 1, k: 'pay', s: 'A' }, { k: 'end', s: 'A' }, null])
    assert.equal(questFrameOk(bad), false, JSON.stringify(bad));
  const save = { guildMemberships: { mortal: { 10: { guild: 'FightersGuild', rank: 3 } }, vampire: { 22: { rank: 6 } } } };
  assert.deepEqual([guildRankHeld(save, 10), guildRankHeld(save, 22), guildRankHeld(save, 11)], [3, 6, null]);
  assert.equal(guildRankHeld({ guildMemberships: { 10: { rank: 2 } } }, 10), 2, 'a book from before the two were kept apart');
  assert.equal(guildRankHeld({}, 10), null);
});

test('quest book: the quests a save holds are taken in once, as they stand', () => {
  const item = (original, it, more = {}) => ({ type: 'Item', symbol: { original }, resourceSpecific: { item: it, ...more } });
  const save = {
    quest: {
      machine: {
        quests: [
          { questName: 'A', resources: [item('_gold_', { group: 'Currency', stackCount: 480 }), item('_paid_', { group: 'Currency', stackCount: 90 }, { goldPaid: true }), item('_letter_', { group: 'UselessItems2', templateIndex: 9 })] },
          { questName: 'DONE', questTombstoned: true, resources: [item('_gold_', { group: 'Currency', stackCount: 999 })] },
        ],
      },
    },
  };
  const b = questsAdopted({ ...fresh(), n: 4 }, save, (it) => `p${it.templateIndex}`, 77);
  assert.deepEqual(b, { sd: SEED, n: 4, ad: 1, t: [{ s: 'A', n: QUEST_OLD, at: 77, g: [['_gold_', 480, 0]], p: [['_letter_', 'p9', 1]] }] });
  assert.equal(questGoldLeft(b, questKeyOf('A', QUEST_OLD, '_gold_')), 480);
  assert.deepEqual(questsAdopted(b, { quest: { machine: { quests: [{ questName: 'B', resources: [] }] } } }, () => 'x', 0), b, 'once');
  assert.deepEqual(questsAdopted(fresh(), {}, () => 'x', 0), { sd: SEED, n: 0, ad: 1 });
  // the key of a quest's gold as a whole, off any of its items
  const quest = { resources: new Map([['a', {}], ['b', { daggerfallUnityItem: { questKey: 'A|3|_letter_' } }]]) };
  assert.equal(questWholeKey(quest), 'A|3|*');
  assert.equal(questWholeKey({ resources: new Map() }), null);
  assert.equal(questWholeKey(null), null);
});
