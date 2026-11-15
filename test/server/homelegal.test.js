// The legal standing's movers outside the court where the server holds it (`law:server`; server/src/homeLegal.js,
// game-server/src/legalStood.js), each a cause the server knows: a quest script's `legal repute` line for a take the
// home holds, a bounty contract the game server's kills earned, a raid's cleanse the town cell credited, a loan the
// boot defaulted. Played through the real home, vault, account service and judge with claims `on`: an honest player
// keeps each gain and pays each charge once; a page's own standing, a line its script never says or says less often,
// a contract with no kill, a raid never told and a line for a quest never taken move nothing.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { holdGroups } from '../../src/net/realm/heldGroups.js';
import { setActHome } from '../../src/systems/realmActs.js';
import { askHome } from '../../server/src/characterHome.js';
import { questBookHeld } from '../../server/src/homeQuests.js';
import { questTakeByScript } from '../../src/net/realm/questBook.js';
import { legalStood } from '../../game-server/src/legalStood.js';
import { legalLinesOf } from '../../game-server/src/questRegard.js';
import { questLines } from '../../game-server/src/questRolls.js';
import { grantRaidReputation, RAID_LEGAL_REP } from '../../src/systems/raidingParties.js';
import { rewardContract, CONTRACT_LEGAL_GAIN } from '../../src/systems/standing.js';
import { REPUTATION_LOSS_PER_CRIME, LEGAL_REP_MAX } from '../../src/systems/court.js';
import { CRIMES } from '../../src/systems/crimes.js';
import { blankAccount } from '../../src/systems/banking.js';
import { STAT_KEYS_ORDER } from '../../src/systems/statMods.js';
import { judgePlaceFiles, composeMaps } from '../../game-server/src/judgePlaces.js';
import { bountySites, boardPostings } from '../../src/systems/bounty/bountyBoard.js';
import { bountyLandWild } from '../../src/systems/bounty/bountyQuarry.js';
import { faunaBandAt } from '../../src/systems/tamrielFauna.js';
import { huntGameDayAt } from '../../src/net/huntLaw.js';
import { courtHome, courtRegion, sheetOf, skip, HALL } from '../courtHome.mjs';

const REGION = skip ? 0 : await courtRegion();
const free = () => {
  holdGroups([]);
  setActHome(null);
};
const settle = async () => {
  for (let n = 0; n < 40; n++) await new Promise((r) => setImmediate(r));
};
/** The script whose lines are -10 at its start and +10 twice: at its reward and at a whip's turn. */
const SCRIPT = 'K0C00Y03';
const repIn = (/** @type {any} */ X, /** @type {number} */ r) => X.kept().legalRep?.[r] ?? 0;

/** A take of `s` at the home, as the page takes it. @param {any} X @param {string} s */
async function took(X, s, q = 1) {
  await X.send({ t: 'quest', q, k: 'take', s, n: X.ws.last('ready').qs.n, f: 0, rp: 1000 });
  assert.equal(X.ws.last('quested')?.ok, true, JSON.stringify(X.ws.last('quested')));
}
/** A `legal repute` line the page says ran. @param {any} X @param {string} s @param {number} v */
async function line(X, s, v, q = 10) {
  await X.send({ t: 'quest', q, k: 'law', s, v });
  return X.ws.all('quested').find((f) => f.q === q);
}
/** The take of `s` with steps `st` on the home's book. @param {any} X @param {string} s @param {any} st */
function stepped(X, s, st) {
  const book = questBookHeld(X.home.held);
  const t = book.t.map((/** @type {any} */ x) => (x.s === s ? { ...x, st, fo: undefined, sb: undefined } : x));
  X.home.held.heldClock = { ...X.home.held.heldClock, qb: { ...book, t } };
}
/** The take's steps held. @param {any} X @param {string} s */
const played = (X, s) => stepped(X, s, undefined);

test("the judge reads a script's `legal repute` lines as the quest's own action does, and gives a line no more often than the script says it, in the seat's region (mutants: the count not read; the amount not matched; the region not the seat's)", { skip }, () => {
  const lines = /** @type {string[]} */ (questLines(SCRIPT));
  assert.deepEqual([legalLinesOf(lines, -10), legalLinesOf(lines, 10), legalLinesOf(lines, 20)], [1, 2, 0]);
  const save = { legalRep: { [REGION]: -5 } };
  const ask = (/** @type {any} */ a) => legalStood({ save, a }, 'x').body;
  const at = 'town:m233992630';
  assert.deepEqual(ask({ q: { s: SCRIPT, v: 10, c: 0 }, at }).set.legalRep, { [REGION]: 5 });
  assert.deepEqual(ask({ q: { s: SCRIPT, v: 10, c: 1 }, at }).set.legalRep, { [REGION]: 5 });
  assert.equal(ask({ q: { s: SCRIPT, v: 10, c: 2 }, at }).ok, false, 'said twice, given twice');
  assert.equal(ask({ q: { s: SCRIPT, v: 20, c: 0 }, at }).ok, false, 'an amount the script never says');
  assert.equal(ask({ q: { s: SCRIPT, v: 10, c: 0 } }).ok, false, 'no seat, no region');
  assert.equal(ask({ q: { s: 'NO_SUCH', v: 10, c: 0 }, at }).ok, false);
});

