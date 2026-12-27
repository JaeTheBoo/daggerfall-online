// The game server's count of each seat's health, magicka and fatigue in a dungeon it runs (game-server/src/seatVitals.js),
// and the client's half of it (src/scenes/gsVitalsHost.js).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import {
  RoomVitals, VITALS_MODES, VIT_PVE, VIT_ACK_MS, VIT_CUT_MIN, VITALS_MEMORY_MS, VIT_HEALTH_PER_LEVEL, VIT_REPORT_HZ, VIT_ALLY_M,
} from '../../game-server/src/seatVitals.js';
import { lifeStealMost } from '../../src/systems/lifeSteal.js';
import { guardBookOf } from '../../game-server/src/seatGuards.js';
import { vitalsFromEnv } from '../../game-server/src/gameServer.js';
import { stockSheet } from '../../game-server/src/character.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { loadGameFiles, dungeonLevel } from '../../game-server/src/levels.js';
import { seatFrame, seatPlayer, CLOSE_BAD_FRAME } from '../../game-server/src/seats.js';
import { readGsVit, readGsVitDown, readGsHarm, readGsCast, readGsGift, spellKey, GS_VIT_REPORT_MS, GS_GIFT_MATES_MAX } from '../../src/net/gsWire.js';
import { GIFT_WINDOW_MS } from '../../game-server/src/spells.js';
import { MISSILE_SPEED } from '../../src/systems/spellcast.js';
import { PVP_VITALS, VITAL_WHOLE, DECLARE, potionHealAt, healthCapAt } from '../../src/net/wild/pvpVitals.js';
import { respawnHealth } from '../../src/systems/deathRespawn.js';
import { createGsVitalsHost } from '../../src/scenes/gsVitalsHost.js';
import { pvpPotionDrunk, resetPvpPotions } from '../../src/combat/pvpPotions.js';
import { POTION_RECIPES, potionRecipeKey } from '../../src/systems/potionRecipes.js';
import { TEMPLATES } from '../../src/systems/item/itemKinds.js';
import { SPAWNER_ARMS, RESTING_DISTANCE } from '../../src/systems/encounters.js';
import { CLASSIC_MINUTES_PER_SECOND } from '../../src/systems/worldTick.js';
import { createPlayerMagic } from '../../src/scenes/hostMagic.js';
import { setServedCasts } from '../../src/systems/servedCasts.js';
import { openSeatEvents, tallyUse } from '../../game-server/src/seatEvents.js';
import { SKILLS } from '../../src/systems/skills.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const files = skip ? null : loadGameFiles(ARENA2);
const CEMETERY = 'dungeon:m131233';
const REST_ARM = SPAWNER_ARMS.dungeonRest;

/** A room the count lives in, enforcing unless told: its foes (none unless given) and its log. */
function roomOf({ mode = 'enforce', foes = [] } = {}) {
  const lines = [];
  const room = { log: (line) => lines.push(line), key: 'dungeon:test', nowMs: 0, foes, rest: new Map(), bodies: [] };
  room.vitals = new RoomVitals(room, { mode });
  return { room, vitals: room.vitals, lines };
}
/** A hostile foe within rest's distance of a seat at the origin: no rest pays while it stands. */
const near = () => ({ dead: false, ai: { isHostile: true, feet: [1, 0, 0] } });
/** A seat on its record's sheet: `max` health at level 5, standing at the origin. */
function seatOf({ account = 'acct-a', ci = 'r1', rid = 'relay0001', max = 100, level = 5, items = [] } = {}) {
  const sheet = Object.assign(stockSheet(), { level, maxHealth: max, health: max, items });
  const sent = [];
  return { account, ci, name: account, rid, sheet, sheetFrom: 'record', level, sent, send: (f) => sent.push(f), shadow: { anchored: true, motor: { pos: [0, 0, 0] } } };
}
/** A report as readGsVit hands it on. */
const vit = (n, w, h, extra = {}) => ({ n, w, h, hm: 100, m: null, mm: null, f: null, fm: null, u: [], g: [], ...extra });
/** A foe whose blows the client scales by `scale`. */
const foe = (scale) => ({ entity: scale ? { damageScale: scale } : {} });
const vits = (seat) => seat.sent.filter((f) => f.t === 'vit');
const fx = (type, subType, o = {}) => ({
  type, subType, durationBase: 3, durationMod: 0, durationPerLevel: 1, chanceBase: 100, chanceMod: 0, chancePerLevel: 1,
  magnitudeBaseLow: 10, magnitudeBaseHigh: 20, magnitudeLevelBase: 1, magnitudeLevelHigh: 2, magnitudePerLevel: 1, ...o,
});
/** Heal Health, 30 at most at level 5. */
const HEAL = { name: 'Heal', element: 4, rangeType: 0, custom: true, effects: [fx(10, 8)] };
const bottle = (name, n = 1) => ({ group: 'UselessItems1', templateIndex: TEMPLATES.Glass_Bottle, stackCount: n, potionRecipeKey: potionRecipeKey(POTION_RECIPES.find((r) => r.name === name).ingredients) });

test('vitals: the dungeon table stands on the numbers it names, and GS_VITALS enforces unless it says measure', () => {
  assert.equal(VIT_PVE.hpRegen, PVP_VITALS.hpRegen, 'unseen regen is PvP\'s');
  assert.equal((100 * VIT_PVE.hpRegen) / VITAL_WHOLE, 0.1, 'a tenth of a point a second at 100 health: all a client that keeps no blow off ignores, past its bank');
  assert.equal(VIT_PVE.bank, 0.25);
  assert.ok(1000 / GS_VIT_REPORT_MS < VIT_REPORT_HZ, 'the server takes every report an honest client sends');
  assert.deepEqual(VITALS_MODES, ['measure', 'enforce', 'all']);
  assert.deepEqual([vitalsFromEnv(undefined), vitalsFromEnv(''), vitalsFromEnv('measure'), vitalsFromEnv('enforce'), vitalsFromEnv('all')], ['enforce', 'enforce', 'measure', 'enforce', 'all']);
  // `all` enforces health and cuts the pools; enforce alone leaves them logged
  assert.deepEqual([new RoomVitals({}, { mode: 'all' }).enforce, new RoomVitals({}, { mode: 'all' }).cutPools, new RoomVitals({}, { mode: 'enforce' }).cutPools], [true, true, false]);
  assert.equal(new RoomVitals({}, { mode: 'all', rise: 'refuse' }).refuseRise, true, 'and refuses a rise with no reason as enforce does');
  assert.throws(() => vitalsFromEnv('1'), /GS_VITALS must be one of measure, enforce/, 'anything else stops the start');
  // the server's start hands every room its mode; a room built bare, as the tests build one, only measures
  assert.equal(new RoomVitals({}).enforce, false, 'a room measures unless told');
});

