// A held revenant on the game server (game-server/src/ledRevenant.js). Its page's ask names its record's terms, and
// the server wears them by the rule its page's own stand wears them, holds its health and rolls every blow on it
// and by it. It does not die here: at no health it is down, with no body, and its page says what it did (a last
// stand, a kneel) or takes it away. These pins run a real cell's room with seats of plain data.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { loadGameFiles, fieldLevel, dungeonLevel } from '../../game-server/src/levels.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { FieldBody } from '../../game-server/src/fieldBody.js';
import { ledSwing, ledClock } from '../../game-server/src/ledFoes.js';
import { FATE_STAND, FATE_KNEEL, revenantDown, revenantRoars, heldRevenant, streetRevenant } from '../../game-server/src/ledRevenant.js';
import { seatFrame } from '../../game-server/src/seats.js';
import { readGsStand } from '../../src/net/gsWire.js';
import { blowTakenNames, blowTakenScale } from '../../src/systems/blowTaken.js';
import { standHealth, REVENANT_HEALTH_PER_RANK, REVENANT_DAMAGE_PER_RANK, REVENANT_LEVEL_PER_RANK, serveRevenantRules } from '../../src/systems/revenant/revenantSheet.js';
import { LAST_STAND_ROAR, PHASE_TWO, WEAK, ADAPT, FESTER, adaptMask, weakIndex } from '../../src/systems/revenant/revenantFeud.js';
import { DREAD } from '../../src/systems/revenant/revenantUnquiet.js';
import { ELITE_FOE_HEALTH_MULT } from '../../src/systems/eliteFoes.js';
import { MOBILE_TYPES as M } from '../../src/characters/mobile/mobileTypes.js';
import { isNight } from '../../src/world/worldClock.js';
import { skyClassicMinutes } from '../../src/net/skyLaw.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const files = skip ? null : loadGameFiles(ARENA2);
const CELL = 'world:12,27';
const NEXT = 'world:13,27';
const RAT = 0;
const HERE = [40000, 12, 90000];

const seatAt = (pos, account, more = {}) => {
  const sent = [];
  const shadow = new FieldBody({});
  shadow.push({ frames: [[0.05, 1.5, 0, 1, 0, 0]], pos: [...pos], water: null, free: false, anchor: false, turn: null, fix: 0, jumps: null, phase: null, sheathed: false });
  shadow.step(0);
  return { rid: `rid-${account}`, account, name: account, level: 7, sheet: null, shadow, send: (f) => sent.push(f), sent, ...more };
};
/** An ask to stand a revenant: its record's terms as the wire reads them. */
const terms = (more = {}) => ({ id: 'rv-1', rank: 3, wrath: 0, wounds: 0, lessons: 0, weak: -1, dread: false, ...more });
const ask = (n, p, more = {}) => ({ n, t: RAT, p: [...p], y: null, gender: 'unspecified', passive: false, led: true, ...more });
async function room(key = CELL) {
  const foes = new RoomFoes({ level: fieldLevel(files, key), log: () => {} });
  await foes.stand(5);
  return foes;
}
const at = (k) => [HERE[0] + 1 + k * 0.2, HERE[1], HERE[2]];
/** A seat and the revenant the room stands on its ask. */
async function stood(foes, k, rv, more = {}, seatMore = {}) {
  const seat = seatAt(HERE, `acct-${k}`, seatMore);
  return { seat, foe: await foes.askStand(seat, ask(k, at(k), { revenant: terms(rv), ...more }), 1000).stood };
}
const MELEE = { kind: 'melee', weapon: null };
const recordOf = (foes, f, nowMs = 5000) => foes._record(f, nowMs, true);

