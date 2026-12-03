// Every faction's regard held by the server (`ownMode` `guilds:server,standing:server`; net/realm/standingReps.js):
// a raid's cleanse the relay saw gives the region's People what Daggerfall's GrantReputation gives, a quest's end its
// questor's tree, and a week of the world's calendar a standing below zero a point back; a page's own word on any
// faction's regard is refused at its checkpoint. Played through the real home, vault, account service and judge.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { judgePlaceFiles } from '../../game-server/src/judgePlaces.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { claimModeNow, askHome } from '../../server/src/characterHome.js';
import { tellRaidRegard } from '../../server/src/raidRegard.js';
import { GUILD_FACTION_IDS } from '../../src/systems/guild/guildFactions.js';
import { ensureFactionRep, setReputation } from '../../src/systems/faction/factionRep.js';
import { getPeopleOfCurrentRegion } from '../../src/systems/talk/talk.js';
import { holdGroups } from '../../src/net/realm/heldGroups.js';
import { applyServerFields } from '../../src/systems/serverFields.js';
import { GUILD_REP_FACTIONS } from '../../src/net/realm/guildReps.js';
import { RAID_PEOPLE_REP } from '../../src/systems/raidingParties.js';
import { NORMALIZE_INTERVAL_MINUTES, RECOVERY_INTERVAL_MINUTES } from '../../src/systems/court.js';
import {
  allRepsOver,
  standingHeld,
  standingDrift,
  standingDrifted,
  STANDING_RECOVERY_MINUTES,
  STANDING_WALK_MINUTES,
} from '../../src/net/realm/standingReps.js';
import { heldOf } from '../../src/net/realm/heldClock.js';
import { sharedClassicMinutes, wallMsForClassicMinutes } from '../../src/net/wire.js';
import { PIXEL_UNITS } from '../../src/net/wire.js';
import { standHome } from '../homeHarness.mjs';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const judgeCtx = skip ? null : await judgeSetup({ arena2: ARENA2 });
const dict = skip ? null : judgePlaceFiles(/** @type {string} */ (ARENA2)).factions.factionDict;
const FIGHTERS = GUILD_FACTION_IDS.FightersGuild;
const DAGGERFALL = 17;
const PEOPLE = skip ? 0 : getPeopleOfCurrentRegion(dict, DAGGERFALL).id;
const BOTH = 'guilds:server,standing:server';
const settle = async () => {
  for (let n = 0; n < 40; n++) await new Promise((r) => setImmediate(r));
};
const sheet = (/** @type {Record<number, number>} */ reps = {}) => {
  const e = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }), {
    goldPieces: 100, items: [], guildMemberships: { mortal: {}, vampire: {} },
  });
  const store = /** @type {any} */ (ensureFactionRep(e, dict));
  for (const [f, n] of Object.entries(reps)) setReputation(store, Number(f), n);
  return e;
};
const repOf = (/** @type {any} */ save, /** @type {number} */ f) => save.factionRep.rep[save.factionRep.ids.indexOf(f)] ?? 0;
const bound = (/** @type {string} */ ci, /** @type {string} */ sub, /** @type {number} */ px, /** @type {number} */ py) => ({
  ci, sub, id: ci, pose: { x: px * PIXEL_UNITS + 5, z: (499 - py) * PIXEL_UNITS + 5 },
});
const cellOf = (/** @type {any} */ env, /** @type {any[]} */ binds) => ({ env, _all: () => new Map(binds.map((b, i) => [{ i }, b])) });

async function homeIn(/** @type {string | undefined} */ mode, reps = {}) {
  const A = await standHome('on', snapshotPlayer(sheet(reps)));
  if (mode) A.env.OWN_MODE = mode;
  claimModeNow(A.env);
  A.env.GS_JUDGE_KEY = 'k'.repeat(40);
  A.env.JUDGE = { fetch: async (/** @type {Request} */ req) => Response.json(judgeBody(new Uint8Array(await req.arrayBuffer()), /** @type {any} */ (judgeCtx)).body) };
  return A;
}
const free = () => holdGroups([]);

test('every regard over a store: each faction the server holds, the flags and powers the page\'s; held only beside the guilds (mutants: a faction not read; held alone)', (t) => {
  t.after(free);
  const page = { ids: [1000, FIGHTERS, 1001], rep: [3, 1, 7], power: [9, 9, 9] };
  const home = { ids: [FIGHTERS, 1000, 1001], rep: [12, 0, -4], power: [1, 1, 1] };
  assert.deepEqual(allRepsOver(page, home), { ids: [1000, FIGHTERS, 1001], rep: [0, 12, -4], power: [9, 9, 9] });
  const same = { ...page, rep: [0, 12, -4] };
  assert.equal(allRepsOver(same, home), same);
  assert.equal(allRepsOver(null, home), null);
  holdGroups(['standing']);
  assert.equal(standingHeld(), false, 'alone it holds nothing');
  holdGroups(['guilds', 'standing']);
  assert.equal(standingHeld(), true);
});

