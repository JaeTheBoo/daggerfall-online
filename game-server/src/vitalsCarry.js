// A character's count goes with it from room to room, so it is one count however many rooms and workers it passes:
// its health, magicka and fatigue, whether it lies dead, what a foe's spell left on it (a hold, a silence, a drain),
// its timed guards, Regenerate and reflections, and its special gems' turns. A room's leave writes them into the
// character's carries on the wall clock (seatEvents.js), which the main thread keeps between its seats on any worker
// (pool.js); the next room's join takes them, once. The count goes on as it left, with what the game's own regeneration
// gives over the time between. A character the server holds no count of is counted as its first room always counted it.
import { PVP_VITALS, VITAL_WHOLE } from '../../src/net/wild/pvpVitals.js';
import { regenerateOverRounds, REGENERATE_PER_ROUNDS } from '../../src/systems/passiveSpecials.js';
import { REGENERATION_FLAGS } from '../../src/systems/specialAdvantages.js';
import { regeneratesHealth } from '../../src/systems/loot/tradeoffs.js';
import { CLASSIC_MINUTES_PER_SECOND } from '../../src/systems/worldTick.js';
import { VIT_PVE } from './seatVitals.js';
import { keepFraction } from '../../src/systems/renownLayer.js';
import { poolMaxOf, poolUnder } from './poolCount.js';
import { wearLayer } from './seatLayer.js';
import { memoryCarried } from './seatRolls.js';
import { packGemState, unpackGemState } from '../../src/systems/specialGems/gemState.js';

/** The most of what a foe's spell left that a character carries to its next room. */
export const HOLDS_CARRIED = 16;
/** A magic round, as the page's clock runs it. */
const ROUND_MS = 1000 / CLASSIC_MINUTES_PER_SECOND;
/** The timed reflections and tongues a room's spells keep for a seat (spells.js _seat). */
const SPELL_TIMERS = Object.freeze(['mirror', 'mateMirror', 'tongue', 'mateTongue']);
/** The guards' times and pools (seatGuards.js guardState). The blow word a Dawn's charges count from is the room's own. */
const GUARD_TIMES = Object.freeze(['gearAt', 'halvedUntil', 'wardAt', 'reprieveUntil', 'reprieveAt', 'shieldUntil', 'lootHurtAt']);
const GUARD_VALUES = Object.freeze(['ward', 'lootWard', 'reprieve', 'shield', 'shieldTop', 'shieldShare', 'shieldCap']);
/** The drains a foe's spell leaves, which hold until a cure and run no rounds (effects.js). */
const DRAINS = Object.freeze(['drainAttribute', 'transferAttribute']);
const keyOf = (/** @type {any} */ seat) => `${seat.account}\n${seat.ci ?? ''}`;

/** A time on a thread's clock as the wall clock has it, and back: one not set stays not set. */
const clocks = (/** @type {number} */ wallMs, /** @type {number} */ nowMs) => ({
  wall: (/** @type {number} */ t) => (Number.isFinite(t) ? t - nowMs + wallMs : null),
  here: (/** @type {number|null|undefined} */ t) => (Number.isFinite(t) ? /** @type {number} */ (t) - wallMs + nowMs : -Infinity),
});

/**
 * What a foe's spell or the character's own left that goes with it: not a ward, buff or concealment (seatMagic.js
 * park took them), nor what its record or a worn piece holds, which the next room reads again.
 */
export const lingers = (/** @type {any} */ a) => !!a && !a.saved && !a.held && !a.ended && (a.permanent ? DRAINS.includes(a.kind) : a.roundsRemaining > 0);

/** An entry as plain data for another thread. Its caster is a foe of the room it was cast in, so it goes without one. */
function plainEntry(/** @type {any} */ a, /** @type {number} */ wallMs) {
  try {
    return { ...JSON.parse(JSON.stringify({ ...a, caster: null })), at: wallMs };
  } catch {
    return null;
  }
}

/** What a count stands under: its maximum, and the online layer's share of its health and of its magicka. */
const standsUnder = (/** @type {any} */ seat, /** @type {any} */ L) => ({ max: L.max, lh: seat.sheet?.renownHp ?? 0, lm: seat.sheet?.renownMp ?? 0 });

/**
 * The seat leaves `foes`' room: its count goes into its character's carries. A count at 0 that waits for its page's
 * word dies here: the word cannot come on a closed socket, and the next room counts the death it carries, never a
 * second one. Answers whether the count went.
 * @param {any} foes the room's RoomFoes @param {any} seat @param {number} wallMs @param {number} nowMs
 */