test('gs revenant: the server stands a revenant on its ask’s terms by the sheet’s own rule, over an elite’s mark, a class foe its rank’s levels higher, and keeps what it stood with', { skip }, async () => {
  const foes = await room();
  foes.level.field = false;   // a town's own ground: nothing else scales a foe
  const plainSeat = seatAt(HERE, 'acct-plain');
  const plain = await foes.askStand(plainSeat, ask(90, at(9)), 1000).stood;
  const { foe } = await stood(foes, 1, { rank: 3, wrath: 2, lessons: adaptMask(['mailed']), weak: weakIndex('fire') });
  const e = foe.entity;
  assert.deepEqual([e.revenant.id, e.revenant.rank, e.revenant.learned, e.revenant.weak, e.revenant.dread], ['rv-1', 3, ['mailed'], 'fire', false]);
  assert.deepEqual([{ ...e.revStood }.wrath, e.revenant.edge.taken.blade, plain.entity.revenant], [2, ADAPT.TAKEN.mailed[1], undefined]);
  const weight = (1 + REVENANT_HEALTH_PER_RANK * 3) * (1 + FESTER.HEALTH * 2);
  assert.ok(Math.abs(e.healthMult - weight) < 1e-9, `${e.healthMult}`);
  assert.ok(Math.abs(e.damageScale - (1 + REVENANT_DAMAGE_PER_RANK * 3) * (1 + FESTER.BLOWS * 2)) < 1e-9);
  assert.equal(e.health, e.maxHealth);
  assert.deepEqual(foe.rev, heldRevenant({ id: 'rv-1', rank: 3, dread: false }));
  assert.deepEqual([foe.rec.street.revenant.id, foe.rec.street.revenant.rank, typeof foe.rec.street.revenant.night], ['rv-1', 3, 'boolean']);
  assert.equal(foe.marks, undefined, 'no body’s list is ever rolled for it');
  // over an elite's mark, as its page stands it
  const { foe: elite } = await stood(foes, 2, { id: 'rv-2', rank: 1 }, { elite: true, traits: 0 });
  assert.deepEqual([elite.entity.eliteFoe, elite.entity.revenant.id], [true, 'rv-2']);
  assert.ok(Math.abs(elite.entity.healthMult - ELITE_FOE_HEALTH_MULT * (1 + REVENANT_HEALTH_PER_RANK)) < 1e-9);
  // a class foe is built its rank's levels over its asker's; a monster at its kind's own
  const { foe: mage } = await stood(foes, 3, { id: 'rv-3', rank: 2 }, { t: M.Mage });
  const { foe: plainMage } = await stood(foes, 4, { id: 'rv-4', rank: 2 }, { t: M.Mage, revenant: undefined });
  assert.deepEqual([mage.entity.level - plainMage.entity.level, plainMage.rev], [2 * REVENANT_LEVEL_PER_RANK, undefined]);
  // the night is the server's own sky, never the ask's
  const hours = Array.from({ length: 48 }, (_, h) => Date.UTC(2026, 0, 1) + h * 30 * 60_000);
  const [dark, light] = [hours.find((w) => isNight(skyClassicMinutes(w))), hours.find((w) => !isNight(skyClassicMinutes(w)))];
  assert.deepEqual([streetRevenant(terms(), RAT, dark).night, streetRevenant(terms(), RAT, light).night, 'night' in terms()], [true, false, false]);
  // and what a revenant takes from a blow is registered in the server's process
  assert.ok(blowTakenNames().includes('revenant'));
});