test('vitals: a count starts at the record\'s maximum, with the best body\'s health for each signed level past it, and a join at the lower of the claim and that', () => {
  const { vitals, lines } = roomOf();
  const seat = seatOf();
  vitals.join(seat, { vt: true, signed: 7 }, 0);
  assert.equal(seat.vitals.max, 100 + 2 * VIT_HEALTH_PER_LEVEL, 'two levels past the record');
  assert.deepEqual(vitals.report(seat, vit(1, 0, 80, { hm: 170 }), 0), { hp: 80 }, 'a claim under it is the start');
  assert.deepEqual(vits(seat), []);
  const over = seatOf({ account: 'acct-b' });
  vitals.join(over, { vt: true, signed: 5 }, 0);
  assert.deepEqual(vitals.report(over, vit(1, 0, 150, { hm: 150 }), 0), { hp: 100 }, 'a claim past it starts at the record\'s maximum');
  assert.deepEqual(vits(over), [{ t: 'vit', w: 1, c: 50 }], 'and the client is cut to it');
  assert.ok(lines.some((l) => l.includes('shows 150 health at most, past the 100')), 'a shown maximum past the server\'s is logged');
  over.vitals.credit = 1000;
  over.vitals.creditAt = 0;
  assert.deepEqual(vitals.report(over, vit(2, 1, 1000, { hm: 1000 }), 0), { hp: 100 * VIT_PVE.maxSlack }, 'later, a rise reaches the shown maximum, held to its slack');
  const none = seatOf({ account: 'acct-c', level: 1 });
  none.sheetFrom = 'claim';
  vitals.join(none, { vt: true, signed: 3 }, 0);
  assert.equal(none.vitals.max, healthCapAt(3), 'a seat with no record: the most PvP allows at its signed level');
});

test('vitals: a foe\'s blow comes off the count at the client\'s scale, leaves a full count at 1, and the harm frame carries its word', () => {
  const { vitals } = roomOf({ foes: [near()] });
  const seat = seatOf();
  vitals.join(seat, { vt: true, signed: 5 }, 0);
  vitals.report(seat, vit(1, 0, 90), 0);
  assert.equal(vitals.harm(seat, foe(1.5), 20, 100), 1, 'the first word');
  assert.equal(seat.vitals.hp, 60, '20 at the client\'s scale of 1.5');
  assert.equal(vitals.harm(seat, foe(), 0, 100), 0, 'a miss takes nothing and is no word');
  const full = seatOf({ account: 'acct-b' });
  vitals.join(full, { vt: true, signed: 5 }, 0);
  vitals.harm(full, foe(), 500, 100);
  assert.equal(full.vitals.hp, 1, 'FULL-GUARD: one blow never takes a full count to 0');
  vitals.harm(full, foe(), 500, 200);
  assert.ok(full.vitals.hp <= 0 && vitals.pending.has(full.vitals), 'the next one does, and the count waits for its client');
});

test('vitals: the credit fills from unseen regen up to its bank, and a paid credit not spent lapses to the bank', () => {
  const { vitals } = roomOf({ foes: [near()] });
  const seat = seatOf();
  vitals.join(seat, { vt: true, signed: 5 }, 0);
  const L = seat.vitals;
  assert.equal(L.credit, 100 * VIT_PVE.bank, 'a count starts with its bank full');
  vitals.report(seat, vit(1, 0, 50), 0);
  vitals.report(seat, vit(2, 0, 75), 0);
  assert.ok(Math.abs(L.credit) < 1e-9, 'a rise of 25 spent the bank');
  vitals.heal(seat, 60, 100_000);
  const regen = (100 * VIT_PVE.hpRegen * 100) / VITAL_WHOLE;
  assert.ok(Math.abs(L.credit - (regen + 60)) < 1e-9, '100 s of unseen regen, and a heal the server saw on top');
  assert.deepEqual(vitals.report(seat, vit(3, 0, 75), 100_000 + PVP_VITALS.creditMs + 1), { hp: 75 });
  assert.ok(Math.abs(L.credit - 100 * VIT_PVE.bank) < 1e-6, 'not taken in time, it lapses to the bank');
});

test('vitals: a rest pays a rise only with no hostile foe within its distance and no blow since the last report', () => {
  const standing = near();
  const { room, vitals } = roomOf({ foes: [standing] });
  const seat = seatOf();
  vitals.join(seat, { vt: true, signed: 5 }, 0);
  vitals.report(seat, vit(1, 0, 50), 0);
  seat.vitals.credit = 0;
  vitals.report(seat, vit(2, 0, 55), 1000);
  assert.equal(vits(seat).length, 1, 'a foe near: no rest, and the rise is cut');
  const w = vits(seat)[0].w;
  standing.ai.feet = [RESTING_DISTANCE + 1, 0, 0];
  vitals.report(seat, vit(3, w, 55), 2000);
  assert.equal(vits(seat).length, 1, 'none near: the rest paid it');
  room.rest.set(1, near());
  vitals.report(seat, vit(4, w, 65), 3000);
  assert.equal(vits(seat).length, 2, 'a rest\'s encounter near is a foe near');
  room.rest.clear();
  const struck = vitals.harm(seat, foe(), 1, 3500);
  vitals.report(seat, vit(5, struck, 67), 4000);
  assert.equal(vits(seat).length, 3, 'a blow since the last report: no rest');
});

test('vitals: a Regenerate the seat cast pays its rounds, and nothing past them', () => {
  const { vitals } = roomOf({ foes: [near()] });
  const seat = seatOf();
  vitals.join(seat, { vt: true, signed: 5 }, 0);
  vitals.report(seat, vit(1, 0, 50), 0);
  seat.vitals.credit = 0;
  const REGEN = { name: 'Regen', element: 4, rangeType: 0, custom: true, effects: [fx(18, 255, { durationBase: 10, durationPerLevel: 1, durationMod: 0, magnitudeBaseLow: 2, magnitudeBaseHigh: 2, magnitudeLevelBase: 0, magnitudeLevelHigh: 0 })] };
  vitals.healCast(seat, REGEN, 5, seat, 0);
  const round = 1000 / CLASSIC_MINUTES_PER_SECOND;
  assert.deepEqual(vitals.report(seat, vit(2, 0, 70), 10 * round), { hp: 70 }, 'ten rounds of 2');
  assert.deepEqual(vits(seat), []);
  seat.vitals.credit = 0;
  vitals.report(seat, vit(3, 0, 90), 20 * round);
  assert.equal(vits(seat).length, 1, 'its rounds are over');
});

test('vitals: a loss the client reports is taken as it is, and harm it has not applied yet is counted in', () => {
  const { vitals } = roomOf({ foes: [near()] });
  const seat = seatOf();
  vitals.join(seat, { vt: true, signed: 5 }, 0);
  vitals.report(seat, vit(1, 0, 100), 0);
  assert.deepEqual(vitals.report(seat, vit(2, 0, 64), 100), { hp: 64 }, 'a foe\'s spell the server cannot see');
  vitals.harm(seat, foe(), 10, 200);
  assert.deepEqual(vitals.report(seat, vit(3, 0, 64), 250), { hp: 54 }, 'a report from before the blow: the blow still stands');
  assert.deepEqual(vitals.report(seat, vit(4, 1, 60), 300), { hp: 60 }, 'a rise of 6 no claim names, paid from the bank');
  assert.deepEqual(vits(seat), [], 'no cut');
  assert.deepEqual(vitals.report(seat, vit(4, 1, 99), 400), { refused: 'stale' }, 'a report no newer than the last is not read');
});

