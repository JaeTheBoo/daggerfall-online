// PROF2b (2026-10-03, Mac: "plus we need to build motherloads"): THE MOTHERLODES - the law both ends read
// (src/net/motherlodeLaw.js: the day's three on the land's mountains and deserts, their hours, their ore, their yield)
// and the account service's half (server-account/src/motherlodes.js: the judge's three for the day, kept; a strike through the
// harvest's route, the relay's Watch receipt on the Motherlode's pixel, an Apprentice's Mining, the twenty, the
// account's one a day, the ore into the Stores, the XP, the 10 silver), driven through the real Worker over
// node:sqlite with every migration applied (test/accountDb.mjs). bible/06-Systems/Professions-Arc.md 6, 38.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { standService, T0, clockPicksLodes } from '../accountDb.mjs';
import { fakeJudge, judgeBound } from '../fakeJudge.mjs';
import { mintWatchReceipt } from '../../src/net/watchReceipt.js';
import { utcDay } from '../../src/net/marksLaw.js';
import { xpForRank, harvestXp, glintsMax, specOk } from '../../src/net/professionLaw.js';
import { CLIMATES, regionOfTheatre } from '../../src/formats/mapsTables.js';
import {
  MOTHERLODES_A_DAY, MOTHERLODE_STRIKERS, MOTHERLODE_SILVER, MOTHERLODE_RANK, MOTHERLODE_TIER, MOTHERLODE_OPEN_S, MOTHERLODE_THIRD_S,
  MOTHERLODE_RISE_SPREAD_S, MOTHERLODE_WARN_S, MOTHERLODE_SENSE_WARN_S, MOTHERLODE_WATCH_S, MOTHERLODE_ORES, MOTHERLODE_CLIMATES,
  motherlodeKey, parseMotherlodeKey, motherlodeTimes, motherlodeOre, motherlodeSites, motherlodeOpen, motherlodeYield, motherlodeWarnS,
} from '../../src/net/motherlodeLaw.js';

const { subtle } = globalThis.crypto;
const DAY = 86400;
const DAY0 = utcDay(T0);
let _now = T0;
const realNow = Date.now;
const clock = (s) => { _now = s; Date.now = () => _now * 1000; };
test.after(() => { Date.now = realNow; });
clock(T0);
let _rid = 0;
const rid = () => `mlode-${String(++_rid).padStart(6, '0')}`;
const M = CLIMATES.Mountain, W = CLIMATES.Woodlands;

// ─── THE LAW ─────────────────────────────────────────────────────────────────────────────────────────────────────────

test('PROF2b the law: three a day, twenty strikers, 10 silver, Mining 25, tier 6; each in its own third of the UTC day within its first six hours, standing two; a warning of ten minutes, a Sense\'s thirty; a Watch of ten; the key in its one spelling (mutants: the twenty; the third; the spread; the hours it stands; the key\'s leading zero)', () => {
  assert.deepEqual([MOTHERLODES_A_DAY, MOTHERLODE_STRIKERS, MOTHERLODE_SILVER, MOTHERLODE_RANK, MOTHERLODE_TIER], [3, 20, 10, 25, 6]);
  assert.deepEqual([MOTHERLODE_THIRD_S, MOTHERLODE_RISE_SPREAD_S, MOTHERLODE_OPEN_S, MOTHERLODE_WARN_S, MOTHERLODE_SENSE_WARN_S, MOTHERLODE_WATCH_S],
    [8 * 3600, 6 * 3600, 2 * 3600, 600, 1800, 600]);
  assert.deepEqual([motherlodeWarnS(false), motherlodeWarnS(true)], [600, 1800]);
  for (let day = DAY0; day < DAY0 + 30; day++) {
    for (let k = 0; k < 3; k++) {
      const t = motherlodeTimes(day, k);
      assert.ok(t.opensAt >= day * DAY + k * MOTHERLODE_THIRD_S && t.opensAt < day * DAY + k * MOTHERLODE_THIRD_S + MOTHERLODE_RISE_SPREAD_S, `${day}:${k} in its third's six hours`);
      assert.equal(t.opensAt % 60, 0, 'a whole minute');
      assert.equal(t.closesAt - t.opensAt, MOTHERLODE_OPEN_S);
    }
  }
  assert.equal(motherlodeKey(DAY0, 2), `mlode:${DAY0}:2`);
  assert.deepEqual(parseMotherlodeKey(`mlode:${DAY0}:1`), { day: DAY0, k: 1 });
  assert.deepEqual([`mlode:0${DAY0}:1`, `mlode:${DAY0}:3`, `mlode:${DAY0}:01`, 'vein:1:2:3:4', null].map(parseMotherlodeKey), [null, null, null, null, null]);
  const lode = { opensAt: 1000, closesAt: 2000 };
  assert.deepEqual([999, 1000, 1999, 2000].map((t) => motherlodeOpen(lode, t)), [false, true, true, false]);
  assert.deepEqual([motherlodeYield(0, false), motherlodeYield(2, false), motherlodeYield(2, true), motherlodeYield(0, true), motherlodeYield(9, false)], [4, 6, 9, 6, 6]);
});

