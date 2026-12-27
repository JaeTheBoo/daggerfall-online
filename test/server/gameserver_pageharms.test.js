// The harm a page lands on its player itself, which no game server counted (src/net/gsPageHarms.js): a foe's spell or
// round the page landed, the blow of a foe the page runs, a foe's thorns or bleed, or a harm no foe dealt, by its cause
// (src/systems/harmCause.js). The page's damage door names each in its vitals report (scenes/gsVitalsHost.js), the server reads it (gsWire.js readGsVit), and the balance log
// keeps it beside the blows the server rolled (game-server/src/balanceLog.js notePageHarms).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { GS_PAGE_HARM, GS_PAGE_HARMS_MAX, pageHarmOf, addPageHarm } from '../../src/net/gsPageHarms.js';
import { readGsVit } from '../../src/net/gsWire.js';
import { createGsVitalsHost } from '../../src/scenes/gsVitalsHost.js';
import { hurtPlayer, withServedHurt } from '../../src/characters/playerEntity.js';
import { setStruck } from '../../src/systems/sigil/sigilSetPowers.js';
import { withFoeHarmLanding, foeHarmLanding } from '../../src/systems/harmMark.js';
import { landFoeThorns } from '../../src/systems/foeThorns.js';
import { HARM_CAUSES, HARM_CAUSE_CODE_MAX, withHarmCause } from '../../src/systems/harmCause.js';
import { startBleed, tickBleed } from '../../src/systems/blowEffects.js';
import { tickActiveEffects } from '../../src/systems/effects.js';
import { createPlayerMagic } from '../../src/scenes/hostMagic.js';
import { RoomVitals } from '../../game-server/src/seatVitals.js';
import { stockSheet } from '../../game-server/src/character.js';
import { enemyDisplayName } from '../../src/characters/enemy/enemyBasics.js';
import { BALANCE_LINE, notePageHarms, noteSeatDied, noteVisitEnded } from '../../game-server/src/balanceLog.js';

/** An Orc of level 6 whose blows land at 1.25, as the page holds it. */
const pageOrc = () => ({ mobileType: 7, level: 6, damageScale: 1.25, isPlayer: false, activeEffects: [], skills: new Array(40).fill(30), stats: {} });
/** A made spell that burns by touch for 5 rounds: 4 as it lands and 4 on each round after. */
const ROT = {
  name: 'Rot',
  index: 12,
  element: 4,
  rangeType: 1,
  custom: true,
  effects: [{ type: 1, subType: 0, durationBase: 5, durationMod: 0, durationPerLevel: 1, chanceBase: 100, chanceMod: 0, chancePerLevel: 1, magnitudeBaseLow: 4, magnitudeBaseHigh: 4, magnitudeLevelBase: 0, magnitudeLevelHigh: 0, magnitudePerLevel: 1 }],
};
/** A player as the vitals host reads it. */
const pagePlayer = () => ({ isPlayer: true, health: 80, maxHealth: 100, magicka: 10, maxMagicka: 20, fatigue: 100, stats: { strength: 50, endurance: 50 }, activeEffects: [] });
/** A vitals host the server counts, the world's mode it reads, and the reports it sends. */
function countedHost(entity) {
  const sent = [];
  let clock = 0;
  const modes = { mode: 'dungeon' };
  const host = createGsVitalsHost(modes, { live: () => true, send: (f) => sent.push(f) > 0, entity, now: () => clock, timers: { setTimeout: () => 1, clearTimeout() {} } });
  host.welcome(true);
  host.pump(0);
  /** The next report, sent at `t`. */
  const report = (t) => {
    clock = t;
    host.pump(t);
    return sent.at(-1);
  };
  return { host, sent, report, modes };
}