test("the drift on the world's calendar: a week gives a standing below zero a point back, 112 days takes one from a standing above zero; the first fold marks the minute (mutants: the recovery not paid; the walk not paid; the mark not kept)", (t) => {
  t.after(free);
  assert.deepEqual([STANDING_RECOVERY_MINUTES, STANDING_WALK_MINUTES], [RECOVERY_INTERVAL_MINUTES, NORMALIZE_INTERVAL_MINUTES]);
  const store = { ids: [1, 2, 3], rep: [-5, 4, 0], flags: [0, 0, 0] };
  const W = STANDING_RECOVERY_MINUTES;
  assert.equal(standingDrift(store, W + 1, 2 * W), store, 'no boundary crossed');
  assert.deepEqual(standingDrift(store, W, 3 * W).rep, [-3, 4, 0], 'two weeks: two points back');
  assert.deepEqual(standingDrift(store, STANDING_WALK_MINUTES - 1, STANDING_WALK_MINUTES + 1).rep, [-4, 3, 0], "the walk's boundary is a week's too");
  assert.deepEqual(standingDrift(store, 0, 100 * W).rep, [0, 0, 0], 'never past zero');
  holdGroups(['guilds', 'standing']);
  const f = { save: { factionRep: store }, held: { minutes: 0, seconds: 0 } };
  assert.equal(standingDrifted(f, 5 * W), false, 'the first fold marks the minute');
  assert.equal(/** @type {any} */ (f.held).sd, 5 * W);
  assert.equal(standingDrifted(f, 7 * W), true);
  assert.deepEqual(f.save.factionRep.rep, [-3, 4, 0]);
  assert.equal(heldOf({ minutes: 1, seconds: 1, sd: 7 * W })?.sd, 7 * W, 'the held clock keeps the mark');
  holdGroups(['guilds']);
  const g = { save: { factionRep: store }, held: { minutes: 0, seconds: 0, sd: W } };
  assert.equal(standingDrifted(g, 9 * W), false, 'the guilds alone: no drift of the home\'s');
});

test("honest: a raid defended pays the region's People where every regard is held, and the page's own grant is told back over; under the guilds alone the People stay the page's (mutants: the held regard not kept from the judge)", { skip }, async (t) => {
  t.after(free);
  const X = await homeIn(BOTH);
  const me = X.a.character;
  tellRaidRegard(cellOf(X.env, [bound(me, 'sub-a', 200, 300)]), { key: '17:5:100', px: 200, py: 300 }, [['sub-a', {}]]);
  await settle();
  await settle();
  assert.deepEqual([repOf(X.kept(), PEOPLE), repOf(X.kept(), FIGHTERS)], [RAID_PEOPLE_REP, 3]);
  // the page's checkpoint carries its own grant; the home's stands
  const page = structuredClone(X.kept().factionRep);
  page.rep[page.ids.indexOf(PEOPLE)] = RAID_PEOPLE_REP;
  assert.equal(repOf(await X.checkpoint({ ...X.kept(), factionRep: page }), PEOPLE), RAID_PEOPLE_REP);
  const G = await homeIn('guilds:server');
  tellRaidRegard(cellOf(G.env, [bound(G.a.character, 'sub-a', 200, 300)]), { key: '17:5:101', px: 200, py: 300 }, [['sub-a', {}]]);
  await settle();
  await settle();
  assert.deepEqual([repOf(G.kept(), PEOPLE), repOf(G.kept(), FIGHTERS)], [0, 3], "the guilds' alone");
});

