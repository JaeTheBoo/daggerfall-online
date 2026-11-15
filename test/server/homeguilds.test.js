// A guild's walk-in join where the server holds the guilds (`ownMode` `guilds:server`; systems/guildActs.js): the
// judge asks Daggerfall's own test of the save the home holds and writes the membership; the memberships and the
// reputation are then the server's, so a checkpoint never writes them, and the home tells the page its own. Played
// through the real home, vault, account service and judge; the home's state and sockets are fakes.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { claimModeNow } from '../../server/src/characterHome.js';
import { standHome } from '../homeHarness.mjs';
import { GUILD_RULES } from '../../src/systems/guildActs.js';
import { GUILD_FACTION_IDS } from '../../src/systems/guild/guildFactions.js';
import { GUILDS, joinGuild } from '../../src/systems/guild/guilds.js';
import { holdGroups, groupsHeard } from '../../src/net/realm/heldGroups.js';
import { heldPageField } from '../../src/net/realm/saveOwners.js';
import { setActHome } from '../../src/systems/realmActs.js';
import { installGuildJoinAsk } from '../../src/systems/guildHeld.js';
import { applyServerFields } from '../../src/systems/serverFields.js';
import { judgePlaceFiles } from '../../game-server/src/judgePlaces.js';
import { ensureFactionRep, getReputation, setReputation } from '../../src/systems/faction/factionRep.js';
import { guildRepsOver, GUILD_REP_FACTIONS } from '../../src/net/realm/guildReps.js';
import { DIVINES } from '../../src/systems/guild/guildFactions.js';
import { donateThroughHome } from '../../src/systems/serviceAsk.js';
import { updateRank } from '../../src/systems/guild/guilds.js';
import { regardMovesOf, regardLinesOf } from '../../game-server/src/questRegard.js';
import { questLines } from '../../game-server/src/questRolls.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const judgeCtx = skip ? null : await judgeSetup({ arena2: ARENA2 });
const dict = skip ? null : judgePlaceFiles(/** @type {string} */ (ARENA2)).factions.factionDict;
const HALL = `interior:m233992630.${266 + 3 * 0x1000000}`;
/** Charing's temple as a page with both town packs keys it: a gift is a temple's. */
const TEMPLE = `interior:m4326545.${0x1020d + 3 * 0x1000000}`;
const FIGHTERS = GUILD_FACTION_IDS.FightersGuild;
const settle = async () => {
  for (let n = 0; n < 40; n++) await new Promise((r) => setImmediate(r));
};
/** A character whose every skill stands at `v`, with no memberships. */
const sheetOf = (/** @type {number} */ v) =>
  Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }), {
    goldPieces: 1000, items: [], skills: Array.from({ length: 35 }, () => v), guildMemberships: { mortal: {}, vampire: {} },
  });
const fighters = (/** @type {any} */ save) => save?.guildMemberships?.mortal?.[GUILDS.FightersGuild.guildGroup] ?? null;

async function homeIn(/** @type {string | undefined} */ mode, skill = 30, sheet = sheetOf(skill)) {
  const A = await standHome('log', snapshotPlayer(sheet));
  if (mode) A.env.OWN_MODE = mode;
  claimModeNow(A.env);
  A.env.GS_JUDGE_KEY = 'k'.repeat(40);
  A.env.JUDGE = { fetch: async (/** @type {Request} */ req) => Response.json(judgeBody(new Uint8Array(await req.arrayBuffer()), /** @type {any} */ (judgeCtx)).body) };
  await A.home._seat(HALL, true);
  let n = 0;
  const ask = async (/** @type {string} */ k, /** @type {any} */ a) => {
    n += 1;
    await A.send({ t: 'do', n, k, a });
    await settle();
    return A.ws.all('did').find((f) => f.n === n);
  };
  return { ...A, ask };
}
const free = () => {
  holdGroups([]);
  setActHome(null);
};

