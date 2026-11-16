// A sea fight the server counts where it holds the fleet (systems/naval/seaFight.js): a ship of the sea met where the
// seat sails, each volley's balls judged against a ship of the record (her guns there, her reload at the men aboard)
// and rolled by the judge, her hold taken once she is struck by that count and her casks hauled once she is sunk by
// it. The honest captain fights a Pirate Sloop through the naval host's half (scenes/naval/seaFightHeld.js) and is paid
// by the home; the cheats take a prize never won, take it twice, meet a ship too great for their level, shoot from a
// ship the record does not hold, faster than the guns load, with more balls than the guns, from far away, and haul a
// cask twice or one she never had. Played through the real home, vault, account service and judge.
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
import { holdAllSkills, FIELD_LAWS, SEA_FIGHTS_MOST, seaFightsCopy } from '../../src/net/realm/saveOwners.js';
import { setActHome } from '../../src/systems/realmActs.js';
import { SEA_RULES } from '../../src/systems/naval/seaActs.js';
import { seaFightsOf, fightRowOf, FIGHT_STATE, HARM_MOST, DUE_GUNS_MOST, RELOAD_SLACK_MS } from '../../src/systems/naval/seaFight.js';
import { SHIP_CLASSES } from '../../src/systems/naval/navalShips.js';
import { flotsamKeys, drawHold } from '../../src/systems/naval/navalPlunder.js';
import { createShipDamage } from '../../src/systems/naval/navalDamage.js';
import { createSeaFightsOf } from '../../src/scenes/naval/seaFightHeld.js';
import { SIGIL_SETS } from '../../src/systems/sigil/sigilSets.js';
import { FIGHT_CLAIMED } from '../../src/systems/naval/seaFight.js';
import { prizeDeedValue } from '../../src/systems/naval/navalPlunder.js';
import { LEGENDS, hauntOf, legendOfClass, LEGEND_RISE_DAYS } from '../../src/systems/naval/etherShips.js';
import { BANDS, etherBandAt } from '../../src/world/ethericSea.js';
import { ONLINE_MINUTES_PER_MS, WORLD_CELL } from '../../src/net/wire.js';
import { createEtherHost } from '../../src/scenes/etherHost.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const judgeCtx = skip ? null : await judgeSetup({ arena2: ARENA2 });
const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const R = (/** @type {number} */ n) => n.toString(16).padStart(64, '0');
const settle = async () => {
  for (let n = 0; n < 60; n++) await new Promise((r) => setImmediate(r));
};
const until = async (/** @type {() => boolean} */ done) => {
  for (let n = 0; n < 5000 && !done(); n++) await new Promise((r) => setImmediate(r));
};
const BASE = structuredClone({ ...playerEntity });
/** A ship of the record: a Small Ship, five long guns a side, her whole crew aboard. */
const SHIP = { u: 5, h: 2, v: 1000 };
const sheetOf = (ships = [SHIP]) =>
  Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone(BASE), { goldPieces: 100, items: [], yardShips: structuredClone(ships) });
const SLOOP = SHIP_CLASSES.findIndex((c) => c.id === 'pirateSloop');
const FLAGSHIP = SHIP_CLASSES.findIndex((c) => c.id === 'pirateFlagship');
const LEGEND = SHIP_CLASSES.findIndex((c) => c.legend);
/** The seat at sea, world cell 6,6, and a pixel of it; and a cell far off. */
const SEAT = 'world:6,6';
const FAR = 'world:20,6';
const AT = { x: 100, y: 100 };
const SEED = 0x51007;
const free = () => {
  holdGroups([]);
  holdAllSkills(false);
  setActHome(null);
};
/** The judge's clock, moved on by hand: a battery's reload is the server's own time. */
const realNow = Date.now;
let clock = realNow();
const tick = (/** @type {number} */ ms) => {
  clock += ms;
};
const clockOn = () => {
  Date.now = () => clock;
};
const clockOff = () => {
  Date.now = realNow;
};
/** A starboard broadside of all five guns' balls in the hull, volley `v`. @param {number} v */
const broadside = (v, o = {}) => ({ s: SEED, u: SHIP.u, d: 0, l: 0, v, z: [0, 0, 0, 0, 0], p: [1, 0, 0, 0], ...o });

