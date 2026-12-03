// A quest's reward at the character's home (server/src/characterHome.js `_quest`, src/net/realm/questBook.js), over
// the real vault and the real judge: the seed said at the hello, a quest taken and minted by the judge, its gold paid
// out of its take once, its piece proved by its take, and its end. Nothing is read from a store for any of it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { magicWithoutFiles } from '../magicStandIn.mjs';
import { questBookHeld } from '../../server/src/homeQuests.js';
import { questKeyOf, questGoldLeft, QUEST_OLD, QUEST_SEED_RE, QUEST_ROLL_KIND } from '../../src/net/realm/questBook.js';
import { standHome } from '../homeHarness.mjs';

const judgeCtx = await judgeSetup({ arena2: process.env.ARENA2_PATH });

magicWithoutFiles();
/** The real judge behind a home's environment; `asks` keeps what it was asked. */
const withJudge = (/** @type {any} */ env, /** @type {any[]} */ asks = []) =>
  Object.assign(env, {
    GS_JUDGE_KEY: 'k'.repeat(40),
    JUDGE: {
      fetch: async (/** @type {Request} */ req) => {
        const bytes = new Uint8Array(await req.arrayBuffer());
        asks.push(JSON.parse(new TextDecoder().decode(bytes)));
        return Response.json(judgeBody(bytes, judgeCtx).body);
      },
    },
  });
const id = (n) => n.toString(16).padStart(16, '0');
const take = (n, more = {}) => ({ t: 'quest', q: n + 1, k: 'take', s: 'M0B00Y16', n, f: 0, rp: 1000, ...more });
const gain = (q, cs) => ({ t: 'gain', q, cs });

test('quests at the home: the seed is said at the hello, and a quest taken is minted by the judge and kept in memory', async () => {
  const H = await standHome('on');
  const qs = H.ws.last('ready').qs;
  assert.ok(QUEST_SEED_RE.test(qs.sd) && qs.n === 0, JSON.stringify(qs));
  assert.deepEqual(questBookHeld(H.home.held), { sd: qs.sd, n: 0, ad: 1 });
  const asks = [];
  withJudge(H.env, asks);
  await H.send(take(0));
  const said = H.ws.last('quested');
  assert.equal(said.ok, true, JSON.stringify(said));
  assert.deepEqual([said.q, said.n, Object.keys(said.gold), Object.keys(said.items)], [1, 1, ['_gold_'], ['_magic_']]);
  // the judge was asked with the home's own seed and the level the home holds, and no save
  const ask = asks.find((a) => a.k === QUEST_ROLL_KIND);
  assert.deepEqual([ask.sd, ask.n, ask.s, ask.lv, 'save' in ask, 'g' in ask], [qs.sd, 0, 'M0B00Y16', 1, false, false]);
  const book = questBookHeld(H.home.held);
  assert.deepEqual([book.n, book.t.length, book.t[0].s, book.t[0].g[0].slice(0, 2)], [1, 1, 'M0B00Y16', ['_gold_', said.gold._gold_]]);
  // the book goes where the save goes: a checkpoint's save carries it on the held clock
  const page = await H.checkpoint(H.kept());
  assert.equal(page.held.qb.t[0].s, 'M0B00Y16');
});

test('quests at the home: gold is paid out of the take once, a piece is proved by it once, and the end closes it', async () => {
  const H = await standHome('on');
  withJudge(H.env);
  await H.send(take(0));
  const { gold, items } = H.ws.last('quested');
  const key = questKeyOf('M0B00Y16', 0, '_gold_');
  const purse = () => H.home._goldHeld(H.home.held);
  const had = purse();
  // the giant not yet dead: its reward is kept on the take, and so is the piece it carries, under the id answered
  await H.send(gain(9, [{ i: id(1), k: 'quest', key, c: gold._gold_ }]));
  assert.deepEqual(H.ws.last('gained').rs.map((r) => [r.c, r.why]), [[0, 'kept']]);
  await H.send({ t: 'pack', q: 19, as: [{ i: id(6), k: 'quest', it: items._magic_ }] });
  const proved = H.ws.last('packed').rs[0];
  assert.ok(proved.uid && !proved.no && !proved.why, JSON.stringify(proved));
  assert.ok(questBookHeld(H.home.held).t[0].p, 'kept, not yet proved');
  // the game server tells its kill: the script's own foe, and the kept reward is paid with it
  await H.home._events('f'.repeat(16), [{ s: 1, ci: H.a.character, k: 'kill', t: 16, l: 9 }]);
  assert.equal(purse(), had + gold._gold_);
  // the same claim asked again off the pile says what it paid, and pays nothing more
  await H.send(gain(10, [{ i: id(1), k: 'quest', key, c: gold._gold_ }]));
  assert.deepEqual(H.ws.last('gained').rs.map((r) => [r.c, r.again, r.was]), [[0, true, gold._gold_]]);
  assert.equal(purse(), had + gold._gold_);
  // asked again under another claim, or for half again: nothing past what the script minted
  await H.send(gain(11, [{ i: id(2), k: 'quest', key, c: Math.ceil(gold._gold_ * 1.5) }, { i: id(3), k: 'quest', key, c: 5 }]));
  const more = 0;
  assert.deepEqual(H.ws.last('gained').rs.map((r) => [r.c, r.why]), [[0, 'cap'], [0, 'cap']]);
  assert.equal(purse(), had + gold._gold_ + more);
  // gold that names no quest, or a quest never taken, is paid nothing
  await H.send(gain(12, [{ i: id(4), k: 'quest', c: 400 }, { i: id(5), k: 'quest', key: questKeyOf('S0000008', 0, 'totemReward1'), c: 25_000 }]));
  assert.deepEqual(H.ws.last('gained').rs.map((r) => r.c), [0, 0]);
  assert.equal(purse(), had + gold._gold_ + more);
  // the piece, laid with the kill: the judge's own, proved under the id it was answered
  assert.ok(JSON.parse(H.home.held.save).items.some((/** @type {any} */ it) => it.uid === proved.uid));
  assert.equal(questBookHeld(H.home.held).t[0].p, undefined, 'the take holds it no more');
  // a second one under the same key, and one that is not the judge's piece, are the page's word alone
  await H.send({ t: 'pack', q: 21, as: [{ i: id(7), k: 'quest', it: { ...items._magic_, uid: undefined } }, { i: id(8), k: 'quest', it: { ...items._magic_, value: 999_999, questKey: questKeyOf('M0B00Y16', 0, '_magic_') } }] });
  assert.deepEqual(H.ws.last('packed').rs.map((r) => r.no), ['source', 'source']);
  // the end: the take is over, and that roll of the script is not taken again
  await H.send({ t: 'quest', q: 30, k: 'end', s: 'M0B00Y16' });
  assert.equal(H.ws.last('quested').ok, true);
  assert.deepEqual([questBookHeld(H.home.held).t, questBookHeld(H.home.held).dn], [undefined, ['M0B00Y16|0']]);
  await H.send(take(0));
  assert.deepEqual([H.ws.last('quested').ok, H.ws.last('quested').why, H.ws.last('quested').n], [false, 'again', 1]);
  await H.send(take(1));
  assert.equal(H.ws.last('quested').ok, true, 'the next roll of it is a new quest');
  // a script taken again is a new quest: its old take is over, and the roll it was taken on is not taken twice
  await H.send(take(1, { q: 40 }));
  assert.equal(H.ws.last('quested').why, 'again');
  assert.equal(questBookHeld(H.home.held).t, undefined);
  await H.send(take(2, { q: 42 }));
  assert.equal(H.ws.last('quested').ok, true, 'a restart on the next roll');
  await H.send(take(9, { s: 'S0000008', q: 41 }));
  assert.deepEqual([H.ws.last('quested').why, H.ws.last('quested').n], ['stale', 3]);
  for (const bad of [{ t: 'quest', q: 50, k: 'take', s: 'bad name', n: 0, f: 0, rp: 0 }, { t: 'quest', q: 50, k: 'pay', s: 'A' }]) {
    await H.send(bad);
    assert.equal(H.ws.last('quested').why, 'shape');
  }
});

