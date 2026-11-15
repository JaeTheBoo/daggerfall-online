// The page's side of a pocket the home rolls (src/systems/pocketHome.js): where the server counts Pickpocket and the
// game server rolls no pocket of the one met (no socket open, a room not its, a foe it does not hold), the page asks
// the home and shows its roll, casting no die of its own and adding no coin; with no answer nothing shows. Where the
// page counts the skills it rolls its own as before.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { activateMobileEnemy } from '../../src/player/mobileEnemyActivate.js';
import { pocketHeld, askHomePocket } from '../../src/systems/pocketHome.js';
import { setPracticeHome } from '../../src/systems/practiceDoor.js';
import { setStockHome } from '../../src/systems/stockLists.js';
import { holdAllSkills } from '../../src/net/realm/saveOwners.js';

const dice = () => {
  throw new Error('the page cast a die');
};
const settle = () => new Promise((r) => setImmediate(r));

/** The home's session, answering each pocket with `answer`, and the asks it heard. */
function homeSession(/** @type {any} */ answer) {
  /** @type {any[]} */
  const asked = [];
  return { asked, pocket: async (/** @type {string} */ m, /** @type {number | undefined} */ lv) => (asked.push({ m, lv }), answer) };
}
const held = (/** @type {any} */ session) => {
  setPracticeHome(true);
  holdAllSkills(true);
  setStockHome(session, {});
};
const clean = () => {
  setPracticeHome(false);
  holdAllSkills(false);
  setStockHome(null);
};

test("a foe the game server does not hold, where the server counts Pickpocket: the home's roll is shown and the page casts no die (mutants: the home not asked; the page's own roll)", async (t) => {
  t.after(clean);
  const s = homeSession({ ok: true, got: true, g: 5 });
  held(s);
  assert.equal(pocketHeld(), true);
  const player = { level: 5, skills: Array(35).fill(5), goldPieces: 0, items: [] };
  /** @type {string[]} */
  const said = [];
  const foe = { entity: { isClass: true, level: 3 }, ai: { isHostile: true } };
  assert.equal(activateMobileEnemy(foe, 1, 'steal', player, { hud: (m) => said.push(m), modal: (m) => said.push(m), rolls: dice }), true);
  assert.equal(said.length, 0, 'nothing before the home rolls');
  await settle();
  assert.deepEqual(s.asked.map((a) => a.lv), [3], "the foe's level named");
  assert.equal(said.length, 1);
  assert.match(said[0], /5 gold/);
  assert.equal(player.goldPieces, 0, "the home's coin comes as its change, none of the page's");
});

test('no answer from the home shows nothing and rolls nothing; a person asks with no level (mutants: a fallback roll)', async (t) => {
  t.after(clean);
  const s = homeSession({ ok: false, why: 'offline' });
  held(s);
  assert.equal(await askHomePocket({ person: { _talkSeed: 9 } }), null);
  assert.equal(s.asked[0].lv, undefined);
  const player = { level: 5, skills: Array(35).fill(5), goldPieces: 0, items: [] };
  /** @type {string[]} */
  const said = [];
  const foe = { entity: { isClass: true, level: 3 }, ai: { isHostile: true } };
  assert.equal(activateMobileEnemy(foe, 1, 'steal', player, { hud: (m) => said.push(m), modal: (m) => said.push(m), rolls: dice }), true);
  await settle();
  assert.deepEqual([said.length, player.goldPieces], [0, 0]);
  setStockHome(null);
  assert.equal(await askHomePocket({ person: {} }), null, 'no home, no pocket');
});

test('where the page counts the skills it rolls its own pocket as before (mutants: the setting not read)', () => {
  assert.equal(pocketHeld(), false);
  const seq = [0, 0.99, 0.5];
  const player = { level: 5, skills: Array(35).fill(100), goldPieces: 0, items: [] };
  const foe = { entity: { isClass: true, level: 3 }, ai: { isHostile: true } };
  assert.equal(activateMobileEnemy(foe, 1, 'steal', player, { hud: () => {}, modal: () => {}, rolls: () => seq.shift() ?? 0 }), true);
  assert.equal(player.goldPieces, 4);
});