test('vitals: a declared health potion in the record\'s count is credited; one past it inside the potion clock is not, and is logged', () => {
  const { vitals, lines } = roomOf({ foes: [near()] });
  const seat = seatOf({ items: [bottle('healing', 2)] });
  vitals.join(seat, { vt: true, signed: 5 }, 0);
  const t = 10_000;
  vitals.report(seat, vit(1, 0, 10), 0);
  seat.vitals.credit = 0;
  assert.deepEqual(vitals.report(seat, vit(2, 0, 90, { u: [DECLARE.hpPotion] }), t), { hp: 90 }, `a potion heals ${potionHealAt(5)} at most at level 5`);
  assert.deepEqual(vitals.report(seat, vit(3, 0, 10), t), { hp: 10 });
  assert.deepEqual(vitals.report(seat, vit(4, 0, 90, { u: [DECLARE.hpPotion] }), t), { hp: 90 }, 'the second the record holds, at once');
  assert.deepEqual(vits(seat), []);
  vitals.report(seat, vit(5, 0, 10), t);
  seat.vitals.credit = 0;
  assert.deepEqual(vitals.report(seat, vit(6, 0, 90, { u: [DECLARE.hpPotion] }), t), { hp: 10 }, 'a third, inside the potion clock: no credit');
  assert.deepEqual(vits(seat), [{ t: 'vit', w: 1, c: 80 }], 'the rise is cut');
  assert.ok(lines.some((l) => l.includes('drank past the 2 potions its record holds')));
  seat.vitals.credit = 0;
  assert.deepEqual(vitals.report(seat, vit(7, 1, 90, { u: [DECLARE.hpPotion] }), t + PVP_VITALS.potionMs), { hp: 90 }, 'past the count, one each potion clock');
  assert.deepEqual(vits(seat).length, 1);
});

test('vitals: a forged rise is cut once it gathers to the least cut; a malformed report closes the socket', () => {
  const { vitals, lines } = roomOf({ foes: [near()] });
  const seat = seatOf();
  vitals.join(seat, { vt: true, signed: 5 }, 0);
  vitals.report(seat, vit(1, 0, 50), 0);
  seat.vitals.credit = 0;
  assert.deepEqual(vitals.report(seat, vit(2, 0, 51), 0), { hp: 50 }, 'one past the count');
  assert.deepEqual(vits(seat), [], 'gathered: under the least cut');
  assert.deepEqual(vitals.report(seat, vit(3, 0, 51), 0), { hp: 50 }, 'the same claim again is no new rise');
  assert.deepEqual(vitals.report(seat, vit(4, 0, 52), 0), { hp: 50 });
  assert.deepEqual(vits(seat), [{ t: 'vit', w: 1, c: VIT_CUT_MIN }], 'two past: cut');
  assert.deepEqual(vitals.report(seat, vit(5, 1, 50), 0), { hp: 50 }, 'the client took the cut');
  assert.ok(lines.some((l) => l.includes('rose 1 health past what the server can account for')), 'logged once');
  for (const bad of [null, {}, { n: 0, w: 0, h: 1, hm: 1 }, { n: 1, w: -1, h: 1, hm: 1 }, { n: 1, w: 0, h: -1, hm: 1 }, { n: 1, w: 0, h: 1, hm: Infinity },
    { n: 1, w: 0, h: 1, hm: 1, m: 5 }, { n: 1, w: 0, h: 1, hm: 1, u: [DECLARE.kit] }, { n: 1, w: 0, h: 1, hm: 1, u: [1, 1, 1, 1, 1, 1, 1, 1, 1] }, { n: 1.5, w: 0, h: 1, hm: 1 }]) {
    assert.equal(readGsVit(bad), null, JSON.stringify(bad));
  }
  assert.deepEqual(readGsVit({ t: 'vit', n: 2, w: 3, h: 40, hm: 100, m: 5, mm: 9, f: 0, fm: 64, u: [1, 2] }), { n: 2, w: 3, h: 40, hm: 100, m: 5, mm: 9, f: 0, fm: 64, u: [1, 2], p: [], g: [], cv: null });
  const closes = [];
  const rooms = new Map([['dungeon:test', { foes: { vitals } }]]);
  const sock = { ...seatOf({ account: 'acct-b' }), roomKey: 'dungeon:test', close: (code, why) => closes.push([code, why]) };
  seatFrame(rooms, sock, JSON.stringify({ t: 'vit', n: 1, w: 0, h: 50, hm: 100, u: [DECLARE.kit] }));
  assert.deepEqual(closes, [[CLOSE_BAD_FRAME, 'bad vit']], 'a forged declaration is no frame');
});

test('vitals: a report sent faster than any client sends is not read', () => {
  const { vitals } = roomOf();
  const seat = seatOf();
  vitals.join(seat, { vt: true, signed: 5 }, 0);
  let read = 0;
  for (let n = 1; n <= 40; n++) if (!vitals.report(seat, vit(n, 0, 100), 0).refused) read++;
  assert.equal(read, 8, 'its bank, then nothing until it fills');
});

test('vitals: god mode - a client that never loses health is cut, and dies about when an unguarded one would', () => {
  const { vitals } = roomOf({ foes: [near()] });
  const seat = seatOf();
  vitals.join(seat, { vt: true, signed: 5 }, 0);
  let n = 0;
  vitals.report(seat, vit(++n, 0, 100), 0);
  let blows = 0;
  for (let t = 1000; t < 400_000 && !seat.vitals.dead; t += 1000) {
    const w = vitals.harm(seat, foe(), 30, t);
    blows++;
    vitals.report(seat, vit(++n, w, 100), t + 100);
  }
  assert.ok(seat.vitals.dead, 'dead on the server\'s count');
  assert.equal(blows, 5, 'one blow past the 4 that kill an unguarded 100: the bank\'s 25 and its regen');
  const sent = vits(seat);
  assert.ok(sent.filter((f) => f.c > 0).length >= 3, 'cut on the way');
  assert.equal(sent.at(-1).d, 1, 'and told it died');
  assert.deepEqual(vitals.report(seat, vit(++n, sent.at(-1).w, 100), 400_000), { dead: true }, 'a dead count hears no report');
  assert.equal(vitals.harm(seat, foe(), 30, 400_000), 0, 'and takes no blow');
});