test('page harms: an entry names the foe and how it struck, sums the same harm, and keeps a report to its most', () => {
  const orc = pageOrc();
  assert.equal(pageHarmOf(null, 0), null, 'a hurt that took nothing is no harm');
  assert.deepEqual(pageHarmOf(null, 3.456), { k: GS_PAGE_HARM.other, n: 3.46 }, 'nothing names it');
  assert.deepEqual(pageHarmOf({ cause: 'fall' }, 3), { k: GS_PAGE_HARM.other, n: 3, c: HARM_CAUSES.fall.code }, 'no foe: its cause');
  assert.deepEqual(pageHarmOf({ cause: 'no such cause' }, 3), { k: GS_PAGE_HARM.other, n: 3 }, 'a cause no list holds is left out');
  assert.deepEqual(pageHarmOf({ kind: 'bleed', foe: orc }, 2), { k: GS_PAGE_HARM.bleed, n: 2, t: 7, l: 6, d: 1.25 });
  assert.deepEqual(pageHarmOf({ kind: 'spell', foe: orc, spell: ROT, id: { i: 3, xs: 1 } }, 6), { k: GS_PAGE_HARM.spell, n: 6, t: 7, l: 6, d: 1.25, sp: 12, el: 4, i: 3, xs: 1 });
  assert.deepEqual(pageHarmOf({ kind: 'round', foe: orc, element: 2 }, 2), { k: GS_PAGE_HARM.round, n: 2, t: 7, l: 6, d: 1.25, el: 2 });
  assert.deepEqual(pageHarmOf({ kind: 'blow', foe: orc }, 4), { k: GS_PAGE_HARM.blow, n: 4, t: 7, l: 6, d: 1.25 });
  const list = [];
  addPageHarm(list, pageHarmOf({ kind: 'blow', foe: orc }, 4));
  addPageHarm(list, pageHarmOf({ kind: 'blow', foe: orc }, 1.5));
  addPageHarm(list, pageHarmOf({ kind: 'blow', foe: { ...orc, level: 7 } }, 2));
  assert.deepEqual(list.map((harm) => [harm.l, harm.n]), [[6, 5.5], [7, 2]], 'the same foe\'s blows are one entry');
  for (let level = 10; level < 10 + GS_PAGE_HARMS_MAX; level++) addPageHarm(list, pageHarmOf({ kind: 'blow', foe: { ...orc, level } }, 1));
  assert.equal(list.length, GS_PAGE_HARMS_MAX);
  assert.equal(addPageHarm(list, pageHarmOf({ kind: 'blow', foe: orc }, 1)), true, 'a harm already listed still adds');
});

test('page harms: a report reads its harms and drops a malformed one, never the report', () => {
  const frame = { t: 'vit', n: 1, w: 0, h: 80, hm: 100, m: 10, mm: 20, f: 100, fm: 100, cv: 0 };
  assert.equal(readGsVit(frame).ph, undefined, 'a report with none says none');
  const good = { k: GS_PAGE_HARM.spell, n: 6, t: 7, l: 6, d: 1.25, sp: 12, el: 4, i: 3, xs: 1 };
  const bad = [{ k: 9, n: 1 }, { k: 0, n: 0 }, { k: 0, n: -1 }, { k: 2, n: 1, l: 0 }, { k: 0, n: 1, sp: 99999 }, { k: 1, n: 1, el: 8 }, { k: 2, n: 1, xs: 1 }, null, [1, 2]];
  const read = readGsVit({ ...frame, ph: [good, ...bad, { k: GS_PAGE_HARM.other, n: 2.5, extra: 'x' }] });
  assert.ok(read, 'the report stands');
  assert.deepEqual(read.ph, [good, { k: GS_PAGE_HARM.other, n: 2.5 }]);
  const caused = [{ k: GS_PAGE_HARM.other, n: 3, c: HARM_CAUSES.trap.code }, { k: GS_PAGE_HARM.other, n: 3, c: HARM_CAUSE_CODE_MAX }];
  assert.deepEqual(readGsVit({ ...frame, ph: [...caused, ...[0, HARM_CAUSE_CODE_MAX + 1, 1.5, 'fall'].map((c) => ({ k: GS_PAGE_HARM.other, n: 3, c }))] }).ph, caused, 'a cause is a code, and one this build does not know is kept');
  const many = readGsVit({ ...frame, ph: new Array(GS_PAGE_HARMS_MAX + 5).fill({ k: GS_PAGE_HARM.other, n: 1 }) });
  assert.equal(many.ph.length, GS_PAGE_HARMS_MAX);
  assert.equal(readGsVit({ ...frame, ph: 'all of it' }).ph, undefined);
});