test("the judge's contract, raid and default are the page's own rules: a contract's two points to the band's top, a raid's +5 clamped, a default's charge (mutants: a cause not given; the clamp not kept)", { skip }, () => {
  const page = { legalRep: { [REGION]: 97 } };
  rewardContract(page, REGION);
  const at = (/** @type {number} */ v, /** @type {any} */ a) => legalStood({ save: { legalRep: { [REGION]: v } }, a }, 'x').body;
  assert.deepEqual(at(97, { ct: REGION }).set.legalRep, page.legalRep);
  assert.equal(at(LEGAL_REP_MAX, { ct: REGION }).ok, false, 'at the top a contract gives none');
  assert.equal(CONTRACT_LEGAL_GAIN, 2);
  const e = { legalRep: { [REGION]: 98 } };
  grantRaidReputation({ player: e, store: { dict: new Map() } }, REGION);
  assert.deepEqual(at(98, { rd: REGION }).set.legalRep, e.legalRep, "GrantReputation's legal half");
  assert.deepEqual(at(-3, { rd: REGION }).set.legalRep, { [REGION]: -3 + RAID_LEGAL_REP });
  assert.deepEqual(at(0, { df: [REGION] }).set.legalRep, { [REGION]: -REPUTATION_LOSS_PER_CRIME[CRIMES.LoanDefault] });
  assert.equal(at(0, { df: [-1, 99] }).ok, false);
});

test("a quest's `legal repute` played under law:server and claims on: a penalty charged at once, a gain once the take's steps are held and kept until then, each no more often than the script says it (mutants: the line not told; the gain given before its steps; the kept gain never paid; the kept gain not cleared; the count not kept)", { skip }, async (t) => {
  t.after(free);
  const X = await courtHome('law:server');
  await took(X, SCRIPT);
  assert.equal((await line(X, SCRIPT, -10, 10))?.ok, true);
  assert.equal(X.rep(), -10, 'the penalty is the home\'s at once');
  // the reward's +10 before the home holds the take's steps: kept, not given
  // a take whose reward asks another building sat in since (questBook.js questStepsDone `b`)
  stepped(X, SCRIPT, { _reward_: [['b']] });
  assert.equal((await line(X, SCRIPT, 10, 11))?.ok, true);
  assert.equal(X.rep(), -10, 'no gain before the steps');
  assert.deepEqual(questTakeByScript(questBookHeld(X.home.held), SCRIPT)?.lk?.map((e) => e[0]), [10]);
  await X.home._seat(HALL, true);
  await settle();
  assert.equal(X.rep(), 0, 'the kept gain is given the moment the steps are held');
  assert.equal(questTakeByScript(questBookHeld(X.home.held), SCRIPT)?.lk, undefined, 'given, it is kept no more');
  assert.equal((await line(X, SCRIPT, 10, 12))?.ok, true, 'the second line the script says');
  assert.equal(X.rep(), 10);
  assert.equal((await line(X, SCRIPT, 10, 13))?.why, 'legal', 'a third the script never says');
  assert.equal(X.rep(), 10);
  // the page's own standing at a checkpoint is dropped: the home's stands
  const save = await X.checkpoint({ ...X.kept(), legalRep: { [REGION]: 90 } });
  assert.equal(save.legalRep[REGION], 10);
});

test("a quest's `legal repute`, cheated: a line for a quest never taken, an amount the script never says and a page's raised standing move nothing; where the page holds the law its own stands (mutants: a take not asked for; the amount not read)", { skip }, async (t) => {
  t.after(free);
  const X = await courtHome('law:server');
  assert.equal((await line(X, SCRIPT, 10, 10))?.why, 'take', 'no take, no line');
  await took(X, SCRIPT);
  played(X, SCRIPT);
  assert.equal((await line(X, SCRIPT, 50, 11))?.why, 'legal', 'the script says no +50');
  assert.equal(X.rep(), 0);
  free();
  const P = await courtHome('law:page');
  await took(P, SCRIPT);
  assert.equal((await line(P, SCRIPT, 10, 11))?.ok, true, "the page's own");
  assert.equal(repIn(P, REGION), 0, 'the home moves nothing of the page\'s');
});

test("a raid's cleanse under law:server: the town cell's word gives the region's +5 on the home's save once a raid, whoever holds the guilds; a page's own +5 with no raid is dropped (mutants: the raid's standing not given; given twice)", { skip }, async (t) => {
  t.after(free);
  const X = await courtHome('law:server');
  const me = X.a.character;
  const key = `${REGION}:5:100`;
  assert.deepEqual(await askHome(X.env, me, { t: 'raid', w: key }), { ok: true, page: true });
  assert.equal(X.rep(), RAID_LEGAL_REP);
  assert.deepEqual(await askHome(X.env, me, { t: 'raid', w: key }), { ok: true, page: true });
  assert.equal(X.rep(), RAID_LEGAL_REP, 'once a raid');
  const C = await courtHome('law:server');
  const save = await C.checkpoint({ ...C.kept(), legalRep: { [REGION]: RAID_LEGAL_REP } });
  assert.equal(save.legalRep[REGION] ?? 0, 0, 'a raid never told gives nothing');
});