test('PROF2b the law: the day\'s three in three regions, each region holding mountains or deserts as likely as another, the same for every reader whatever order its land came in; a pixel of any other climate never, nor a region that is none; fewer where fewer regions hold such land; a main source of a tier-6 ore yields it (mutants: the land\'s order; a region twice; a region weighed by its pixels; the climates unread; the main source unread)', () => {
  const pixels = (n, climate, y = 50) => Array.from({ length: n }, (_, i) => ({ x: 100 + i, y: y + (i % 3), climate }));
  const land = new Map([[21, pixels(8, M)], [17, pixels(2, CLIMATES.Desert)], [5, pixels(30, M)], [9, pixels(40, W)]]);
  const a = motherlodeSites(DAY0, land);
  const b = motherlodeSites(DAY0, new Map([...land].reverse().map(([region, list]) => [region, [...list].reverse()])));
  assert.deepEqual(a, b, 'one order, whoever read the land first');
  assert.deepEqual(a.map((s) => s.region).sort((x, y) => x - y), [5, 17, 21], 'three regions, never the one of woods alone');
  assert.ok(a.every((s) => MOTHERLODE_CLIMATES.includes(s.climate) && land.get(s.region).some((p) => p.x === s.x && p.y === s.y)), 'each on its own region\'s pixel');
  assert.deepEqual(a.map((s) => [s.k, s.key]), [0, 1, 2].map((k) => [k, motherlodeKey(DAY0, k)]));
  // each region alike: the day's first lands in a region of one pixel as often as in one of five hundred
  const lopsided = new Map([[1, pixels(1, M)], [2, pixels(500, M)], [3, pixels(1, CLIMATES.Desert2)], [4, pixels(1, CLIMATES.MountainWoods)]]);
  const firsts = new Map();
  for (let day = DAY0; day < DAY0 + 800; day++) {
    const [first] = motherlodeSites(day, lopsided);
    firsts.set(first.region, (firsts.get(first.region) ?? 0) + 1);
  }
  assert.deepEqual([...firsts.keys()].sort(), [1, 2, 3, 4]);
  assert.ok([...firsts.values()].every((n) => n > 140 && n < 260), `each about a quarter: ${JSON.stringify([...firsts])}`);
  assert.equal(motherlodeSites(DAY0, new Map()).length, 0);
  assert.equal(motherlodeSites(DAY0, new Map([[21, pixels(5, W)], [22, pixels(5, CLIMATES.Ocean)]])).length, 0, 'no mountains or deserts');
  assert.equal(motherlodeSites(DAY0, new Map([[999, pixels(5, M)], [-1, pixels(5, M)]])).length, 0, 'no region of the world');
  assert.deepEqual(motherlodeSites(DAY0, new Map([[21, pixels(9, M)], [22, pixels(2, M)]])).map((s) => s.k), [0, 1], 'fewer where fewer regions hold such land');
  // the ore: the tier-6 ore its region is a main source of, else one of the three
  const rolled = new Set();
  for (let day = DAY0; day < DAY0 + 20; day++) rolled.add(motherlodeOre(day, 0, 21));
  assert.deepEqual([...rolled].sort(), [...MOTHERLODE_ORES].sort(), 'Anticlere, a main source of none: each of the three');
  const MORROWIND = regionOfTheatre(4), WAYREST = 23;
  for (let day = DAY0; day < DAY0 + 4; day++) {
    assert.equal(motherlodeOre(day, 0, MORROWIND), 'ore:ebony', 'Morrowind, Ebony\'s main source');
    assert.equal(motherlodeOre(day, 0, WAYREST), 'ore:orichalcum', 'Wayrest, Orichalcum\'s');
  }
});

// ─── THE SERVICE ─────────────────────────────────────────────────────────────────────────────────────────────────────