test('page harms: a foe\'s spell the page lands is that foe\'s, and so are its later rounds', () => {
  const player = { isPlayer: true, level: 5, health: 50, maxHealth: 50, magicka: 200, maxMagicka: 200, skills: new Array(40).fill(50), skillUses: new Array(40).fill(0), stats: { intelligence: 50, willpower: 50, endurance: 50, strength: 50, agility: 50, speed: 50, personality: 50, luck: 50 }, career: {}, activeEffects: [], items: [] };
  const seen = [];
  const playerSinks = { hurt: (n) => seen.push([n, foeHarmLanding()?.kind ?? null, foeHarmLanding()?.foe ?? null]), heal() {}, drainMagicka() {}, restoreMagicka() {}, drainFatigue() {}, restoreFatigue() {}, say() {} };
  const magic = createPlayerMagic({
    renderer: { createBillboardBatch: () => ({ origin: null }), destroyBillboardBatch: () => {} },
    audio: { playOneShot() {}, play3d() {}, playOneShotId() {}, play3dId() {} },
    getTexture: async () => ({ getSize: () => [16, 16], getScale: () => [0, 0] }),
    uploadRecord() {}, uploadRecordFrame() {},
    collider: { raycast: () => Infinity },
    playerEntity: player,
    playerSinks,
    say() {}, surfacePlayer() {},
    foes: () => [],
    foeSinks: () => ({ hurt() {}, heal() {}, drainMagicka() {}, restoreMagicka() {}, drainFatigue() {}, restoreFatigue() {} }),
    absorbCtx: () => ({ inside: true, day: false }),
    rolls: () => 0.99,
  });
  const orc = pageOrc();
  magic.strikePlayerFrom(ROT, 5, { entity: orc, ai: { feet: [0, 0, 0] } });
  assert.ok(seen.length >= 1, 'the spell took health as it landed');
  assert.deepEqual(seen.map(([, kind, foe]) => [kind, foe === orc]), seen.map(() => ['spell', true]), 'its first round is the spell\'s');
  seen.length = 0;
  tickActiveEffects(player, playerSinks, () => 0.99);
  assert.deepEqual(seen.map(([, kind, foe]) => [kind, foe === orc]), [['round', true]], 'a later round is the foe\'s round');
  assert.equal(foeHarmLanding(), null, 'nothing lands after');
});

