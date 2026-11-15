// A quest's lesson through a character's home (server/src/homeSkills.js lessonUnowed): while every skill slot is the
// server's, a lesson is refused before the judge, since only a quest's word owes one and the server judges no quest's
// end; under page the judge tallies the lesson's session as before. Over the real home, the real vault and the
// server's own judge (game-server/src/actVerdict.js).
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { standHome } from '../homeHarness.mjs';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { holdAllSkills } from '../../src/net/realm/saveOwners.js';
import { SKILLS } from '../../src/systems/skills.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';

const judgeCtx = await judgeSetup();
const settle = async () => {
  for (let n = 0; n < 40; n++) await new Promise((r) => setImmediate(r));
};

/** A played character, every skill at 30. */
const sheet = () =>
  Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }), { items: [], skills: Array.from({ length: 35 }, () => 30), chargenDone: true });

/** A home under `mode` with claims on and the server's judge; `ask` an act as the page asks it. */
async function homeIn(/** @type {string | undefined} */ mode) {
  const A = await standHome('on', snapshotPlayer(sheet()));
  if (mode) A.env.OWN_MODE = mode;
  A.env.GS_JUDGE_KEY = 'k'.repeat(40);
  A.env.JUDGE = { fetch: async (/** @type {Request} */ req) => Response.json(judgeBody(new Uint8Array(await req.arrayBuffer()), /** @type {any} */ (judgeCtx)).body) };
  const ask = async (/** @type {string} */ k, /** @type {any} */ a) => {
    await A.send({ t: 'do', n: 1, k, a });
    await settle();
    return A.ws.all('did').find((f) => f.n === 1);
  };
  return { ...A, ask };
}

test('skills:server: a lesson no quest of the server\'s owes is refused and tallies nothing; under page the judge tallies its session as before (mutants: the lesson let through; the door unasked)', async (t) => {
  t.after(() => holdAllSkills(false));
  const H = await homeIn('skills:server');
  const was = H.kept().skillUses?.[SKILLS.Archery] ?? 0;
  const no = await H.ask('lesson', { k: SKILLS.Archery });
  assert.deepEqual([no?.ok, no?.why], [false, 'lesson'], JSON.stringify(no));
  assert.equal(H.kept().skillUses?.[SKILLS.Archery] ?? 0, was);
  holdAllSkills(false);
  const P = await homeIn(undefined);
  const before = P.kept().skillUses?.[SKILLS.Archery] ?? 0;
  const ok = await P.ask('lesson', { k: SKILLS.Archery });
  assert.equal(ok?.ok, true, JSON.stringify(ok));
  assert.ok((P.kept().skillUses?.[SKILLS.Archery] ?? 0) > before, 'the session tallied');
});