test('vitals: honest play with no powers - blows, potions, a heal spell, a leech and a rest - is never cut', () => {
  const { room, vitals } = roomOf({ foes: [near()] });
  const seat = seatOf({ items: [bottle('healing', 8)] });
  vitals.join(seat, { vt: true, signed: 5 }, 0);
  seat.vitals.book = { ...guardBookOf(seat.sheet), leech: 10 };
  seat.vitals.bookOf = seat.sheet;
  let n = 0;
  let h = 100;
  let drunk = 0;
  const report = (t, w, extra) => vitals.report(seat, vit(++n, w, Math.floor(h), extra), t);
  report(0, 0);
  let w = 0;
  for (let k = 0; k < 80; k++) {
    const t = 1000 + k * 1000;
    w = vitals.harm(seat, foe(), k % 3 ? 4 : 12, t);
    h -= k % 3 ? 4 : 12;
    report(t + 50, w);
    if (h < 50) {
      h = Math.min(100, h + potionHealAt(5));
      drunk++;
      report(t + 300, w, { u: [DECLARE.hpPotion] });
    }
    if (k % 7 === 3) {
      vitals.healCast(seat, HEAL, 5, seat, t + 400);
      h = Math.min(100, h + 25);
      report(t + 450, w);
    }
    if (k % 9 === 4) {
      vitals.landed(seat, 50, t + 500);
      h = Math.min(100, h + 5);
      report(t + 550, w);
    }
  }
  room.foes.length = 0;
  h = Math.max(1, h - 40);
  report(100_000, w);
  for (let t = 100_000; h < 100; ) {
    t += GS_VIT_REPORT_MS;
    h = Math.min(100, h + 4 * (GS_VIT_REPORT_MS / 1000 / 0.75));
    report(t, w);
  }
  assert.ok(drunk >= 3 && drunk <= 8, `${drunk} potions drunk`);
  assert.deepEqual(vits(seat), [], 'no cut, no death');
  assert.deepEqual([seat.vitals.pastN, seat.vitals.claimsPastN], [0, 0]);
  assert.equal(Math.floor(seat.vitals.hp), 100, 'the count follows the client');
});

test('vitals: an ally heal the healer\'s cast names is credited to the mate it reached', () => {
  const { room, vitals } = roomOf({ foes: [near()] });
  const healer = seatOf({ account: 'acct-h', rid: 'relay000h' });
  const mate = seatOf({ account: 'acct-m', rid: 'relay000m' });
  mate.shadow.motor.pos = [3, 0, 0];
  room.bodies.push({ seat: healer, feet: healer.shadow.motor.pos }, { seat: mate, feet: mate.shadow.motor.pos });
  vitals.join(mate, { vt: true, signed: 5 }, 0);
  vitals.report(mate, vit(1, 0, 40), 0);
  mate.vitals.credit = 0;
  assert.equal(vitals.allyCast(healer, HEAL, 5, 'relay000m', 100), true);
  assert.deepEqual(vitals.report(mate, vit(2, 0, 70), 200), { hp: 70 }, 'Heal Health\'s most, 30 at level 5');
  assert.deepEqual(vits(mate), []);
  assert.equal(vitals.allyCast(healer, HEAL, 5, 'relay0009', 100), false, 'no mate by that id');
  mate.shadow.motor.pos = [50, 0, 0];
  room.bodies[1].feet = mate.shadow.motor.pos;
  assert.equal(vitals.allyCast(healer, HEAL, 5, 'relay000m', 100), false, 'one too far');
  assert.deepEqual(readGsCast({ t: 'cast', n: 1, k: 0, h: 1, d: [0, 0, 1], a: 'relay000m' })?.a, 'relay000m');
  assert.equal(readGsCast({ t: 'cast', n: 1, k: 0, h: 1, d: [0, 0, 1], a: 'x y' }), null, 'a malformed id is no frame');
});

test('vitals: a rejoin goes on from the count, with a rest\'s worth for the time away; a dead one comes back at half; one forgotten starts afresh', () => {
  const { vitals, lines } = roomOf({ foes: [near()] });
  const seat = seatOf();
  vitals.join(seat, { vt: true, signed: 5 }, 0);
  vitals.report(seat, vit(1, 0, 40), 0);
  vitals.harm(seat, foe(), 5, 100);
  seat.left = true;
  const again = seatOf();
  vitals.join(again, { vt: true, signed: 5 }, 5000);
  assert.equal(again.vitals, seat.vitals, 'the same count');
  assert.deepEqual(vitals.report(again, vit(1, 0, 75), 5000), { hp: 75 }, 'its words go on, and five seconds of rest paid the rise');
  assert.deepEqual(vits(again), []);
  vitals.report(again, vit(2, 1, 0), 6000);
  assert.equal(again.vitals.dead, true, 'its client said it died');
  again.left = true;
  const risen = seatOf();
  vitals.join(risen, { vt: true, signed: 5 }, 8000);
  assert.equal(risen.vitals.dead, true, 'dead still, until its page says whether it stands');
  assert.deepEqual(vitals.report(risen, vit(1, 0, 30), 8000), { hp: 30 }, 'a page that stands rose while it was away: under half, a Resurrect\'s 30 per cent');
  assert.deepEqual([risen.vitals.dead, risen.vitals.joinCap], [false, respawnHealth(100)], 'alive again, held to half');
  assert.ok(lines.some((l) => l.includes('joined again after its death')));
  risen.left = true;
  const later = seatOf();
  vitals.join(later, { vt: true, signed: 5 }, 8000 + VITALS_MEMORY_MS + 1);
  assert.notEqual(later.vitals, risen.vitals, 'past the memory: a new count');
  assert.equal(later.vitals.hp, 100);
});

test('vitals: a page that joins again while it lies dead is the same death, counted once, and rises as soon as its page says so', () => {
  const { vitals, lines } = roomOf({ foes: [near()] });
  const told = [];
  const seated = () => {
    const seat = seatOf();
    openSeatEvents(seat, (ev) => told.push(ev.k), new Map());
    return seat;
  };
  const deaths = () => [told.filter((k) => k === 'death').length, lines.filter((l) => l.includes(' fell (')).length];
  const seat = seated();
  vitals.join(seat, { vt: true, signed: 5 }, 0);
  vitals.report(seat, vit(1, 0, 40), 0);
  vitals.report(seat, vit(2, 0, 0), 1000);
  assert.deepEqual([seat.vitals.dead, deaths()], [true, [1, 1]]);
  // its socket drops and its page joins again, still on its death screen: its first report says no health
  seat.left = true;
  const again = seated();
  vitals.join(again, { vt: true, signed: 5 }, 3000);
  assert.deepEqual(vitals.report(again, vit(1, 0, 0), 3100), { dead: true });
  assert.deepEqual([again.vitals.dead, again.vitals.deaths, deaths()], [true, 1, [1, 1]], 'one death, said once and told its home once');
  assert.equal(lines.some((l) => l.includes('joined again after its death')), false);
  // it rises: the death is as old as it was, so the rise is taken at once
  assert.deepEqual(vitals.report(again, vit(2, 0, 50, { rz: 1 }), 4100), { hp: 50 });
  assert.deepEqual([again.vitals.dead, deaths()], [false, [1, 1]]);
  // a later report with no health is a new death, and a second join's first report is read once only
  vitals.report(again, vit(3, 0, 0), 9000);
  assert.deepEqual(deaths(), [2, 2]);
  again.left = true;
  const third = seated();
  vitals.join(third, { vt: true, signed: 5 }, 10_000);
  vitals.report(third, vit(1, 0, 0), 10_100);
  assert.deepEqual(vitals.report(third, vit(2, 0, 40), 10_400), { dead: true }, 'a later report that stands and says no rise is no rise');
  assert.deepEqual(deaths(), [2, 2]);
});