/** A home with claims on, the stock's whole law and the fleet held, seated at `room`, the real judge behind it. */
async function homeIn(room = SEAT, ships = [SHIP]) {
  const A = await standHome('on', snapshotPlayer(sheetOf(ships)));
  A.env.OWN_MODE = 'fleet:server';
  A.env.STOCK_LAW = 'all';
  claimModeNow(A.env);
  A.env.GS_JUDGE_KEY = 'k'.repeat(40);
  A.env.JUDGE = { fetch: async (/** @type {Request} */ req) => Response.json(judgeBody(new Uint8Array(await req.arrayBuffer()), /** @type {any} */ (judgeCtx)).body) };
  await A.home._seat(room, true);
  let n = 0;
  const ask = async (/** @type {string} */ k, /** @type {any} */ a) => {
    n += 1;
    await A.send({ t: 'do', n, k, a: { i: U(1000 + n), ...a } });
    await settle();
    return A.ws.all('did').find((f) => f.n === n);
  };
  const saved = () => JSON.parse(A.home.held.save);
  const row = () => fightRowOf(saved(), SEED);
  const move = async (/** @type {string} */ from, /** @type {string} */ to) => {
    await A.home._seat(from, false);
    await A.home._seat(to, true);
    await settle();
  };
  return { ...A, ask, saved, row, move };
}
/** Volleys at the reload until the sloop's row reaches `state`. @param {any} X @param {number} state */
async function fightTo(X, state, v0 = 1) {
  for (let v = v0; v < v0 + 40 && (X.row()?.[5] ?? 0) < state; v++) {
    tick(10_000);
    const r = await X.ask('seaShot', broadside(v, { z: [0] }));
    assert.equal(r?.ok, true, JSON.stringify(r));
  }
  assert.equal(X.row()[5], state);
}