async function stand(extra = {}) {
  /** The judge's land the day's sites are picked over: region to its mountain pixels. */
  const land = new Map();
  const s = await standService({ PROFESSIONS_OPEN: 'on', MARKS_OPEN: 'on', DEVELOPER_HANDLES: 'Mac', ...judgeBound(fakeJudge(() => null, { lodeLand: land })), ...extra });
  const raw = s.env.DB._raw;
  /** `n` regions of the judge's land, each holding one pixel of `climate`. */
  const rise = (n, climate = M) => {
    for (let i = 0; i < n; i++) land.set(30 + i, [{ x: 200 + i, y: 80, climate }]);
  };
  const setXp = (who, xp) => raw.prepare(`INSERT INTO prof_tracks (player, char_id, profession, xp, updated_at) VALUES (?, ?, 'mining', ?, ?)
    ON CONFLICT (player, char_id, profession) DO UPDATE SET xp = excluded.xp`).run(who.id, who.character, xp, _now);
  const balance = (who) => Number(raw.prepare('SELECT balance FROM marks WHERE account = ?').get(who.id)?.balance ?? 0);
  const stores = (who, m) => Number(raw.prepare("SELECT qty FROM prof_stores WHERE player = ? AND char_id = ? AND material = ? AND origin = 'own'").get(who.id, who.character, m)?.qty ?? 0);
  const read = async (who) => { await clockPicksLodes(s); return s.call('/v1/prof/motherlodes', { character: who.character }, who.secret); };
  const watch = (who, lode, { nowS = _now, x = lode.x, y = lode.y } = {}) => mintWatchReceipt({ s: who.id, x, y, c: 4242 }, s.gateKey, { subtle, nowS });
  const strike = async (who, lode, extra2 = {}) => s.call('/v1/prof/harvest', {
    character: who.character, node: lode.key, kind: 'ore', act: { glints: glintsMax(MOTHERLODE_TIER), clean: true }, at: _now - 2, rid: rid(),
    watch: await watch(who, lode), ...extra2,
  }, who.secret);
  /** A miner of `rank`, its Mining track set. */
  const miner = async (handle, rank = MOTHERLODE_RANK) => { const w = await s.seated(handle); setXp(w, xpForRank(rank)); return w; };
  return { ...s, raw, land, rise, setXp, balance, stores, read, watch, strike, miner };
}

test('PROF2b DONE WHEN: the day\'s three the judge picks, kept; at its rising an Apprentice miner the relay saw on its pixel strikes it - its ore into the Stores as own, tier 6\'s XP, 10 silver - said in a harvest\'s answer; asked twice, one strike; a second Motherlode that day refused, the account\'s one (mutants: the silver unstruck; the strike twice; the day\'s one an account)', async () => {
  clock(DAY0 * DAY + 60);
  const s = await stand();
  s.rise(6);
  const ann = await s.miner('Ann');
  const r = await s.read(ann);
  assert.equal(r.status, 200, JSON.stringify(r.body));
  assert.equal(r.body.lodes.length, 3);
  assert.deepEqual([r.body.strikers, r.body.rank, r.body.silver, r.body.found], [20, 25, 10, null]);
  assert.deepEqual(r.body.lodes, motherlodeSites(DAY0, s.land).map((l) => ({ ...l, struck: 0 })));
  assert.equal(s.raw.prepare('SELECT COUNT(*) AS n FROM motherlodes WHERE day = ?').get(DAY0).n, 3, 'kept');
  const [l0, l1] = r.body.lodes;
  // before its rising: closed
  clock(l0.opensAt - 30);
  assert.equal((await s.strike(ann, l0)).body.error, 'motherlode-closed');
  clock(l0.opensAt + 120);
  const id = rid();
  const hit = await s.strike(ann, l0, { rid: id });
  assert.equal(hit.status, 200, JSON.stringify(hit.body));
  assert.deepEqual([hit.body.motherlode, hit.body.node, hit.body.kind, hit.body.material, hit.body.qty, hit.body.xp], [true, l0.key, 'ore', l0.material, hit.body.qty, harvestXp(6, 25, true)]);
  assert.ok(hit.body.qty >= 6 && hit.body.qty <= 9, 'a clean act: 4-6 and half again');
  assert.deepEqual(hit.body.marks, { struck: 10, balance: 10 });
  assert.deepEqual(hit.body.lode, { struck: 1, strikers: 20 });
  assert.equal(hit.body.today, 0, 'the day\'s sixty untouched');
  assert.equal(s.stores(ann, l0.material), hit.body.qty);
  assert.equal(hit.body.track.xp, xpForRank(25) + harvestXp(6, 25, true));
  const again = await s.strike(ann, l0, { rid: id });
  assert.deepEqual([again.body.repeat, again.body.qty, again.body.marks.struck], [true, hit.body.qty, 10]);
  assert.equal(s.balance(ann), 10, 'struck once');
  // another the same day: the account's one
  clock(l1.opensAt + 60);
  assert.equal((await s.strike(ann, l1)).body.error, 'motherlode-found');
  assert.equal((await s.read(ann)).body.found, l0.key);
  assert.deepEqual(s.raw.prepare("SELECT kind, amount, rid FROM marks_ledger WHERE kind = 'motherlode'").all().map((x) => ({ ...x })), [{ kind: 'motherlode', amount: 10, rid: `motherlode:${DAY0}` }]);
});

