// Refining as the account service decides it (server-account/src/gemRefine.js): an Unknown Gem opened into one of the
// seventy-six special gems, the Essence a clean opening gives back, and three special gems for one Unknown Gem. The
// goods, the rank, the record in and the record out, the experience, the walls of the Essence, the switch and the word
// the home takes the gem by. Driven through the real Worker over node:sqlite with every migration applied.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { T0 } from '../accountDb.mjs';
import { CHIP_TOOL_NAMES, chipStone, chipStrike } from '../../src/net/chipStone.js';
import { cleanBlows, slipOn } from '../chipPlay.mjs';
import { freshRecord, keepGemRows, specialGem, unknownGem } from '../gemRecords.mjs';
import { drawing, freshRid, standJeweler } from '../jewelStand.mjs';
import { layRecord, realmAt, realmJoinAt, recordOf, seatRealm } from '../realmSeat.mjs';
import { xpForRank } from '../../src/net/professionLaw.js';
import { UNKNOWN_GEM_TYPES } from '../../src/net/gemVeins.js';
import { REFINE_GOODS, REFINE_XP, SPECIAL_GEMS, specialGemAt, specialGemsOfType } from '../../src/net/specialGemLaw.js';
import { madeClaimsValid, verifyMadeWord } from '../../src/net/realm/madeGrant.js';
import { mintSpecialGem, mintUnknownGem } from '../../src/systems/gems.js';

const NOW = T0;
const realNow = Date.now;
Date.now = () => NOW * 1000;
test.after(() => {
  Date.now = realNow;
});

/** A draw for a unit of the service's dice. */
const drawFor = (unit) => Math.floor(unit * 2 ** 32);
/** The dice of a stone these tests can always open clean: the record's key, the first gem of its type, and the stone's seed. */
const EASY_STONE = Object.freeze([0, 0, 77]);

/** A jeweler at `rank` with the goods of `times` openings in the Stores. */
async function jewelerFor({ rank = 25, times = 1, origin = 'own', spec100 = null, parts = {}, ...env } = {}) {
  const s = await standJeweler({ now: () => NOW, ...env });
  for (const [part, value] of Object.entries(parts)) s.setPart(part, value);
  const mac = await s.seated('Mac');
  s.setXp(mac, xpForRank(rank), { spec100 });
  for (const { key, n } of REFINE_GOODS) s.give(mac, key, origin, n * times);
  /** Gems in the pack of `who`, each with the service's record of it. */
  const hold = (who, items) => {
    keepGemRows(s.raw, items);
    const save = recordOf(s.env, who.character);
    layRecord(s.env, who.character, { ...save, items: [...save.items, ...items.map(({ item }) => item)] });
    return items.map(({ item }) => item.provenance);
  };
  const record = (id) => s.raw.prepare('SELECT * FROM gem_records WHERE id = ?').get(id);
  const ask = (who, path, body) => s.call(path, { character: who.character, rid: freshRid(), ...body }, who.secret);
  return {
    s,
    mac,
    hold,
    record,
    pack: (who) => recordOf(s.env, who.character).items.map((item) => item.provenance ?? null),
    open: (who, gem, more = {}) => ask(who, '/v1/prof/refine', { gem, realm: realmAt(s.env, who.character), ...more }),
    clean: (who, rid, blows) => ask(who, '/v1/prof/refine-clean', { rid, blows }),
    swap: (who, gems, type, more = {}) =>
      ask(who, '/v1/prof/gem-swap', { gems, type, realm: realmAt(s.env, who.character), ...more }),
  };
}
const rowsOf = (s) => s.raw.prepare('SELECT * FROM prof_refines ORDER BY rowid').all();

test('an Unknown Gem opened: it leaves the record, its goods the Stores, a special gem of its type comes with a record of its own, and 100 XP is paid', async () => {
  for (const type of UNKNOWN_GEM_TYPES) {
    const { s, mac, hold, record, pack, open } = await jewelerFor();
    const [gem] = hold(mac, [unknownGem(type)]);
    const wanted = specialGemsOfType(type).at(-1);
    const answer = await drawing([0, drawFor(0.9999), 77], () => open(mac, gem)); // the record's new key draws first
    assert.equal(answer.status, 200, JSON.stringify(answer.body));
    const { body } = answer;
    assert.deepEqual(
      [body.work, body.type, body.gem, body.seed, body.rank, body.isClean, body.xp],
      ['open', type, wanted.id, 77, 25, false, REFINE_XP],
    );
    assert.deepEqual(pack(mac), [], 'the home puts the new gem in');
    assert.equal(record(gem).spent_at, NOW);
    const { id, kind, type: madeType, gem: madeGem, spent_at: spentAt, player, source } = record(body.record);
    assert.deepEqual(
      [id, kind, madeType, madeGem, spentAt, player, source],
      [body.record, 'special', type, wanted.id, null, mac.id, 'open'],
    );
    for (const { key } of REFINE_GOODS) assert.deepEqual(s.stores(mac, key), [], key);
    assert.equal(s.xpOf(mac), xpForRank(25) + REFINE_XP);
    assert.ok(body.realm.seq > 0);
    const word = await verifyMadeWord(body.mw, s.identityPublic, { subtle: globalThis.crypto.subtle });
    assert.deepEqual([word.w, word.g], ['refine', [['sgem', wanted.id, body.record]]]);
  }
});