test('gs revenant: at no health it is down, not dead: no body, no blow on it or by it, and its record says so; its page takes it away with no body', { skip }, async () => {
  const foes = await room();
  const { seat, foe } = await stood(foes, 1, { rank: 1 });
  const other = seatAt(HERE, 'acct-other');
  foe.ai.feet = [...HERE];
  const max = foe.entity.maxHealth;
  assert.deepEqual([recordOf(foes, foe).dn, recordOf(foes, foe).sn], [undefined, 0]);
  assert.equal(foes._land(foe, seat, max - 1, 2000, MELEE), max - 1);
  assert.deepEqual([foe.entity.health, revenantDown(foe)], [1, false]);
  assert.equal(foes._land(foe, other, 50, 2100, MELEE), 50, 'another seat’s blow fells it');
  assert.deepEqual([foe.dead, foe.entity.health, foe.rev.down, foe.killedBy, foes.loot.boxes.has(`enc:${foe.i}`)], [false, 0, 1, null, false]);
  const r = recordOf(foes, foe);
  assert.deepEqual([r.d, r.h, r.dn, r.sn], [0, 0, 1, 0]);
  // down, nothing lands on it and it swings at nobody
  assert.equal(foes._land(foe, seat, 40, 2200, MELEE), 0);
  assert.equal(foes._land(foe, seat, 40, 2200, { kind: 'spell', whole: true }), 0);
  assert.equal(ledSwing(foes, seat, { i: foe.i }, 9000), null);
  foe.by = seat;
  foe.byMs = 59_000;
  assert.equal(ledClock(foes, foe, 60_000, 'server'), null, 'nor does the clock swing it');
  assert.equal(foe.ledSince ?? null, null, 'it is in no fight the clock counts');
  // a foe that stands is counted from here, so the line above is the down's own
  const up = await foes.askStand(seat, ask(60, HERE), 2400).stood;
  Object.assign(up, { by: seat, byMs: 59_000 });
  ledClock(foes, up, 60_000, 'server');
  assert.equal(up.ledSince?.seat, seat);
  // a rank with no last stand has none to take; a kneel keeps it down; neither is another seat's to say
  assert.equal(foes.fate(seat, { i: foe.i, k: FATE_STAND, rank: 1 }, 2300), false);
  assert.equal(foes.fate(other, { i: foe.i, k: FATE_KNEEL }, 2300), false);
  assert.equal(foes.fate(seat, { i: 999, k: FATE_KNEEL }, 2300), false);
  assert.equal(foes.fate(seat, { i: foe.i, k: FATE_KNEEL }, 2300), true);
  assert.deepEqual([foe.rev.down, foe.rev.knelt, foe.entity.health], [1, true, 0]);
  // a revenant knelt to its seat may be sworn to it: its species fights beside the seat from now (allyBlows.js)
  assert.deepEqual([[...(seat.oaths ?? [])], other.oaths ?? null], [[foe.t], null]);
  // its page takes it away (an execution, a slip, an oath): the server forgets it, and no body lies
  assert.equal(foes.ledGone(seat, { i: foe.i }), 1);
  assert.deepEqual([foes.rest.get(foe.i) ?? null, foes.loot.boxes.has(`enc:${foe.i}`)], [null, false]);
  // a plain foe beside it dies as ever, with its body
  const plain = await foes.askStand(seat, ask(50, at(5)), 3000).stood;
  foes._land(plain, seat, 99999, 3100, MELEE);
  assert.deepEqual([plain.dead, foes.loot.boxes.has(`enc:${plain.i}`), recordOf(foes, plain).dn, recordOf(foes, plain).sn], [true, true, undefined, undefined]);
});

