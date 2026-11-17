// A quest's reward as a page really asks for it, over the real vault and the real judge. A script gives its reward
// and ends in one task (`give pc _reward_`, `end quest`), and the page hands the gold over as the player takes it,
// so the quest's end reaches the home before the gold's claim. The gold the record proved at the end stands through
// it and is paid when claimed; gold not proved by then goes, and a kill after the end pays nothing. A questor's hall
// entered as a private copy (an instance, net/instanceRoom.js) is the same hall.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { questBookHeld } from '../../server/src/homeQuests.js';
import { questKeyOf, questBookOf, questEnded, questGoldLeft, questGoldPaid, publicRoom, seatedAt, goldKept, questStepsWanted, QUEST_WON_MAX } from '../../src/net/realm/questBook.js';
import { INSTANCE_TAG_SOURCE } from '../../src/net/instanceRoom.js';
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
const HALL = 'interior:m4326545.132107';
const COPY = `${HALL}.i786111fb47ec1759.4f533b36`;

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
    return { n, gold: r.gold._gold_ };
  };
  const killed = (/** @type {number} */ t) => H.home._events(FEED, [{ s: ++s, ci: H.a.character, k: 'kill', t, l: 9 }]);
  const claim = async (/** @type {number} */ n, /** @type {number} */ c) => {
    await H.send({ t: 'gain', q: ++q, cs: [{ i: U(++q), k: 'quest', key: questKeyOf(S, n, '_gold_'), c }] });
    return H.ws.last('gained').rs[0];
  };
  const end = async (ok = 1) => {
    await H.send({ t: 'quest', q: ++q, k: 'end', s: S, ok });
    return H.ws.last('quested');
  };
  const purse = () => H.home._goldHeld(H.home.held);
  return { H, take, killed, claim, end, purse };
}

test('quest end: the reward claimed after its quest ended is paid as minted, once; a second claim and a second quest\'s giant add nothing', async () => {
  const { take, killed, claim, end, purse } = await stood();
  const { n, gold } = await take();
  await killed(GIANT);
  assert.equal((await end()).ok, true);
  const paid = await claim(n, gold);
  assert.deepEqual([paid.c, paid.why ?? null], [gold, null], 'the end came first, as a page sends it: paid');
  assert.equal(purse(), 100 + gold);
  assert.equal((await claim(n, gold)).c, 0, 'once');
  await killed(GIANT);
  assert.equal(purse(), 100 + gold);
});

test('quest end: gold the record did not prove by the end goes with it, a lost quest keeps none, and a kill after the end pays nothing', async () => {
  const { take, killed, claim, end, purse } = await stood();
  // won on the page's word alone, no giant dead: nothing stands, and the giant after is no proof of it
  const a = await take();
  assert.equal((await end(1)).ok, true);
  await killed(GIANT);
  assert.equal((await claim(a.n, a.gold)).c, 0);
  assert.equal(purse(), 100);
  // a quest that ended lost, its giant dead: its gold is gone with it
  const b = await take();
  await killed(GIANT);
  assert.equal((await end(0)).ok, true);
  assert.equal((await claim(b.n, b.gold)).c, 0);
  assert.equal(purse(), 100);
});

test('quest end: a quest taken in the hall and claimed in a private copy of that hall is paid; another building is not the hall', async () => {
  const { H, take, killed, claim, purse } = await stood();
  await H.home._seat(HALL, true);
  const { n, gold } = await take();
  await H.home._seat(HALL, false);
  await H.home._seat('dungeon:m187853213', true);
  await killed(GIANT);
  await H.home._seat('dungeon:m187853213', false);
  // another building: the gold is kept, and the log says what it waits for
  await H.home._seat('interior:m4326545.999', true);
  const lines = [];
  const was = console.log;
  console.log = (/** @type {any} */ l) => lines.push(String(l));
  try {
    assert.equal((await claim(n, gold)).why, 'kept');
  } finally {
    console.log = was;
  }
  assert.ok(lines.some((l) => l.includes(`gold of ${questKeyOf(S, n, '_gold_')} kept: waits for q (took in ${HALL}`)), lines.join('\n'));
  assert.equal(purse(), 100);
  await H.home._seat('interior:m4326545.999', false);
  // the hall, entered as a private copy: the kept claim is paid as the seat is told
  await H.home._seat(COPY, true);
  assert.equal(purse(), 100 + gold);
});