test('the dice pick by the table: each gem holds its own share of a type, and no rank or place moves it', async () => {
  for (const type of UNKNOWN_GEM_TYPES) {
    let from = 0;
    for (const gem of specialGemsOfType(type)) {
      const share = gem.chance / 100;
      assert.equal(specialGemAt(type, from + share / 2).id, gem.id, gem.id);
      from += share;
    }
    assert.ok(Math.abs(from - 1) < 1e-9, `${type} comes to a whole`);
  }
});

test('the same request asked again answers the same gem and spends nothing more', async () => {
  const { s, mac, hold, open } = await jewelerFor({ times: 2 });
  const [first, second] = hold(mac, [unknownGem('weapon'), unknownGem('weapon')]);
  const rid = freshRid();
  const one = await open(mac, first, { rid });
  const again = await open(mac, second, { rid });
  assert.deepEqual([again.body.repeat, again.body.gem, again.body.record], [true, one.body.gem, one.body.record]);
  assert.equal(again.body.mw, one.body.mw);
  assert.equal(rowsOf(s).length, 1);
  assert.deepEqual(s.stores(mac, 'metal:gold'), [['own', 2]]);
});

test('one opening gives one character one gem: another of the account that asks it again hears of no gem, nor of goods the first took out', async () => {
  const { s, mac, hold, open } = await jewelerFor();
  const [gem] = hold(mac, [unknownGem('weapon')]);
  const rid = freshRid();
  assert.equal((await open(mac, gem, { rid })).status, 200);
  const drawn = { material: 'metal:iron', qty: 100, rid: freshRid() };
  s.give(mac, drawn.material, 'own', drawn.qty);
  const taken = await s.call('/v1/stores/withdraw', { character: mac.character, ...drawn }, mac.secret);
  assert.ok(taken.body.mw, 'the goods go in the pack that asked for them');

  const other = (await seatRealm(s.env, mac.secret, 'Alty')).id;
  await realmJoinAt(s.env, mac.secret, other);
  for (const [path, body] of [
    ['/v1/prof/refine', { gem, rid }],
    ['/v1/prof/gem-swap', { gems: [gem], type: 'weapon', rid }],
  ]) {
    const answer = await s.call(path, { character: other, ...body }, mac.secret);
    assert.deepEqual([answer.status, answer.body.error, answer.body.mw], [409, 'prof-gem-gone', undefined], path);
  }
  const again = await s.call('/v1/stores/withdraw', { character: other, ...drawn }, mac.secret);
  assert.equal(again.body.mw, undefined, 'and no other pack');
});

test('a fault of the database uses nothing up and is asked again; a refusal names the gems that are used up, and no others', async () => {
  const { s, mac, hold, record, open, swap, pack } = await jewelerFor();
  const [gem] = hold(mac, [unknownGem('weapon')]);
  const { DB } = s.env;
  const [prepare, batch] = [DB.prepare.bind(DB), DB.batch.bind(DB)];
  let isDeciding = false;
  DB.prepare = (sql) => {
    isDeciding ||= sql.includes('INTO prof_refines');
    return prepare(sql);
  };
  DB.batch = async (steps) => {
    if (!isDeciding) return batch(steps);
    DB.batch = batch;
    throw new Error('the storage was reset');
  };
  const rid = freshRid();
  const failed = await open(mac, gem, { rid });
  assert.deepEqual([failed.status, failed.body.error, failed.body.gone], [500, 'server', undefined]);
  assert.deepEqual([record(gem).spent_at, pack(mac)], [null, [gem]]);
  assert.equal((await open(mac, gem, { rid })).status, 200);

  const three = hold(mac, specialGemsOfType('armour').slice(0, 3).map(specialGem));
  s.raw.prepare('UPDATE gem_records SET spent_at = 1 WHERE id = ?').run(three[1]);
  const refusal = await swap(mac, three, 'weapon');
  assert.deepEqual([refusal.status, refusal.body.error, refusal.body.gone], [409, 'prof-gem-gone', [three[1]]]);
});