test('gs revenant: its asker’s word of a last stand raises a copy that is down, once: its rank’s share of its health, a roar no blow takes health in, and phase two’s blows', { skip }, async () => {
  const foes = await room();
  const { seat, foe } = await stood(foes, 1, { rank: 3 });
  const e = foe.entity;
  const [max, scale] = [e.maxHealth, e.damageScale];
  // not down: no word of a stand is taken, so a page cannot cut its foe's health short
  assert.equal(foes.fate(seat, { i: foe.i, k: FATE_STAND, rank: 3 }, 1500), false);
  assert.equal(foes.seats.get(seat).refused, 1, 'a word refused is counted on its seat');
  assert.equal(e.health, max);
  foes._land(foe, seat, 99999, 2000, MELEE);
  assert.equal(foe.rev.down, 1);
  assert.equal(foes.fate(seat, { i: foe.i, k: FATE_STAND, rank: 3 }, 2100), true);
  assert.deepEqual([e.health, foe.rev.down, foe.rev.stands, foe.rev.p2, recordOf(foes, foe).dn, recordOf(foes, foe).sn], [standHealth(max, 3, 1), 0, 1, true, undefined, 1]);
  assert.equal(e.health, Math.round(max * 0.3));
  assert.ok(Math.abs(e.damageScale - scale * PHASE_TWO.BLOWS) < 1e-9);
  // the roar: a blow is rolled and told, and takes no health; after it, blows land
  const roar = LAST_STAND_ROAR * 1000;
  assert.deepEqual([revenantRoars(foe, 2100 + roar - 1), revenantRoars(foe, 2100 + roar)], [true, false]);
  assert.equal(foes._land(foe, seat, 9, 2100 + roar - 1, MELEE), 9);
  assert.equal(e.health, standHealth(max, 3, 1));
  assert.equal(foes._land(foe, seat, 9, 2100 + roar, MELEE), 9);
  assert.equal(e.health, standHealth(max, 3, 1) - 9);
  // once a stand: the next fall has none, and phase two is on it once
  foes._land(foe, seat, 99999, 5000, MELEE);
  assert.equal(foes.fate(seat, { i: foe.i, k: FATE_STAND, rank: 5 }, 5100), false);
  assert.deepEqual([foe.rev.down, foe.rev.stands, e.health], [1, 1, 0]);
  assert.ok(Math.abs(e.damageScale - scale * PHASE_TWO.BLOWS) < 1e-9);
  // a deed in this stand may have raised its rank: the page says its rank now, and a rank only makes the copy harder
  const { seat: s2, foe: young } = await stood(foes, 2, { id: 'rv-2', rank: 2 });
  foes._land(young, s2, 99999, 6000, MELEE);
  assert.equal(foes.fate(s2, { i: young.i, k: FATE_STAND }, 6100), false, 'rank 2 has no stand');
  assert.equal(foes.fate(s2, { i: young.i, k: FATE_STAND, rank: 4 }, 6100), true);
  assert.deepEqual([young.rev.rank, young.entity.health], [4, standHealth(young.entity.maxHealth, 4, 1)]);
  const { seat: s3, foe: high } = await stood(foes, 3, { id: 'rv-3', rank: 5 });
  foes._land(high, s3, 99999, 6000, MELEE);
  assert.equal(foes.fate(s3, { i: high.i, k: FATE_STAND, rank: 3 }, 6100), true);
  assert.deepEqual([high.rev.rank, high.entity.health], [5, standHealth(high.entity.maxHealth, 5, 1)], 'never under the rank it stood with');
  // the Dread stands twice, its second on its own share, in the fury it already has
  const { seat: s4, foe: dread } = await stood(foes, 4, { id: 'rv-4', rank: 5, dread: true });
  const d = dread.entity;
  const blows = d.damageScale;
  assert.equal(dread.rev.dread, true);
  foes._land(dread, s4, 99999, 7000, MELEE);
  assert.equal(foes.fate(s4, { i: dread.i, k: FATE_STAND, rank: 5 }, 7100), true);
  assert.equal(d.health, Math.round(d.maxHealth * 0.4));
  foes._land(dread, s4, 99999, 9000, MELEE);
  assert.equal(foes.fate(s4, { i: dread.i, k: FATE_STAND, rank: 5 }, 9100), true);
  assert.deepEqual([d.health, dread.rev.stands], [Math.round(d.maxHealth * DREAD.SECOND_STAND), 2]);
  assert.ok(Math.abs(d.damageScale - blows * PHASE_TWO.BLOWS) < 1e-9, 'phase two once');
  foes._land(dread, s4, 99999, 12_000, MELEE);
  assert.equal(foes.fate(s4, { i: dread.i, k: FATE_STAND, rank: 5 }, 12_100), false);
});

test('gs revenant: its asker’s own whole kill is told apart from any other fall, a `fate` frame reaches the room, and a bad one closes the seat', { skip }, async () => {
  const foes = await room();
  const { seat, foe } = await stood(foes, 1, { rank: 3 });
  foes._land(foe, seat, foe.entity.maxHealth, 2000, { kind: 'spell', whole: true });
  assert.deepEqual([foe.rev.down, recordOf(foes, foe).dn], [2, 2]);
  const { seat: s2, foe: f2 } = await stood(foes, 2, { id: 'rv-2', rank: 3 });
  foes._land(f2, seat, f2.entity.maxHealth, 2000, { kind: 'spell', whole: true });
  foes.fate(s2, { i: f2.i, k: FATE_STAND, rank: 3 }, 2100);
  foes._land(f2, null, f2.entity.maxHealth, 9000, { kind: 'spell', whole: true });
  assert.deepEqual([f2.rev.stands, f2.rev.down], [1, 1], 'another seat’s whole kill, and nobody’s, is a fall like any');
  // the frame, through the seat's own dispatch
  const rooms = new Map([[CELL, { foes }]]);
  const closed = [];
  Object.assign(seat, { roomKey: CELL, close: (code, why) => closed.push(why) });
  seatFrame(rooms, seat, JSON.stringify({ t: 'fate', i: foe.i, k: FATE_KNEEL }));
  assert.equal(foe.rev.knelt, true);
  seatFrame(rooms, seat, JSON.stringify({ t: 'fate', i: foe.i, k: 7 }));
  assert.deepEqual(closed, ['bad fate']);
});