test('quests at the home: the questor\'s guild counts only as the save the home holds says', async () => {
  const guildMemberships = { mortal: { 10: { guild: 'FightersGuild', rank: 2, lastRankChange: 0 } }, vampire: {} };
  const H = await standHome('on', { guildMemberships });
  const asks = [];
  withJudge(H.env, asks);
  // the page says the top rank: the home lets stand the rank its own copy holds
  await H.send(take(0, { f: 41, g: { gg: 10, rk: 9, pw: 60 } }));
  assert.deepEqual(asks.at(-1).g, { gg: 10, rk: 2, pw: 60 });
  await H.send({ t: 'quest', q: 2, k: 'end', s: 'M0B00Y16' });
  // a guild the save holds no membership of is no guild: the level's formula stands
  await H.send(take(1, { f: 60, g: { gg: 11, rk: 9, pw: 100 } }));
  assert.equal('g' in asks.at(-1), false);
});

test('quests at the home: with no judge a quest is not taken; where the home only watches, the page\'s word is paid and counted', async () => {
  const H = await standHome('log');
  await H.send(take(0));
  assert.deepEqual([H.ws.last('quested').ok, H.ws.last('quested').why], [false, 'judge']);
  assert.equal(questBookHeld(H.home.held).t, undefined);
  const had = H.home._goldHeld(H.home.held);
  await H.send(gain(10, [{ i: id(1), k: 'quest', key: questKeyOf('M0B00Y16', 0, '_gold_'), c: 700 }]));
  assert.deepEqual(H.ws.last('gained').rs.map((r) => [r.c, r.why]), [[700, 'cap']]);
  assert.equal(H.home._goldHeld(H.home.held), had + 700);
  assert.equal(H.home.held.flags['log-cap'], 1);
  // the door off: nothing of quests is kept or said
  const off = await standHome(null);
  assert.equal(off.ws.last('ready').qs, undefined);
  await off.send(take(0));
  assert.equal(off.ws.last('quested').why, 'off');
});

test('quests at the home: a quest the save held before the home kept quests still pays what it minted', async () => {
  const quest = {
    machine: {
      quests: [{ questName: 'K0C00Y00', resources: [{ type: 'Item', symbol: { original: '_gold_' }, resourceSpecific: { item: { group: 'Currency', templateIndex: 276, stackCount: 480 } } }] }],
    },
  };
  const H = await standHome('on', { quest });
  const key = questKeyOf('K0C00Y00', QUEST_OLD, '_gold_');
  assert.equal(questGoldLeft(questBookHeld(H.home.held), key), 480);
  const had = H.home._goldHeld(H.home.held);
  await H.send(gain(10, [{ i: id(1), k: 'quest', key, c: 480 }]));
  assert.equal(H.home._goldHeld(H.home.held), had + 480);
});

test('quests at the home: the judge is asked for the pieces of the gender the home\'s own save holds', async () => {
  const woman = await standHome('on', { gender: 'female' });
  const asks = [];
  withJudge(woman.env, asks);
  await woman.send(take(0));
  assert.equal(woman.ws.last('quested').ok, true);
  assert.equal(asks.at(-1).gd, 1);
  const man = await standHome('on', { gender: 'male' });
  withJudge(man.env, asks);
  await man.send(take(0));
  assert.equal('gd' in asks.at(-1), false, 'a man\'s ask is the shape it was');
});