test('quest end, the book: a private copy is its building; won gold stands only where proved, leaves once paid, and never crowds out waiting gear', () => {
  assert.equal(new RegExp(`${INSTANCE_TAG_SOURCE}$`).test(COPY), true, 'the tag is the instance law\'s own');
  assert.deepEqual([publicRoom(COPY), publicRoom(HALL), publicRoom('dungeon:m5'), publicRoom(7)], [HALL, HALL, 'dungeon:m5', '']);
  assert.deepEqual([seatedAt([COPY], HALL), seatedAt([HALL], COPY), seatedAt(['world:1,2', COPY], HALL), seatedAt([`${HALL}9`], HALL), seatedAt([], HALL), seatedAt([], undefined)], [true, true, true, false, false, true]);
  const takeOf = (/** @type {any} */ more) => ({ s: 'A', n: 3, at: 0, g: [['_gold_', 100, 0], ['_tip_', 20, 20]], fo: [16], st: { _gold_: [['k16', 'q']], _tip_: [[]] }, tr: HALL, ...more });
  const book = (/** @type {any} */ t) => questBookOf({ sd: '0123456789abcdef', n: 4, t: [t] });
  // proved at the end: the unpaid item stands, with no step left; the one paid before does not
  const proved = takeOf({ kt: [16] });
  assert.deepEqual(goldKept(/** @type {any} */ (proved), [COPY]), { g: [['_gold_', 100, 0]], st: { _gold_: [[]] }, kc: [] });
  assert.equal(goldKept(/** @type {any} */ (proved), ['world:1,2']), null, 'not at the questor: not proved');
  assert.equal(goldKept(/** @type {any} */ (takeOf({})), [HALL]), null, 'no kill: not proved');
  assert.equal(questStepsWanted(/** @type {any} */ (takeOf({})), '_gold_', ['world:1,2']), `k16 and q (took in ${HALL}, sits in ["world:1,2"]); kills held []`);
  const key = 'A|3|_gold_';
  const won = questEnded(book(proved), 'A', { won: true, rooms: [COPY] });
  assert.ok(questGoldLeft(won, key) >= 100, 'claimable after the end');
  assert.equal(questGoldLeft(questEnded(book(proved), 'A'), key), 0, 'not won: gone, as it was');
  assert.equal(questGoldLeft(questEnded(book(proved), 'A', { won: true, rooms: [] }), key), 0, 'won away from the questor: gone');
  const paid = questGoldPaid(won, key, 100);
  assert.equal((questBookOf(paid)?.t ?? []).length, 0, 'paid: the ended take is kept no more');
  // gold-only ended takes go before one whose gear waits
  const gear = { s: 'G', n: 0, at: 0, w: 1, p: [['ql-0', 'aa', 1]] };
  const golds = Array.from({ length: QUEST_WON_MAX + 4 }, (_, i) => ({ s: `Q${i}`, n: i + 1, at: 0, w: 1, g: [['_gold_', 10, 0]] }));
  const kept = questBookOf({ sd: '0123456789abcdef', n: 99, t: [gear, ...golds] })?.t ?? [];
  assert.equal(kept.length, QUEST_WON_MAX);
  assert.ok(kept.some((t) => t.s === 'G'), 'the gear\'s take stands');
  assert.equal(kept.at(-1)?.s, `Q${QUEST_WON_MAX + 3}`, 'and the newest gold');
});