test('gs revenant: every seat’s blow on it is weighed by the lessons and the weakness its copy wears', { skip }, async () => {
  const foes = await room();
  const { foe } = await stood(foes, 1, { rank: 3, lessons: adaptMask(['mailed']), weak: weakIndex('axe') });
  const peer = { isPlayer: true, peer: true };
  const saber = { templateIndex: 120, material: 0 };
  const axe = { templateIndex: 127, material: 0 };
  serveRevenantRules({ isDay: () => false });
  assert.equal(blowTakenScale(peer, foe.entity, saber, { kind: 'melee' }), ADAPT.TAKEN.mailed[1], 'a blade it has learned');
  assert.equal(blowTakenScale(peer, foe.entity, axe, { kind: 'melee' }), WEAK.STRUCK, 'an axe, its weakness');
  assert.equal(blowTakenScale(peer, foe.entity, null, { kind: 'melee' }), 1, 'bare hands, neither');
  const plain = await foes.askStand(seatAt(HERE, 'acct-p'), ask(70, at(7)), 1000).stood;
  assert.equal(blowTakenScale(peer, plain.entity, axe, { kind: 'melee' }), 1);
});

test('gs revenant: a held revenant goes with its character over a cell’s edge as it is: its stands, its phase two and whether it is down; another record’s ask is another foe', { skip }, async () => {
  const foes = await room();
  const carry = { events: { carry: { foes: null } } };
  const { seat, foe } = await stood(foes, 1, { rank: 3, wrath: 1 }, {}, carry);
  const scale = foe.entity.damageScale;
  foes._land(foe, seat, 99999, 2000, MELEE);
  foes.fate(seat, { i: foe.i, k: FATE_STAND, rank: 3 }, 2100);
  foes._land(foe, seat, 99999, 9000, MELEE);
  assert.deepEqual([foe.rev.down, foe.rev.stands, foe.rev.p2], [1, 1, true]);
  const max = foe.entity.maxHealth;
  foes.ledLeft(seat, true);
  assert.deepEqual(seat.events.carry.foes.map((c) => [c.n, c.health, c.rev.stands, c.rev.down, c.rev.p2]), [[1, 0, 1, 1, true]]);
  const next = await room(NEXT);
  const again = await next.askStand(seat, ask(1, at(1), { revenant: terms({ rank: 3, wrath: 1 }) }), 20_000).stood;
  assert.deepEqual([again.entity.health, again.entity.maxHealth, again.rev.stands, again.rev.down, again.rev.p2, again.rev.roarUntil, again.dead], [0, max, 1, 1, true, -Infinity, false]);
  assert.ok(Math.abs(again.entity.damageScale - scale * PHASE_TWO.BLOWS) < 1e-9, `${again.entity.damageScale} over ${scale}`);
  assert.equal(next._land(again, seat, 5, 21_000, MELEE), 0, 'still down in the next room');
  assert.equal(next.loot.boxes.has(`enc:${again.i}`), false);
  // carried again: the same number asked as another record's revenant, or as a plain foe, is a new foe
  next.ledLeft(seat, true);
  const back = await room();
  const other = await back.askStand(seat, ask(1, at(1), { revenant: terms({ id: 'rv-9', rank: 3 }) }), 40_000).stood;
  assert.deepEqual([other.rev.stands, other.rev.down, other.entity.health === other.entity.maxHealth], [0, 0, true]);
  seat.events.carry.foes = null;
  back.ledLeft(seat, true);
  const plain = await next.askStand(seat, ask(1, at(1)), 60_000).stood;
  assert.deepEqual([plain.rev, plain.entity.revenant], [undefined, undefined]);
});