test('vitals: a report that says it rose and holds no health is no rise: a page felled again as it rose dies once', () => {
  const { vitals, lines } = roomOf({ foes: [near()] });
  const seat = seatOf();
  vitals.join(seat, { vt: true, signed: 5 }, 0);
  vitals.report(seat, vit(1, 0, 40), 0);
  vitals.report(seat, vit(2, 0, 0), 1000);
  assert.deepEqual(vitals.report(seat, vit(3, 0, 50, { rz: 1 }), 4100), { hp: 50 }, 'it rose');
  // felled again a second on, while its page still says it rose
  vitals.report(seat, vit(4, 0, 0, { rz: 1 }), 5100);
  assert.deepEqual([seat.vitals.dead, seat.vitals.deaths], [true, 2]);
  for (const [n, at] of [[5, 6000], [6, 8200], [7, 9000]]) assert.deepEqual(vitals.report(seat, vit(n, 0, 0, { rz: 1 }), at), { dead: true });
  assert.deepEqual([seat.vitals.dead, seat.vitals.deaths, lines.filter((l) => l.includes(' fell (')).length], [true, 2, 2], 'the second death is one death, however long its page says it rose');
});

test('vitals: a count at 0 waits for its client; a report that saw the blow and kept health it can account for lives', () => {
  const { vitals } = roomOf({ foes: [near()] });
  const seat = seatOf();
  vitals.join(seat, { vt: true, signed: 5 }, 0);
  vitals.report(seat, vit(1, 0, 10), 0);
  const w = vitals.harm(seat, foe(), 30, 100);
  assert.ok(vitals.pending.has(seat.vitals));
  assert.deepEqual(vitals.report(seat, vit(2, 0, 10), 200), { hp: -20 }, 'a report from before the blow: it waits');
  assert.deepEqual(vitals.report(seat, vit(3, w, 5), 300), { hp: 5 }, 'what it kept, its bank paid: alive');
  assert.equal(vitals.pending.size, 0, 'no count waits');
  vitals.harm(seat, foe(), 300, 400);
  vitals.step(400 + VIT_ACK_MS - 1);
  assert.equal(seat.vitals.dead, false);
  vitals.step(400 + VIT_ACK_MS);
  assert.equal(seat.vitals.dead, true, 'no word in time: dead');
  assert.deepEqual(vits(seat).at(-1), { t: 'vit', w: w + 2, d: 1 });
});

test('vitals: under enforce a seat the count calls dead earns no uses, said once; under measure it still earns, the gap enforce closes', () => {
  const earn = (mode) => {
    const { vitals } = roomOf({ mode, foes: [near()] });
    const seat = seatOf();
    openSeatEvents(seat, () => {});
    // as seats.js wires it
    seat.events.out = () => vitals.out(seat);
    vitals.join(seat, { vt: true, signed: 5 }, 0);
    vitals.report(seat, vit(1, 0, 10), 0);
    vitals.harm(seat, foe(), 300, 100);
    vitals.step(100 + VIT_ACK_MS);
    tallyUse(seat, SKILLS.Dodging, 2, false, 200 + VIT_ACK_MS);
    return seat;
  };
  const enforced = earn('enforce');
  assert.equal(enforced.vitals.dead, true);
  assert.equal(enforced.events.uses.size, 0, 'out of the fight');
  assert.ok(enforced.events.declined.has('uses out of the fight'));
  const measured = earn('measure');
  assert.equal(measured.vitals.dead, false);
  assert.equal(measured.events.uses.get(SKILLS.Dodging), 2, 'a seat at 0 still earns under measure');
});

test('vitals: measuring - nothing is cut or called, the counts and logs say how far, and the count takes the client\'s word', () => {
  const { vitals, lines } = roomOf({ mode: 'measure', foes: [near()] });
  const seat = seatOf();
  vitals.join(seat, { vt: true, signed: 5 }, 0);
  vitals.report(seat, vit(1, 0, 50), 0);
  seat.vitals.credit = 0;
  assert.deepEqual(vitals.report(seat, vit(2, 0, 90), 0), { hp: 90 }, 'the client\'s word');
  assert.deepEqual([seat.vitals.pastN, seat.vitals.past], [1, 40]);
  const w = vitals.harm(seat, foe(), 500, 100);
  assert.deepEqual(vitals.report(seat, vit(3, w, 90), 200), { hp: 90 }, 'the client\'s word, past a blow it could not have lived');
  assert.deepEqual([seat.vitals.dead, seat.vitals.would, vitals.pending.size], [false, 1, 0], 'a death it would have called');
  const w2 = vitals.harm(seat, foe(), 500, 300);
  vitals.step(300 + VIT_ACK_MS);
  assert.deepEqual([seat.vitals.dead, seat.vitals.would], [false, 2], 'and one on no word');
  assert.deepEqual(vits(seat), [], 'no frame');
  assert.equal(vitals.out(seat), false);
  assert.ok(lines.some((l) => l.includes('would have died')));
  assert.match(vitals.summary(seat), /2 rises past the count .*2 deaths it would have called/);
  vitals.report(seat, vit(4, w2, 0), 400 + VIT_ACK_MS);
  assert.deepEqual([seat.vitals.dead, vitals.out(seat)], [true, false], 'its own death is counted, and nothing is refused');
});

test('vitals: magicka and fatigue are counted - a cast past the count and a rise past the credit logged, nothing refused', () => {
  const { vitals, lines } = roomOf({ foes: [near()] });
  const seat = seatOf();
  vitals.join(seat, { vt: true, signed: 5 }, 0);
  vitals.report(seat, vit(1, 0, 100, { m: 50, mm: 100, f: 6400, fm: 6400 }), 0);
  vitals.spent(seat, 'm', 30, 100);
  assert.equal(seat.vitals.m.v, 20);
  vitals.spent(seat, 'm', 80, 100);
  assert.equal(seat.vitals.m.short, 1, 'a cast past the count');
  assert.ok(lines.some((l) => l.includes('spent 80 magicka with 20 left')));
  seat.vitals.m.credit = 0;
  vitals.report(seat, vit(2, 0, 100, { m: 60, mm: 100, f: 6400, fm: 6400 }), 200);
  assert.equal(Math.round(seat.vitals.m.past), 60, 'a rise with nothing to pay it');
  assert.equal(seat.vitals.m.v, 60, 'then the client\'s word');
  vitals.gain(seat, { m: 30 }, 300);
  vitals.report(seat, vit(3, 0, 100, { m: 90, mm: 100, f: 6400, fm: 6400 }), 300);
  assert.equal(Math.round(seat.vitals.m.past), 60, 'a gain the server sent pays its rise');
  assert.deepEqual(vits(seat), []);
});

