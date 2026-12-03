// A treasure chart is a piece the home holds, where the server holds the fleet (systems/naval/seaActs.js): read, the
// home takes it off the pack and keeps its seed; its cache is raised only off a seed the record holds unraised, once,
// and the judge pays the chart's own gold and rolls its two strongbox lots on the home's seed, which arrive in the act's
// answer. An honest captain reads a chart, raises its cache through the harbour office and keeps its gold and lots; the
// cheats raise a cache with no chart, with a forged seed, twice, off a chart the home never held, or off a piece that is
// no chart, and keep a lot the home never rolled. Played through the real home, vault, account service and judge.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { claimModeNow } from '../../server/src/characterHome.js';
import { standHome } from '../homeHarness.mjs';
import { holdGroups, groupsHeard } from '../../src/net/realm/heldGroups.js';
import { holdAllSkills } from '../../src/net/realm/saveOwners.js';
import { setActHome } from '../../src/systems/realmActs.js';
import { createHarbourOffice } from '../../src/scenes/harbourOffice.js';
import { createCaptainLedger } from '../../src/systems/naval/captainLedger.js';
import { mintChart, cacheGold, CHART_SITE } from '../../src/systems/naval/treasureCharts.js';
import { SEA_RULES, yardChartsOf, CACHE_LOTS } from '../../src/systems/naval/seaActs.js';
import { cacheHauled } from '../../src/scenes/naval/cacheHaul.js';
import { craftLaid } from '../../src/net/realm/craftBook.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const judgeCtx = skip ? null : await judgeSetup({ arena2: ARENA2 });
const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const TOWN = 'town:m233992630';
const GOTHWAY = { key: '182,160', name: 'Gothway', px: 182, py: 160, region: 17, crown: 'Daggerfall' };
const SEED = 0x5eed1234;
const settle = async () => {
  for (let n = 0; n < 60; n++) await new Promise((r) => setImmediate(r));
};
/** The sheet as it stands before any roll: a pile's roll leaves a reader of its own on the page's live sheet. */
const BASE = structuredClone({ ...playerEntity });
/** Steps the loop until `done` says so, or a long while. @param {() => boolean} done */
const until = async (done) => {
  for (let n = 0; n < 5000 && !done(); n++) await new Promise((r) => setImmediate(r));
};
const sheetOf = (/** @type {any[]} */ items, gold = 1_000) =>
  Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone(BASE), { goldPieces: gold, items });
const chartOf = (/** @type {string} */ uid, seed = SEED) => Object.assign(mintChart(seed), { uid });
const free = () => {
  holdGroups([]);
  holdAllSkills(false);
  setActHome(null);
};

/** A home with claims on and the fleet held, holding `items`, seated in Gothway, the real judge behind it; `o` another
 *  claims mode, fleet or law. */
async function homeIn(/** @type {any[]} */ items, gold = 1_000, o = { mode: 'on', own: 'fleet:server', law: 'all' }) {
  const A = await standHome(o.mode, snapshotPlayer(sheetOf(items, gold)));
  A.env.OWN_MODE = o.own;
  A.env.STOCK_LAW = o.law;
  claimModeNow(A.env);
  A.env.GS_JUDGE_KEY = 'k'.repeat(40);
  A.env.JUDGE = { fetch: async (/** @type {Request} */ req) => Response.json(judgeBody(new Uint8Array(await req.arrayBuffer()), /** @type {any} */ (judgeCtx)).body) };
  await A.home._seat(TOWN, true);
  let n = 0;
  const ask = async (/** @type {string} */ k, /** @type {any} */ a) => {
    n += 1;
    await A.send({ t: 'do', n, k, a: { i: U(1000 + n), ...a } });
    await settle();
    return A.ws.all('did').find((f) => f.n === n);
  };
  return { ...A, ask };
}
/** The page's acts through home `X` for `entity`, the fleet held unless `fleet` is false. */
function pageOn(/** @type {any} */ X, /** @type {any} */ entity, fleet = true) {
  let n = 500;
  setActHome({
    act: async (/** @type {string} */ k, /** @type {any} */ a, /** @type {any} */ settled) => {
      n += 1;
      await X.send({ t: 'do', n, k, a });
      await settle();
      return settled(X.ws.all('did').find((f) => f.n === n), false);
    },
  }, entity);
  groupsHeard(fleet ? { hg: ['fleet'] } : {});
}
/** The harbour office over a real ledger, every pixel open sea, Gothway the one port; what it said and paid. */
function officeOf(/** @type {any} */ entity) {
  const L = createCaptainLedger();
  const said = /** @type {string[]} */ ([]);
  const credited = /** @type {any[]} */ ([]);
  const office = createHarbourOffice({
    ledger: L,
    day: () => 0,
    level: () => entity.level ?? 1,
    gold: () => entity.goldPieces,
    credit: (/** @type {number} */ n, /** @type {any} */ kind) => credited.push([n, kind]),
    mid: (/** @type {string} */ text) => said.push(text),
    port: () => GOTHWAY,
    ports: () => [GOTHWAY],
    seaAt: () => true,
  });
  return { L, office, said, credited };
}