test("a sea fight's rules: a ship met where the seat sails at a class the sea sends there; a ball counted from a ship of the record, no sooner than its battery loads, no more than its guns, at her own numbers; struck, taken once; sunk, each cask once (mutants: the class's level unread; the reload unread; the guns' count unread; the record ship unread; the taken state unread)", { skip }, (t) => {
  t.after(clockOff);
  clockOn();
  const e = sheetOf();
  assert.equal(SEA_RULES.seaMeet(e, { s: SEED, c: FLAGSHIP, ...AT, w: 0 }).ok, false, 'a flagship is beyond a first-level captain');
  assert.equal(SEA_RULES.seaMeet(e, { s: SEED, c: LEGEND, ...AT, w: 0 }).ok, false, 'a legend sails only past the Veil');
  assert.equal(SEA_RULES.seaMeet(e, { s: SEED, c: SLOOP, ...AT, w: 2 }).ok, false, 'the Bay is no band of the Eltheric Ocean');
  assert.equal(SEA_RULES.seaShot(e, { r: R(1), ...broadside(1) }).ok, false, 'a ship never met');
  assert.equal(SEA_RULES.seaMeet(e, { s: SEED, c: SLOOP, ...AT, w: 0 }).ok, true);
  const cls = SHIP_CLASSES[SLOOP];
  assert.deepEqual(fightRowOf(e, SEED), [SEED, SLOOP, cls.hullHp, cls.sailHp, cls.crew, 0, AT.x, AT.y, 0, 0, 0, 1]);
  assert.equal(SEA_RULES.seaTake(e, { r: R(1), s: SEED }).ok, false, 'a prize never struck');
  assert.equal(SEA_RULES.seaShot(e, { r: R(1), ...broadside(1, { u: 99 }) }).ok, false, 'a ship the record does not hold');
  assert.equal(SEA_RULES.seaShot(e, { r: R(1), ...broadside(1, { z: [0, 0, 0, 0, 0, 0] }) }).ok, false, 'six balls from five guns');
  assert.equal(SEA_RULES.seaShot(e, { r: R(1), ...broadside(1, { d: 3, z: [0] }) }).ok, true, 'a barrel off her stern');
  assert.equal(SEA_RULES.seaShot(e, { r: R(1), ...broadside(1) }).ok, true);
  const hull = fightRowOf(e, SEED)[2];
  assert.ok(hull < cls.hullHp, 'her hull counted down');
  assert.equal(SEA_RULES.seaShot(e, { r: R(2), ...broadside(2) }).ok, false, 'the same battery before it loads');
  assert.equal(SEA_RULES.seaShot(e, { r: R(2), ...broadside(1, { z: [0] }) }).ok, false, 'a sixth ball of the same volley');
  assert.equal(SEA_RULES.seaShot(e, { r: R(2), ...broadside(2, { d: 1, z: [0] }) }).ok, true, 'her other side, loaded');
  tick(2_000);
  assert.equal(SEA_RULES.seaShot(e, { r: R(3), ...broadside(3) }).ok, false, 'two seconds is no long gun\'s reload');
  tick(2_600 - RELOAD_SLACK_MS);
  assert.equal(SEA_RULES.seaShot(e, { r: R(3), ...broadside(3, { z: [0] }) }).ok, true, 'loaded at half her reload, the quickest a crew is drilled');
  for (let v = 4; fightRowOf(e, SEED)[5] === FIGHT_STATE.afloat; v++) {
    tick(10_000);
    assert.equal(SEA_RULES.seaShot(e, { r: R(v), ...broadside(v, { z: [0] }) }).ok, true);
  }
  assert.equal(fightRowOf(e, SEED)[5], FIGHT_STATE.struck);
  const gold = e.goldPieces;
  assert.equal(SEA_RULES.seaTake(e, { r: R(9), s: SEED }).ok, true);
  assert.ok(e.goldPieces > gold || e.items.length > 0, 'her hold paid');
  assert.equal(SEA_RULES.seaTake(e, { r: R(9), s: SEED }).ok, false, 'taken twice');
  assert.equal(SEA_RULES.seaShot(e, { r: R(99), ...broadside(99) }).ok, false, 'a ship taken fights no more');
  assert.equal(FIELD_LAWS.seaFights(e.seaFights), true);
  // another, sunk: each of her casks hauled once, none she never had
  const S2 = SEED + 1;
  assert.equal(SEA_RULES.seaMeet(e, { s: S2, c: SLOOP, ...AT, w: 0 }).ok, true);
  for (let v = 200; fightRowOf(e, S2)[5] < FIGHT_STATE.sunk; v++) {
    tick(10_000);
    assert.equal(SEA_RULES.seaShot(e, { r: R(v), ...broadside(v, { s: S2 }) }).ok, true);
  }
  assert.equal(SEA_RULES.seaTake(e, { r: R(5), s: S2 }).ok, false, 'a sunk ship is no prize to board');
  const n = flotsamKeys(SHIP_CLASSES[SLOOP], S2).length;
  assert.equal(SEA_RULES.seaCask(e, { r: R(5), s: S2, n: 0 }).ok, true);
  assert.equal(SEA_RULES.seaCask(e, { r: R(6), s: S2, n: 0 }).ok, false, 'a cask hauled twice');
  assert.equal(SEA_RULES.seaCask(e, { r: R(6), s: S2, n: n }).ok, false, 'a cask she never had');
});

