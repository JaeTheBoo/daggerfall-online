// A quest's reward where the home holds the rules (claims on), over the real vault and the real judge: the giant's
// quest (M0B00Y16), whose script names its foe. The honest character takes it, the game server tells the giant's kill,
// and the reward is paid as the judge minted it and kept through the checkpoint. A page that takes it over and over,
// asks half again, and ends it with no giant dead keeps nothing, and one giant is one quest's.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { magicWithoutFiles } from '../magicStandIn.mjs';
import { questBookHeld } from '../../server/src/homeQuests.js';
import { questKeyOf } from '../../src/net/realm/questBook.js';
import { countGold } from '../../src/net/realm/homeChange.js';
import { standHome, skew } from '../homeHarness.mjs';

const judgeCtx = await judgeSetup({ arena2: process.env.ARENA2_PATH });

magicWithoutFiles();
const withJudge = (/** @type {any} */ env) =>
  Object.assign(env, {
    GS_JUDGE_KEY: 'k'.repeat(40),
    JUDGE: { fetch: async (/** @type {Request} */ req) => Response.json(judgeBody(new Uint8Array(await req.arrayBuffer()), judgeCtx).body) },
  });
const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const S = 'M0B00Y16';
const GIANT = 16;
const FEED = 'f'.repeat(16);

async function stood() {
  const H = await standHome('on', { goldPieces: 100 });
  withJudge(H.env);
  let q = 0;
  let s = 0;
  const take = async () => {
    const n = questBookHeld(H.home.held)?.n ?? 0;
    await H.send({ t: 'quest', q: ++q, k: 'take', s: S, n, f: 0, rp: 1000 });
    const r = H.ws.last('quested');
    assert.equal(r.ok, true, JSON.stringify(r));
    return { n, gold: r.gold._gold_, magic: r.items._magic_ };
  };
  const killed = (/** @type {number} */ t) => H.home._events(FEED, [{ s: ++s, ci: H.a.character, k: 'kill', t, l: 9 }]);
  const claim = async (/** @type {number} */ n, /** @type {number} */ c) => {
    await H.send({ t: 'gain', q: ++q, cs: [{ i: U(++q), k: 'quest', key: questKeyOf(S, n, '_gold_'), c }] });
    return H.ws.last('gained').rs[0];
  };
  const end = async () => {
    await H.send({ t: 'quest', q: ++q, k: 'end', s: S, ok: 1 });
    return H.ws.last('quested');
  };
  const purse = () => H.home._goldHeld(H.home.held);
  return { H, take, killed, claim, end, purse };
}

test('quests, claims on: the giant slain, its reward is paid as minted, its piece proved, and both are kept', async () => {
  const { H, take, killed, claim, end, purse } = await stood();
  const { n, gold, magic } = await take();
  await killed(GIANT);
  assert.deepEqual(await claim(n, gold), { i: U(3), c: gold });
  await H.send({ t: 'pack', q: 90, as: [{ i: U(90), k: 'quest', it: magic }] });
  const uid = H.ws.last('packed').rs[0].uid;
  assert.match(uid, /^[0-9a-f]{16}$/);
  assert.equal((await end()).ok, true);
  const save = await H.checkpoint({ ...H.kept(), goldPieces: 100 + gold });
  assert.equal(countGold(save).c, 100 + gold);
  assert.ok(save.items.some((/** @type {any} */ it) => it.uid === uid));
  assert.equal(purse(), 100 + gold);
});

test('quests, claims on: taken over and over, asked half again and ended with no giant dead, it pays nothing', async () => {
  const { H, take, killed, claim, end, purse } = await stood();
  let offered = 0;
  for (let k = 0; k < 3; k++) {
    const { n, gold, magic } = await take();
    offered += gold;
    // a kill of another kind is no step of this quest
    await killed(0);
    assert.deepEqual([(await claim(n, Math.ceil(gold * 1.5))).c, (await claim(n, gold)).why], [0, 'kept']);
    await H.send({ t: 'pack', q: 80 + k, as: [{ i: U(80 + k), k: 'quest', it: magic }] });
    // packed before its steps, the piece is kept on the take (claims_questpieces.test.js), and goes with it
    assert.match(H.ws.last('packed').rs[0].uid, /^[0-9a-f]{16}$/);
    assert.equal((await end()).ok, true);
    // once it is over, its gold is none of the home's to pay, whatever comes after
    await killed(GIANT);
    assert.equal((await claim(n, gold)).c, 0);
  }
  assert.ok(offered > 0);
  assert.equal(purse(), 100, 'the home kept nothing of the three');
  // one giant is one quest's: a giant slain before the take is no step of it
  const { n, gold } = await take();
  assert.equal((await claim(n, 1)).why, 'kept');
  await killed(GIANT);
  assert.equal(purse(), 101, 'the kept claim is paid on the kill, as it asked');
  const paid = await claim(n, 1_000_000);
  assert.equal(paid.c, gold - 1, 'paid as minted, no more');
  assert.ok(Object.keys(H.home.held.flags ?? {}).includes('quest-steps'));
});