export function parkVitals(foes, seat, wallMs, nowMs) {
  const carry = seat?.events?.carry;
  const vitals = foes?.vitals;
  const L = seat?.vitals;
  if (!carry || !vitals || !L || vitals.ledgers.get(L.key) !== L || L.seat !== seat) return false;
  // a newer seat of the character took the carries already: what this one leaves is older than what that one counts
  if (carry.tally && carry.tally.seat !== seat) return false;
  const { wall } = clocks(wallMs, nowMs);
  if (vitals.pending.has(L)) vitals._die(L, nowMs, 'its page left before its word', false);
  const pool = (/** @type {any} */ P) => ({ v: P.v, max: P.max, heard: P.heard, credit: P.credit, creditAt: wall(P.creditAt) });
  carry.vit = { at: wallMs, room: seat.roomKey, hp: L.hp, dead: L.dead === true, died: wall(L.diedMs), fell: L.dead && L.fellAt ? [...L.fellAt] : null, credit: L.credit, creditAt: wall(L.creditAt), m: pool(L.m), f: pool(L.f) };
  // the maximum the count stood under, and the online layer's share of it, for the next room's layer (goOn)
  Object.assign(carry.vit, standsUnder(seat, L));
  const G = L.g;
  const g = { saved: /** @type {Record<string, number|null>} */ ({}), ...Object.fromEntries(GUARD_TIMES.map((k) => [k, wall(G[k])])), ...Object.fromEntries(GUARD_VALUES.map((k) => [k, G[k]])) };
  for (const [k, t] of Object.entries(G.saved ?? {})) g.saved[k] = wall(/** @type {number} */ (t));
  /** @type {Record<string, { chance: number, until: number|null }>} */
  const sp = {};
  const s = foes.spells?.seats?.get?.(keyOf(seat));
  for (const k of SPELL_TIMERS) if (s?.[k] && s[k].until > nowMs) sp[k] = { chance: s[k].chance, until: wall(s[k].until) };
  carry.timed = { at: wallMs, regenTo: L.regenTo > nowMs ? wall(L.regenTo) : null, regenPerS: L.regenPerS, g, sp, recovery: vitals.recovery.parked(L, wall), gems: packGemState(seat.sheet, wallMs) };
  const t = foes.spells?.magic?.targetOf?.(seat);
  carry.holds = null;
  if (t) {
    carry.holds = t.activeEffects.filter(lingers).slice(0, HOLDS_CARRIED).map((/** @type {any} */ a) => plainEntry(a, wallMs)).filter(Boolean);
    t.activeEffects = t.activeEffects.filter((/** @type {any} */ a) => !lingers(a));
  }
  return true;
}

/**
 * What the game's own regeneration gives the count over `away` ms between rooms. Daggerfall heals by rest alone
 * (DFU DaggerfallRestWindow.TickRest, FormulaHelper.CalculateHealthRecoveryRate), and a rest is judged at the next
 * report (seatVitals.js _rested). What runs without one: the sky's regeneration a round (firmamentPowers.js), the
 * rounds of a Regenerate the server credited, and a career's Regenerate Health that holds everywhere, its rounds run
 * from the count's `health` (passiveSpecials.js regenerateOverRounds). One by light, darkness or water, and Rapid
 * Healing, are left to the credit (careerHeal.js). A trade-off may stop the natural ones or lessen each (seatVitals.js
 * landing).
 */
export function regenAway(/** @type {any} */ vitals, /** @type {any} */ L, /** @type {any} */ seat, /** @type {any} */ timed, /** @type {number} */ away, /** @type {number} */ wallMs, /** @type {number} */ health) {
  if (!(away > 0)) return 0;
  const sky = vitals._book(L, seat).sky?.regen ?? 0;
  let n = (away * L.max * sky) / 1000 / ROUND_MS;
  if (timed?.regenTo != null) n += (Math.max(0, Math.min(wallMs, timed.regenTo) - timed.at) / 1000) * (timed.regenPerS || 0);
  if (seat.sheet?.career?.regeneration === REGENERATION_FLAGS.general && regeneratesHealth(seat.sheet)) {
    n += regenerateOverRounds(L.max, health, Math.floor(away / (REGENERATE_PER_ROUNDS * ROUND_MS)));
  }
  return n;
}