test("the chart's rules: a chart held is read once into the record and leaves its list; a cache is raised once off a seed read, its gold the chart's own and two strongbox lots on the home's seed; no chart, a forged seed, a piece that is no chart, a repeat are refused (mutants: the chart's piece not read; the raised mark not kept; the cache's gold not the chart's)", { skip }, () => {
  const r = 'a'.repeat(64);
  const sword = Object.assign(createWeapon(120, 1), { uid: U(2) });
  const e = sheetOf([chartOf(U(1)), sword]);
  assert.equal(SEA_RULES.cacheRaise(e, { s: SEED, r }).ok, false, 'a cache with no chart read');
  assert.equal(SEA_RULES.chartRead(e, { u: U(2), r }).ok, false, 'a piece that is no chart');
  assert.equal(SEA_RULES.chartRead(e, { u: U(9), r }).ok, false, 'a chart the lists do not hold');
  assert.equal(SEA_RULES.chartRead(e, { u: U(1) }).ok, false, "no seed of the home's");
  assert.equal(SEA_RULES.chartRead(e, { u: U(1), r }).ok, true);
  assert.deepEqual(yardChartsOf(e), [[SEED, 0]]);
  assert.equal(e.items.some((/** @type {any} */ it) => it.uid === U(1)), false, 'the chart left the pack');
  assert.equal(SEA_RULES.cacheRaise(e, { s: SEED + 1, r }).ok, false, 'a forged seed');
  const pieces = e.items.length;
  const gold = e.goldPieces;
  assert.equal(SEA_RULES.cacheRaise(e, { s: SEED, r }).ok, true);
  assert.deepEqual(yardChartsOf(e), [[SEED, 1]]);
  assert.ok(e.goldPieces - gold >= cacheGold(SEED, e.level ?? 1), `the chart's gold at least: ${e.goldPieces - gold}`);
  assert.ok(e.items.length > pieces, 'the lots in the pack');
  assert.equal(SEA_RULES.cacheRaise(e, { s: SEED, r }).ok, false, 'the same cache twice');
  // a second chart of the same seed is read off the pack, and raises nothing again
  e.items.push(chartOf(U(3)));
  assert.equal(SEA_RULES.chartRead(e, { u: U(3), r }).ok, true);
  assert.deepEqual(yardChartsOf(e), [[SEED, 1]]);
  assert.equal(SEA_RULES.cacheRaise(e, { s: SEED, r }).ok, false, 'a raised cache off a second chart');
  // the lots are the home's seed's: the same seed rolls the same lots, another seed others
  const lotsOf = (/** @type {string} */ seed) => {
    const x = sheetOf([], 0);
    x.yardCharts = [[SEED, 0]];
    SEA_RULES.cacheRaise(x, { s: SEED, r: seed });
    return JSON.stringify([x.goldPieces, x.items.map((/** @type {any} */ it) => [it.templateIndex, it.group, it.rarity ?? null])]);
  };
  assert.equal(lotsOf(r), lotsOf(r));
  assert.equal(CACHE_LOTS, 2);
});