if (!skip) {
  /** The cemetery's foes, their counts enforced, and a seat standing at the first live one. */
  const served = async () => {
    const foes = new RoomFoes({ level: dungeonLevel(files, CEMETERY), rolls: () => 0.5, vitals: 'enforce' });
    await foes.stand(5);
    const f = foes.foes.find((x) => !x.dead);
    const seat = { ...seatOf(), roomKey: CEMETERY, close() {}, shadow: { anchored: true, motor: { pos: [f.ai.feet[0] + 1, f.ai.feet[1], f.ai.feet[2]], height: 1.8, eye: [0, 0, 0] } } };
    const players = new Map([[seat.account, seat]]);
    const rooms = new Map([[CEMETERY, { foes, players }]]);
    foes.vitals.join(seat, { vt: true, signed: 5 }, 0);
    return { foes, f, seat, players, rooms };
  };

  test('vitals: a dead seat is refused its blows, shots, casts, item casts, companions\' blows, reflections, rest asks and takes, no foe hunts it, and it is sent no gain', async () => {
    const { foes, f, seat, players, rooms } = await served();
    const fallen = foes.foes.find((x) => !x.dead && x !== f);
    fallen.entity.health = 1;
    foes._land(fallen, null, 1, 0);
    foes.step(0, players);
    assert.ok(foes.bodies.some((b) => b.seat === seat), 'alive: a body the foes hunt');
    foes.vitals.harm(seat, f, 1e4, 0);
    foes.vitals.harm(seat, f, 1e4, 0);
    foes.step(VIT_ACK_MS, players);
    assert.equal(seat.vitals.dead, true);
    assert.equal(vits(seat).at(-1).d, 1, 'told');
    assert.deepEqual(foes.bodies, [], 'no foe hunts it');
    const frames = [
      { t: 'hit', i: f.i },
      { t: 'shot', n: 1, o: [0, 1.6, 0], d: [0, 0, -1], dr: 500, w: [130, 0] },
      { t: 'cast', n: 1, k: 0, h: 1, d: [0, 0, -1] },
      { t: 'cast', n: 2, h: 1, d: [0, 0, -1], it: { u: '0123456789abcdef', s: 8 } },
      { t: 'ally', i: f.i, n: 1, m: 144, f: seat.shadow.motor.pos },
      { t: 'reflect', i: f.i, sp: 1 },
      { t: 'rest', rs: { t: 0, lo: REST_ARM.minDistance, hi: REST_ARM.maxDistance, v: 0, f: [1, 2, 3], y: 0.5, s: [9, 2, 3] } },
    ];
    for (const frame of frames) assert.equal(seatFrame(rooms, seat, JSON.stringify(frame)), undefined, frame.t);
    const box = [...foes.loot.boxes.values()][0];
    assert.ok(box, 'a box to take from');
    assert.equal(foes.loot.refusal(seat, box), 'dead', 'a take');
    assert.deepEqual(seat.vitals.refused, { blow: 1, shot: 1, cast: 2, ally: 1, reflect: 1, rest: 1, take: 1 });
    assert.equal(foes.seats.get(seat), undefined, 'no blow reached the foes');
    assert.equal(foes.allies.seats.get(seat), undefined, 'nor a companion\'s');
    assert.equal(foes.spells.seats.size, 0, 'no cast reached the spells');
    const before = seat.sent.length;
    foes.spells._gain(seat, { health: 10, fatigue: 0, magicka: 0, rider: null, riderN: 0 });
    assert.equal(seat.sent.length, before, 'no gain');
    assert.match(foes.summary(seat), /refused while out: 1 blow, 1 shot, 2 cast, 1 ally, 1 reflect, 1 rest/);
  });

  // The blow's and the shaft's word are pinned beside their own frames (gameserver_foes, gameserver_shots).
  test('vitals: the room\'s landing, kill and gain credit the seat\'s count by its record, and a tick steps only a count that waits', async () => {
    const { foes, f, seat, players } = await served();
    const L = seat.vitals;
    L.credit = 0;
    foes._land(f, seat, 3, 0);
    assert.equal(L.credit, 0, 'a record with no leech heals nothing on a landing');
    L.book = { ...guardBookOf(seat.sheet), leech: 10, kill: 5 };
    L.bookOf = seat.sheet;
    foes._land(f, seat, 3, 0);
    assert.ok(Math.abs(L.credit - 0.3) < 1e-9, 'its leech\'s share of the landing');
    [L.credit, f.entity.health] = [0, 100_000];
    foes._land(f, seat, 50_000, 0);
    assert.equal(L.credit, lifeStealMost(L.max), 'a great landing is credited one strike\'s life steal');
    L.credit = 0;
    f.entity.health = 2;
    foes._land(f, seat, 2, 0);
    assert.ok(f.dead && Math.abs(L.credit - (0.2 + L.max * 0.05)) < 1e-9, 'and its kill\'s heal');
    L.credit = 0;
    foes.spells._gain(seat, { health: 7, fatigue: 0, magicka: 0, rider: null, riderN: 0 });
    assert.deepEqual(seat.sent.at(-1), { t: 'gain', h: 7 });
    assert.ok(Math.abs(L.credit - 7) < 1e-9, 'what the gain gave, once');
    assert.deepEqual([readGsHarm({ t: 'harm', i: 0, dmg: 5, w: 7 })?.w, readGsHarm({ t: 'harm', i: 0, dmg: 5, w: -1 })], [7, null], 'the client reads a harm\'s word');
    let stepped = 0;
    const step = foes.vitals.step.bind(foes.vitals);
    foes.vitals.step = (nowMs) => (stepped++, step(nowMs));
    foes.step(0, players);
    assert.equal(stepped, 0, 'nothing waits: no count is stepped');
    foes.vitals.harm(seat, { entity: {} }, 1e4, 0);
    foes.vitals.harm(seat, { entity: {} }, 1e4, 0);
    foes.step(100, players);
    assert.equal(stepped, 1, 'a count at 0 is');
  });

  test('vitals: a heal the seat cast on itself, or gave a party mate by its relay id, is credited to the one it healed', async () => {
    const foes = new RoomFoes({ level: dungeonLevel(files, CEMETERY), rolls: () => 0.5, vitals: 'enforce' });
    await foes.stand(5);
    const healer = { ...seatOf({ account: 'acct-h', rid: 'relay000h' }), sheet: Object.assign(stockSheet(), { level: 5, maxHealth: 100, magicka: 300, maxMagicka: 300, spells: [HEAL] }) };
    const mate = seatOf({ account: 'acct-m', rid: 'relay000m' });
    mate.shadow.motor.pos = [3, 0, 0];
    foes.bodies = [{ seat: healer, feet: healer.shadow.motor.pos }, { seat: mate, feet: mate.shadow.motor.pos }];
    for (const seat of [healer, mate]) foes.vitals.join(seat, { vt: true, signed: 5 }, 0);
    healer.vitals.credit = mate.vitals.credit = 0;
    const self = readGsCast({ t: 'cast', n: 1, k: 0, h: spellKey(HEAL), e: null, d: [0, 0, 1] });
    assert.deepEqual(foes.spells.cast(healer, self, 0), { landed: 0 });
    assert.ok(healer.vitals.credit >= 30 - 1e-9, `its own heal (${healer.vitals.credit})`);
    const gift = readGsCast({ t: 'cast', n: 2, k: 0, h: spellKey(HEAL), e: null, d: [0, 0, 1], a: 'relay000m' });
    assert.deepEqual(foes.spells.cast(healer, gift, 5000), { landed: 1 });
    assert.ok(mate.vitals.credit >= 30 - 1e-9, `the mate's (${mate.vitals.credit})`);
    assert.equal(foes.shots.flights.size, 0, 'no missile flew');
  });

  test('vitals: a gift frame credits each mate its release reached, once, within the release\'s reach; an area of gifts credits its caster too', async () => {
    const foes = new RoomFoes({ level: dungeonLevel(files, CEMETERY), rolls: () => 0.5, vitals: 'enforce' });
    await foes.stand(5);
    const AREA = { name: 'Mend All', element: 4, rangeType: 3, custom: true, effects: [fx(10, 8)] };
    const BOLT = { name: 'Mend Bolt', element: 4, rangeType: 2, custom: true, effects: [fx(10, 8)] };
    const healer = { ...seatOf({ account: 'acct-h', rid: 'relay000h' }), sheet: Object.assign(stockSheet(), { level: 5, maxHealth: 100, magicka: 300, maxMagicka: 300, spells: [AREA, BOLT] }) };
    const near = seatOf({ account: 'acct-m', rid: 'relay000m' });
    const far = seatOf({ account: 'acct-f', rid: 'relay000f' });
    near.shadow.motor.pos = [2, 0, 0];
    far.shadow.motor.pos = [80, 0, 0];
    foes.bodies = [healer, near, far].map((seat) => ({ seat, feet: seat.shadow.motor.pos }));
    for (const seat of [healer, near, far]) {
      foes.vitals.join(seat, { vt: true, signed: 5 }, 0);
      seat.vitals.credit = 0;
    }
    const castOf = (n, spell) => readGsCast({ t: 'cast', n, k: healer.sheet.spells.indexOf(spell), h: spellKey(spell), e: null, d: [0, 0, 1] });
    assert.equal(foes.spells.gift(healer, readGsGift({ t: 'gift', n: 1, as: ['relay000m'] }), 0).given, 0, 'no release by that number');
    foes.spells.cast(healer, castOf(1, AREA), 1000);
    assert.ok(healer.vitals.credit >= 30 - 1e-9, `an area of gifts lands on its caster (${healer.vitals.credit})`);
    assert.deepEqual(foes.spells.gift(healer, readGsGift({ t: 'gift', n: 1, as: ['relay000m', 'relay000f', 'relay0zzz'] }), 1100), { given: 1 }, 'the mate near; the far one and a stranger not');
    assert.ok(near.vitals.credit >= 30 - 1e-9 && far.vitals.credit < 1, `${near.vitals.credit}, ${far.vitals.credit}`);
    near.vitals.credit = 0;
    assert.deepEqual(foes.spells.gift(healer, readGsGift({ t: 'gift', n: 1, as: ['relay000m'] }), 1200), { given: 0 }, 'once a release');
    assert.equal(near.vitals.credit, 0);
    foes.spells.cast(healer, castOf(2, BOLT), 6000);
    assert.deepEqual(foes.spells.gift(healer, readGsGift({ t: 'gift', n: 2, as: ['relay000f'] }), 6100), { given: 0 }, 'a missile not yet flown that far');
    const flown = 6000 + ((80 - VIT_ALLY_M) / MISSILE_SPEED) * 1000 + 100;
    assert.deepEqual(foes.spells.gift(healer, readGsGift({ t: 'gift', n: 2, as: ['relay000f'] }), flown), { given: 1 }, 'and once it could have');
    foes.spells.cast(healer, castOf(3, BOLT), 20_000);
    assert.deepEqual(foes.spells.gift(healer, readGsGift({ t: 'gift', n: 3, as: ['relay000m'] }), 20_000 + GIFT_WINDOW_MS + 1), { given: 0 }, 'past the window');
    assert.deepEqual(readGsGift({ t: 'gift', n: 4, as: ['relay000m', 'relay000f'] }), { n: 4, as: ['relay000m', 'relay000f'] });
    for (const bad of [{ n: -1, as: ['relay000m'] }, { n: 1, as: [] }, { n: 1, as: ['x y'] }, { n: 1, as: ['relay000m', 'relay000m'] }, { n: 1, as: new Array(GS_GIFT_MATES_MAX + 1).fill(0).map((_, i) => `relay${String(i).padStart(4, '0')}`) }, { n: 1 }]) {
      assert.equal(readGsGift(bad), null, JSON.stringify(bad));
    }
    const closes = [];
    const rooms = new Map([[CEMETERY, { foes, players: new Map() }]]);
    const socket = { ...healer, roomKey: CEMETERY, close: (code, why) => closes.push([code, why]) };
    foes.spells.cast(healer, castOf(5, AREA), 30_000);
    foes.nowMs = 30_100;
    near.vitals.credit = 0;
    seatFrame(rooms, socket, JSON.stringify({ t: 'gift', n: 5, as: ['relay000m'] }));
    assert.ok(near.vitals.credit >= 30 - 1e-9, `the seat's frame reaches the room (${near.vitals.credit})`);
    seatFrame(rooms, socket, JSON.stringify({ t: 'gift', n: 1, as: ['x y'] }));
    assert.deepEqual(closes, [[CLOSE_BAD_FRAME, 'bad gift']]);
  });

  test('vitals: a welcome says the server counts the seat\'s health; under enforce a hello that sends none is seated without the foes, under measure with them', async () => {
    const welcomed = async ({ enforce, vt }) => {
      const level = dungeonLevel(files, CEMETERY);
      const room = { ready: Promise.resolve(), level, tick: 0, foes: null, kept: null, players: new Map(), picks: new Map() };
      const rooms = { join: (_key, seat) => (room.players.set(seat.account, seat), room), leave() {}, get: () => room, onGrant: null };
      const sent = [];
      const conn = { send: (f) => sent.push(f), close() {}, open: () => true };
      const seat = seatPlayer({ rooms, conn, roomKey: CEMETERY, who: { s: `acct-${enforce}-${vt}`, n: 'Ana' }, hello: { tok: 't', ...(vt ? { vt: 1 } : {}) }, log: () => {}, clock: () => 1000, foes: true, vitals: enforce ? 'enforce' : 'measure' });
      await seat.welcomed;
      await room.foes?.ready;
      return { seat, welcome: sent.find((f) => f.t === 'welcome') };
    };
    const counted = await welcomed({ enforce: true, vt: true });
    assert.deepEqual([counted.welcome.foes, counted.welcome.vt], [true, 1]);
    const old = await welcomed({ enforce: true, vt: false });
    assert.deepEqual([old.welcome.foes, old.welcome.vt, old.seat.unserved], [undefined, undefined, true], 'no foes for a client that sends no health');
    const measured = await welcomed({ enforce: false, vt: false });
    assert.deepEqual([measured.welcome.foes, measured.welcome.vt], [true, undefined], 'measuring: seated as before');
  });
}