test("honest: a quest's success moves its questor's tree on the home's save, the factions past the guilds' twenty-two kept (mutants: the held regard not kept from the judge)", { skip }, async (t) => {
  t.after(free);
  const X = await homeIn(BOTH);
  const before = structuredClone(X.kept().factionRep);
  const ready = X.ws.last('ready').qs;
  await X.send({ t: 'quest', q: 1, k: 'take', s: 'M0B00Y16', n: ready.n, f: FIGHTERS, rp: 1000 });
  // ended before the server saw its giant fall: nothing
  await X.send({ t: 'quest', q: 2, k: 'end', s: 'M0B00Y16', ok: 1 });
  assert.equal(repOf(X.kept(), FIGHTERS), 0, 'no steps seen, no regard');
  await X.send({ t: 'quest', q: 3, k: 'take', s: 'M0B00Y16', n: ready.n + 1, f: FIGHTERS, rp: 1000 });
  await X.home._events('f'.repeat(16), [{ s: 1, ci: X.a.character, k: 'kill', t: 16, l: 9 }]);
  await X.send({ t: 'quest', q: 4, k: 'end', s: 'M0B00Y16', ok: 1 });
  const after = X.kept().factionRep;
  assert.equal(repOf(X.kept(), FIGHTERS), 5);
  const moved = after.ids.filter((/** @type {number} */ f, /** @type {number} */ i) => after.rep[i] !== before.rep[before.ids.indexOf(f)]);
  assert.ok(moved.some((/** @type {number} */ f) => !GUILD_REP_FACTIONS.includes(f)), `a faction past the twenty-two moved: ${moved}`);
});

test("cheats refused where every regard is held: a page that writes a People's regard, a guild's, or a hated faction back to zero keeps the home's; an end with no take moves nothing; under the guilds alone the People are the page's (mutants: the page's regard taken)", { skip }, async (t) => {
  t.after(free);
  const X = await homeIn(BOTH, { [PEOPLE]: -20, [FIGHTERS]: 4 });
  const forged = structuredClone(X.kept().factionRep);
  forged.rep[forged.ids.indexOf(PEOPLE)] = 60;
  forged.rep[forged.ids.indexOf(FIGHTERS)] = 90;
  const save = await X.checkpoint({ ...X.kept(), factionRep: forged });
  assert.deepEqual([repOf(save, PEOPLE), repOf(save, FIGHTERS)], [-20, 4]);
  await X.send({ t: 'quest', q: 9, k: 'end', s: 'M0B00Y16', ok: 1 });
  assert.deepEqual([repOf(X.kept(), PEOPLE), repOf(X.kept(), FIGHTERS)], [-20, 4], 'no take, no regard');
  assert.deepEqual(await askHome(X.env, X.a.character, { t: 'raid', w: 's.ev1' }), { error: 'body' }, 'no raid of its own word');
  const G = await homeIn('guilds:server', { [PEOPLE]: -20 });
  const page = structuredClone(G.kept().factionRep);
  page.rep[page.ids.indexOf(PEOPLE)] = 60;
  assert.equal(repOf(await G.checkpoint({ ...G.kept(), factionRep: page }), PEOPLE), 60, "the guilds alone: the People are the page's as before");
});

test("honest: the home's own fold pays a hated faction its weeks back on the world's calendar, where every regard is held (mutants: the fold pays no drift)", { skip }, async (t) => {
  t.after(free);
  const X = await homeIn(BOTH, { [PEOPLE]: -20 });
  const h = X.home.held;
  // the first fold stands a day past a week's turn of the world's calendar, so the fifteen days after it cross two
  // turns whatever the hour the test runs at
  const week = 7 * 1440;
  const start = (Math.floor(sharedClassicMinutes(Date.now()) / week) + 1) * week + 1440;
  let at = wallMsForClassicMinutes(start);
  t.mock.method(Date, 'now', () => at);
  assert.equal(X.home._fold(h, true), true, 'the first fold marks the minute');
  at = wallMsForClassicMinutes(start + 15 * 1440);
  X.home._fold(h, true);
  assert.equal(repOf(JSON.parse(h.save), PEOPLE), -18, 'two weeks crossed: two points back');
});

test("the page writes every held regard of an answer where standing is held, the guilds' alone where it is not (mutants: the setter's store the guilds' alone)", (t) => {
  t.after(free);
  const row = () => ({ rep: 0, flags: 0, power: 0 });
  const e = /** @type {any} */ ({ factionRep: { dict: new Map([[FIGHTERS, row()], [1000, { ...row(), rep: 3 }]]) } });
  const told = { factionRep: { ids: [FIGHTERS, 1000], rep: [9, -9], flags: [0, 0], power: [0, 0] } };
  holdGroups(['guilds']);
  applyServerFields(e, told);
  assert.deepEqual([e.factionRep.dict.get(FIGHTERS).rep, e.factionRep.dict.get(1000).rep], [9, 3]);
  holdGroups(['guilds', 'standing']);
  applyServerFields(e, told);
  assert.deepEqual([e.factionRep.dict.get(FIGHTERS).rep, e.factionRep.dict.get(1000).rep], [9, -9]);
});