/** The carried count goes on, `away` ms after it left. A dead one is the same death, as a room's own memory has it. */
function goOn(/** @type {any} */ vitals, /** @type {any} */ seat, /** @type {any} */ L, /** @type {any} */ v, /** @type {any} */ timed, /** @type {number} */ away, /** @type {number} */ wallMs, /** @type {number} */ nowMs) {
  const { here } = clocks(wallMs, nowMs);
  vitals.pending.delete(L);
  L.lethal = 0;
  if (v.dead) {
    L.dead = true;
    L.hp = 0;
    // its first report says whether its page still lies dead (seatVitals.js report): the rise a rejoin has
    L.rejoined = true;
    L.diedMs = here(v.died);
    L.raisedMs = -Infinity;
    L.fellAt = v.room === seat.roomKey ? v.fell : null;
  } else {
    L.dead = false;
    L.rejoined = false;
    L.hp = Math.min(L.max, v.hp + vitals.landing(L, regenAway(vitals, L, seat, timed, away, wallMs, v.hp)));
  }
  L.joinCap = L.max;
  // the credit lapses and refills over the time between as the room's own does over its seconds (seatVitals.js _accrue)
  const bank = L.max * (vitals.bankShare ?? VIT_PVE.bank);
  let credit = Number(v.credit) || 0;
  if (wallMs - (v.creditAt ?? -Infinity) > PVP_VITALS.creditMs) credit = Math.min(credit, bank);
  if (credit < bank) credit = Math.min(bank, credit + (away / 1000) * ((VIT_PVE.hpRegen * L.max) / VITAL_WHOLE));
  L.credit = credit;
  L.creditAt = here(v.creditAt);
  L.at = nowMs;
  // A page that joined its own room again stood where it was, and may have rested: its next report is judged by a
  // rest from the moment it left (seatVitals.js _rested). One that came through a door or over an edge was on its way.
  L.restAt = v.room === seat.roomKey ? nowMs - away : nowMs;
  for (const which of /** @type {const} */ (['m', 'f'])) {
    const c = v[which];
    if (!c) continue;
    Object.assign(L[which], { v: c.v, max: c.max, heard: c.heard === true, credit: c.credit, creditAt: here(c.creditAt), at: nowMs - away, pre: 0, preAt: -Infinity });
    // the record's round gifts run through the time between, as its page's rounds do (poolCount.js)
    L[which].round = vitals._poolBook(L, seat).round[which];
    vitals._poolAccrue(L[which], which, nowMs);
  }
  layerMoved(seat, L, v);
  if (!L.dead && L.hp <= 0) vitals._lethal(L, nowMs);
}

/** The timed state the character carried: a Regenerate's rounds, the guards' times and pools, the reflections, the gems' turns. */
function timedArrive(/** @type {any} */ vitals, /** @type {any} */ seat, /** @type {any} */ L, /** @type {any} */ timed, /** @type {number} */ wallMs, /** @type {number} */ nowMs) {
  if (!timed) return;
  const { here } = clocks(wallMs, nowMs);
  if (timed.regenTo != null && timed.regenTo > wallMs) {
    L.regenTo = here(timed.regenTo);
    L.regenPerS = timed.regenPerS;
  }
  vitals.recovery.carried(L, timed.recovery ?? [], here);
  unpackGemState(seat.sheet, timed.gems, wallMs);
  const g = timed.g ?? {};
  for (const k of GUARD_TIMES) L.g[k] = here(g[k]);
  for (const k of GUARD_VALUES) if (g[k] !== undefined) L.g[k] = g[k];
  L.g.saved = Object.fromEntries(Object.entries(g.saved ?? {}).map(([k, t]) => [k, here(/** @type {number} */ (t))]));
  const spells = vitals.room.spells;
  if (!spells?._seat || !timed.sp) return;
  const s = spells._seat(seat, nowMs);
  for (const k of SPELL_TIMERS) {
    const r = timed.sp[k];
    if (r && r.until > wallMs && here(r.until) > s[k].until) s[k] = { chance: r.chance, until: here(r.until) };
  }
}

/** What a foe's spell left on the character stands on its target here, less the rounds the way took. */
function holdsArrive(/** @type {any} */ vitals, /** @type {any} */ seat, /** @type {any[]} */ holds, /** @type {number} */ wallMs, /** @type {number} */ nowMs) {
  const magic = vitals.room.spells?.magic;
  if (!magic || !holds.length) return 0;
  const M = magic.of(seat, nowMs);
  let n = 0;
  for (const { at, ...a } of holds) {
    const rounds = a.permanent ? a.roundsRemaining : a.roundsRemaining - Math.floor(Math.max(0, wallMs - at) / magic.roundMs);
    if (!a.permanent && !(rounds > 0)) continue;
    M.target.activeEffects.push({ ...a, roundsRemaining: rounds });
    n++;
  }
  if (!n) return 0;
  // a hold that came with the seat holds from its welcome, with the grace a new hold gives a page on its way to hear it
  if (magic.paralysed(seat)) M.heldAt = nowMs;
  magic._wake(nowMs);
  return n;
}