test('page harms: the vitals host names each hurt the page landed, and none the server counted', () => {
  const entity = pagePlayer();
  const { host, report, modes } = countedHost(entity);
  const orc = pageOrc();
  // a foe's spell the server sent with no word: the page lands it, with the foe's id
  host.saw({ t: 'harm', i: 3, xs: 1, dmg: 0, sp: 12 }, () => withFoeHarmLanding({ foe: orc, kind: 'spell', spell: ROT }, () => hurtPlayer(entity, 6)));
  // its round later names the same foe's id
  withFoeHarmLanding({ foe: orc, kind: 'round', element: 4 }, () => hurtPlayer(entity, 2));
  // the blow of a foe the page runs, named by the id its spell brought
  setStruck(orc, entity, 4);
  hurtPlayer(entity, 4);
  // a fall
  hurtPlayer(entity, 3);
  // my own blow on it paid back
  landFoeThorns(orc, 5, (n) => hurtPlayer(entity, n), { striker: entity });
  // a blow and a spell the server counted: their own word, never a page harm
  host.saw({ t: 'harm', i: 0, dmg: 5, w: 1 }, () => {
    setStruck(orc, entity, 5);
    hurtPlayer(entity, 5);
  });
  withServedHurt(() => hurtPlayer(entity, 1));
  const frame = report(1000);
  assert.deepEqual(frame.ph, [
    { k: GS_PAGE_HARM.spell, n: 6, t: 7, l: 6, d: 1.25, sp: 12, el: 4, i: 3, xs: 1 },
    { k: GS_PAGE_HARM.round, n: 2, t: 7, l: 6, d: 1.25, el: 4, i: 3, xs: 1 },
    { k: GS_PAGE_HARM.blow, n: 4, t: 7, l: 6, d: 1.25, i: 3, xs: 1 },
    { k: GS_PAGE_HARM.other, n: 3 },
    { k: GS_PAGE_HARM.thorns, n: 5, t: 7, l: 6, d: 1.25, i: 3, xs: 1 },
  ]);
  assert.deepEqual(readGsVit(frame).ph, frame.ph, 'the server reads what the page said');
  hurtPlayer(entity, 2);
  assert.equal(report(2000).ph?.length, 1, 'each harm is said once');
  hurtPlayer(pagePlayer(), 2);
  modes.mode = 'menu';
  hurtPlayer(entity, 2);
  modes.mode = 'dungeon';
  assert.equal(report(3000).ph, undefined, 'another body\'s hurt, or one where the server counts nothing, is no harm said');
  host.welcome(false);
  hurtPlayer(entity, 2);
  host.welcome(true);
  assert.equal(report(4000).ph, undefined, 'nor one before a welcome that counts');
});

/** A room that keeps the balance lines it logs, read back as objects. */
function standInRoom() {
  const lines = [];
  const orc = { t: 7, i: 0, dead: false, ai: { isHostile: true, feet: [1, 0, 0] }, entity: { level: 6, maxHealth: 40, health: 40, damageScale: 1.25 } };
  const room = { key: 'dungeon:1', nowMs: 0, level: { location: null }, log: (line) => lines.push(line), foes: [orc], rest: new Map(), bodies: [], spells: { book: new Map([[12, ROT]]) } };
  const balance = () => lines.filter((line) => line.startsWith(BALANCE_LINE)).map((line) => JSON.parse(line.slice(BALANCE_LINE.length)));
  return { room, orc, balance };
}
const standInSeat = () => ({ ci: 'r0123456789abcdef0123', name: 'Tester', level: 5, sheet: { level: 5, career: { name: 'Mage' }, stats: {}, skills: [] }, vitals: { max: 60 } });

test('page harms: a harm no foe dealt is named by its cause, as the health it took', () => {
  const entity = pagePlayer();
  const { host, report, sent } = countedHost(entity);
  const orc = pageOrc();
  const named = (/** @type {any} */ frame) => (frame.ph ?? []).map((harm) => [harm.k, harm.n, harm.c ?? null, harm.i ?? null]);
  const other = GS_PAGE_HARM.other;
  hurtPlayer(entity, 3, { cause: 'fall' });
  withHarmCause('poison', () => hurtPlayer(entity, 2));
  withHarmCause('wornItem', () => withHarmCause('sunlight', () => hurtPlayer(entity, 1)));
  withHarmCause('spell', () => hurtPlayer(entity, 4, { cause: 'player', spare: () => {} }));
  assert.deepEqual(named(report(1000)), [[other, 3, HARM_CAUSES.fall.code, null], [other, 2, HARM_CAUSES.poison.code, null], [other, 1, HARM_CAUSES.sunlight.code, null], [other, 4, HARM_CAUSES.player.code, null]], 'the hurt\'s own cause, else the innermost one landing');

  // a cause wins over a blow the door took before: that blow's foe did not poison me
  setStruck(orc, entity, 4);
  hurtPlayer(entity, 4, { cause: 'trap' });
  assert.deepEqual(named(report(2000)), [[other, 4, HARM_CAUSES.trap.code, null]]);
  // the blow of another player's body is no foe's
  setStruck({ peer: true, level: 9 }, entity, 4);
  hurtPlayer(entity, 4);
  assert.deepEqual(named(report(3000)), [[other, 4, HARM_CAUSES.player.code, null]]);

  // a blow the server counted leaves a bleed: the bleed is that foe's, by the id its blow's frame named
  host.saw({ t: 'harm', i: 5, dmg: 6, w: 1 }, () => {
    setStruck(orc, entity, 6);
    hurtPlayer(entity, 6);
  });
  startBleed(entity, 3, orc, 0);
  tickBleed(entity, (n) => hurtPlayer(entity, n), 1);
  assert.deepEqual(named(report(4000)), [[GS_PAGE_HARM.bleed, 1, null, 5]]);
  // another foe's counted blow names that foe alone
  host.saw({ t: 'harm', i: 9, dmg: 1, w: 2 }, () => {
    setStruck(pageOrc(), entity, 1);
    hurtPlayer(entity, 1);
  });
  tickBleed(entity, (n) => hurtPlayer(entity, n), 2);
  assert.deepEqual(named(report(5000)), [[GS_PAGE_HARM.bleed, 1, null, 5]], 'the foe of the blow that left it');

  // a door that sets health to nought passes every shield and tells no set power, but the report has it
  const had = entity.health;
  hurtPlayer(entity, 500, { bypassShield: true, cause: 'drowning' });
  assert.equal(entity.health, 0);
  assert.deepEqual(named(report(6000)), [[other, had, HARM_CAUSES.drowning.code, null]], 'the health it took, never the whole of what came');
  const told = sent.length;
  hurtPlayer(entity, 5, { cause: 'fall' });
  report(7000);
  assert.equal(sent.length, told, 'a harm that takes nothing is none');
});

