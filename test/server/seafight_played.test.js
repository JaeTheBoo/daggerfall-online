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
import { holdAllSkills, FIELD_LAWS, SEA_FIGHTS_MOST } from '../../src/net/realm/saveOwners.js';
import { setActHome } from '../../src/systems/realmActs.js';
import { SEA_RULES } from '../../src/systems/naval/seaActs.js';
import { seaFightsOf, fightRowOf, FIGHT_STATE, HARM_MOST, DUE_GUNS_MOST, RELOAD_SLACK_MS } from '../../src/systems/naval/seaFight.js';
import { SHIP_CLASSES } from '../../src/systems/naval/navalShips.js';
import { flotsamKeys, drawHold } from '../../src/systems/naval/navalPlunder.js';
import { createShipDamage } from '../../src/systems/naval/navalDamage.js';
import { createSeaFightsOf } from '../../src/scenes/naval/seaFightHeld.js';
import { SIGIL_SETS } from '../../src/systems/sigil/sigilSets.js';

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
  assert.deepEqual(fightRowOf(e, SEED), [SEED, SLOOP, cls.hullHp, cls.sailHp, cls.crew, 0, AT.x, AT.y, 0, 0, 0]);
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
  e.seaFights = { f: Array.from({ length: SEA_FIGHTS_MOST }, (_, i) => [i + 1, SLOOP, 0, 0, 0, i === 3 ? FIGHT_STATE.taken : 0, 0, 0, 0, 0, 0]), g: [] };
  assert.equal(SEA_RULES.seaMeet(e, { s: SEED, c: SLOOP, ...AT, w: 0 }).ok, true);
  const rows = seaFightsOf(e).f;
  assert.equal(rows.length, SEA_FIGHTS_MOST);
  assert.equal(rows.some((r) => r[0] === 4), false, 'the taken one went');
  assert.equal(rows.at(-1)[0], SEED);
  const due = SIGIL_SETS.eltheric.tiers.flat(2).map((x) => (Array.isArray(x?.guns) ? x.guns[1] : null)).filter((x) => x != null);
  assert.ok(due.length === 0 || 1 + Math.max(...due) / 100 <= DUE_GUNS_MOST);
  assert.ok(HARM_MOST >= DUE_GUNS_MOST);
  assert.equal(FIELD_LAWS.seaFights({ f: [[1, 64, 0, 0, 0, 0, 0, 0, 0, 0, 0]], g: [] }), false);
  assert.equal(FIELD_LAWS.seaFights({ f: [], g: [[4, 0, 0, 0]] }), false);
  assert.equal(FIELD_LAWS.seaFights({ f: [], g: [], x: 1 }), false);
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
