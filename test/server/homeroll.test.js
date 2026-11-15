// The Roll where the server holds the guilds (`ownMode` `guilds:server`): the home's save is the character's standing
// with the twenty-two, and the account service's Roll follows it (server-account/src/rollServed.js). Each commit that
// lands, the home tells the vault its twenty-two; what the service credits itself waits as a line the home lays on its
// save once. A page's claim credits none. Played through the real home, vault and account service; the home's state
// and socket are fakes, and the Roll is seeded in the service's tables as a page's first read would seed it.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { claimModeNow } from '../../server/src/characterHome.js';
import { rollTell, rollToldOf, rollGivenLaid, rollTakenOf } from '../../server/src/homeRoll.js';
import { rollServed, rollClaimOf } from '../../server-account/src/rollServed.js';
import { GUILD_REP_FACTIONS } from '../../src/net/realm/guildReps.js';
import { GUILD_FACTION_IDS } from '../../src/systems/guild/guildFactions.js';
import { holdGroups } from '../../src/net/realm/heldGroups.js';
import { rollEntityDoors } from '../../src/net/npcRollTracker.js';
import { standHome } from '../homeHarness.mjs';

const FIGHTERS = GUILD_FACTION_IDS.FightersGuild;
const MAGES = GUILD_FACTION_IDS.MagesGuild;
const settle = async () => {
  for (let n = 0; n < 40; n++) await new Promise((r) => setImmediate(r));
};
/** A saved faction store holding the twenty-two and one faction past them, `reps` their regard. */
const packed = (/** @type {Record<number, number>} */ reps) => {
  const ids = [...GUILD_REP_FACTIONS, 9001];
  return { ids, rep: ids.map((f) => reps[f] ?? 0), flags: ids.map(() => 0), power: ids.map(() => 0) };
};
const repOf = (/** @type {any} */ save, /** @type {number} */ f) => save.factionRep.rep[save.factionRep.ids.indexOf(f)];

test("the Roll's law where the home holds the standing: the word read as the homes read it, a page's claim crediting none, a commit's twenty-two told, and a line laid once within Daggerfall's bounds (mutants: the word not read; the claim's regard kept; a line laid twice; the bounds not kept; another faction's line laid)", () => {
  assert.deepEqual([rollServed({ OWN_MODE: 'skills:server, guilds : server' }), rollServed({ OWN_MODE: 'guilds:page' }), rollServed({ OWN_MODE: 'server' }), rollServed({})], [true, false, false, false]);
  const body = { character: 'c', deltas: { [FIGHTERS]: 5 }, members: null };
  assert.deepEqual(rollClaimOf({ OWN_MODE: 'guilds:server' }, body), { ...body, deltas: {} });
  assert.equal(rollClaimOf({ OWN_MODE: 'guilds:page' }, body), body);
  const save = { factionRep: packed({ [FIGHTERS]: 10, [MAGES]: 99, 9001: 50 }), held: { minutes: 0, seconds: 0, rg: 7 } };
  const told = rollToldOf(save);
  assert.equal(told.g, 7);
  assert.equal(told.f.length, 22);
  assert.deepEqual(told.f.find(([f]) => f === FIGHTERS), [FIGHTERS, 10]);
  assert.equal(told.f.some(([f]) => f === 9001), false, 'the twenty-two alone');
  assert.equal(rollTakenOf({ minutes: 0, seconds: 0 }), 0);
  const laid = rollGivenLaid(save, 7, [[6, FIGHTERS, 2], [8, FIGHTERS, 2], [9, MAGES, 2], [10, 9001, 2], [11, FIGHTERS, -200]]);
  assert.equal(laid?.last, 11);
  assert.deepEqual([repOf(laid?.save, FIGHTERS), repOf(laid?.save, MAGES), repOf(laid?.save, 9001)], [-100, 100, 50]);
  assert.equal(rollGivenLaid(save, 11, [[6, FIGHTERS, 2], [11, FIGHTERS, 2]]), null, 'none new');
  assert.equal(repOf(rollGivenLaid(save, 7, [[7, FIGHTERS, 2], [8, FIGHTERS, 3]])?.save, FIGHTERS), 13, 'a line taken is not laid again');
});