test("the record's bounds: a full record lets a finished fight go first; the Captain's Due's most is the set's own; a fight's value outside its law is refused", () => {
  const e = sheetOf();
  e.seaFights = { f: Array.from({ length: SEA_FIGHTS_MOST }, (_, i) => [i + 1, SLOOP, 0, 0, 0, i === 3 ? FIGHT_STATE.taken : 0, 0, 0, 0, 0, 0, i + 1]), g: [] };
  assert.equal(SEA_RULES.seaMeet(e, { s: SEED, c: SLOOP, ...AT, w: 0 }).ok, true);
  const rows = seaFightsOf(e).f;
  assert.equal(rows.length, SEA_FIGHTS_MOST);
  assert.equal(rows.some((r) => r[0] === 4), false, 'the taken one went');
  assert.equal(rows.at(-1)[0], SEED);
  const due = SIGIL_SETS.eltheric.tiers.flat(2).map((x) => (Array.isArray(x?.guns) ? x.guns[1] : null)).filter((x) => x != null);
  assert.ok(due.length === 0 || 1 + Math.max(...due) / 100 <= DUE_GUNS_MOST);
  assert.ok(HARM_MOST >= DUE_GUNS_MOST);
  assert.equal(FIELD_LAWS.seaFights({ f: [[1, 63, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]], g: [] }), true);
  assert.equal(FIELD_LAWS.seaFights({ f: [[1, 64, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]], g: [] }), false);
  assert.equal(FIELD_LAWS.seaFights({ f: [], g: [[4, 0, 0, 0]] }), false);
  assert.equal(FIELD_LAWS.seaFights({ f: [], g: [], x: 1 }), false);
  assert.equal(FIELD_LAWS.seaFights({ f: [], g: [], l: [[2, 9]] }), true);
  assert.equal(FIELD_LAWS.seaFights({ f: [], g: [], l: [[16, 9]] }), false, 'no legend past the list');
  assert.equal(FIELD_LAWS.seaFights({ f: [], g: [], l: [[2, 9], [2, 10]] }), false, 'one end a legend');
  assert.deepEqual(seaFightsCopy({ f: [], g: [], l: [[2, 9]] }).l, [[2, 9]], "the legends' ends go where the save goes");
  // a ship whose fight the judge counts burns for the eye alone
  const d = createShipDamage({ hullHp: 200, sailHp: 100, crew: 10 });
  d.held = true;
  d.apply({ hull: 0, sail: 0, crew: 0, fire: true }, 0);
  d.step(5, 5);
  assert.equal(d.fires, 1);
  assert.deepEqual([d.hull, d.sail, d.crew], [200, 100, 10]);
});

test('the honest captain through the naval host: a Pirate Sloop met and struck by the judge\'s count, her numbers laid as the judge counted them, her hold taken into the pack by the home with no coin of the page\'s (mutants: the page lays its own harm; the hold the page\'s)', { skip }, async (t) => {
  t.after(() => {
    free();
    clockOff();
  });
  clockOn();
  const X = await homeIn();
  const entity = sheetOf();
  let n = 500;
  setActHome({
    act: async (/** @type {string} */ k, /** @type {any} */ a, /** @type {any} */ settled) => {
      n += 1;
      const mine = n;
      await X.send({ t: 'do', n: mine, k, a });
      await until(() => X.ws.all('did').some((f) => f.n === mine));
      return settled(X.ws.all('did').find((f) => f.n === mine), false);
    },
  }, entity);
  groupsHeard({ hg: ['fleet'] });
  const said = /** @type {string[]} */ ([]);
  const cls = SHIP_CLASSES[SLOOP];
  const entry = { id: 'sea:1', ship: { seed: SEED, cls, damage: createShipDamage({ hullHp: cls.hullHp, sailHp: cls.sailHp, crew: cls.crew }) } };
  let landed = 0;
  const fights = createSeaFightsOf({
    say: (text) => said.push(text),
    land: (en, hurt) => {
      landed += 1;
      en.ship.damage.apply(hurt, 0);
    },
    at: () => AT,
    stats: () => null,
    uidOf: (s) => Number(String(s).slice(3)),
  });
  const hit = (/** @type {number} */ v) => ({ type: 'hit', side: 'starboard', volley: v, gun: 'long', shot: null, shooter: `me:${SHIP.u}` });
  for (let v = 1; v < 40 && entry.ship.damage.state === 'afloat'; v++) {
    tick(10_000);
    for (let b = 0; b < 2; b++) assert.equal(fights.ball(entry, hit(v), 'hull', true), true);
    const was = landed;
    await until(() => landed > was || said.length > 0);
    assert.deepEqual(said, []);
    assert.equal(Math.round(entry.ship.damage.hull), X.row()[2], 'her hull as the judge counted it');
  }
  assert.equal(entry.ship.damage.state, 'struck');
  assert.equal(X.row()[5], FIGHT_STATE.struck);
  assert.equal(entry.ship.damage.held, true);
  assert.equal(fights.ball(entry, { ...hit(1), shooter: 'sea:2' }, 'hull', false), true, "another's blow lays nothing on her");
  const gold = X.saved().goldPieces;
  const items = X.saved().items.length;
  assert.deepEqual(drawHold(cls, SEED, fights.lots(entry, () => [{ fake: true }])), [], 'none of the page\'s own');
  await until(() => said.length > 0);
  assert.match(said[0], /Your crew carries the plunder to your pack/);
  assert.ok(X.saved().goldPieces > gold || X.saved().items.length > items, 'the home paid her hold');
  assert.equal(X.row()[5], FIGHT_STATE.taken);
  assert.equal(entity.items.length, X.saved().items.length, 'the page laid the pieces the home rolled, none of its own');
  // another sloop sunk by the judge's count: each of her casks hauled by its act, once; a cask of a ship it never
  // counted is the host's own
  const S2 = SEED + 2;
  const sunk = { id: 'sea:3', ship: { seed: S2, cls, damage: createShipDamage({ hullHp: cls.hullHp, sailHp: cls.sailHp, crew: cls.crew }) } };
  for (let v = 300; v < 340 && fightRowOf(X.saved(), S2)?.[5] !== FIGHT_STATE.sunk; v++) {
    tick(10_000);
    for (let b = 0; b < 5; b++) fights.ball(sunk, hit(v), 'hull', true);
    const was = landed;
    await until(() => landed > was);
  }
  assert.equal(fightRowOf(X.saved(), S2)[5], FIGHT_STATE.sunk);
  said.length = 0;
  const keys = flotsamKeys(cls, S2);
  assert.equal(fights.cask({ from: 'merchantCoaster', lot: keys[0] }), false, "a cask of a ship the judge never counted is the host's own");
  for (const lot of keys) assert.equal(fights.cask({ from: cls.id, lot }), true);
  assert.equal(fights.cask({ from: cls.id, lot: keys[0] }), false, 'no cask of hers is left to haul');
  await until(() => said.length >= keys.length);
  assert.ok(said.every((s) => /Your crew carries the plunder/.test(s)), said.join(' | '));
  assert.equal(fightRowOf(X.saved(), S2)[8], (1 << keys.length) - 1, 'each cask hauled once');
});

