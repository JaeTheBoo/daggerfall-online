// A pocket's coin where the server counts every skill (`ownMode` `skills:server`): the game server rolls a pocket
// (game-server/src/seatDeeds.js) and its coin reaches the home as the rooms' loot does, so a `pick` gold claim the page
// makes is none of it. Under claims `on` the home pays it nothing; under `log` it pays and counts it; where the page
// counts the skills a pick is paid as before. Played through the real home and vault; the sockets are fakes.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { claimModeNow } from '../../server/src/characterHome.js';
import { picksUnjudged } from '../../server/src/homeTheft.js';
import { holdAllSkills } from '../../src/net/realm/saveOwners.js';
import { standHome } from '../homeHarness.mjs';

const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const sheet = () => Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }), { goldPieces: 100, items: [] });

async function homeIn(/** @type {string} */ claims, /** @type {string | undefined} */ mode) {
  const A = await standHome(claims, snapshotPlayer(sheet()));
  if (mode) A.env.OWN_MODE = mode;
  claimModeNow(A.env);
  let q = 0;
  const gain = async (/** @type {any[]} */ cs) => {
    await A.send({ t: 'gain', q: ++q, cs });
    return A.ws.last('gained');
  };
  return { ...A, gain };
}

test("a pocket's coin is the game server's where the server counts every skill: a pick the page claims is refused under `on`, paid and counted under `log`, and paid as before where the page counts the skills (mutants: the pick not refused; refused where the page counts them; the finding not counted)", async (t) => {
  t.after(() => holdAllSkills(false));
  const pick = (/** @type {number} */ n) => ({ i: U(n), k: 'pick', c: 5 });
  holdAllSkills(true);
  assert.deepEqual(picksUnjudged([pick(1), { i: U(2), k: 'misc', c: 5 }]).map((c) => c.i), [U(1)]);
  const on = await homeIn('on', 'skills:server');
  // the claim beside it is one the home still pays on the page's word: a nameless one pays nothing where it holds the rules
  const r = await on.gain([pick(3), { i: U(4), k: 'take', c: 5 }]);
  assert.deepEqual(r.rs.map((/** @type {any} */ x) => [x.i, x.c, x.why]), [[U(4), 5, undefined], [U(3), 0, 'kind']]);
  assert.match(JSON.stringify(on.home.held.flags), /"pick-held"/, 'the finding counted');
  const log = await homeIn('log', 'skills:server');
  const l = await log.gain([pick(5)]);
  assert.equal(l.rs[0].c, 5, 'the home only watches');
  assert.match(JSON.stringify(log.home.held.flags), /"log-pick-held"/);
  holdAllSkills(false);
  assert.deepEqual(picksUnjudged([pick(6)]), [], 'the page counts the skills');
  const page = await homeIn('on', undefined);
  assert.equal((await page.gain([pick(7)])).rs[0].c, 5);
});