test('refused with nothing spent: the switch closed, a rank too low, goods short, a gem not in the pack, one with no record yet, one already used, one that is no Unknown Gem, and no word of where the record stands', async () => {
  const closed = await jewelerFor({ parts: { unknownGems: 'off' } });
  const [shut] = closed.hold(closed.mac, [unknownGem('weapon')]);
  const refusal = await closed.open(closed.mac, shut);
  assert.deepEqual([refusal.status, refusal.body.error], [403, 'prof-refining-closed']);

  const low = await jewelerFor({ rank: 24 });
  const [early] = low.hold(low.mac, [unknownGem('weapon')]);
  assert.equal((await low.open(low.mac, early)).body.error, 'prof-rank');

  const poor = await jewelerFor({ times: 0 });
  const [dear] = poor.hold(poor.mac, [unknownGem('weapon')]);
  const short = await poor.open(poor.mac, dear);
  assert.deepEqual([short.status, short.body.error], [409, 'stores-short']);
  assert.deepEqual(poor.pack(poor.mac), [dear], 'it stays in the pack');
  assert.equal(poor.record(dear).spent_at, null);

  const { s, mac, hold, record, open, pack } = await jewelerFor();
  const [gem, used, cut] = hold(mac, [unknownGem('weapon'), unknownGem('weapon'), specialGem(SPECIAL_GEMS[0])]);
  s.raw.prepare('UPDATE gem_records SET spent_at = 1 WHERE id = ?').run(used);
  const loose = freshRecord();
  s.raw
    .prepare(
      "INSERT INTO gem_records (id, kind, type, source, player, char_id, found_at) VALUES (?, 'unknown', 'weapon', 'x', 'p', 'c', 1)",
    )
    .run(loose);
  for (const [asked, more, status, error] of [
    [used, {}, 409, 'prof-gem-gone'],
    [cut, {}, 409, 'prof-gem-gone'],
    [loose, {}, 409, 'prof-gem-gone'],
    [freshRecord(), {}, 409, 'prof-gem-new'],
    ['no-record', {}, 400, 'bad-piece'],
    [gem, { realm: null }, 400, 'realm-needed'],
  ]) {
    const answer = await open(mac, asked, more);
    assert.deepEqual([answer.status, answer.body.error], [status, error], String(asked));
  }
  assert.equal(pack(mac).length, 3);
  assert.equal(record(gem).spent_at, null);
  assert.equal(rowsOf(s).length, 0);
});

test('a gem whose record is of another type than the item in the pack is refused', async () => {
  const { mac, s, hold, open } = await jewelerFor();
  const [gem] = hold(mac, [{ ...unknownGem('weapon'), type: 'accessory' }]);
  assert.equal((await open(mac, gem)).body.error, 'prof-gem-gone');
  assert.equal(rowsOf(s).length, 0);
});

test('a clean opening gives its 50 Arcane Essence back once, as the Essence it used was: own stays own, and Essence bought for gold stays walled', async () => {
  for (const origin of ['own', 'bought', 'gold', 'loose']) {
    const { s, mac, hold, open, clean } = await jewelerFor({ origin });
    const [gem] = hold(mac, [unknownGem('technique')]);
    const rid = freshRid();
    const { body } = await drawing(EASY_STONE, () => open(mac, gem, { rid }));
    assert.deepEqual(s.stores(mac, 'essence:arcane'), []);
    const blows = cleanBlows(body.gem, body.seed, body.rank);
    const claimed = await clean(mac, rid, blows);
    assert.deepEqual([claimed.status, claimed.body.isClean, claimed.body.mw], [200, true, undefined]);
    assert.deepEqual(s.stores(mac, 'essence:arcane'), [[origin, 50]]);
    const twice = await clean(mac, rid, blows);
    assert.deepEqual([twice.body.repeat, twice.body.isClean], [true, true]);
    assert.deepEqual(s.stores(mac, 'essence:arcane'), [[origin, 50]], 'once');
  }
});

test('a stone opened with a slip, or not opened, gives nothing back; and only the opener claims', async () => {
  const { s, mac, hold, open, clean } = await jewelerFor();
  const [gem] = hold(mac, [unknownGem('armour')]);
  const rid = freshRid();
  const { body } = await drawing(EASY_STONE, () => open(mac, gem, { rid }));
  const blows = cleanBlows(body.gem, body.seed, body.rank);
  const stone = chipStone(body.gem, body.seed);
  for (const [x, y, tool] of blows.slice(0, -1)) chipStrike(stone, x, y, CHIP_TOOL_NAMES[tool]);
  for (const told of [
    [...blows.slice(0, -1), slipOn(stone), ...blows.slice(-1)],
    blows.slice(0, -1),
    [],
    null,
    [[60, 51]],
    [[60, 51, 9]],
    [[-1, 4, 0]],
    Array(81).fill([60, 51, 0]),
  ]) {
    const refused = await clean(mac, rid, told);
    assert.deepEqual([refused.status, refused.body.error], [409, 'prof-not-clean'], JSON.stringify(told)?.slice(0, 60));
  }
  const wren = await s.seated('Wren');
  assert.equal((await clean(wren, rid, blows)).body.error, 'prof-gem-gone');
  const alt = { ...mac, character: wren.character };
  assert.equal((await clean(alt, rid, blows)).body.error, 'prof-gem-gone', 'another character of the same player');
  assert.deepEqual(s.stores(mac, 'essence:arcane'), []);
  assert.equal((await clean(mac, rid, blows)).body.isClean, true);
});