test("the join's rule: Daggerfall's test of the save's standing and skills, rank 0, once a group, never a guild of invitation (mutants: the test not asked; the invitation not read; joined twice; the book not set)", { skip }, () => {
  const e = sheetOf(30);
  assert.equal(GUILD_RULES.guildJoin(e, { f: FIGHTERS }).ok, true);
  assert.equal(fighters(e)?.rank, 0);
  assert.equal(GUILD_RULES.guildJoin(e, { f: FIGHTERS }).ok, false, 'joined already');
  assert.equal(GUILD_RULES.guildJoin(sheetOf(0), { f: FIGHTERS }).ok, false, 'no skill past the bar');
  assert.equal(GUILD_RULES.guildJoin(sheetOf(30), { f: GUILD_FACTION_IDS.ThievesGuild }).ok, false, 'by invitation');
});

test('through the home: the join is the judge\'s, and while the guilds are held a checkpoint never writes a membership; under page it is the page\'s as before (mutants: the held fields still the page\'s; the held set not kept; the held fields not told)', { skip }, async (t) => {
  t.after(free);
  const X = await homeIn('guilds:server');
  assert.equal(heldPageField('guildMemberships'), true);
  const did = await X.ask('guildJoin', { f: FIGHTERS });
  assert.equal(did?.ok, true, JSON.stringify(did));
  assert.equal(fighters(did.set)?.rank, 0);
  assert.equal(fighters(X.kept())?.rank, 0);
  const forged = structuredClone(X.kept().guildMemberships);
  forged.mortal[GUILDS.FightersGuild.guildGroup].rank = 9;
  const save = await X.checkpoint({ ...X.kept(), guildMemberships: forged });
  assert.equal(fighters(save)?.rank, 0, 'the home\'s membership');
  assert.ok(did.hg?.includes('guilds'), 'the home tells the groups it holds');
  free();
  const P = await homeIn(undefined);
  assert.equal((await P.ask('guildJoin', { f: FIGHTERS }))?.ok, true);
  assert.equal(fighters(P.kept()), null, "no group held: the judge's word on the page's fields is let go");
  const page = structuredClone(P.kept().guildMemberships ?? { mortal: {}, vampire: {} });
  page.mortal[GUILDS.FightersGuild.guildGroup] = { guild: 'FightersGuild', rank: 3, lastRankChange: 0 };
  assert.equal(fighters(await P.checkpoint({ ...P.kept(), guildMemberships: page }))?.rank, 3);
});

test("the hall's Join played where the guilds are held: the page asks the act, and the home's membership lands on the character (mutants: the join not asked)", { skip }, async (t) => {
  t.after(() => {
    free();
    installGuildJoinAsk();
  });
  const X = await homeIn('guilds:server');
  const entity = sheetOf(30);
  let n = 300;
  setActHome({
    act: async (/** @type {string} */ k, /** @type {any} */ a, /** @type {any} */ settled) => {
      n += 1;
      await X.send({ t: 'do', n, k, a });
      await settle();
      return settled(X.ws.all('did').find((f) => f.n === n), false);
    },
  }, entity);
  groupsHeard({ hg: ['guilds'] });
  installGuildJoinAsk();
  joinGuild({}, GUILDS.FightersGuild, { year: 405, dayOfYear: 1 });
  await settle();
  await settle();
  assert.equal(fighters(entity)?.rank, 0, 'the home\'s membership, written by its answer');
  assert.equal(fighters(X.kept())?.rank, 0);
});