test('gs vitals host: it reports when its vitals move, applies a harm\'s word, a cut never below 1, a death, and declares a potion', () => {
  resetPvpPotions();
  const sent = [];
  const entity = { health: 80, maxHealth: 100, magicka: 10, maxMagicka: 20, fatigue: 100, stats: { strength: 50, endurance: 50 }, activeEffects: [] };
  const timers = { setTimeout: () => 1, clearTimeout() {} };
  const host = createGsVitalsHost({ mode: 'dungeon' }, { live: () => true, send: (f) => sent.push(f) > 0, entity, now: () => 0, timers });
  assert.deepEqual(host.hello(), { vt: 1 });
  assert.equal(host.pump(0), false, 'no word from the server: nothing sent');
  host.welcome(true);
  assert.equal(host.pump(0), true);
  assert.deepEqual(sent.at(-1), { t: 'vit', n: 1, w: 0, h: 80, hm: 100, m: 10, mm: 20, f: 100, fm: 6400, cv: 0 });
  assert.equal(host.pump(GS_VIT_REPORT_MS - 1), false, 'not before its gap');
  assert.equal(host.pump(GS_VIT_REPORT_MS), false, 'nothing moved');
  host.saw({ t: 'harm', i: 0, dmg: 5, w: 3 });
  entity.health = 75.5;
  assert.equal(host.pump(2 * GS_VIT_REPORT_MS), true);
  assert.deepEqual([sent.at(-1).w, sent.at(-1).h], [3, 75], 'the word, and its health never rounded up');
  assert.equal(host.apply({ t: 'vit', w: 4, c: 30 }), true);
  assert.equal(entity.health, 45.5);
  host.apply({ t: 'vit', w: 5, c: 500 });
  assert.equal(entity.health, 1, 'a cut leaves 1');
  pvpPotionDrunk(bottle('healing'), 0);
  host.pump(3 * GS_VIT_REPORT_MS);
  assert.deepEqual([sent.at(-1).w, sent.at(-1).u], [5, [DECLARE.hpPotion]], 'the potion declared');
  assert.deepEqual(sent.at(-1).p, [bottle('healing').potionRecipeKey], 'with its recipe, for the wards a bottle lands');
  assert.equal(host.apply({ t: 'vit', w: 6, d: 1 }), true);
  assert.equal(entity.health, 0, 'dead by the player\'s own death');
  assert.deepEqual([readGsVitDown({ w: 1, c: 0 }), readGsVitDown({ w: 1, d: 2 }), readGsVitDown({ w: -1, c: 1 }), readGsVitDown({ w: 1, d: 1, c: 3 })], [null, null, null, null]);
  host.welcome(false);
  entity.health = 50;
  assert.equal(host.pump(10_000), false, 'a server that counts nothing hears nothing');
});

