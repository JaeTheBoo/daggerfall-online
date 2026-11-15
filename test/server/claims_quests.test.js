// A quest's reward where the home holds the rules (claims on), over the real vault and the real judge: the giant's
// quest (M0B00Y16), whose script names its foe. The honest character takes it, the game server tells the giant's kill,
// and the reward is paid as the judge minted it and kept through the checkpoint. A page that takes it over and over,
// asks half again, and ends it with no giant dead keeps nothing, and one giant is one quest's.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { questBookHeld } from '../../server/src/homeQuests.js';
import { questKeyOf } from '../../src/net/realm/questBook.js';
import { countGold } from '../../src/net/realm/homeChange.js';
import { standHome } from '../homeHarness.mjs';

const judgeCtx = await judgeSetup({ arena2: process.env.ARENA2_PATH });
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
    assert.deepEqual([(await claim(n, Math.ceil(gold * 1.5))).c, (await claim(n, gold)).why], [0, 'wait']);
    await H.send({ t: 'pack', q: 80 + k, as: [{ i: U(80 + k), k: 'quest', it: magic }] });
    assert.equal(H.ws.last('packed').rs[0].no, 'wait');
    assert.equal((await end()).ok, true);
    // once it is over, its gold is none of the home's to pay, whatever comes after
    await killed(GIANT);
    assert.equal((await claim(n, gold)).c, 0);
  }
  assert.ok(offered > 0);
  assert.equal(purse(), 100, 'the home kept nothing of the three');
  // one giant is one quest's: a giant slain before the take is no step of it
  const { n } = await take();
  assert.equal((await claim(n, 1)).why, 'wait');
  await killed(GIANT);
  const paid = await claim(n, 1_000_000);
  assert.ok(paid.c > 0 && paid.c < 1_000_000, 'paid as minted, no more');
  assert.ok(Object.keys(H.home.held.flags ?? {}).includes('quest-steps'));
});

test('quests, claims on: no clock, only the steps: paid the moment the giant is slain and the questor is back in sight', async () => {
  const { H, take, killed, claim, purse } = await stood();
  const HALL = 'interior:m4326545.132107';
  await H.home._seat(HALL, true);
  const { n, gold } = await take();
  // slain in a dungeon, and asked there: the gold is the questor's, so it is asked again
  await H.home._seat(HALL, false);
  await H.home._seat('dungeon:m187853213', true);
  await killed(GIANT);
  assert.equal((await claim(n, gold)).why, 'wait');
  // back in the hall, at once and whole
  await H.home._seat('dungeon:m187853213', false);
  await H.home._seat(HALL, true);
  assert.equal((await claim(n, gold)).c, gold);
  assert.equal(purse(), 100 + gold);
});