test("the page where the home holds the guilds: the Roll's word is not laid on the character, which the home's word reaches (mutants: the Roll's word laid)", (t) => {
  t.after(() => holdGroups([]));
  const row = () => ({ rep: 10, flags: 0, power: 0 });
  const entity = { factionRep: { dict: new Map([[FIGHTERS, row()]]) } };
  const doors = rollEntityDoors(() => entity);
  holdGroups(['guilds']);
  doors.write({ [FIGHTERS]: 50 });
  assert.equal(entity.factionRep.dict.get(FIGHTERS).rep, 10);
  holdGroups([]);
  doors.write({ [FIGHTERS]: 50 });
  assert.equal(entity.factionRep.dict.get(FIGHTERS).rep, 50, "the page's Roll as before");
});

test("a commit that lands where the home holds the guilds: the Roll is set to its twenty-two with the service's lines not yet taken, the home lays each line on its save once, and the next commit lets them go; where the page holds the guilds nothing is told (mutants: the commit not told; the lines not counted in the Roll; a line laid twice; the taken line not kept; the lines never let go; told where the page holds them)", async (t) => {
  t.after(() => holdGroups([]));
  const A = await standHome('log', { factionRep: packed({ [FIGHTERS]: 10, [MAGES]: 4 }) });
  A.env.OWN_MODE = 'guilds:server';
  A.S.env.OWN_MODE = 'guilds:server';
  claimModeNow(A.env);
  const db = A.S.env.DB._raw;
  const ci = A.a.character;
  const player = db.prepare('SELECT player FROM realm_characters WHERE id = ?').get(ci).player;
  db.prepare('INSERT INTO npc_roll_heads (char_id, player, cap, seq, tag, seeded_at, updated_at) VALUES (?, ?, 100, 1, NULL, 1, 1)').run(ci, player);
  for (const f of GUILD_REP_FACTIONS) db.prepare('INSERT INTO npc_roll (char_id, faction_id, player, rep, owed) VALUES (?, ?, ?, ?, ?)').run(ci, f, player, f === MAGES ? 30 : 0, 5);
  // a hall writ's credit, as the service writes it beside the Roll's own
  db.prepare('INSERT INTO npc_roll_given (char_id, player, faction_id, amount, at) VALUES (?, ?, ?, 2, 1)').run(ci, player, FIGHTERS);
  const roll = (/** @type {number} */ f) => db.prepare('SELECT rep, owed FROM npc_roll WHERE char_id = ? AND faction_id = ?').get(ci, f);
  const commit = async () => {
    A.home.held.dirty = true;
    await A.home._flush();
    await settle();
    await settle();
  };
  await commit();
  assert.deepEqual({ ...roll(FIGHTERS) }, { rep: 12, owed: 0 }, "the home's ten and the writ's two");
  assert.deepEqual({ ...roll(MAGES) }, { rep: 4, owed: 0 }, "the home's word over the Roll's own");
  assert.equal(repOf(A.kept(), FIGHTERS), 12, 'the line laid on the save held');
  assert.ok(rollTakenOf(A.home.held.heldClock) > 0, 'the line it took kept');
  // a page's claim through the service's door credits none of its regard
  A.S.env.CHAPTERS_OPEN = 'on';
  const lease = db.prepare('SELECT lease FROM realm_characters WHERE id = ?').get(ci).lease;
  const claimed = await A.S.call('/v1/chapters/claim', { character: ci, lease, rid: 'claim-000001', deltas: { [FIGHTERS]: 5 }, members: null }, A.a.secret);
  assert.equal(claimed.status, 200, JSON.stringify(claimed.body));
  assert.equal(roll(FIGHTERS).rep, 12, 'none of the claim');
  await commit();
  await commit();
  assert.equal(repOf(A.kept(), FIGHTERS), 12, 'once');
  assert.equal(roll(FIGHTERS).rep, 12);
  assert.equal(db.prepare('SELECT COUNT(*) AS n FROM npc_roll_given WHERE char_id = ?').get(ci).n, 0, 'let go once a commit holds it');
  // where the page holds the guilds the home tells nothing, and the vault refuses the word
  holdGroups([]);
  db.prepare('UPDATE npc_roll SET rep = 77 WHERE char_id = ? AND faction_id = ?').run(ci, FIGHTERS);
  rollTell(A.home, A.home.held, A.home.held.save);
  await settle();
  assert.equal(roll(FIGHTERS).rep, 77);
  A.S.env.OWN_MODE = 'guilds:page';
  holdGroups(['guilds']);
  rollTell(A.home, A.home.held, A.home.held.save);
  await settle();
  assert.equal(roll(FIGHTERS).rep, 77, "the service's own mode read");
});
