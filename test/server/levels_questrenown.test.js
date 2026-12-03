// A quest's Renown under `skills:server` (server/src/homeSkills.js renownQuest, server-account/src/renownServed.js
// vaultRenown): a home holding its character with claims on, over the real vault, account service and judge. An
// honest questor takes a quest the judge mints, the game server tells a kill of the foe its script names, and the
// quest won pays the page's price of a quest at the character's level, once. A cheat's end of a quest it never took,
// an end before the server saw its steps, the same end told again, and the page's own report pay nothing.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { renownQuestXp } from '../../src/net/renown.js';
import { holdAllSkills } from '../../src/net/realm/saveOwners.js';
import { questBookHeld } from '../../server/src/homeQuests.js';
import { standHome } from '../homeHarness.mjs';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const judgeCtx = skip ? null : await judgeSetup({ arena2: ARENA2 });
/** The giant's quest the claims' tests take: its script names foe kind 16 (questBook.js questStepsDone). */
const SCRIPT = 'M0B00Y16';
const GIANT = 16;
const waitFor = async (/** @type {() => boolean} */ ok, n = 200) => {
  for (let i = 0; i < n && !ok(); i++) await new Promise((r) => setTimeout(r, 10));
  return ok();
};

/** A home under `skills:server` with claims on and the real judge. */
async function questor(/** @type {string} */ name) {
  const H = await standHome('on', {}, { name });
  H.env.OWN_MODE = 'skills:server';
  H.S.env.OWN_MODE = 'skills:server';
  H.env.GS_JUDGE_KEY = 'k'.repeat(40);
  H.env.JUDGE = { fetch: async (/** @type {Request} */ req) => Response.json(judgeBody(new Uint8Array(await req.arrayBuffer()), /** @type {any} */ (judgeCtx)).body) };
  let q = 0;
  const quest = async (/** @type {any} */ f) => {
    await H.send({ t: 'quest', q: ++q, ...f });
    return H.ws.last('quested');
  };
  const take = (/** @type {number} */ n) => quest({ k: 'take', s: SCRIPT, n, f: 0, rp: 1000 });
  const end = () => quest({ k: 'end', s: SCRIPT, ok: 1 });
  const renown = () => H.S.env.DB._raw.prepare('SELECT xp FROM renown_tracks WHERE player = ? AND char_id = ?').get(H.a.id, H.a.character)?.xp ?? 0;
  const killed = (/** @type {number} */ s) => H.home._events('f'.repeat(16), [{ s, ci: H.a.character, k: 'kill', t: GIANT, l: 9 }]);
  return { ...H, take, end, renown, killed };
}

test("levels, a quest's Renown: a quest won whose steps the server saw pays the page's price once; a cheat's ends pay nothing", { skip, timeout: 120_000 }, async (t) => {
  t.after(() => holdAllSkills(false));
  const H = await questor('Brynja');
  // the cheat's end of a quest it never took
  assert.equal((await H.end()).ok, true);
  await new Promise((r) => setTimeout(r, 50));
  assert.equal(H.renown(), 0, 'a quest never taken pays no Renown');
  // taken, and ended before the server saw the giant fall
  assert.equal((await H.take(0)).ok, true);
  await H.end();
  await new Promise((r) => setTimeout(r, 50));
  assert.equal(H.renown(), 0, 'a quest whose steps the server did not see pays no Renown');
  // the honest questor: taken again, the giant felled where the game server saw it, then won
  const again = await H.take(questBookHeld(H.home.held).n);
  assert.equal(again.ok, true, JSON.stringify(again));
  await H.killed(1);
  // the kill's own Renown comes first: the quest's is what the end adds
  await waitFor(() => H.renown() > 0);
  const before = H.renown();
  await H.end();
  const price = renownQuestXp(1, 1);
  assert.ok(await waitFor(() => H.renown() === before + price), `the quest pays ${price}: ${H.renown() - before}`);
  // the same end told again pays nothing more
  await H.end();
  await new Promise((r) => setTimeout(r, 50));
  assert.equal(H.renown(), before + price, 'an end told twice pays once');
  // the page's own report of a quest's Renown credits nothing under skills:server
  const rep = await H.S.call('/v1/renown/xp', { character: H.a.character, xp: price, rid: '0123456789abcdef' }, H.a.secret);
  assert.equal(rep.body.credited, 0, JSON.stringify(rep.body));
  assert.equal(H.renown(), before + price);
});