test("an answer's held fields land on the character only while the group is held (mutants: the held setter not used; the store written whole)", (t) => {
  t.after(free);
  const m = { mortal: { FightersGuild: { guild: 'FightersGuild', rank: 0, lastRankChange: 9 } }, vampire: {} };
  const e = sheetOf(30);
  assert.deepEqual(applyServerFields(e, { guildMemberships: m }), []);
  assert.deepEqual(e.guildMemberships, { mortal: {}, vampire: {} });
  holdGroups(['guilds']);
  assert.deepEqual(applyServerFields(e, { guildMemberships: m, pendingFactionRep: [{ f: 1 }] }), ['guildMemberships']);
  assert.deepEqual(e.guildMemberships, m);
  assert.notDeepEqual(e.pendingFactionRep, [{ f: 1 }], "a backstory's regard is the page's");
  // of the faction store only the guilds' regard is written: another faction's stays as the page has it
  const row = () => ({ rep: 0, flags: 0, power: 0 });
  e.factionRep = { dict: new Map([[FIGHTERS, row()], [1000, { ...row(), rep: 3 }]]) };
  applyServerFields(e, { factionRep: { ids: [FIGHTERS, 1000], rep: [9, -9], flags: [0, 0], power: [0, 0] } });
  assert.deepEqual([e.factionRep.dict.get(FIGHTERS).rep, e.factionRep.dict.get(1000).rep], [9, 3]);
});

/** A character with a faction store: `reps` its regard by faction, `rank` its rank in the Fighters Guild if any. */
function storedSheet(/** @type {Record<number, number>} */ reps, /** @type {number | null} */ rank = null, skill = 30) {
  const e = sheetOf(skill);
  const store = /** @type {any} */ (ensureFactionRep(e, dict));
  for (const [f, n] of Object.entries(reps)) setReputation(store, Number(f), n);
  if (rank != null) e.guildMemberships.mortal[GUILDS.FightersGuild.guildGroup] = { guild: 'FightersGuild', rank, lastRankChange: 0 };
  return e;
}
const repOf = (/** @type {any} */ save, /** @type {number} */ f) => save.factionRep.rep[save.factionRep.ids.indexOf(f)];
/** A faction no guild's rank reads. */
const OTHER = skip ? 0 : [.../** @type {any} */ (dict).keys()].find((f) => f > 0 && !GUILD_REP_FACTIONS.includes(f));
/** The page's character played through home `X`, its acts numbered from `n`. */
function pageOn(/** @type {any} */ X, /** @type {any} */ entity, n = 400) {
  setActHome({
    act: async (/** @type {string} */ k, /** @type {any} */ a, /** @type {any} */ settled) => {
      n += 1;
      await X.send({ t: 'do', n, k, a: { ...a, i: (1000 + n).toString(16).padStart(16, '0') } });
      await settle();
      return settled(X.ws.all('did').find((f) => f.n === n), false);
    },
  }, entity);
  groupsHeard({ hg: ['guilds'] });
}

test("the guilds' regard over a store: the twenty-two are the server's, every other faction and the regions' power the page's (mutants: the regard not read)", () => {
  const page = { ids: [1000, FIGHTERS, 1001], rep: [3, 1, 7], power: [9, 9, 9] };
  const home = { ids: [FIGHTERS, 1000, 1001], rep: [12, 0, 0], power: [1, 1, 1] };
  assert.deepEqual(guildRepsOver(page, home), { ids: [1000, FIGHTERS, 1001], rep: [3, 12, 7], power: [9, 9, 9] });
  const same = { ...page, rep: [3, 12, 7] };
  assert.equal(guildRepsOver(same, home), same, "agreeing, the page's own");
  assert.equal(guildRepsOver(null, home), null);
  assert.equal(GUILD_REP_FACTIONS.length, 22);
});

test("a checkpoint where the guilds are held takes the page's store but for the guilds' regard (mutants: the store whole the home's)", { skip }, async (t) => {
  t.after(free);
  const X = await homeIn('guilds:server', 30, storedSheet({ [FIGHTERS]: 10 }));
  const page = structuredClone(X.kept().factionRep);
  page.rep[page.ids.indexOf(FIGHTERS)] = 90;
  page.rep[page.ids.indexOf(OTHER)] = -7;
  const save = await X.checkpoint({ ...X.kept(), factionRep: page });
  assert.deepEqual([repOf(save, FIGHTERS), repOf(save, OTHER)], [10, -7]);
});