test('the cheats through the real home: a prize never won, taken twice, a ship too great met, shot from a ship the record does not hold, before the guns load, with more balls than guns and from far away are refused, and nothing is paid (mutants: the seat unread; the meet\'s pixel unread)', { skip }, async (t) => {
  t.after(clockOff);
  clockOn();
  const X = await homeIn();
  const gold = X.saved().goldPieces;
  assert.equal((await X.ask('seaTake', { s: SEED }))?.ok, false, 'a prize never met');
  assert.equal((await X.ask('seaMeet', { s: SEED, c: FLAGSHIP, ...AT, w: 1 }))?.ok, false, 'a flagship in the deep at the first level');
  assert.equal((await X.ask('seaMeet', { s: SEED, c: SLOOP, x: 400, y: 100, w: 0 }))?.ok, false, 'met far from the seat');
  assert.equal((await X.ask('seaMeet', { s: SEED, c: SLOOP, ...AT, w: 0 }))?.ok, true);
  assert.equal((await X.ask('seaTake', { s: SEED }))?.ok, false, 'a prize never won');
  assert.equal((await X.ask('seaShot', broadside(1, { u: 77 })))?.ok, false, 'a ship the record does not hold');
  assert.equal((await X.ask('seaShot', broadside(1, { z: [0, 0, 0, 0, 0, 0, 0, 0] })))?.ok, false, 'eight balls from five guns');
  tick(10_000);
  assert.equal((await X.ask('seaShot', broadside(1)))?.ok, true);
  assert.equal((await X.ask('seaShot', broadside(2)))?.ok, false, 'before the guns load');
  await X.move(SEAT, FAR);
  tick(10_000);
  assert.equal((await X.ask('seaShot', broadside(3)))?.ok, false, 'a fight from far away');
  await X.move(FAR, SEAT);
  await fightTo(X, FIGHT_STATE.struck, 4);
  await X.move(SEAT, FAR);
  assert.equal((await X.ask('seaTake', { s: SEED }))?.ok, false, 'a prize taken from far away');
  await X.move(FAR, SEAT);
  assert.equal(X.saved().goldPieces, gold, 'nothing paid yet');
  assert.equal((await X.ask('seaTake', { s: SEED }))?.ok, true);
  const paid = X.saved().goldPieces;
  assert.equal((await X.ask('seaTake', { s: SEED }))?.ok, false, 'taken twice');
  assert.equal(X.saved().goldPieces, paid);
});

