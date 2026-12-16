// A quest's piece packed before its steps, where the home holds the rules (claims on), over the real vault and the
// real judge: the giant's quest (M0B00Y16), whose magic piece is the giant's reward. The honest page packs the piece
// before the giant is slain: the home answers it an id and keeps it, and lays it in the save the moment the game
// server tells the kill, as a change the page places, with no ask again. A forged piece is kept for nothing, a piece
// asked twice is one piece, a piece of a take ended before its steps is never laid, and the save keeps none early.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { magicWithoutFiles } from '../magicStandIn.mjs';
import { questBookHeld } from '../../server/src/homeQuests.js';
import { changeValid } from '../../src/net/realm/homeChange.js';
import { piecesLaidIn } from '../../src/net/realm/questKeptPieces.js';
import { standHome } from '../homeHarness.mjs';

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

async function stood(/** @type {string} */ mode = 'on') {
  const H = await standHome(mode, { goldPieces: 100, items: [] });
  withJudge(H.env);
  let q = 0;
  let s = 0;
  const take = async () => {
    const n = questBookHeld(H.home.held)?.n ?? 0;
    await H.send({ t: 'quest', q: ++q, k: 'take', s: S, n, f: 0, rp: 1000 });
    const r = H.ws.last('quested');
    assert.equal(r.ok, true, JSON.stringify(r));
    return { n, magic: r.items._magic_ };
  };
  const killed = (/** @type {number} */ t) => H.home._events(FEED, [{ s: ++s, ci: H.a.character, k: 'kill', t, l: 9 }]);
  const pack = async (/** @type {any} */ it) => {
    await H.send({ t: 'pack', q: ++q, as: [{ i: U(++q), k: 'quest', it }] });
    return H.ws.last('packed').rs[0];
  };
  const end = async () => {
    await H.send({ t: 'quest', q: ++q, k: 'end', s: S, ok: 1 });
    return H.ws.last('quested');
  };
  /** the pieces the home's save holds of uid `u` */
  const inSave = (/** @type {string} */ u) => JSON.parse(H.home.held.save).items.filter((/** @type {any} */ it) => it?.uid === u).length;
  const laidTold = () => H.ws.all('own').flatMap((/** @type {any} */ f) => f.a ?? []);
  return { H, take, killed, pack, end, inSave, laidTold };
}

test('quest pieces, an honest page under claims on: packed before the giant is slain, kept, then laid on the kill with no ask again (mutants: not kept; never laid; laid with no steps)', async () => {
  const { H, take, killed, pack, inSave, laidTold } = await stood();
  const { magic } = await take();
  const r = await pack(magic);
  assert.equal(r.no, undefined, JSON.stringify(r));
  assert.match(r.uid, /^[0-9a-f]{16}$/);
  assert.equal(inSave(r.uid), 0, 'not the save\'s before its steps');
  // a kill of another kind and a dungeon sat in are no steps of it: still kept
  await killed(0);
  await H.home._seat('dungeon:m187853213', true);
  assert.equal(inSave(r.uid), 0, 'not laid with no giant slain');
  const page = { items: [{ ...magic, uid: r.uid }] };
  const asked = H.ws.all('packed').length;
  await killed(GIANT);
  assert.equal(inSave(r.uid), 1);
  // a kill may drop sheet music on the home's own dice, told after the quest's change: read the change with the piece
  const told = H.ws
    .all('own')
    .findLast((/** @type {any} */ frame) => (frame.a ?? []).some((/** @type {any} */ it) => it?.uid === r.uid));
  assert.ok(told && changeValid(told), 'a change the page places');
  assert.deepEqual(told.a.map((/** @type {any} */ it) => it.uid), [r.uid]);
  // the page places it over its own copy, and one it lost to a reload comes back
  assert.equal(piecesLaidIn(page, told), 1);
  assert.equal(page.items.length, 1);
  const reloaded = { items: [] };
  piecesLaidIn(reloaded, told);
  assert.deepEqual(reloaded.items.map((/** @type {any} */ it) => it.uid), [r.uid]);
  assert.equal(H.ws.all('packed').length, asked, 'the page asked nothing again');
  const save = await H.checkpoint({ ...H.kept(), items: page.items });
  assert.equal(save.items.filter((/** @type {any} */ it) => it.uid === r.uid).length, 1);
  assert.equal(laidTold().length, 1);
});

test('quest pieces, under claims on: kept through a home that stops, laid when the kill comes after', async () => {
  const { H, take, pack } = await stood();
  const { magic } = await take();
  const r = await pack(magic);
  assert.match(r.uid, /^[0-9a-f]{16}$/);
  const back = await H.restart();
  await back.home._events(FEED, [{ s: 1, ci: H.a.character, k: 'kill', t: GIANT, l: 9 }]);
  assert.equal(JSON.parse(back.home.held.save).items.filter((/** @type {any} */ it) => it?.uid === r.uid).length, 1);
  assert.deepEqual(back.ws.all('own').flatMap((/** @type {any} */ f) => f.a ?? []).map((/** @type {any} */ it) => it.uid), [r.uid]);
});

test('quest pieces, a cheating page under claims on: a forged piece, a piece asked twice, a take ended before its steps, the piece saved early (mutants: the print not checked; a second id; kept past its take)', async () => {
  const { H, take, killed, pack, end, inSave, laidTold } = await stood();
  const { magic } = await take();
  // a forged piece under the take's key is kept for nothing
  const forged = await pack({ ...magic, enchantmentPoints: (magic.enchantmentPoints ?? 0) + 5_000, value: (magic.value ?? 0) + 99_999 });
  assert.equal(forged.uid, undefined);
  // the true piece asked twice is one piece
  const a = await pack(magic);
  const b = await pack(magic);
  assert.equal(a.uid, b.uid);
  // the save the page keeps before the steps holds none of it
  const early = await H.checkpoint({ ...H.kept(), items: [{ ...magic, uid: a.uid }] });
  assert.equal(early.items.filter((/** @type {any} */ it) => it.uid === a.uid).length, 0);
  await killed(GIANT);
  assert.equal(inSave(a.uid), 1);
  assert.equal(laidTold().length, 1, 'laid once');
  // a take ended before its steps: its kept piece goes with it, and a giant after lays nothing
  assert.equal((await end()).ok, true);
  const next = await take();
  const c = await pack(next.magic);
  assert.match(c.uid, /^[0-9a-f]{16}$/);
  assert.equal((await end()).ok, true);
  await killed(GIANT);
  assert.equal(inSave(c.uid), 0);
  assert.equal(laidTold().length, 1);
});

test('quest pieces, claims log: a piece before its steps is taken as before, and nothing is kept', async () => {
  const { take, pack, H } = await stood('log');
  const { magic } = await take();
  const r = await pack(magic);
  assert.match(r.uid, /^[0-9a-f]{16}$/);
  assert.equal((questBookHeld(H.home.held)?.t ?? []).some((/** @type {any} */ t) => t.kq?.length), false);
});