test("the hall's review where the guilds are held: the judge's rank on the home's regard and clock, never past the book's ceiling (mutants: the review not judged; the ceiling not read; the review not asked)", { skip }, async (t) => {
  t.after(() => {
    free();
    installGuildJoinAsk();
  });
  const X = await homeIn('guilds:server', 30, storedSheet({ [FIGHTERS]: 100 }, 0, 100));
  const rank = async (/** @type {any} */ a) => fighters((await X.ask('guildReview', { f: FIGHTERS, ...a }))?.set)?.rank;
  assert.equal(await rank({ w: 1, c: 2 }), 2);
  const top = await rank({ w: 1 });
  assert.equal(top, 7, "a review's ceiling online: ranks 8 and 9 are seats");
  assert.equal((await X.ask('guildReview', { f: GUILD_FACTION_IDS.MagesGuild, w: 1 }))?.ok, false, 'no member there');
  // the page's own review asks it: the home's rank lands on the character
  const entity = storedSheet({ [FIGHTERS]: 100 }, 0, 100);
  pageOn(X, entity);
  installGuildJoinAsk();
  const book = { [GUILDS.FightersGuild.guildGroup]: { guild: 'FightersGuild', rank: 0, lastRankChange: 0 } };
  updateRank(book, GUILDS.FightersGuild, entity, entity.factionRep, { year: 405, dayOfYear: 1 }, { rankCeiling: 7, promoteWhenEarned: true });
  await settle();
  await settle();
  assert.equal(fighters(entity)?.rank, top);
});

test("a quest's success where the guilds are held: the judge's regard to its questor's faction, once at its end, and none for a failure (mutants: the success not counted; the faction not kept)", { skip }, async (t) => {
  t.after(free);
  const X = await homeIn('guilds:server', 30, storedSheet({ [FIGHTERS]: 10 }));
  const ready = X.ws.last('ready').qs;
  await X.send({ t: 'quest', q: 1, k: 'take', s: 'M0B00Y16', n: ready.n, f: FIGHTERS, rp: 1000 });
  assert.equal(X.ws.last('quested')?.ok, true, JSON.stringify(X.ws.last('quested')));
  await X.send({ t: 'quest', q: 2, k: 'end', s: 'M0B00Y16', ok: 1 });
  assert.equal(repOf(X.kept(), FIGHTERS), 15);
  await X.send({ t: 'quest', q: 3, k: 'end', s: 'M0B00Y16', ok: 1 });
  assert.equal(repOf(X.kept(), FIGHTERS), 15, 'ended once');
  await X.send({ t: 'quest', q: 4, k: 'take', s: 'M0B00Y16', n: ready.n + 1, f: FIGHTERS, rp: 1000 });
  await X.send({ t: 'quest', q: 5, k: 'end', s: 'M0B00Y16', ok: 0 });
  assert.equal(repOf(X.kept(), FIGHTERS), 15, 'a failure costs nothing online');
});

test("a donation's favour where the guilds are held: the judge's, on the home's roll, and the window says what the regard did (mutants: the favour not judged; the divine not asked)", { skip }, async (t) => {
  t.after(free);
  const ARKAY = DIVINES.Arkay;
  const X = await homeIn('guilds:server', 30, storedSheet({ [ARKAY]: 0 }));
  await X.home._seat(TEMPLE, true);
  const entity = storedSheet({ [ARKAY]: 0 });
  pageOn(X, entity, 600);
  /** @type {any} */
  let favour = null;
  donateThroughHome(entity, { g: 100, store: entity.factionRep, divine: ARKAY, poor: () => [], thanks: (_paid, f) => ((favour = f), []), answer: () => true });
  for (let i = 0; i < 4; i++) await settle();
  assert.equal(repOf(X.kept(), ARKAY), 1, 'a gift of 100 at no regard is sure to please');
  assert.equal(getReputation(entity.factionRep, ARKAY), 1);
  assert.deepEqual(favour, { raised: true });
});