/** A legend's class, her haunt and its waters' word. @param {string} id */
const legendAt = (id) => {
  const legend = /** @type {any} */ (LEGENDS.find((l) => l.id === id));
  const h = hauntOf(legend);
  return { legend, c: SHIP_CLASSES.findIndex((c) => c.id === legend.classId), x: h.px, y: h.py, w: 2 + BANDS.indexOf(/** @type {any} */ (etherBandAt(h.px))) };
};
/** The ms of the judge's clock the aether takes to raise a legend again. */
const RISE_MS = Math.ceil((LEGEND_RISE_DAYS * 1440) / ONLINE_MINUTES_PER_MS) + 1;
/** Broadsides at the reload until row `s` of `e` is sunk. @param {any} e @param {number} s @param {number} v0 */
function sinkByRules(e, s, v0) {
  for (let v = v0; v < v0 + 400 && fightRowOf(e, s)[5] < FIGHT_STATE.sunk; v++) {
    tick(10_000);
    assert.equal(SEA_RULES.seaShot(e, { r: R(v), ...broadside(v, { s }) }).ok, true);
  }
  assert.equal(fightRowOf(e, s)[5], FIGHT_STATE.sunk);
}

test("a prize claimed and a legend ended: a taken ship joins the record's ships once, on her prize deed's value; a legend is met only in her haunt, and her end pays her purse and rolls her piece once until the aether raises her (mutants: the claim's state unread; the claim kept twice; the haunt unread; the legend paid every time)", { skip }, (t) => {
  t.after(clockOff);
  clockOn();
  const e = sheetOf();
  assert.equal(SEA_RULES.seaMeet(e, { s: SEED, c: SLOOP, ...AT, w: 0 }).ok, true);
  assert.equal(SEA_RULES.seaClaim(e, { s: SEED, u: 900 }).ok, false, 'a prize never struck');
  for (let v = 1; fightRowOf(e, SEED)[5] === FIGHT_STATE.afloat; v++) {
    tick(10_000);
    assert.equal(SEA_RULES.seaShot(e, { r: R(v), ...broadside(v, { z: [0] }) }).ok, true);
  }
  assert.equal(SEA_RULES.seaClaim(e, { s: SEED, u: 900 }).ok, false, 'struck, not yet taken');
  assert.equal(SEA_RULES.seaTake(e, { r: R(80), s: SEED }).ok, true);
  assert.equal(SEA_RULES.seaClaim(e, { s: SEED, u: SHIP.u }).ok, false, 'a number the record holds');
  assert.equal(SEA_RULES.seaClaim(e, { s: SEED, u: 900 }).ok, true);
  const h = SHIP_CLASSES[SLOOP].hull;
  assert.deepEqual(e.yardShips.at(-1), { u: 900, h, v: prizeDeedValue(h), c: 0 });
  assert.ok(fightRowOf(e, SEED)[8] & FIGHT_CLAIMED);
  assert.equal(SEA_RULES.seaClaim(e, { s: SEED, u: 901 }).ok, false, 'claimed twice');
  assert.equal(e.yardShips.length, 2);
  // a legend: only in her haunt, past the Veil in her band
  const W = legendAt('wake');
  assert.equal(SEA_RULES.seaMeet(e, { s: 77, c: W.c, x: W.x + 80, y: W.y, w: 2 + BANDS.indexOf(/** @type {any} */ (etherBandAt(W.x + 80))) }).ok, false, 'outside her haunt');
  assert.equal(SEA_RULES.seaMeet(e, { s: 77, c: W.c, x: W.x, y: W.y, w: W.w }).ok, true);
  const gold = e.goldPieces;
  sinkByRules(e, 77, 100);
  assert.equal(e.goldPieces - gold >= W.legend.purse, true, 'her purse paid');
  assert.equal(FIELD_LAWS.seaFights(e.seaFights), true);
  assert.equal(SEA_RULES.seaMeet(e, { s: 78, c: W.c, x: W.x, y: W.y, w: W.w }).ok, false, 'ended, she sails no more until the aether raises her');
  tick(RISE_MS);
  assert.equal(SEA_RULES.seaMeet(e, { s: 78, c: W.c, x: W.x, y: W.y, w: W.w }).ok, true, 'risen again');
  const again = e.goldPieces;
  sinkByRules(e, 78, 600);
  assert.equal(e.goldPieces - again >= W.legend.purse, true, 'risen, her purse is paid again');
  // two copies of her met while she sailed: the second's end pays nothing
  tick(RISE_MS);
  assert.equal(SEA_RULES.seaMeet(e, { s: 81, c: W.c, x: W.x, y: W.y, w: W.w }).ok, true);
  assert.equal(SEA_RULES.seaMeet(e, { s: 82, c: W.c, x: W.x, y: W.y, w: W.w }).ok, true);
  sinkByRules(e, 81, 700);
  const once = e.goldPieces;
  sinkByRules(e, 82, 800);
  assert.equal(e.goldPieces - once < W.legend.purse, true, 'her purse paid once a rising');
  // the Abyss's legend carries her piece every time
  const S = legendAt('starless');
  const items = e.items.length;
  assert.equal(SEA_RULES.seaMeet(e, { s: 79, c: S.c, x: S.x, y: S.y, w: S.w }).ok, true);
  sinkByRules(e, 79, 1000);
  assert.equal(e.items.length > items, true, 'her piece of the Tidemail');
  assert.equal(e.items.some((it) => it.aetheric || /Tidemail|Eltheric/i.test(String(it.name ?? ''))), true, JSON.stringify(e.items.map((it) => it.name)));
});