/** The land's own wild, as the judge's board reads it. */
const maps = skip ? null : composeMaps(judgePlaceFiles(String(process.env.ARENA2_PATH)).maps);
if (maps) maps.getFaunaBand = faunaBandAt;
const wildAt = maps ? bountyLandWild(maps) : null;
/** A posting of one open-ground group on today's board, at `level`. */
function posting(level = 5) {
  const day = huntGameDayAt(Date.now());
  for (let px = 300; px < 340; px++) {
    const sites = bountySites(px, 200, () => true);
    const p = boardPostings({ day, px, py: 200, level, sites, wild: /** @type {any} */ (wildAt)(px, 200) }).find((q) => q.kind !== 'dungeon' && q.count < 6);
    if (p) return p;
  }
  throw new Error('no posting');
}
let told = 0;
const kills = (/** @type {any} */ X, /** @type {number} */ t, n = 1) =>
  X.home._events('gs', Array.from({ length: n }, () => ({ s: ++told, ci: X.home.held.id, k: 'kill', t, l: 5 })));
const spoil = async (/** @type {any} */ X, /** @type {any} */ p, q = 50) => {
  await X.send({ t: 'spoil', q, p: 'bounty', r: p.id, w: { g: p.gold, n: p.count, b: p.mobileType, u: 0 } });
  await settle();
  return X.ws.all('spoiled').find((f) => f.q === q);
};

test("a bounty contract under law:server and claims on: the game server's kills earn it, and its board's region is two points better once; a contract with no kill and the same hunt again give none (mutants: the contract's standing not given; the board's region not read; given twice)", { skip }, async (t) => {
  t.after(free);
  const X = await courtHome('law:server', Object.assign(sheetOf(40), { level: 5 }));
  const p = posting();
  const rg = /** @type {any} */ (maps).getRegionIndexAt(p.town.px, p.town.py);
  const none = await spoil(X, p, 50);
  assert.equal(none, undefined, 'kept for its kill');
  assert.equal(repIn(X, rg), 0, 'no kill, no contract');
  await kills(X, p.mobileType, p.count);
  await settle();
  assert.equal(repIn(X, rg), CONTRACT_LEGAL_GAIN, 'the kept ask is answered as its kill comes');
  const again = await spoil(X, p, 51);
  assert.equal(again?.ok, true, JSON.stringify(again));
  assert.equal(repIn(X, rg), CONTRACT_LEGAL_GAIN, 'once a contract');
  const save = await X.checkpoint({ ...X.kept(), legalRep: { [rg]: 40 } });
  assert.equal(save.legalRep[rg], CONTRACT_LEGAL_GAIN, "the page's own standing is dropped");
});

/** A sheet's eight stats, as a booted record holds them. */
const STATS = Object.fromEntries(STAT_KEYS_ORDER.map((k) => [k, 50]));

test("a loan's default under law:server: the boot that settles it charges the region's standing once; a boot that defaults nothing charges none; under law:page the home charges none (mutants: the default not charged; charged again at the next boot; an old mark charged)", { skip }, async (t) => {
  t.after(free);
  const accounts = Array.from({ length: REGION + 1 }, (_, i) => blankAccount(i));
  accounts[REGION] = { ...accounts[REGION], loanTotal: 40_000, loanDueDate: 1 };
  // a branch that defaulted long before: its mark stands, and is no new default
  const OLD = REGION === 0 ? 1 : 0;
  accounts[OLD] = { ...accounts[OLD], hasDefaulted: true };
  const X = await courtHome('law:server', sheetOf(40, 0));
  const owing = JSON.stringify({ ...X.kept(), goldPieces: 0, stats: STATS, bankAccounts: accounts });
  const booted = JSON.parse(/** @type {string} */ (await X.home._booted(X.a.character, owing)));
  assert.equal(booted.bankAccounts[REGION].hasDefaulted, true, JSON.stringify(booted.bankAccounts[REGION]));
  assert.equal(booted.legalRep[REGION], -REPUTATION_LOSS_PER_CRIME[CRIMES.LoanDefault]);
  assert.equal(booted.legalRep[OLD] ?? 0, 0, 'a mark that did not rise is not charged');
  const again = JSON.parse(/** @type {string} */ (await X.home._booted(X.a.character, JSON.stringify(booted))));
  assert.equal(again.legalRep[REGION], -REPUTATION_LOSS_PER_CRIME[CRIMES.LoanDefault], 'a default is charged once');
  free();
  const P = await courtHome('law:page', sheetOf(40, 0));
  const paged = JSON.parse(/** @type {string} */ (await P.home._booted(P.a.character, JSON.stringify({ ...P.kept(), goldPieces: 0, stats: STATS, bankAccounts: accounts }))));
  assert.equal(paged.bankAccounts[REGION].hasDefaulted, true);
  assert.equal(paged.legalRep?.[REGION] ?? 0, 0, 'the page holds the law');
});