test('quests, claims on: no clock, only the steps: paid the moment the giant is slain and the questor is back in sight', async () => {
  const { H, take, killed, claim, purse } = await stood();
  const HALL = 'interior:m4326545.132107';
  await H.home._seat(HALL, true);
  const { n, gold } = await take();
  // slain in a dungeon, and asked there: the gold is the questor's, so the home keeps the claim
  await H.home._seat(HALL, false);
  await H.home._seat('dungeon:m187853213', true);
  await killed(GIANT);
  assert.equal((await claim(n, gold)).why, 'kept');
  assert.equal(purse(), 100);
  // back in the hall, at once and whole, with no ask again
  const asked = H.ws.all('gained').length;
  await H.home._seat('dungeon:m187853213', false);
  await H.home._seat(HALL, true);
  assert.equal(purse(), 100 + gold);
  assert.equal(H.ws.all('gained').length, asked);
  assert.equal(H.ws.last('own').c, gold);
});

/** The coin the home told the page in its changes, on socket `ws`. @param {any} ws */
const toldCoin = (ws) => ws.all('own').reduce((/** @type {number} */ n, /** @type {any} */ f) => n + (f.c ?? 0), 0);

test('quests, claims on: asked before the giant is slain, the gold is kept and paid when the kill arrives, with no ask again', async () => {
  const { H, take, killed, claim, purse } = await stood();
  const { n, gold } = await take();
  assert.deepEqual(await claim(n, gold), { i: U(3), c: 0, why: 'kept' });
  const asked = H.ws.all('gained').length;
  const told = toldCoin(H.ws);
  await killed(GIANT);
  assert.equal(purse(), 100 + gold);
  assert.equal(toldCoin(H.ws) - told, gold, 'told as a change of its own');
  assert.equal(H.ws.all('gained').length, asked, 'the page asked nothing again');
  // the same claim asked again, as a page whose answer was lost does, says what it paid
  await H.send({ t: 'gain', q: 50, cs: [{ i: U(3), k: 'quest', key: questKeyOf(S, n, '_gold_'), c: gold }] });
  assert.deepEqual(H.ws.last('gained').rs[0], { i: U(3), c: 0, again: true, was: gold });
  assert.equal(purse(), 100 + gold);
  const save = await H.checkpoint({ ...H.kept(), goldPieces: 100 + gold });
  assert.equal(countGold(save).c, 100 + gold);
});

test('quests, claims on: a kill told long after the claim, or after the home restarted, still pays', async () => {
  const late = await stood();
  const a = await late.take();
  assert.equal((await late.claim(a.n, a.gold)).why, 'kept');
  // far past six minutes of a page's asks, and past the held clock moving on
  skew.ms += 3_600_000;
  await late.killed(GIANT);
  assert.equal(late.purse(), 100 + a.gold);

  const { H, take, claim } = await stood();
  const { n, gold } = await take();
  assert.equal((await claim(n, gold)).why, 'kept');
  const back = await H.restart();
  await back.home._events(FEED, [{ s: 1, ci: H.a.character, k: 'kill', t: GIANT, l: 9 }]);
  assert.equal(back.home._goldHeld(back.home.held), 100 + gold);
  assert.equal(toldCoin(back.ws), gold);
});