test('three special gems make one Unknown Gem of the type asked for: the three leave the record, spent, and nothing else is used or paid', async () => {
  const { s, mac, hold, record, pack, swap, open } = await jewelerFor();
  const gems = hold(mac, [specialGem(SPECIAL_GEMS[0]), specialGem(SPECIAL_GEMS[30]), specialGem(SPECIAL_GEMS[60])]);
  const answer = await swap(mac, gems, 'accessory');
  assert.equal(answer.status, 200, JSON.stringify(answer.body));
  const { body } = answer;
  assert.deepEqual([body.work, body.type, body.gem, body.xp, body.stores], ['swap', 'accessory', undefined, 0, []]);
  assert.deepEqual(pack(mac), []);
  for (const gem of gems) assert.equal(record(gem).spent_at, NOW);
  assert.deepEqual(
    [record(body.record).kind, record(body.record).type, record(body.record).gem],
    ['unknown', 'accessory', null],
  );
  assert.equal(s.xpOf(mac), xpForRank(25));
  assert.deepEqual(s.stores(mac, 'metal:gold'), [['own', 2]]);
  const word = await verifyMadeWord(body.mw, s.identityPublic, { subtle: globalThis.crypto.subtle });
  assert.deepEqual([word.w, word.g], ['refine', [['ugem', 'accessory', body.record]]]);
  // the Unknown Gem it gave opens like any other
  hold(mac, [{ item: mintUnknownGem('accessory', body.record), kind: 'unknown', type: 'accessory', gem: null }]);
  assert.equal((await open(mac, body.record)).status, 200);
});

test('a trade refused: two gems, the same one three times, an Unknown Gem among them, one gone from the pack, no such type, and a rank too low', async () => {
  const { s, mac, hold, pack, swap } = await jewelerFor();
  const [one, two, three, raw] = hold(mac, [
    specialGem(SPECIAL_GEMS[0]),
    specialGem(SPECIAL_GEMS[0]),
    specialGem(SPECIAL_GEMS[1]),
    unknownGem('weapon'),
  ]);
  for (const [gems, type, status, error] of [
    [[one, two], 'weapon', 400, 'bad-piece'],
    [[one, one, one], 'weapon', 400, 'bad-piece'],
    [[one, two, raw], 'weapon', 409, 'prof-gem-gone'],
    [[one, two, three], 'imprint', 400, 'prof-gem-type'],
    [[one, two, freshRecord()], 'weapon', 409, 'prof-gem-new'],
  ]) {
    const answer = await swap(mac, gems, type);
    assert.deepEqual([answer.status, answer.body.error], [status, error], error);
  }
  assert.equal(pack(mac).length, 4);
  const save = recordOf(s.env, mac.character);
  layRecord(s.env, mac.character, { ...save, items: save.items.filter((item) => item.provenance !== three) });
  assert.equal((await swap(mac, [one, two, three], 'weapon')).body.error, 'prof-gem-gone');
  s.setXp(mac, xpForRank(24));
  assert.equal((await swap(mac, [one, two, three], 'weapon')).body.error, 'prof-rank');
  assert.equal(rowsOf(s).length, 0);
});

test('a word for a refining names one of the seventy-six or an Unknown Gem of a type, and nothing else', () => {
  const says = (good, w = 'refine') =>
    madeClaimsValid({ m: 'a'.repeat(16), s: 'player-1', h: 'b'.repeat(16), w, g: [good], i: NOW });
  const id = 'c'.repeat(16);
  assert.equal(says(['sgem', 'fire-opal', id]), true);
  assert.equal(says(['ugem', 'weapon', id]), true);
  for (const good of [
    ['sgem', 'ruby', id],
    ['sgem', 'fire-opal', 'nope'],
    ['sgem', 'fire-opal'],
    ['ugem', 'fire-opal', id],
    ['stuff', 'metal:gold', 3],
  ])
    assert.equal(says(good), false, JSON.stringify(good));
  assert.equal(says(['sgem', 'fire-opal', id], 'haul'), false, 'no vein gives a special gem');
});