test('PROF2b the Watch: a strike counts only from an account the relay saw on the Motherlode\'s own pixel in the ten minutes before - another pixel, an older receipt, another account\'s and an unsigned one are refused; a rank under 25 too (mutants: the pixel unread; the ten minutes; the account unread; the rank)', async () => {
  clock(DAY0 * DAY + 60);
  const s = await stand();
  s.rise(4);
  const ann = await s.miner('Ann'), bea = await s.miner('Bea'), low = await s.miner('Low', MOTHERLODE_RANK - 1);
  const [l0] = (await s.read(ann)).body.lodes;
  clock(l0.opensAt + 900);
  assert.equal((await s.strike(ann, l0, { watch: await s.watch(ann, l0, { x: l0.x + 1 }) })).body.error, 'motherlode-watch', 'the next pixel');
  assert.equal((await s.strike(ann, l0, { watch: await s.watch(ann, l0, { nowS: _now - 2 - MOTHERLODE_WATCH_S - 1 }) })).body.error, 'motherlode-watch', 'eleven minutes old');
  assert.equal((await s.strike(ann, l0, { watch: await s.watch(bea, l0) })).body.error, 'motherlode-watch', 'another account\'s');
  assert.equal((await s.strike(ann, l0, { watch: 'k1.e30.' })).body.error, 'motherlode-watch', 'unsigned');
  assert.equal((await s.strike(ann, l0, { watch: undefined })).body.error, 'motherlode-watch', 'none');
  assert.equal((await s.strike(low, l0)).body.error, 'prof-rank');
  assert.equal((await s.strike(ann, l0, { watch: await s.watch(ann, l0, { nowS: _now - 2 - MOTHERLODE_WATCH_S }) })).status, 200, 'ten minutes to the second');
});

test('PROF2b the twenty: the first twenty accounts strike, the twenty-first is refused `motherlode-full`; the read says the count; a strike after it goes is `motherlode-closed`; silver shut, the ore still comes and no silver is said; a service no judge answers has none (mutants: the twenty unread; the hours unread; the silver without the switch)', async () => {
  clock(DAY0 * DAY + 60);
  const s = await stand();
  s.rise(3);
  const first = await s.miner('Firsty');
  const [l0] = (await s.read(first)).body.lodes;
  clock(l0.opensAt + 60);
  assert.equal((await s.strike(first, l0)).status, 200);
  for (let i = 1; i < MOTHERLODE_STRIKERS; i++) assert.equal((await s.strike(await s.miner(`Miner${i}`), l0)).status, 200, `striker ${i + 1}`);
  const late = await s.miner('Lately');
  assert.equal((await s.strike(late, l0)).body.error, 'motherlode-full');
  assert.equal((await s.read(late)).body.lodes[0].struck, 20);
  const l1 = (await s.read(late)).body.lodes[1];
  clock(l1.closesAt + 2);
  assert.equal((await s.strike(late, l1)).body.error, 'motherlode-closed', 'gone at its second hour - an act ending on it');
  // silver shut
  const shut = await stand({ MARKS_OPEN: 'off' });
  shut.rise(3);
  clock(DAY0 * DAY + 60);
  const c = await shut.miner('Cora');
  const [m0] = (await shut.read(c)).body.lodes;
  clock(m0.opensAt + 60);
  const r = await shut.strike(c, m0);
  assert.deepEqual([r.status, 'marks' in r.body, shut.raw.prepare("SELECT COUNT(*) AS n FROM marks_ledger WHERE kind = 'motherlode'").get().n], [200, false, 0]);
  // no judge bound: none
  const bare = await standService({ PROFESSIONS_OPEN: 'on', MARKS_OPEN: 'on' });
  const d = await bare.seated('Dora');
  assert.deepEqual((await bare.call('/v1/prof/motherlodes', { character: d.character }, d.secret)).body.lodes, []);
  clock(T0);
});

test('PROF2b Motherlode Sense is chosen at Mining 100 as any specialisation (PIN MOVED from AUDIT 29 A17: named and locked until its Motherlodes)', () => {
  assert.equal(specOk('mining', 100, 'motherlode-sense'), true);
});