test("the honest captain claims her prize and sells it at the yard by the record; a legend's purse and piece are the home's, the page's own purse paid nothing where the server holds the fleet (mutants: the page's claim unsent; the page pays the legend's purse)", { skip }, async (t) => {
  t.after(() => {
    free();
    clockOff();
  });
  clockOn();
  const X = await homeIn();
  const entity = sheetOf();
  let n = 700;
  setActHome({
    act: async (/** @type {string} */ k, /** @type {any} */ a, /** @type {any} */ settled) => {
      n += 1;
      const mine = n;
      await X.send({ t: 'do', n: mine, k, a });
      await until(() => X.ws.all('did').some((f) => f.n === mine));
      return settled(X.ws.all('did').find((f) => f.n === mine), false);
    },
  }, entity);
  groupsHeard({ hg: ['fleet'] });
  const said = /** @type {string[]} */ ([]);
  let landed = 0;
  const fights = createSeaFightsOf({
    say: (text) => said.push(text),
    land: (en, hurt) => {
      landed += 1;
      en.ship.damage.apply(hurt, 0);
    },
    at: () => AT,
    stats: () => null,
    uidOf: (s) => Number(String(s).slice(3)),
  });
  const cls = SHIP_CLASSES[SLOOP];
  const entry = { id: 'sea:9', ship: { seed: SEED + 9, cls, damage: createShipDamage({ hullHp: cls.hullHp, sailHp: cls.sailHp, crew: cls.crew }) } };
  const hit = (/** @type {number} */ v) => ({ type: 'hit', side: 'starboard', volley: v, gun: 'long', shot: null, shooter: `me:${SHIP.u}` });
  for (let v = 100; v < 160 && entry.ship.damage.state === 'afloat'; v++) {
    tick(10_000);
    fights.ball(entry, hit(v), 'hull', true);
    fights.ball(entry, hit(v), 'hull', true);
    const was = landed;
    await until(() => landed > was);
  }
  assert.equal(entry.ship.damage.state, 'struck');
  drawHold(cls, SEED + 9, fights.lots(entry, () => []));
  await until(() => fightRowOf(X.saved(), SEED + 9)?.[5] === FIGHT_STATE.taken);
  assert.equal(fights.claimed(entry, { UID: 4242 }), 'claim');
  await until(() => (X.saved().yardShips ?? []).some((s) => s.u === 4242));
  const rec = X.saved().yardShips.find((s) => s.u === 4242);
  assert.deepEqual(rec, { u: 4242, h: cls.hull, v: prizeDeedValue(cls.hull), c: 0 });
  const gold = X.saved().goldPieces;
  assert.equal((await X.ask('shipyardSell', { u: 4242, s: 1000 }))?.ok, true, 'the yard buys the record\'s prize');
  assert.ok(X.saved().goldPieces > gold, 'and the home pays for her');
  // a legend ended on the page: no purse of its own where the server holds the fleet
  let credited = 0;
  const mids = /** @type {string[]} */ ([]);
  const ether = createEtherHost({ ledger: { legendDay: () => null, endLegend: () => {} }, day: () => 1, credit: (/** @type {number} */ g) => (credited += g), mid: (/** @type {string} */ s) => mids.push(s) });
  assert.equal(ether.legendEnded('wake', 'sink'), 0);
  assert.equal(credited, 0, "the page's purse pays nothing of hers");
  assert.match(mids[0], /sunk/);
  free();
  assert.equal(ether.legendEnded('wake', 'sink') > 0, true, 'where the page holds the fleet it pays as before');
});