/**
 * The seat sits in a room that counts none of it: the room runs no foes, or the seat sends no health. There its page
 * is its own, a heal or a rest the server never sees, so the count it carried is let go and the next room counts
 * the character as one the server holds no count of.
 */
export function letVitalsGo(/** @type {any} */ seat) {
  const carry = seat?.events?.carry;
  if (carry) carry.vit = carry.timed = carry.holds = null;
}

/**
 * The online layer moved since the count stood under `v` (a Renown level, the sky's stars, the level's floor): its page
 * kept each count's fraction of its maximum (renownLayer.js setRenownLayer), so the count does too. It only ever rises
 * by it, never past the new maximum, so no page that kept its count is cut.
 */
function layerMoved(/** @type {any} */ seat, /** @type {any} */ L, /** @type {any} */ v) {
  const sheet = seat.sheet;
  if (!sheet || seat.sheetFrom !== 'record') return;
  if (!L.dead && v.max > 0 && (sheet.renownHp ?? 0) !== (v.lh ?? 0)) L.hp = Math.min(L.max, Math.max(L.hp, keepFraction(L.hp, v.max, L.max)));
  const most = poolMaxOf(seat, 'm');
  const P = L.m;
  if (P.heard && most && P.max > 0 && (sheet.renownMp ?? 0) !== (v.lm ?? 0)) poolUnder(P, most);
}

/**
 * The seat stands on `sheet`, a new one or its own with what its layer reads moved (its Renown, its sky), and wears the
 * online layer on it again. The count of its room follows: the record's books are read again, since they read the
 * Renown and the sky, and health and magicka keep their fraction of the maximum.
 * @param {any} seat @param {any} vitals the room's RoomVitals, or null where none counts the seat @param {any} [sheet]
 */
export function wearLayerAgain(seat, vitals, sheet = seat.sheet) {
  const L = vitals && !seat.unserved ? vitals.ledger(seat) : null;
  const under = L ? standsUnder(seat, L) : null;
  memoryCarried(seat.sheet, sheet);
  seat.sheet = sheet;
  wearLayer(seat);
  if (!L) return;
  // a new sheet wears no buff yet: the seat's magic lays its own on before the maxima are read, as at a report
  vitals.room.spells?.magic?.of(seat, vitals.room.nowMs);
  L.book = L.pbook = null;
  L.max = vitals._max(L, seat);
  L.cap = Math.max(L.cap ?? L.max, L.max);
  layerMoved(seat, L, under);
}

/** The count rested in full, as a cautious journey's arrival and a first room count it, its bank at the room's share. */
function restedFull(/** @type {any} */ L, share = VIT_PVE.bank) {
  if (L.dead) return;
  L.hp = L.joinCap = L.max;
  L.credit = Math.max(L.credit, L.max * share);
  for (const P of [L.m, L.f]) if (P.heard) [P.v, P.credit] = [P.max, Math.max(P.credit, P.max * share)];
}

/**
 * A room's join of `seat` (seatVitals.js join): its count `L` takes what its character carried, once. Answers whether
 * it did: a seat with no carries, or one whose character left no count, is counted by the room as it always was.
 */
export function takeVitals(/** @type {any} */ vitals, /** @type {any} */ seat, /** @type {any} */ L, /** @type {number} */ nowMs) {
  const carry = seat?.events?.carry;
  if (!carry) return false;
  // A journey (journeyCarry.js) ends in the open world. Its minutes pass on the character's own clock, a magic round
  // each, as the page's tick walks them on arrival: what lingers and the timed guards run those rounds out, and the
  // way's regeneration is the trip's. A cautious traveller arrives rested in full, as its page heals it (DFU
  // DaggerfallTravelPopUp, the cautious journey's nights at inns).
  const trip = carry.trip && String(seat.roomKey ?? '').startsWith('world:') ? carry.trip : null;
  if (trip) carry.trip = null;
  const wallMs = (vitals.room.wallMs?.() ?? Date.now()) + (Number(trip?.min) || 0) * ROUND_MS;
  const [v, timed, holds] = [carry.vit ?? null, carry.timed ?? null, Array.isArray(carry.holds) ? carry.holds : []];
  carry.vit = carry.timed = carry.holds = null;
  holdsArrive(vitals, seat, holds, wallMs, nowMs);
  timedArrive(vitals, seat, L, timed, wallMs, nowMs);
  if (!v || !Number.isFinite(v.at)) {
    if (trip?.cautious) restedFull(L, vitals.bankShare);
    return false;
  }
  goOn(vitals, seat, L, v, timed, Math.max(0, wallMs - v.at), wallMs, nowMs);
  if (trip?.cautious) restedFull(L, vitals.bankShare);
  return true;
}
