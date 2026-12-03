// A raid's regard where the server holds the guilds and the home's claims are `on`: the home's once-a-raid record is
// on its held clock, so a home restarted gives no second grant (server/src/raidRegard.js raidsGiven), and a tell the
// home did not keep stays owed on the cleansed ledger and is told again at the cell's next word on that raid, with no
// timer (raidRegardOwed). Played through the real home, vault, account service and judge.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { judgePlaceFiles } from '../../game-server/src/judgePlaces.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { claimModeNow, askHome } from '../../server/src/characterHome.js';
import { tellRaidRegard, raidRegardOwed, raidsGiven, clockRaided, RAIDS_KEPT } from '../../server/src/raidRegard.js';
import { GUILD_FACTION_IDS } from '../../src/systems/guild/guildFactions.js';
import { ensureFactionRep } from '../../src/systems/faction/factionRep.js';
import { holdGroups } from '../../src/net/realm/heldGroups.js';
import { heldOf, newHeld } from '../../src/net/realm/heldClock.js';
import { PIXEL_UNITS } from '../../src/net/wire.js';
import { standHome } from '../homeHarness.mjs';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const judgeCtx = skip ? null : await judgeSetup({ arena2: ARENA2 });
const dict = skip ? null : judgePlaceFiles(/** @type {string} */ (ARENA2)).factions.factionDict;
const FIGHTERS = GUILD_FACTION_IDS.FightersGuild;
const settle = async () => {
  for (let n = 0; n < 60; n++) await new Promise((r) => setImmediate(r));
};
const repOf = (/** @type {any} */ save, /** @type {number} */ f) => save.factionRep.rep[save.factionRep.ids.indexOf(f)] ?? 0;
const bound = (/** @type {string} */ ci, /** @type {string} */ sub) => ({ ci, sub, id: ci, pose: { x: 200 * PIXEL_UNITS + 5, z: (499 - 300) * PIXEL_UNITS + 5 } });

async function homeOn() {
  const e = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }), { goldPieces: 100, items: [], guildMemberships: { mortal: {}, vampire: {} } });
  if (dict) ensureFactionRep(e, dict);
  const A = await standHome('on', snapshotPlayer(e));
  A.env.OWN_MODE = 'guilds:server';
  claimModeNow(A.env);
  A.env.GS_JUDGE_KEY = 'k'.repeat(40);
  A.env.JUDGE = { fetch: async (/** @type {Request} */ req) => Response.json(judgeBody(new Uint8Array(await req.arrayBuffer()), /** @type {any} */ (judgeCtx)).body) };
  return A;
}

test('the record of raids given is a held clock field, the newest kept, and read back as the clock is (mutants: the record not kept; not bounded)', () => {
  let clock = /** @type {any} */ (newHeld());
  for (let n = 0; n < RAIDS_KEPT + 3; n++) clock = clockRaided(clock, `17:5:${100 + n}`);
  const h = { heldClock: heldOf(JSON.parse(JSON.stringify(clock))) };
  assert.equal(raidsGiven(h).length, RAIDS_KEPT);
  assert.equal(raidsGiven(h).at(-1), `17:5:${100 + RAIDS_KEPT + 2}`);
  assert.deepEqual(raidsGiven({ heldClock: heldOf({ ...newHeld(), rd: ['not a key', 7] }) }), []);
});

test("honest: a raid's regard is given once, and a home restarted over the same record gives no second grant (mutants: the record in memory alone)", { skip }, async (t) => {
  t.after(() => holdGroups([]));
  const X = await homeOn();
  const me = X.a.character;
  assert.deepEqual(await askHome(X.env, me, { t: 'raid', w: '17:5:100' }), { ok: true });
  assert.equal(repOf(X.kept(), FIGHTERS), 3);
  // the home's record kept, a new home over its storage, as after the relay stops
  await X.home._keep(true);
  const back = await X.restart();
  X.homes.set(me, back.home);
  assert.deepEqual(await askHome(X.env, me, { t: 'raid', w: '17:5:100' }), { ok: true, again: true }, 'a cheat that asks again after a restart');
  assert.equal(repOf(JSON.parse(back.home.held.save), FIGHTERS), 3);
});

test("a tell the home did not keep stays owed on the cleansed ledger and is told again at the cell's next word, once kept no more (mutants: the owed not kept; not told again; told again once kept)", { skip }, async (t) => {
  t.after(() => holdGroups([]));
  const X = await homeOn();
  const me = X.a.character;
  // the home cannot be reached at the cleanse: its tell is lost
  const real = X.env.CHARACTERS;
  let down = true;
  const env = { ...X.env, CHARACTERS: { idFromName: real.idFromName, get: (/** @type {string} */ id) => (down ? { fetch: async () => new Response('{}', { status: 503 }) } : real.get(id)) } };
  /** @type {any[]} */
  const saved = [];
  const room = { env, _all: () => new Map([[{}, bound(me, 'sub-a')]]), _raidSave: async (/** @type {any} */ led) => saved.push(structuredClone(led)) };
  const led = /** @type {any} */ ({ key: '17:5:100', px: 200, py: 300, cl: { at: 1, top: [], n: 1 } });
  assert.deepEqual(tellRaidRegard(room, led, [['sub-a', {}]]), [me]);
  await settle();
  assert.deepEqual(led.ho, [me], 'owed');
  assert.deepEqual(saved.at(-1)?.ho, [me], 'and kept with the ledger');
  assert.equal(repOf(X.kept(), FIGHTERS), 0);
  // the next word on that raid: the home is back, and the tell is kept
  down = false;
  assert.deepEqual(raidRegardOwed(room, led), [me]);
  await settle();
  await settle();
  assert.equal(repOf(X.kept(), FIGHTERS), 3);
  assert.deepEqual(led.ho, []);
  assert.deepEqual(saved.at(-1)?.ho, []);
  assert.deepEqual(raidRegardOwed(room, led), [], 'none owed: no tell');
  assert.deepEqual(raidRegardOwed(room, { ...led, cl: undefined, ho: [me] }), [], 'a raid not cleansed owes none');
});