test('the prize cheats through the real home: a claim of a ship never taken, twice, from far away, and a legend met outside her haunt are refused (mutants: the claim\'s seat unread)', { skip }, async (t) => {
  t.after(clockOff);
  clockOn();
  const X = await homeIn();
  assert.equal((await X.ask('seaClaim', { s: SEED, u: 900 }))?.ok, false, 'a ship never met');
  assert.equal((await X.ask('seaMeet', { s: SEED, c: SLOOP, ...AT, w: 0 }))?.ok, true);
  await fightTo(X, FIGHT_STATE.struck, 1);
  assert.equal((await X.ask('seaClaim', { s: SEED, u: 900 }))?.ok, false, 'a ship never taken');
  assert.equal((await X.ask('seaTake', { s: SEED }))?.ok, true);
  await X.move(SEAT, FAR);
  assert.equal((await X.ask('seaClaim', { s: SEED, u: 900 }))?.ok, false, 'a claim from far away');
  await X.move(FAR, SEAT);
  assert.equal((await X.ask('seaClaim', { s: SEED, u: 900 }))?.ok, true);
  assert.equal((await X.ask('seaClaim', { s: SEED, u: 901 }))?.ok, false, 'claimed twice');
  assert.equal(X.saved().yardShips.filter((s) => s.u === 900 || s.u === 901).length, 1);
  const W = legendAt('wake');
  assert.equal((await X.ask('seaMeet', { s: 77, c: W.c, x: W.x, y: W.y, w: W.w }))?.ok, false, 'a legend from the Bay');
  const cell = `world:${Math.floor(W.x / WORLD_CELL)},${Math.floor(W.y / WORLD_CELL)}`;
  await X.move(SEAT, cell);
  assert.equal((await X.ask('seaMeet', { s: 77, c: W.c, x: W.x, y: W.y, w: W.w }))?.ok, true, 'a legend in her haunt');
  assert.equal(legendOfClass(SHIP_CLASSES[W.c].id)?.id, 'wake');
  // the Abyss's legend sunk through the home: her purse and her piece of the Tidemail in the record
  const S = legendAt('starless');
  await X.move(cell, `world:${Math.floor(S.x / WORLD_CELL)},${Math.floor(S.y / WORLD_CELL)}`);
  assert.equal((await X.ask('seaMeet', { s: 79, c: S.c, x: S.x, y: S.y, w: S.w }))?.ok, true);
  const gold = X.saved().goldPieces;
  const items = X.saved().items.length;
  for (let v = 500; v < 900 && fightRowOf(X.saved(), 79)[5] < FIGHT_STATE.sunk; v++) {
    tick(10_000);
    assert.equal((await X.ask('seaShot', broadside(v, { s: 79 })))?.ok, true);
  }
  assert.equal(X.saved().goldPieces - gold >= S.legend.purse, true, 'her purse paid by the home');
  assert.equal(X.saved().items.length > items, true, 'her piece in the pack');
  assert.equal((await X.ask('seaMeet', { s: 80, c: S.c, x: S.x, y: S.y, w: S.w }))?.ok, false, 'ended, she is met no more this month');
});