test("the judge's reading of a script's line of regard and a questline's ending: the script's amount, no more often than it says it, for a faction its person may stand in; an ending's standing flat, a failure's none (mutants: a comment read as a line; the count not bound; the questor's tree not asked; a named person's faction not the table's; a career's not its own; the region's people taken for a guild; a faction type not read; a failure's standing given; a line moved flat)", { skip }, () => {
  const d = /** @type {Map<number, any>} */ (dict);
  const line = (/** @type {string} */ s, /** @type {string} */ t, /** @type {number} */ v, /** @type {number} */ f, qf = 0, c = 0) =>
    regardMovesOf({ s, r: { p: t, v, f, qf, c } }, d);
  assert.equal(regardLinesOf(/** @type {string[]} */ (questLines('K0C00Y00')), '_qgiver_', 10), 1);
  assert.equal(regardLinesOf(/** @type {string[]} */ (questLines('WAQ_SHIP_ATTACK_PIRATE')), '_Court_', 1), 0, 'a comment is no line');
  // the questor stands in the take's questor's tree; the line runs once, as the script says it once
  assert.deepEqual(line('C0B10Y15', '_questgiver_', 7, FIGHTERS, FIGHTERS), [[FIGHTERS, 7, true]]);
  assert.deepEqual(line('C0B10Y15', '_questgiver_', 7, FIGHTERS, FIGHTERS, 1), [], 'given as often as the script says it');
  assert.deepEqual(line('C0B10Y15', '_questgiver_', 9, FIGHTERS, FIGHTERS), [], 'an amount the script never says');
  assert.deepEqual(line('C0B10Y15', '_questgiver_', 7, GUILD_FACTION_IDS.MagesGuild, FIGHTERS), [], "another guild than the questor's");
  const kin = [...d.values()].find((x) => x.parent === GUILD_FACTION_IDS.MagesGuild)?.id;
  assert.deepEqual(line('C0B10Y15', '_questgiver_', 7, kin, GUILD_FACTION_IDS.MagesGuild), [[kin, 7, true]], "a hall of the questor's tree");
  // a named person is the table's; a career its own, or the region's people (never a guild's); a type one of its type
  const nocturnal = [...d.values()].find((x) => /^nocturnal$/i.test(x.name))?.id;
  assert.deepEqual(line('40C00Y00', '_questgiver_', -20, nocturnal), [[nocturnal, -20, true]]);
  assert.deepEqual(line('40C00Y00', '_questgiver_', -20, FIGHTERS), []);
  assert.deepEqual(line('B0B71Y03', '_ruler_', -50, 242), [[242, -50, true]], 'a noble is of the nobles');
  assert.deepEqual(line('B0B71Y03', '_ruler_', -50, FIGHTERS), []);
  const people = [...d.values()].find((x) => x.type === 15)?.id;
  assert.deepEqual(line('B0B20Y07', '_local_', 4, people), [[people, 4, true]]);
  assert.deepEqual(line('B0B20Y07', '_local_', 4, FIGHTERS), [], "no guild is the region's people");
  const clan = [...d.values()].find((x) => x.type === 6)?.id;
  assert.deepEqual(line('$CUREVAM', '_vamp1_', -20, clan), [[clan, -20, true]]);
  assert.deepEqual(line('$CUREVAM', '_vamp1_', -20, people), [], 'a clan is a vampire clan');
  // an ending's standing as its sheet names it, flat; a failure's none; an ending the sheet lacks none
  assert.deepEqual(regardMovesOf({ s: 'M0B40Y05', o: 'peace' }, d), [[FIGHTERS, 2, false]]);
  assert.deepEqual(regardMovesOf({ s: 'N0B20Y02', o: 'slain' }, d), [], 'online a failure costs no faction');
  assert.deepEqual(regardMovesOf({ s: 'M0B40Y05', o: 'nowhere' }, d), []);
  assert.deepEqual(regardMovesOf({ s: 'NO_SUCH_QUEST', o: 'peace' }, d), []);
});

