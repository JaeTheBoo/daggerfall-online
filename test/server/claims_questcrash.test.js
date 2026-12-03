// A quest's take is the home's live record, carried by every commit as a use is: a page that goes with no checkpoint
// (a crash, a killed tab, a lost link) finds the take, the steps it saw and its reward on its next boot, stamped save
// or not. A take the page never made is still refused, and a take's reward is paid once across the crash. Over the
// real vault and judge, claims on.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { questBookHeld } from '../../server/src/homeQuests.js';
import { questKeyOf, questTakeByScript } from '../../src/net/realm/questBook.js';
import { HOME_LINGER_MS, HOME_LAW_V } from '../../src/net/realm/charHome.js';
import { fakeSocket, standHome, skew } from '../homeHarness.mjs';

const judgeCtx = await judgeSetup({ arena2: process.env.ARENA2_PATH });
const withJudge = (/** @type {any} */ env) =>
  Object.assign(env, {
    GS_JUDGE_KEY: 'k'.repeat(40),
    JUDGE: { fetch: async (/** @type {Request} */ req) => Response.json(judgeBody(new Uint8Array(await req.arrayBuffer()), judgeCtx).body) },
  });
const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
/** The giant's quest: its gold paid on the giant's kill. */
const S = 'M0B00Y16';
const GIANT = 16;
const FEED = 'f'.repeat(16);
const GUILD = 'interior:m4326545.100';
const STORE = 'interior:m4326545.200';

/** A home under claims on, the character seated in the guild; `stamped`: its save one a page's checkpoint stamped. */
async function stood(stamped = false) {
  const H = await standHome('on', { goldPieces: 100, ...(stamped ? { realmCk: 'abcdef0123456789.1' } : {}) });
  withJudge(H.env);
  let q = 0;
  let s = 0;
  let home = H.home;
  let ws = H.ws;
  await home._seat(GUILD, true);
  const take = async () => {
    const n = questBookHeld(home.held)?.n ?? 0;
    await H.send({ t: 'quest', q: ++q, k: 'take', s: S, n, f: 0, rp: 1000 }, ws, home);
    const r = ws.last('quested');
    assert.equal(r.ok, true, JSON.stringify(r));
    return { n, gold: r.gold._gold_ };
  };
  const killed = (/** @type {number} */ t) => home._events(FEED, [{ s: ++s, ci: H.a.character, k: 'kill', t, l: 9 }]);
  const walk = async (/** @type {string} */ from, /** @type {string} */ to) => {
    await home._seat(from, false);
    await home._seat(to, true);
  };
  const claim = async (/** @type {number} */ n, /** @type {number} */ c) => {
    await H.send({ t: 'gain', q: ++q, cs: [{ i: U(++q), k: 'quest', key: questKeyOf(S, n, '_gold_'), c }] }, ws, home);
    return ws.last('gained').rs[0];
  };
  /** The page goes with no checkpoint and no bye; the home waits out the reconnect, commits and lets the character
   *  go; then the page boots again and is seated in the guild. */
  const crash = async () => {
    ws.closed = { code: 1006 };
    await home.webSocketClose(ws);
    for (let i = 0; i < 4 && home.held; i++) {
      skew.ms += HOME_LINGER_MS + 60_000;
      await home.alarm();
    }
    assert.equal(home.held, null, 'let go');
    ws = fakeSocket(H.state, H.a.character);
    skew.ms += 1000;
    // booted as the first hello was, with no judge of the boot: the test's save is no character the judge restores
    const key = H.env.GS_JUDGE_KEY;
    delete H.env.GS_JUDGE_KEY;
    await home.webSocketMessage(ws, JSON.stringify({ t: 'hello', hv: HOME_LAW_V, tok: await H.mint() }));
    H.env.GS_JUDGE_KEY = key;
    assert.ok(home.held, JSON.stringify(ws.frames.at(-1)));
    await home._seat(GUILD, true);
  };
  return { H, take, killed, walk, claim, crash, book: () => questBookHeld(home.held), purse: () => home._goldHeld(home.held) };
}

for (const stamped of [false, true]) {
  const save = stamped ? 'a save a checkpoint stamped' : 'a save no checkpoint stamped';
  test(`quest crash, ${save}: a take with nothing else told stands after the page goes with no checkpoint, and its kill after the boot pays it (mutants: the take left out of the commit)`, async () => {
    const c = await stood(stamped);
    const { n, gold } = await c.take();
    await c.crash();
    assert.ok(questTakeByScript(c.book(), S), `the take stands: ${JSON.stringify(c.book())}`);
    assert.equal(c.book()?.n, n + 1, 'its roll is taken no more');
    await c.killed(GIANT);
    const paid = await c.claim(n, gold);
    assert.deepEqual([paid.c, paid.why], [gold, undefined], JSON.stringify(paid));
  });

  test(`quest crash, ${save}: the steps the take saw stand with it, a building sat in, then a kill (mutants: the steps left out)`, async () => {
    const c = await stood(stamped);
    const { n, gold } = await c.take();
    await c.walk(GUILD, STORE);
    await c.crash();
    assert.equal(/** @type {any} */ (questTakeByScript(c.book(), S))?.sb, 1, JSON.stringify(c.book()));
    await c.killed(GIANT);
    await c.crash();
    assert.deepEqual(/** @type {any} */ (questTakeByScript(c.book(), S))?.kt, [GIANT], 'the kill seen before the second crash');
    const paid = await c.claim(n, gold);
    assert.deepEqual([paid.c, paid.why], [gold, undefined], 'paid on it');
  });
}

test('quest crash, the cheat side: a reward paid before the crash is not paid again after it, and a take never made is refused', async () => {
  const c = await stood();
  const { n, gold } = await c.take();
  await c.killed(GIANT);
  assert.equal((await c.claim(n, gold)).c, gold);
  const before = c.purse();
  await c.crash();
  assert.equal(c.purse(), before, 'the purse came back whole');
  const again = await c.claim(n, gold);
  assert.equal(again.c, 0, JSON.stringify(again));
  assert.equal(c.purse(), before, 'paid once');
  const never = await c.claim(n + 5, gold);
  assert.deepEqual([never.c, never.why], [0, 'cap'], 'a take the page never made');
});