test('gs vitals host: a bottle\'s recipe waits for a report that goes out, is told once, and a bottle with no recipe names none', () => {
  resetPvpPotions();
  const sent = [];
  let up = false;
  const entity = { health: 80, maxHealth: 100, magicka: 10, maxMagicka: 20, fatigue: 100, stats: { strength: 50, endurance: 50 }, activeEffects: [] };
  const host = createGsVitalsHost({ mode: 'dungeon' }, { live: () => true, send: (f) => up && sent.push(f) > 0, entity, now: () => 0, timers: { setTimeout: () => 1, clearTimeout() {} } });
  host.welcome(true);
  pvpPotionDrunk(bottle('healing'), 0);
  pvpPotionDrunk({ ...bottle('healing'), potionRecipeKey: 0 }, 0);
  assert.equal(host.pump(0), false, 'the socket takes nothing');
  up = true;
  assert.equal(host.pump(GS_VIT_REPORT_MS), true);
  assert.deepEqual(sent.at(-1).p, [bottle('healing').potionRecipeKey]);
  entity.health = 70;
  assert.equal(host.pump(2 * GS_VIT_REPORT_MS), true);
  assert.equal(sent.at(-1).p, undefined, 'told once');
  // a bottle drunk and nothing else moved: the report still goes
  pvpPotionDrunk({ ...bottle('healing'), potionRecipeKey: 77 }, 0);
  host.welcome(true);
  assert.equal(host.pump(3 * GS_VIT_REPORT_MS), true);
  assert.equal(sent.at(-1).p, undefined, 'a new welcome starts with no bottle of the last room');
  host.stop();
});

test('gs vitals host: a heal given to the mate under the crosshair is told to the game server, with the mate\'s id', () => {
  const told = [];
  setServedCasts({ holds: () => false, cast: () => false, ally: (sp, eye, dir, id) => told.push([sp.name, id]) > 0 });
  try {
    const player = { isPlayer: true, level: 4, health: 20, maxHealth: 50, maxMagicka: 500, magicka: 500, skills: new Array(40).fill(50), skillUses: new Array(40).fill(0), stats: { intelligence: 50, willpower: 50, endurance: 50, strength: 50 }, career: {}, activeEffects: [] };
    let pick = null;
    const frames = [];
    const sinks = { hurt() {}, heal() {}, drainMagicka() {}, restoreMagicka() {}, drainFatigue() {}, restoreFatigue() {} };
    const magic = createPlayerMagic({
      renderer: { createBillboardBatch: () => ({}), destroyBillboardBatch() {} },
      audio: { playOneShot() {}, playOneShotId() {}, play3d() {}, play3dId() {} },
      getTexture: async () => ({ getSize: () => [16, 16], getScale: () => [0, 0] }),
      uploadRecord() {}, uploadRecordFrame() {},
      collider: { raycast: () => Infinity, heightAt: () => -100 },
      playerEntity: player, playerSinks: { ...sinks, say() {} }, say() {}, surfacePlayer() {},
      foes: () => [], foeSinks: () => sinks, absorbCtx: () => ({ inside: true, day: false }), rolls: () => 0.99, startCastAnim: null,
      allyTarget: () => pick, castAtAlly: (id, frame) => frames.push({ id, frame }) > 0, allyMarks: () => [{ id: 'peer-0002', name: 'Bran', feet: [3, 0, 6], height: 1.8 }],
    });
    magic.firePending([0, 0.9, 0], [0, 0, 1]);
    magic.readySpell({ name: 'Balm', index: 90, element: 4, rangeType: 0, effects: [fx(10, 8), { type: -1, subType: -1 }] });
    pick = { id: 'peer-0002', name: 'Bran', distance: 2 };
    magic.castInput([0, 0.9, 0], [0, 0, 1]);
    magic.firePending([0, 0.9, 0], [0, 0, 1]);
    for (let t = 0; t < 1; t += 1 / 60) magic.update(1 / 60, [0, -50, 0], [0, 0, 1]);
    assert.equal(frames.length, 1, 'given');
    assert.deepEqual(told, [['Balm', 'peer-0002']]);
  } finally {
    setServedCasts(null);
  }
});