test('gs revenant: a held foe that took the name as it stood keeps its health and its kind’s sheet, wears the name’s stamp, and goes down at no health; the word is its asker’s, once', { skip }, async () => {
  const foes = await room();
  const carry = { events: { carry: { foes: null } } };
  const seat = seatAt(HERE, 'acct-1', carry);
  const other = seatAt(HERE, 'acct-other');
  const foe = await foes.askStand(seat, ask(1, at(1), { elite: true, traits: 0 }), 1000).stood;
  const e = foe.entity;
  foes._land(foe, seat, 5, 1500, MELEE);
  const was = [e.health, e.maxHealth, e.healthMult, e.damageScale, e.level];
  const said = terms({ id: 'rv-n', rank: 1, lessons: adaptMask(['mailed']), weak: weakIndex('axe'), named: true });
  assert.equal(foes.named(other, { i: foe.i, revenant: said }, 1600), false, 'another seat’s word is refused');
  assert.equal(foes.named(seat, { i: 999, revenant: said }, 1600), false);
  assert.equal(foes.seats.get(other).refused, 1, 'and counted on its seat');
  // a copy the server's own brain runs is no page's to name
  foe.led = false;
  assert.equal(foes.named(seat, { i: foe.i, revenant: said }, 1600), false);
  foe.led = true;
  assert.equal(foes.named(seat, { i: foe.i, revenant: said }, 1600), true);
  assert.deepEqual([e.revenant.id, e.revenant.rank, e.revenant.learned, e.revenant.weak, e.revStood ?? null], ['rv-n', 1, ['mailed'], 'axe', null]);
  assert.deepEqual([e.health, e.maxHealth, e.healthMult, e.damageScale, e.level], was, 'its health and its sheet are its kind’s, as on its page');
  assert.deepEqual([foe.rev, foe.rec.street.revenant.named, foe.rec.street.eliteFoe], [heldRevenant({ id: 'rv-n', rank: 1, dread: false }), true, true]);
  assert.equal(foes.named(seat, { i: foe.i, revenant: said }, 1700), false, 'told once');
  // the name's lessons and weakness weigh a blow, as its page's body takes them
  const axe = { templateIndex: 127, material: 0 };
  const saber = { templateIndex: 120, material: 0 };
  serveRevenantRules({ isDay: () => false });
  assert.deepEqual([blowTakenScale({ isPlayer: true }, e, axe, { kind: 'melee' }), blowTakenScale({ isPlayer: true }, e, saber, { kind: 'melee' })], [WEAK.STRUCK, ADAPT.TAKEN.mailed[1]]);
  // at no health it is down, with no body, and its asker's kneel is taken
  foes._land(foe, seat, 99999, 2000, MELEE);
  assert.deepEqual([foe.dead, foe.rev.down, foes.loot.boxes.has(`enc:${foe.i}`), recordOf(foes, foe).dn], [false, 1, false, 1]);
  assert.equal(foes.fate(seat, { i: foe.i, k: FATE_KNEEL }, 2100), true);
  // over a cell's edge its name goes with it, worn as the stamp again on its kind's sheet
  foes.ledLeft(seat, true);
  const next = await room(NEXT);
  const again = await next.askStand(seat, ask(1, at(1), { elite: true, traits: 0, revenant: said }), 20_000).stood;
  assert.deepEqual([again.entity.revenant.id, again.entity.revStood ?? null, again.rev.down, again.entity.health, again.entity.maxHealth], ['rv-n', null, 1, 0, was[1]]);
  // a dead foe takes no name, nor does a raid's leader, which no ask names with a revenant's terms
  const plain = await next.askStand(seat, ask(2, at(2)), 21_000).stood;
  next._land(plain, null, 99999, 21_100, MELEE);
  assert.equal(next.named(seat, { i: plain.i, revenant: said }, 21_200), false);
  const leader = await next.askStand(seat, ask(3, at(3), { elite: true, traits: 0, leader: 1 }), 21_300).stood;
  assert.deepEqual([!!leader.entity.raidLeader, next.named(seat, { i: leader.i, revenant: said }, 21_400), leader.rev ?? null], [true, false, null]);
  const boss = await next.askStand(seat, ask(4, at(4), { boss: { hp: 900 } }), 21_500).stood;
  assert.deepEqual([!!boss.entity.staffBoss, next.named(seat, { i: boss.i, revenant: said }, 21_600), boss.rev ?? null], [true, false, null]);
});