test("a script's line of regard where the guilds are held: the page says it ran, and the judge gives what the script names, once a line, for the person's own faction; where the page holds the guilds its own regard stands (mutants: the line not asked; the line given twice; the take's questor not sent; the line's count not kept)", { skip }, async (t) => {
  t.after(free);
  // a temple's quest, taken from a temple's questor
  const ARKAY = DIVINES.Arkay;
  const X = await homeIn('guilds:server', 30, storedSheet({ [ARKAY]: 10 }));
  const ready = X.ws.last('ready').qs;
  await X.send({ t: 'quest', q: 1, k: 'take', s: 'C0B10Y15', n: ready.n, f: ARKAY, rp: 1000 });
  assert.equal(X.ws.last('quested')?.ok, true, JSON.stringify(X.ws.last('quested')));
  await X.send({ t: 'quest', q: 2, k: 'rep', s: 'C0B10Y15', p: '_questgiver_', f: GUILD_FACTION_IDS.MagesGuild, v: 7 });
  assert.equal(X.ws.last('quested')?.why, 'regard', 'a faction the questor never stood in');
  await X.send({ t: 'quest', q: 3, k: 'rep', s: 'C0B10Y15', p: '_questgiver_', f: ARKAY, v: 7 });
  assert.equal(X.ws.last('quested')?.ok, true, JSON.stringify(X.ws.last('quested')));
  assert.equal(repOf(X.kept(), ARKAY), 17);
  await X.send({ t: 'quest', q: 4, k: 'rep', s: 'C0B10Y15', p: '_questgiver_', f: ARKAY, v: 7 });
  assert.equal(X.ws.last('quested')?.why, 'regard', 'the script says it once');
  assert.equal(repOf(X.kept(), ARKAY), 17);
  await X.send({ t: 'quest', q: 5, k: 'rep', s: 'K0C00Y00', p: '_qgiver_', f: FIGHTERS, v: 10 });
  assert.equal(X.ws.last('quested')?.ok, false, 'a script the home never took');
  holdGroups([]);
  const P = await homeIn(undefined, 30, storedSheet({ [FIGHTERS]: 10 }));
  const pready = P.ws.last('ready').qs;
  await P.send({ t: 'quest', q: 1, k: 'take', s: 'C0B10Y15', n: pready.n, f: FIGHTERS, rp: 1000 });
  await P.send({ t: 'quest', q: 2, k: 'rep', s: 'C0B10Y15', p: '_questgiver_', f: FIGHTERS, v: 7 });
  assert.equal(P.ws.last('quested')?.ok, true, "the page's own word");
  assert.equal(repOf(P.kept(), FIGHTERS), 10, "the home moves nothing of the page's");
});

test("a questline's ending where the guilds are held: the judge gives the standing its sheet names beside the success's, once at the end; a failure's ending moves nothing (mutants: the ending not sent; an ending heard with no take)", { skip }, async (t) => {
  t.after(free);
  const MAGES = GUILD_FACTION_IDS.MagesGuild;
  const X = await homeIn('guilds:server', 30, storedSheet({ [FIGHTERS]: 10, [MAGES]: 10 }));
  const ready = X.ws.last('ready').qs;
  await X.send({ t: 'quest', q: 1, k: 'take', s: 'M0B40Y05', n: ready.n, f: FIGHTERS, rp: 1000 });
  await X.send({ t: 'quest', q: 2, k: 'end', s: 'M0B40Y05', ok: 1, o: 'peace' });
  assert.equal(repOf(X.kept(), FIGHTERS), 17, "the success's 5 and the ending's 2");
  await X.send({ t: 'quest', q: 3, k: 'end', s: 'M0B40Y05', ok: 1, o: 'peace' });
  assert.equal(repOf(X.kept(), FIGHTERS), 17, 'ended once');
  await X.send({ t: 'quest', q: 4, k: 'take', s: 'N0B20Y02', n: ready.n + 1, f: MAGES, rp: 1000 });
  await X.send({ t: 'quest', q: 5, k: 'end', s: 'N0B20Y02', ok: 0, o: 'slain' });
  assert.equal(repOf(X.kept(), MAGES), 10, 'a failure costs nothing online');
});