test("a chart read and its cache raised through the harbour office where the fleet is held: the home takes the chart and keeps its seed, the cache's gold and lots are the home's act, the page rolls and pays none of it, and its checkpoint keeps the home's (mutants: the chart read on the page; the cache paid by the page)", { skip }, async (t) => {
  t.after(free);
  const X = await homeIn([chartOf(U(1))]);
  const entity = sheetOf([chartOf(U(1))]);
  pageOn(X, entity);
  const { L, office, said, credited } = officeOf(entity);
  // the honest bot reads its chart: nothing is spent on the page until the home says yes
  const read = office.readChart(entity.items[0]);
  assert.deepEqual(read, { ok: false, text: 'You study the chart.' }, "the use line says the chart is read; the home's answer marks it");
  await until(() => said.length > 0);
  assert.equal(entity.items.length, 0, 'the chart is gone off the page, as the home took it');
  assert.equal(JSON.parse(X.home.held.save).items.length, 0, 'and off the home');
  assert.deepEqual(entity.yardCharts, [[SEED, 0]]);
  assert.match(said.at(-1) ?? '', /You mark the chart's cache/);
  const id = `${CHART_SITE}${SEED}`;
  assert.deepEqual(L.charts().map((c) => c.id), [id]);
  // it sails there and hauls the cache up: the home pays and rolls it, and the page shows what it laid
  const gold = entity.goldPieces;
  const deps = { captain: { raiseCache: (/** @type {string} */ site) => office.raiseCache(site) }, hold: () => assert.fail('the page rolls a lot'), say: (/** @type {string} */ text) => said.push(text) };
  cacheHauled(id, deps, () => assert.fail('the page gives a lot'), () => {}, false);
  await until(() => said.length > 1);
  assert.deepEqual(credited, [], 'the page paid nothing of its own');
  const held = JSON.parse(X.home.held.save);
  assert.ok(held.goldPieces - 1_000 >= cacheGold(SEED, held.level ?? 1), 'the home paid the chart\'s gold');
  // the home's seed is its own each act, so a lot may be all coin: the page lays and says what the home laid
  assert.equal(entity.items.length, held.items.length, 'the page laid the same lots');
  assert.ok(entity.goldPieces >= gold, "the page's purse took the home's change");
  const words = /You haul up the cache: \d+ gold and (\d+) things?\./.exec(said.at(-1) ?? '');
  assert.ok(words, said.at(-1));
  assert.equal(Number(words[1]), held.items.length, 'the words count the lots the home laid');
  assert.deepEqual(L.charts(), [], 'off the captain\'s charts');
  assert.deepEqual(entity.yardCharts, [[SEED, 1]]);
  // the page's checkpoint keeps the home's pieces, and no rule spoke
  const page = { ...held, items: structuredClone(entity.items) };
  const after = await X.checkpoint(page);
  assert.equal(after.items.length, held.items.length);
  assert.equal(X.home.held.flags ?? null, null, 'no rule spoke');
});

test('the cheating bots through the home: a cache with no chart, a forged seed, a chart the home never held, a piece that is no chart, the same cache twice, and a lot the page made up are all refused (mutants: the record not read)', { skip }, async () => {
  const sword = Object.assign(createWeapon(120, 1), { uid: U(2) });
  const X = await homeIn([chartOf(U(1)), sword]);
  const gold = () => JSON.parse(X.home.held.save).goldPieces;
  assert.equal((await X.ask('cacheRaise', { s: SEED }))?.ok, false, 'no chart read');
  assert.equal((await X.ask('chartRead', { u: U(7) }))?.ok, false, 'a chart the home never held');
  assert.equal((await X.ask('chartRead', { u: U(2) }))?.ok, false, 'a piece that is no chart');
  assert.equal(gold(), 1_000);
  assert.equal((await X.ask('chartRead', { u: U(1) }))?.ok, true);
  assert.equal((await X.ask('cacheRaise', { s: SEED ^ 1 }))?.ok, false, 'a forged seed');
  const up = await X.ask('cacheRaise', { s: SEED });
  assert.equal(up?.ok, true, JSON.stringify(up));
  const paid = gold();
  assert.equal((await X.ask('cacheRaise', { s: SEED }))?.ok, false, 'the same cache twice');
  assert.equal(gold(), paid);
  // the page lays the home's answer and adds a strongbox piece of its own: the home keeps its own lots alone
  const held = JSON.parse(X.home.held.save);
  const page = structuredClone(held);
  craftLaid(page, { n: [createWeapon(121, 1)] });
  const after = await X.checkpoint(page);
  assert.equal(after.items.length, held.items.length, 'the made-up lot is not kept');
  // the old claim of a cache's gold pays nothing under the law
  await X.send({ t: 'gain', q: 1, cs: [{ i: U(60), k: 'cache', key: `${CHART_SITE}${SEED}`, c: cacheGold(SEED, 1) }] });
  await settle();
  assert.equal(gold(), paid, 'no gold off a claim');
});

test("a cache claimed for made-up charts, where the fleet is the page's and the law is not `prizes`: claims on refuses every one, claims log pays and counts them; an honest chart read and raised through the home is the act's and kept (mutants: the cache claim left to the claim book; the charts' acts only where the fleet is held)", { skip }, async (t) => {
  t.after(free);
  const law = { mode: 'on', own: '', law: 'takes,sales,buys,wagers,sea' };
  const X = await homeIn([chartOf(U(1))], 1_000, law);
  const gold = () => JSON.parse(X.home.held.save).goldPieces;
  const seeds = [0x1111, 0x2222, 0x3333];
  await X.send({ t: 'gain', q: 1, cs: seeds.map((s, n) => ({ i: U(70 + n), k: 'cache', key: `${CHART_SITE}${s}`, c: cacheGold(s, 1) })) });
  await settle();
  assert.equal(gold(), 1_000, 'no made-up cache paid');
  const ans = X.ws.all('gained').at(-1);
  assert.deepEqual((ans?.rs ?? []).map((/** @type {any} */ r) => [r.c, r.why]), seeds.map(() => [0, 'kind']), JSON.stringify(ans));
  assert.equal(X.home.held.flags?.['cache-held'], 1, JSON.stringify(X.home.held.flags));
  // the honest captain through the same home: the fleet is the page's, and the chart is still the act's
  const entity = sheetOf([chartOf(U(1))]);
  pageOn(X, entity, false);
  const { L, office, said, credited } = officeOf(entity);
  office.readChart(entity.items[0]);
  await until(() => said.length > 0);
  assert.deepEqual(entity.yardCharts, [[SEED, 0]], said.at(-1));
  const id = `${CHART_SITE}${SEED}`;
  const deps = { captain: { raiseCache: (/** @type {string} */ site) => office.raiseCache(site) }, hold: () => assert.fail('the page rolls a lot'), say: (/** @type {string} */ text) => said.push(text) };
  cacheHauled(id, deps, () => assert.fail('the page gives a lot'), () => {}, false);
  await until(() => said.length > 1);
  assert.deepEqual(credited, [], 'no claim of the page');
  assert.ok(gold() - 1_000 >= cacheGold(SEED, 1), "the chart's gold kept");
  assert.deepEqual(L.charts(), []);
  // where the home only watches, the claim is paid as before and counted
  const W = await homeIn([], 1_000, { ...law, mode: 'log' });
  await W.send({ t: 'gain', q: 1, cs: [{ i: U(80), k: 'cache', key: `${CHART_SITE}${seeds[0]}`, c: cacheGold(seeds[0], 1) }] });
  await settle();
  const paidLog = W.ws.all('gained').at(-1);
  assert.deepEqual((paidLog?.rs ?? []).map((/** @type {any} */ r) => r.c), [cacheGold(seeds[0], 1)], JSON.stringify(paidLog));
  assert.equal(W.home.held.flags?.['log-cache-held'], 1, JSON.stringify(W.home.held.flags));
});