test('PROF2b (AUDIT2 BAG1 S8): a carrying client\'s strike lands in the carried count, never the Stores - the count cut first to what the pack holds, only against the count the client heard; asked again, the twin cuts nothing and answers carried (mutants: the ore into the Stores; the twin cutting; the cut against a stale count)', async () => {
  clock(DAY0 * DAY + 60);
  const s = await stand();
  s.rise(4);
  const ann = await s.miner('Ann');
  const [l0] = (await s.read(ann)).body.lodes;
  const carried = () => Number(s.raw.prepare("SELECT COALESCE(SUM(qty), 0) AS n FROM prof_carried WHERE player = ? AND char_id = ? AND material = ?").get(ann.id, ann.character, l0.material).n);
  s.raw.prepare("INSERT INTO prof_carried (player, char_id, material, origin, qty) VALUES (?, ?, ?, 'own', 5)").run(ann.id, ann.character, l0.material);
  clock(l0.opensAt + 120);
  const id = rid();
  // the pack holds 2 of the 5 the client heard: cut to 2, then the strike's ore on top
  const hit = await s.strike(ann, l0, { rid: id, carry: true, held: 2, heldKey: l0.material, seen: 5 });
  assert.equal(hit.status, 200, JSON.stringify(hit.body));
  assert.deepEqual([hit.body.carry, hit.body.motherlode], [true, true]);
  assert.equal(carried(), 2 + hit.body.qty);
  assert.deepEqual(hit.body.carried, { material: l0.material, own: 2 + hit.body.qty, bought: 0 });
  assert.equal(s.stores(ann, l0.material), 0, 'nothing into the Stores');
  // the same strike asked again, saying an empty pack: a twin of a landed act cuts nothing
  const again = await s.strike(ann, l0, { rid: id, carry: true, held: 0, heldKey: l0.material, seen: 2 + hit.body.qty });
  assert.deepEqual([again.body.repeat, again.body.carry, again.body.qty], [true, true, hit.body.qty]);
  assert.equal(carried(), 2 + hit.body.qty, 'the count untouched');
  // a held count read against a count that moved since (the client heard 4, the count is 5) cuts nothing
  const bea = await s.miner('Bea');
  s.raw.prepare("INSERT INTO prof_carried (player, char_id, material, origin, qty) VALUES (?, ?, ?, 'own', 5)").run(bea.id, bea.character, l0.material);
  const stale = await s.strike(bea, l0, { carry: true, held: 0, heldKey: l0.material, seen: 4 });
  assert.equal(stale.status, 200, JSON.stringify(stale.body));
  assert.deepEqual(stale.body.carried, { material: l0.material, own: 5 + stale.body.qty, bought: 0 }, 'never cut against a count it did not hear');
  // a TWIN RACING its first (an older client's: no `seen`, its pack read as empty) - the first's batch held until the
  // twin is past its own prior read: the twin cuts nothing, and the units the save mints are the units counted
  const cy = await s.miner('Cyra');
  s.raw.prepare("INSERT INTO prof_carried (player, char_id, material, origin, qty) VALUES (?, ?, ?, 'own', 4)").run(cy.id, cy.character, l0.material);
  const realBatch = s.env.DB.batch.bind(s.env.DB);
  let held = null;
  s.env.DB.batch = async (list) => {
    if (list.length > 6 && held === null) { let go; held = new Promise((res) => { go = res; }); held.go = go; await held; return realBatch(list); }
    if (list.length > 6 && held) { const out = await realBatch(list); held.go(); return out; }
    return realBatch(list);
  };
  const twinRid = rid();
  const watch = await s.watch(cy, l0);
  const twinBody = { character: cy.character, node: l0.key, kind: 'ore', act: { glints: glintsMax(MOTHERLODE_TIER), clean: true }, at: _now - 2, rid: twinRid, watch, carry: true, held: 0, heldKey: l0.material };
  const [ta, tb] = await Promise.all([s.call('/v1/prof/harvest', twinBody, cy.secret), s.call('/v1/prof/harvest', twinBody, cy.secret)]);
  s.env.DB.batch = realBatch;
  assert.deepEqual([ta.status, tb.status], [200, 200], JSON.stringify([ta.body, tb.body]));
  assert.equal(ta.body.qty, tb.body.qty, 'one strike, told twice');
  const cyCarried = Number(s.raw.prepare('SELECT COALESCE(SUM(qty), 0) AS n FROM prof_carried WHERE player = ? AND char_id = ? AND material = ?').get(cy.id, cy.character, l0.material).n);
  assert.equal(cyCarried, ta.body.qty, 'the four the empty pack does not hold cut once, by the first; the twin cuts nothing more');
});