test('quests, claims on: an early claim whose steps never come, a reward claimed twice, a claim on an ended take or past the take: no more than earned', async () => {
  const { H, take, killed, claim, end, purse } = await stood();
  // the steps never come: a kill of another kind, a dungeon sat in, the clock run on
  const a = await take();
  assert.equal((await claim(a.n, a.gold)).why, 'kept');
  await killed(0);
  await H.home._seat('dungeon:m187853213', true);
  skew.ms += 3_600_000;
  assert.equal(purse(), 100);
  // ended, its kept claim goes with it, and a giant after pays it nothing
  assert.equal((await end()).ok, true);
  await killed(GIANT);
  assert.equal(purse(), 100);
  assert.equal(toldCoin(H.ws), 0);
  // the same reward claimed twice while kept, and for more than the take holds: paid once, as minted
  const b = await take();
  assert.equal((await claim(b.n, 1_000_000)).why, 'kept');
  assert.equal((await claim(b.n, b.gold)).why, 'kept');
  await killed(GIANT);
  assert.equal(purse(), 100 + b.gold);
  assert.equal((await claim(b.n, b.gold)).c, 0);
  assert.equal(purse(), 100 + b.gold);
});

test('quests, claims on: gold asked before its quest piece is packed is paid as the piece is packed; an unpacked piece pays nothing', async () => {
  // the script C0B10Y06 gives its gold for the ingredient brought back to the questor
  const H = await standHome('on', { goldPieces: 100 });
  withJudge(H.env);
  const BREW = 'C0B10Y06';
  const n = questBookHeld(H.home.held)?.n ?? 0;
  await H.send({ t: 'quest', q: 1, k: 'take', s: BREW, n, f: 0, rp: 1000 });
  const took = H.ws.last('quested');
  assert.equal(took.ok, true, JSON.stringify(took));
  const gold = took.gold._gold_;
  await H.send({ t: 'gain', q: 2, cs: [{ i: U(2), k: 'quest', key: questKeyOf(BREW, n, '_gold_'), c: gold }] });
  assert.equal(H.ws.last('gained').rs[0].why, 'kept');
  // a kill is no step of it, and the dungeon its ingredient is found in is only the piece's
  await H.home._events(FEED, [{ s: 1, ci: H.a.character, k: 'kill', t: GIANT, l: 9 }]);
  await H.home._seat('dungeon:m187853213', true);
  assert.equal(H.home._goldHeld(H.home.held), 100);
  await H.send({ t: 'pack', q: 3, as: [{ i: U(3), k: 'quest', it: took.items._ingredient_ }] });
  assert.match(H.ws.last('packed').rs[0].uid, /^[0-9a-f]{16}$/);
  assert.equal(H.home._goldHeld(H.home.held), 100 + gold);
  assert.equal(toldCoin(H.ws), gold);
});

test('quests, claims on: a mate slays the giant while the questor stands beside it: the kept gold is paid; a mate\'s kill of another kind pays nothing (mutants: beside not counted)', async () => {
  const { H, take, claim, purse } = await stood();
  const beside = (/** @type {number} */ t, /** @type {number} */ s) => H.home._events(FEED, [{ s, ci: H.a.character, k: 'beside', t, l: 9 }]);
  const { n, gold } = await take();
  assert.equal((await claim(n, gold)).why, 'kept');
  await beside(0, 1);
  assert.equal(purse(), 100, 'another kind is no step of it');
  await beside(GIANT, 2);
  assert.equal(purse(), 100 + gold);
  assert.equal(toldCoin(H.ws), gold);
});

test('quests, claims log: a claim before the steps is paid whole and counted, as before', async () => {
  const H = await standHome('log', { goldPieces: 100 });
  withJudge(H.env);
  const n = questBookHeld(H.home.held)?.n ?? 0;
  await H.send({ t: 'quest', q: 1, k: 'take', s: S, n, f: 0, rp: 1000 });
  const gold = H.ws.last('quested').gold._gold_;
  await H.send({ t: 'gain', q: 2, cs: [{ i: U(2), k: 'quest', key: questKeyOf(S, n, '_gold_'), c: gold }] });
  assert.deepEqual(H.ws.last('gained').rs[0], { i: U(2), c: gold });
  assert.ok(Object.keys(H.home.held.flags ?? {}).includes('log-quest-steps'));
  // nothing is kept under `log`: the kill pays nothing more
  await H.home._events(FEED, [{ s: 1, ci: H.a.character, k: 'kill', t: GIANT, l: 9 }]);
  assert.equal(H.home._goldHeld(H.home.held), 100 + gold);
});