test('gs revenant: a class foe that took the name as it stood is built at its plain level, and a `named` frame reaches the room; a bad one closes the seat', { skip }, async () => {
  const foes = await room();
  foes.level.field = false;
  const { foe: mage } = await stood(foes, 3, { id: 'rv-3', rank: 2, named: true }, { t: M.Mage });
  const { foe: plainMage } = await stood(foes, 4, {}, { t: M.Mage, revenant: undefined });
  assert.deepEqual([mage.entity.level, mage.entity.revStood ?? null, mage.entity.revenant.id, !!mage.rev], [plainMage.entity.level, null, 'rv-3', true]);
  const seat = seatAt(HERE, 'acct-f');
  const foe = await foes.askStand(seat, ask(8, at(8)), 1000).stood;
  const rooms = new Map([[CELL, { foes }]]);
  const closed = [];
  Object.assign(seat, { roomKey: CELL, close: (code, why) => closed.push(why) });
  seatFrame(rooms, seat, JSON.stringify({ t: 'named', i: foe.i, rv: { id: 'rv-f', rk: 1, nm: 1 } }));
  assert.deepEqual([foe.entity.revenant?.id, !!foe.rev], ['rv-f', true]);
  for (const bad of [{ rv: { id: 'x', rk: 1 } }, { rv: { id: 'x', rk: 1, nm: 1, wr: 1 } }, { rv: { id: 'x', rk: 1, nm: 1, dr: 1 } }, { rv: { id: 'x', rk: 1, nm: 2 } }, { i: 0, rv: { id: 'x', rk: 1, nm: 1 } }]) seatFrame(rooms, seat, JSON.stringify({ t: 'named', i: foe.i, ...bad }));
  assert.deepEqual(closed, ['bad named', 'bad named', 'bad named', 'bad named', 'bad named']);
  // an ask may name a body that took the name as it stood, never with what a stand wears
  const base = { t: 'stand', n: 1, m: RAT, p: [1, 2, 3], ld: 1 };
  assert.equal(readGsStand({ ...base, rv: { id: 'x', rk: 2, nm: 1 } }).revenant.named, true);
  assert.equal(readGsStand({ ...base, rv: { id: 'x', rk: 2, nm: 1, wd: 1 } }), null);
});

test('gs revenant: a class revenant a dungeon stood is built at its rank’s level over its asker’s with no scaling, as its page builds it; a monster takes the dungeon’s', { skip }, async () => {
  const foes = new RoomFoes({ level: dungeonLevel(files, 'dungeon:m131233'), log: () => {} });
  await foes.stand(5);
  const spot = [...foes.foes[0].ai.feet];
  const seat = { ...seatAt(spot, 'acct-d'), level: 10 };
  const standing = async (n, m, rv) => (await foes.askStand(seat, ask(n, spot, { t: m, ...(rv ? { revenant: terms(rv) } : {}) }), 1000).stood);
  const mage = await standing(1, M.Mage, { id: 'rv-m', rank: 2 });
  assert.deepEqual([mage.entity.level, mage.rec.street.dungeon ?? null, mage.entity.revStood.id], [10 + 2 * REVENANT_LEVEL_PER_RANK, null, 'rv-m']);
  const rat = await standing(2, RAT, { id: 'rv-r', rank: 2 });
  assert.ok(rat.rec.street.dungeon, 'a monster stood as one takes the dungeon’s scaling, as its page’s build does');
  const named = await standing(3, M.Mage, { id: 'rv-n', rank: 2, named: true });
  assert.deepEqual([named.entity.level, !!named.rec.street.dungeon], [10, true], 'one named as it stood was built as any');
});