test('page harms: the balance log names a cause, on the death\'s line, in the visit and on a line of its own', () => {
  const { room, balance } = standInRoom();
  const seat = standInSeat();
  notePageHarms(
    room,
    seat,
    [
      { k: GS_PAGE_HARM.other, n: 12, c: HARM_CAUSES.fall.code },
      { k: GS_PAGE_HARM.other, n: 8, c: HARM_CAUSES.fall.code },
      { k: GS_PAGE_HARM.other, n: 4, c: HARM_CAUSE_CODE_MAX },
      { k: GS_PAGE_HARM.other, n: 2 },
      { k: GS_PAGE_HARM.bleed, n: 6, t: 7, l: 6, d: 1.25, i: 0 },
    ],
    1000,
  );
  noteSeatDied(room, seat, { why: 'its own', count: 0, max: 60 }, 1200);
  noteVisitEnded(room, seat, 5000);
  const [death, visit, ...harms] = balance();
  assert.deepEqual([death.source, death.attack, death.rank, death.landed, death.where, death.playerLevel], ['Fall', 'other', 'no enemy', 20, 'dungeon', 5], 'what took the most, its blows summed');
  assert.deepEqual(death.blows.map((blow) => [blow.how, blow.cause ?? null]), [['other', 'Fall'], ['other', 'Fall'], ['other', `Cause ${HARM_CAUSE_CODE_MAX}`], ['other', null], ['bleed', null]]);
  assert.deepEqual([visit.damageTaken, visit.otherDamageTaken], [6, 26]);
  assert.deepEqual(visit.otherTaken.map((tally) => [tally.cause ?? null, tally.blows, tally.landed, tally.most]), [['Fall', 2, 20, 12], [`Cause ${HARM_CAUSE_CODE_MAX}`, 1, 4, 4], [null, 1, 2, 2]]);
  assert.deepEqual(harms.map((harm) => [harm.kind, harm.source, harm.attack, harm.rank, harm.landed]), [
    ['harm', 'Fall', 'other', 'no enemy', 20],
    ['harm', 'Orc', 'bleed', 'plain', 6],
    ['harm', `Cause ${HARM_CAUSE_CODE_MAX}`, 'other', 'no enemy', 4],
    ['harm', 'Not named', 'other', 'no enemy', 2],
  ]);
});

test('page harms: the balance log counts a foe\'s page harm as damage taken, a fall apart, and both on a death\'s line', () => {
  const { room, balance } = standInRoom();
  const seat = standInSeat();
  notePageHarms(
    room,
    seat,
    [
      { k: GS_PAGE_HARM.spell, n: 6, t: 7, l: 6, d: 1.25, sp: 12, el: 4, i: 0 },
      { k: GS_PAGE_HARM.round, n: 2, t: 7, l: 6, d: 1.25, el: 4, i: 0 },
      { k: GS_PAGE_HARM.blow, n: 4, t: 24, l: 9, d: 2 },
      { k: GS_PAGE_HARM.spell, n: 3, t: 99, l: 6, sp: 12, i: 0 },
      { k: GS_PAGE_HARM.other, n: 3 },
      { k: GS_PAGE_HARM.thorns, n: 7, t: 7, l: 6, d: 1.25, i: 0 },
    ],
    1000,
  );
  noteSeatDied(room, seat, { why: 'its own', count: 0, max: 60 }, 1200);
  noteVisitEnded(room, seat, 5000);
  const [death, visit] = balance();
  const [spell, round, blow, wrongType, fall, thorns] = death.blows;
  assert.deepEqual([spell.how, spell.with, spell.element, spell.via, spell.foe.kind, spell.foe.health, spell.landed], ['spell', 'Rot', 'magic', 'page', 'Orc', 40, 6], 'the room\'s own foe, its spell from the book');
  assert.deepEqual([round.how, round.element, round.via, round.foe.kind], ['spellRound', 'magic', 'page', 'Orc']);
  assert.deepEqual([blow.how, blow.via, blow.foe.kind, blow.foe.level, blow.foe.damageScale, blow.foe.health], ['blow', 'page', enemyDisplayName(24), 9, 2, null], 'a foe the room does not hold, as the page said it');
  assert.equal(wrongType.foe.health, null, 'an id whose type does not match is not the room\'s foe');
  assert.deepEqual([fall.how, fall.via, fall.landed], ['other', 'page', 3]);
  assert.deepEqual([thorns.how, thorns.via, thorns.foe.kind, thorns.landed], ['thorns', 'page', 'Orc', 7]);
  assert.deepEqual([visit.damageTaken, visit.otherDamageTaken], [22, 3], 'a foe\'s harm is damage taken; a fall is apart');
  const taken = visit.taken.find((tally) => tally.how === 'spell' && tally.foe === 'Orc');
  assert.deepEqual([taken.via, taken.blows, taken.landed], ['page', 1, 6]);
});

test('page harms: a report\'s harms reach the balance log before its death, so the death\'s line holds the harm that killed', () => {
  const { room, balance } = standInRoom();
  room.vitals = new RoomVitals(room, { mode: 'enforce' });
  const seat = { account: 'acct-a', ci: 'r1', name: 'Ana', rid: 'relay0001', sheet: Object.assign(stockSheet(), { level: 5, maxHealth: 100, health: 100 }), sheetFrom: 'record', level: 5, sent: [], send() {}, shadow: { anchored: true, motor: { pos: [0, 0, 0] } } };
  room.vitals.join(seat, { vt: true, signed: 5 }, 0);
  const vit = (n, h, ph) => readGsVit({ t: 'vit', n, w: 0, h, hm: 100, m: null, mm: null, f: null, fm: null, cv: 0, ph });
  room.vitals.report(seat, vit(1, 70, [{ k: GS_PAGE_HARM.spell, n: 30, t: 7, l: 6, sp: 12, el: 4, i: 0 }]), 1000);
  room.vitals.report(seat, vit(2, 0, [{ k: GS_PAGE_HARM.round, n: 70, t: 7, l: 6, el: 4, i: 0 }]), 1600);
  noteVisitEnded(room, seat, 4000);
  const death = balance().find((line) => line.kind === 'death');
  assert.ok(death, 'the page\'s own death is logged');
  assert.deepEqual(death.blows.map((blow) => [blow.how, blow.via, blow.landed]), [['spell', 'page', 30], ['spellRound', 'page', 70]]);
  const visit = balance().find((line) => line.kind === 'visit');
  assert.equal(visit.damageTaken, 100);
});
