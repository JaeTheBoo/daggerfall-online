// Each seat's health, magicka and fatigue in a dungeon the server runs. The server rolls a foe's blows and shafts at a
// seat, so it counts what they take, and it tells the seat's client when the client's health rose past what the server
// can account for. The client lands each blow through its own door, and its report claims what the door kept off: the
// server allows each claim as far as the record's powers reach (seatGuards.js). A loss the client reports is taken as
// it is. A rise is paid from credit the server can see: the claims it allowed, its own heals, a heal spell the seat
// cast, a declared potion, a rest with no foe near, and a small regen bank (net/wild/pvpVitals.js, with the dungeon's
// own table). Under GS_VITALS=enforce a rise past it is cut, and a count at 0 is a death the client is told of. Under
// measure the server counts and logs. Magicka and fatigue are counted the same way and only logged.
import { VITAL_WHOLE, PVP_VITALS, DECLARE, healthCapAt, potionHealAt } from '../../src/net/wild/pvpVitals.js';
import { foeDamageScaled } from '../../src/combat/formulas.js';
import { enemyDisplayName } from '../../src/characters/enemy/enemyBasics.js';
import { GS_DOOR_STEP, GS_GAIN_MAX } from '../../src/net/gsWire.js';
import { healthRecoveryRate, fatigueRecoveryRate, spellPointRecoveryRate, hasSpecialAbility, SPECIAL_ABILITY, NO_REGEN_REST_SHARE } from '../../src/systems/rest/rest.js';
import { REST_WAIT_PER_HOUR } from '../../src/systems/rest/restSession.js';
import { RESTING_DISTANCE } from '../../src/systems/encounters.js';
import { inPitRing } from '../../src/world/arena/arenaUndercroft.js';
import { respawnHealth } from '../../src/systems/deathRespawn.js';
import { isHealHealth, isRegenerate, isHealFatigue, isShieldEffect, rollDuration } from '../../src/systems/effects.js';
import { elementalShieldElement, ELEMENTAL_SHIELD_MAX } from '../../src/systems/spell/potionEffects.js';
import { isHealSpellPoints } from '../../src/systems/effects.js';
import { rollMagnitude } from '../../src/systems/spellcast.js';
import { FATIGUE_MULTIPLIER } from '../../src/systems/statMods.js';
import { castSchool } from '../../src/systems/spellcost.js';
import { schoolMult } from '../../src/systems/spell/spellPower.js';
import { isPotion } from '../../src/systems/item/itemKinds.js';
import { CLASSIC_MINUTES_PER_SECOND } from '../../src/systems/worldTick.js';
import { ALLY_RANGE_REACH } from '../../src/systems/allyCast.js';
import { take } from './bucket.js';
import { guardBookOf, guardState, struck, allow, shieldRaised, wardRaised, foesNear } from './seatGuards.js';
import { shieldRuleFor } from '../../src/systems/spell/shieldRule.js';
import { castHelpOf, helpedHeal, helpedRounds, potionHelpOf } from '../../src/systems/spell/spellHelp.js';
import { tellDeath, tellRaised, tallyUse } from './seatEvents.js';
import { SKILLS } from '../../src/systems/skills.js';
import { sharedClassicMinutes } from '../../src/net/wire.js';
import { isNight } from '../../src/world/worldClock.js';
import { isPrivateersHold } from '../../src/systems/startDungeon.js';
import { PRIVATEERS_HOLD_MAP_ID } from '../../src/world/dungeon/dungeonTextures.js';
import { takeVitals } from './vitalsCarry.js';
import { poolBookOf, roundGift, shareOf, crossHeal, poolMaxOf, itemUsesHeld, itemGift, ROUND_S } from './poolCount.js';
import { poolRooms, exertion, stepDue } from './poolDue.js';
import { WEAR_REREAD_MS, WEAR_WAIT_MS } from './seatWear.js';
import { ARTIFACTS, hasArtifactSubtype, isWearingArtifact } from '../../src/systems/artifactEffects.js';
import { itemEnchantments, ENCHANTMENT_TYPES } from '../../src/systems/enchantments.js';
import { placeGift } from './placeUses.js';
import { careerHeal } from './careerHeal.js';
import { CAST_PREPAID_MS } from './castPayment.js';
import { notePast, takeGifts } from './judgedGifts.js';
import { tell, measureOn } from './measure.js';
import { noteSeatStruck, noteGuarded, noteSeatDied, noteSeatRose, noteHealthRegained, noteHealed, noteUsed, noteItemUsed, noteSpent, notePageHarms } from './balanceLog.js';
import { SeatMending } from './seatMending.js';
import { SeatDues } from './seatDues.js';
import { SeatRecovery } from './seatRecovery.js';
import { gemGuarded, gemsDrank, gemsHealed, gemsKept, gemsPageHurt, gemsPastFull } from './seatGems.js';
import { lifeStealMost } from '../../src/systems/lifeSteal.js';
import { leechOf } from '../../src/systems/loot/lootPowers.js';
import { hasTradeoff, tradeoffLeech } from '../../src/systems/loot/tradeoffs.js';

/** GS_VITALS: `measure` counts and logs, `enforce` cuts, calls deaths and seats a client that reports nothing without foes;
 *  `all` is enforce, and cuts magicka and fatigue too. */
export const VITALS_MODES = Object.freeze(['measure', 'enforce', 'all']);
/** How long a room keeps a character's count once its seat left. A client that joins again inside it goes on from it. */
export const VITALS_MEMORY_MS = 30_000;
/** The most characters' counts a room keeps; past it the least lately heard goes first. */
export const VITALS_MEMORY_MOST = 256;
/** The changes a count keeps for a report that has not seen them yet, and the blows it keeps for their claims. */
export const VIT_LOG_KEPT = 64;
/** How long a count at 0 waits for a report that saw the blow that took it there. */
export const VIT_ACK_MS = 3000;
/** The least time after a death before the dead count's client may rise where it fell: the page's own death takes as long. */
export const VIT_RISE_MS = 3000;
/** A Resurrect raises a count that fell within this of its caster: the spell's reach, and room for where the body lies. */
export const VIT_RAISE_M = 10;
/** A raised count's rise names the Resurrect for this long after it was cast. */
export const VIT_RAISE_MS = 15_000;
/** The starting dungeon by its map's id, where a death's respawn is in the dungeon itself. A room's foes are
 *  keyed by their location, never by the room's own name, so the place is read off the room's level. It is the
 *  page's own rule online (systems/startDungeon.js isPrivateersHold): a start cell a player's settings move is
 *  the offline start's alone, so the two never disagree about where a rise in place stands. */
export const START_MAP_ID = PRIVATEERS_HOLD_MAP_ID;
/** GS_RISE: `log` lets every rise stand and says its reason; `refuse` keeps a count dead whose rise has none (_unheard). */
export const RISE_MODES = Object.freeze(['log', 'refuse']);
/** GS_VIT_BANK: `on` keeps a quarter of each count's most as a credit that pays any rise and refills at a steady rate;
 *  `off` keeps none, so the credit holds only what a cause the server knows gave, and a round's heal never more than
 *  the count lacks, as its page's rounds stop at full. */
export const BANK_MODES = Object.freeze(['on', 'off']);
/** The reason of a rise nothing the server knows explains (riseWord). */
export const RISE_UNHEARD = 'no Resurrect heard';
/** How long such a rise waits before its seat is called dead again: a Resurrect's cast comes on another socket. */
export const VIT_UNRISEN_MS = 1000;
/** How far back a death's line looks for the blows that came before it, in milliseconds. */
export const VIT_FELL_LOOK_MS = 10_000;

/** A foe as a log line names it: its kind, and the marks it wears. */
export function foeWord(/** @type {any} */ f) {
  if (!f) return 'no foe';
  const e = f.entity ?? {};
  const marks = [e.eliteFoe === true ? 'elite' : null, e.champion != null ? 'champion' : null, f.led === true ? 'held' : null].filter(Boolean);
  return `${enemyDisplayName(f.t) ?? `foe ${f.t}`}${marks.length ? ` (${marks.join(', ')})` : ''}`;
}

/**
 * How the server's copy of a body stood as a death with no blow came, for the death's line: falling and how far
 * down so far, swimming, levitating or riding, and its height. Nothing with no body. @param {any} motor
 */
export function bodyWord(motor) {
  if (!motor?.pos) return '';
  const drop = motor.falling ? Math.max(0, (Number(motor.fallStart) || 0) - motor.pos[1]) : 0;
  const how = [motor.falling ? `falling, ${drop.toFixed(1)} m down so far` : 'not falling', motor.swimming ? 'swimming' : null, motor.levitating ? 'levitating' : null, motor.riding ? 'riding' : null];
  return `; its body ${how.filter(Boolean).join(', ')}, at height ${Math.round(motor.pos[1])}`;
}
/**
 * What a death's line says after the seat's name: why it is a death, what the server's count held as it came, and
 * the blows the server rolled at the seat in the VIT_FELL_LOOK_MS before, with the last one's foe and what it took.
 * A death with no such blow was the page's own: a foe the server does not hold, a fall, a poison.
 * @param {any} L the seat's count @param {number} count what it held before the death @param {number} nowMs @param {string} why
 * @param {any} [motor] the server's copy of the seat's body, which a death with no blow is said with (bodyWord)
 */
export function fellWord(L, count, nowMs, why, motor = null) {
  const blows = L.blows.filter((/** @type {any} */ b) => nowMs - b.at <= VIT_FELL_LOOK_MS);
  const head = `fell (${why}): the count at ${Math.round(count)} of ${Math.round(L.max)}`;
  if (!blows.length) return `${head}; no blow on it in ${VIT_FELL_LOOK_MS / 1000} s${bodyWord(motor)}`;
  const took = blows.reduce((/** @type {number} */ n, /** @type {any} */ b) => n + b.d, 0);
  const last = blows.at(-1);
  return `${head}; ${blows.length} ${blows.length === 1 ? 'blow' : 'blows'} in ${VIT_FELL_LOOK_MS / 1000} s took ${Math.round(took)}; the last a ${last.kind} for ${Math.round(last.d)}`;
}
/**
 * A death told to the staff's measure: what the count held, and the last blow on it. One the server's count called
 * is told as a `vitals` event too.
 * @param {any} L @param {number} count @param {number} nowMs @param {string} why @param {boolean} told
 */
function fellTold(L, count, nowMs, why, told) {
  if (!measureOn()) return;
  const last = L.blows.filter((/** @type {any} */ b) => nowMs - b.at <= VIT_FELL_LOOK_MS).at(-1);
  const d = { hp: count, max: L.max, why, ...(last ? { foe: last.kind, dmg: last.d } : {}) };
  tell('death', told ? 'page' : 'server', L.seat, d);
  if (!told) tell('vitals', 'death', L.seat, d);
}
/** How long the fatigue a replayed step owes waits for the page's own fall to pay it, and a fall waits for a due. */
export const VIT_DUE_MS = 10_000;
/** The least cut a client is sent: smaller ones gather until they reach it, so the health bar does not flicker. */
export const VIT_CUT_MIN = 2;
/** What a count keeps of a credit that lapses, and past full health, in points: a page keeps the part of a point that its
 *  heals leave over, and the next one adds it (playerHeal.js). */
const HEAL_CARRY = 1;
/** Reports a seat may send a second, and the most it may bank. The client sends one every GS_VIT_REPORT_MS at most. */
export const VIT_REPORT_HZ = 8;
export const VIT_REPORT_BANK = 8;
/** Whether a piece heals its wielder the damage its strike deals (enchantments.js VampiricEffect, WhenStrikes). */
const vampiric = (/** @type {any} */ it) => !!itemEnchantments(it)?.some((e) => e.type === ENCHANTMENT_TYPES.VampiricEffect && e.param === 1);

/**
 * The dungeon's table, beside PvP's: unseen regen in parts of the whole a second, for health (PvP's), magicka and
 * fatigue; the bank that regen fills, a share of the maximum; how far a client's shown maximum may pass the server's;
 * and the slack on a rest's rate (a skill raised since the save). A leech's and a kill's heal are the record's own.
 */
export const VIT_PVE = Object.freeze({ hpRegen: PVP_VITALS.hpRegen, mpRegen: PVP_VITALS.mpRegen, fpRegen: PVP_VITALS.mpRegen, bank: 0.25, maxSlack: 1.5, restSlack: 1.5 });
/** The health a level the token signs past the record adds: the best body's (healthCapAt's level-45 body). */
export const VIT_HEALTH_PER_LEVEL = 35;
/** How far a party mate an ally heal reaches may stand, on the server's bodies: the crosshair's reach, and a walk's lag. */
export const VIT_ALLY_M = ALLY_RANGE_REACH + 4;
/** A magic round, as the client's clock runs it. */
const ROUND_MS = 1000 / CLASSIC_MINUTES_PER_SECOND;
/** A roll at the top of every range: a heal's most. */
const TOP = () => 1 - 1e-9;
/** The roll in the middle: what a heal gives as a rule, for what a gem makes of it. */
const MIDDLE = () => 0.5;

/** The key a seat's count is kept by: its account and its record's character, or the seat alone. */
const vitalsKeyOf = (seat) => (seat.account == null ? seat : `${seat.account}\n${seat.ci ?? ''}`);

/** A pool of magicka or fatigue, counted and never acted on. */
const pool = () => ({ v: 0, max: 0, heard: false, credit: 0, creditAt: -Infinity, at: 0, past: 0, pastN: 0, short: 0, castN: /** @type {number | null} */ (null), pre: 0, preAt: -Infinity });

/**
 * Pool `P` (magicka or fatigue: a seat's, or the bridge's to a big boss's room, bossBlows.js) carried to `nowMs`:
 * unseen regen at `rate` into its credit up to `bankShare` of its most, a credit unclaimed for PVP_VITALS.creditMs
 * lapsing to that, and the record's own round gifts (`P.round`, poolCount.js), never past what the pool lacks, as its
 * page's rounds stop at full.
 * @param {any} P @param {number} rate @param {number} bankShare @param {number} nowMs
 */
export function poolAccrued(P, rate, bankShare, nowMs) {
  const s = Math.max(0, nowMs - P.at) / 1000;
  P.at = Math.max(P.at, nowMs);
  const bank = P.max * bankShare;
  if (nowMs - P.creditAt > PVP_VITALS.creditMs) P.credit = Math.min(P.credit, bank);
  if (P.credit < bank) P.credit = Math.min(bank, P.credit + (s * rate * P.max) / VITAL_WHOLE);
  const gift = roundGift(P.round, P.v, P.max, s);
  if (gift > 0) P.credit = Math.min(P.credit + gift, Math.max(P.credit, P.max - P.v));
}

/** Cost `n` taken off pool `P`: what the count itself does not hold out of its credit, so one rise is not paid twice.
 *  @param {any} P @param {number} n */
export function poolTaken(P, n) {
  P.credit = Math.max(0, P.credit - Math.max(0, n - P.v));
  P.v = Math.max(0, P.v - n);
}

/** The potions a sheet carries, every stack counted. */
function potionsOf(sheet) {
  let n = 0;
  for (const it of sheet?.items ?? []) if (isPotion(it)) n += Number.isInteger(it.stackCount) && it.stackCount > 0 ? it.stackCount : 1;
  return n;
}

export class RoomVitals {
  /** @param {any} room the RoomFoes whose seats these are. @param {{ mode?: string, rise?: string, bank?: string }} [opts] GS_VITALS (measure or enforce), GS_RISE (log or refuse) and GS_VIT_BANK (on or off) */
  constructor(room, { mode = VITALS_MODES[0], rise = RISE_MODES[0], bank = BANK_MODES[0] } = {}) {
    this.room = room;
    /** The share of a count's most its bank holds, and whether a round's heal is held to what the count lacks. */
    this.bankShare = bank === 'off' ? 0 : VIT_PVE.bank;
    this.lacking = bank === 'off';
    this.enforce = mode === 'enforce';
    /** Whether a rise with no reason is refused: only where the count's deaths are the server's to call. */
    this.refuseRise = this.enforce && rise === 'refuse';
    /** Whether the server's count of magicka and fatigue is the pools' own, as its count of health is under enforce. */
    this.cutPools = mode === 'all';
    if (this.cutPools) [this.enforce, this.refuseRise] = [true, rise === 'refuse'];
    /** Per character (vitalsKeyOf), the least lately heard first. */
    this.ledgers = new Map();
    /** The counts at 0 that wait for their client's word. Only they are stepped. */
    this.pending = new Set();
    /** The counts with item uses that wait for their record read again (_usedWaits), run each tick. */
    this.waiting = new Set();
    /** Titan's Mending, run on the counts by the server alone. */
    this.mending = new SeatMending();
    /** What Recovery gives back of the blows the seats took. */
    this.recovery = new SeatRecovery();
    /** The health the seats owe by their own trade-offs. */
    this.dues = new SeatDues();
  }

  /** Whether the room holds a seat out of the fight: dead under enforce, or seated without a count. */
  out(seat) {
    return seat.unserved === true || (this.enforce && seat.vitals?.dead === true);
  }

  /**
   * A staff member's word (gsWire.js readGsStaff). `heal`: its page filled its health, magicka and fatigue, so the
   * count is full and its next rise is paid whole. `god`: no blow comes off the count until it is said off, as its
   * page withholds every blow. Only a seat whose token names it staff is heard: any other's word is logged once,
   * but `god` said off, which claims nothing.
   */
  staffWord(seat, word, nowMs = this.room.nowMs) {
    const L = this.ledger(seat, nowMs);
    if (!seat.staff) {
      // a page that is not staff may say god off at each token it is issued
      if ((word.k !== 'god' || word.on) && L.staffNo++ === 0) this.room.log(`vitals: ${seat.name ?? '?'} in ${this.room.key} said a staff word (${word.k}) with no staff glyph on its token`);
      return false;
    }
    if (word.k === 'god') {
      L.god = word.on;
      return true;
    }
    if (L.dead) return false;
    L.max = this._max(L, seat);
    L.hp = L.max;
    L.owed = 0;
    L.credit = L.max * PVP_VITALS.creditMax;
    L.creditAt = nowMs;
    if (L.lethal) this.pending.delete(L);
    L.lethal = 0;
    for (const P of [L.m, L.f]) if (P.heard) [P.v, P.credit] = [P.max, P.max];
    for (const P of [L.m, L.f]) P.owed = 0;
    return true;
  }

  /** Whether the room refuses the seat's `kind` of frame now. A refusal is counted for its leave line. */
  refuses(seat, kind) {
    if (!this.out(seat)) return false;
    const L = seat.vitals;
    if (L) {
      L.refused[kind] = (L.refused[kind] ?? 0) + 1;
      if (L.refusedN++ === 0) this.room.log(`vitals: ${seat.name ?? '?'} in ${this.room.key} sent a ${kind} while out of the fight`);
    }
    return true;
  }

  /**
   * A seat welcomed into the room. A hello that says it reports its health (`vt`) is counted. Under enforce one
   * that does not is seated without the foes, and its client plays its own copy of the dungeon. A count the room
   * remembers goes on, with what a rest would have given in the time the character was away. A dead one stays dead
   * until its first report: one that stands comes back at half its maximum, as the client's respawn does, and one
   * that still lies dead is the same death, counted once (report). Answers whether the seat gets the foes.
   * @param {any} seat @param {{ vt?: boolean, signed?: number }} hello @param {number} nowMs
   */
  join(seat, { vt = true, signed = 1 } = {}, nowMs = this.room.nowMs) {
    if (this.enforce && !vt) {
      seat.unserved = true;
      this.room.log(`vitals: ${seat.name ?? '?'} in ${this.room.key} sends no health, so it is seated without the foes`);
      return false;
    }
    const before = this.ledgers.get(vitalsKeyOf(seat));
    const L = this.ledger(seat, nowMs);
    const known = L === before;
    L.seat = seat;
    L.signed = signed;
    L.vt = vt;
    L.joinW = L.word;
    L.n = 0;
    // a new seat's page has applied no cast's word yet: its reports name none, and settle its magicka from the first
    L.m.castN = null;
    // nor has it said it rose: what an older seat said of a rise is not this one's to answer for (stayed)
    L.unrisenAt = null;
    L.max = L.cap = this._max(L, seat);
    // a page that joins again was loaded again, and owes nothing it held in memory
    this.dues.drop(L);
    if (!known) {
      L.hp = L.joinCap = L.max;
      L.credit = L.max * this.bankShare;
    } else if (L.dead) {
      // it may still lie dead on its page: its first report says, and until then it is the same death
      L.rejoined = true;
    } else this._restFor(L, seat, nowMs - L.heardMs, nowMs);
    // the count its character carried from the room it left goes on here, whatever this room remembered (vitalsCarry.js)
    takeVitals(this, seat, L, nowMs);
    // and the sessions it was judged with no seat to hear them, once (judgedGifts.js)
    takeGifts(this, seat, L, nowMs);
    // its body's steps owe their fatigue to this room's count, from nothing owed (exerted)
    poolRooms.set(seat, this);
    [L.f.dues, L.f.x, L.f.fell] = [[], exertion(), 0];
    L.heardMs = nowMs;
    return true;
  }

  /** The seat's count, kept by its character and made the first time it is touched, full. */
  ledger(seat, nowMs = this.room.nowMs) {
    if (seat.vitals && this.ledgers.get(seat.vitals.key) === seat.vitals && seat.vitals.seat === seat) return seat.vitals;
    const key = vitalsKeyOf(seat);
    let L = this.ledgers.get(key);
    if (L && L.seat !== seat && L.seat?.left === true && nowMs - L.heardMs > VITALS_MEMORY_MS) {
      this.ledgers.delete(key);
      this.pending.delete(L);
      L = undefined;
    }
    if (!L) {
      this._forget(nowMs);
      L = {
        key, seat, signed: seat.level ?? 1, vt: true, hp: 0, max: 0, cap: 0, joinCap: 0, dead: false, heard: false, word: 0, joinW: 0, log: [], owed: 0,
        credit: 0, creditAt: -Infinity, at: nowMs, regenTo: 0, regenPerS: 0, lethal: 0, lethalAt: 0, n: 0, bank: { n: VIT_REPORT_BANK, at: nowMs },
        restAt: nowMs, harmedAt: -Infinity, potions: null, drunk: 0, potionAt: -Infinity, m: pool(), f: pool(), blows: [], g: guardState(), book: null, bookOf: null,
        past: 0, pastN: 0, pastMost: 0, cut: 0, cuts: 0, deaths: 0, would: 0, rose: 0, stale: 0, maxPast: false, refused: {}, refusedN: 0, staffNo: 0, god: false, heardMs: nowMs,
        claimsPast: 0, claimsPastN: 0, savesDenied: 0, unrisenAt: null, toldAgain: false, unheard: 0, stayedN: 0,
      };
      L.max = L.cap = L.joinCap = L.hp = this._max(L, seat);
      L.credit = L.max * this.bankShare;
      this.ledgers.set(key, L);
    }
    seat.vitals = L;
    return L;
  }

  /** The characters not heard of for VITALS_MEMORY_MS whose seat left let go; past VITALS_MEMORY_MOST, the least lately heard. */
  _forget(nowMs) {
    for (const [key, L] of this.ledgers) {
      if ((L.seat && L.seat.left !== true) || nowMs - L.heardMs <= VITALS_MEMORY_MS) continue;
      this.ledgers.delete(key);
      this.pending.delete(L);
    }
    while (this.ledgers.size >= VITALS_MEMORY_MOST) {
      let least = null;
      for (const [key, L] of this.ledgers) if (!least || L.heardMs < least[1].heardMs) least = [key, L];
      this.ledgers.delete(least[0]);
      this.pending.delete(least[1]);
    }
  }

  /**
   * The most health the server allows the seat: its record's maximum (its level, Endurance and saved effects), and
   * the best body's health for each level the token signs past the record. A seat with no record: the most health
   * PvP allows at its signed level.
   */
  _max(L, seat) {
    const sheet = seat.sheet;
    const signed = Math.max(L.signed ?? 1, 1);
    if (seat.sheetFrom === 'record' && Number.isFinite(sheet?.maxHealth) && sheet.maxHealth > 0) {
      return sheet.maxHealth + VIT_HEALTH_PER_LEVEL * Math.max(0, signed - (sheet.level ?? signed));
    }
    return healthCapAt(Math.max(signed, sheet?.level ?? 1));
  }

  /** Unseen regen since the count last moved, into the bank; a paid credit not spent in PVP_VITALS.creditMs lapses to it. */
  _accrue(L, nowMs) {
    const from = L.at;
    const s = Math.max(0, nowMs - from) / 1000;
    L.at = Math.max(L.at, nowMs);
    const bank = L.max * this.bankShare;
    if (nowMs - L.creditAt > PVP_VITALS.creditMs) L.credit = Math.min(L.credit, Math.max(bank, HEAL_CARRY));
    if (L.credit < bank) L.credit = Math.min(bank, L.credit + (s * VIT_PVE.hpRegen * L.max) / VITAL_WHOLE);
    const rs = Math.max(0, Math.min(nowMs, L.regenTo) - from) / 1000;
    if (rs > 0) this._credit(L, this._lack(L, rs * L.regenPerS), nowMs);
    // the sky's regeneration, tenths of a per cent of the maximum a magic round, as the page's round heals it
    const sky = s > 0 && L.seat ? (this._book(L, L.seat).sky?.regen ?? 0) : 0;
    if (sky > 0) this._credit(L, this._lack(L, (s * L.max * sky) / ROUND_MS), nowMs);
    this._credit(L, this._lack(L, this.recovery.due(L, nowMs), HEAL_CARRY), nowMs);
    // the record's other round heals (poolCount.js) and its career's (careerHeal.js), never past what the count lacks,
    // as its page's rounds stop at full
    const rh = L.seat ? roundGift(this._poolBook(L, L.seat).round.h, L.hp, L.max, s) + careerHeal(L.seat.sheet, L.max, from, nowMs, L.harmedAt) : 0;
    if (rh > 0) L.credit = Math.min(L.credit + rh, Math.max(L.credit, L.max - L.hp));
  }

  /** A round's heal of `n`, held to what the count lacks past its credit where no bank is kept (BANK_MODES), and to
   *  `carry` points more. */
  _lack(L, n, carry = 0) {
    return this.lacking ? Math.min(n, Math.max(0, L.max + carry - L.hp - L.credit)) : n;
  }

  /** What of a heal of `n` lands on count `L`: a trade-off its seat wears may lessen each (tradeoffs.js). */
  landing(L, n) {
    return L.seat ? n * (this._book(L, L.seat).heal ?? 1) : n;
  }

  /** A heal of `n` credited, as much of it as lands. One that heals `whole` (a rest, the healers) is never lessened. */
  _credit(L, n, nowMs, whole = false) {
    if (!(n > 0)) return;
    L.credit = Math.min(L.max * PVP_VITALS.creditMax, L.credit + (whole ? n : this.landing(L, n)));
    L.creditAt = nowMs;
  }

  /** A heal the server can see, `n` health, credited to the seat's next rise. `cause` names it for the balance log. */
  heal(seat, n, nowMs = this.room.nowMs, cause = 'other') {
    this._landed(seat, this.landing(this.ledger(seat, nowMs), n), nowMs, cause);
  }

  /** `n` health of a heal that landed on the seat, credited to its next rise as it is. */
  _landed(seat, n, nowMs, cause) {
    if (!(n > 0)) return;
    const L = this.ledger(seat, nowMs);
    this._accrue(L, nowMs);
    const lacked = this._lacked(L, n);
    noteHealed(seat, cause, lacked);
    this._credit(L, n, nowMs, true);
    gemsPastFull(this.room, seat, n - lacked, nowMs);
  }

  /** What of a heal of `n` the count lacked: the health it can give back now, for the balance log. */
  _lacked(L, n) {
    return Math.min(n, Math.max(0, L.max - L.hp));
  }

  /** `n` health credited for `cause` (a rest, a collapse, the healers, a service), noted as far as the count lacked it. */
  _creditFor(L, seat, n, nowMs, cause) {
    if (n > 0) noteHealed(seat, cause, this._lacked(L, n));
    this._credit(L, n, nowMs, true);
  }

  /** What the seat's record can keep off a blow and heal (seatGuards.js), read again when its sheet or what it wears
   *  changes. */
  _book(L, seat) {
    const sheet = seat.sheet ?? null;
    const worn = seat.wear?.n ?? 0;
    if (!L.book || L.bookOf !== sheet || (L.bookWorn ?? 0) !== worn) {
      L.book = guardBookOf(sheet ?? {}, Number.isInteger(seat.renown) ? seat.renown : null);
      L.bookOf = sheet;
      L.bookWorn = worn;
    }
    return L.book;
  }

  /** What the seat's record gives its pools by its own powers (poolCount.js), read again when its sheet or what it wears
   *  changes. */
  _poolBook(L, seat) {
    const sheet = seat.sheet ?? null;
    const worn = seat.wear?.n ?? 0;
    if (!L.pbook || L.pbookOf !== sheet || (L.pbookWorn ?? 0) !== worn) {
      L.pbook = poolBookOf(sheet ?? {}, Number.isInteger(seat.renown) ? seat.renown : null);
      L.pbookOf = sheet;
      L.pbookWorn = worn;
    }
    return L.pbook;
  }

  /**
   * A foe's blow or shaft at the seat, `dmg` as the server rolled it before the client's scale of the foe. It comes off
   * the count at that scale, and the count keeps it for the claims the client's report makes of it. A foe's blow never
   * takes a full count to 0: it leaves 1, as the client's own rule does. Answers the word the `harm` frame carries, and
   * writes it on `frame`, with the seed a counted client's door rolls on (`ev`). A foe's spell the server landed
   * (`spell`, seatMagic.js) comes as it is: its landing scaled it.
   */
  harm(seat, f, dmg, nowMs = this.room.nowMs, frame = null, spell = false) {
    const attack = spell ? 'spell' : frame?.k === 'arrow' ? 'arrow' : 'melee';
    if (!(dmg > 0) || seat.unserved) {
      // a foe's blow that missed is one the balance log counts too
      if (!seat.unserved && !spell) noteSeatStruck(this.room, seat, f, { dmg: 0, raw: 0, counted: 0, attack, spell, countedBlow: null }, nowMs);
      return 0;
    }
    const L = this.ledger(seat, nowMs);
    // a staff member under /god: its page withholds the blow, so the count keeps it off too
    if (L.dead || L.god) return 0;
    this._accrue(L, nowMs);
    const raw = spell ? dmg : foeDamageScaled(f?.entity, dmg);
    const d = L.hp >= L.max && raw >= L.hp ? Math.max(0, L.hp - 1) : raw;
    const ev = Math.floor(Math.random() * 0x100000000);
    const blow = { w: 0, d, raw, foe: `${f?.enc ? 'e' : 'f'}${f?.i}`, at: nowMs, hp: L.hp, max: L.max, ev, claimed: false };
    blow.kind = spell ? `spell of a ${foeWord(f)}` : foeWord(f);
    // a spell's blow says so: the guards that answer a foe's blow alone are not allowed on it (seatGuards.js)
    blow.spell = spell === true;
    // a sworn Revenant of its record may take a share of it, under the Blood Oath
    blow.sworn = !!seat.sworn?.length;
    if (this._book(L, seat).loot.holdFast) blow.near = foesNear(this.room.spells?._live() ?? [], seat.shadow?.motor?.pos);
    L.hp -= d;
    // a path's heal as the blow takes the count under its line (arcanePowers.js pathHurt, martialPowers.js martialHurt)
    const cross = crossHeal(this._poolBook(L, seat).cross, blow.hp, L.hp, L.max);
    noteHealed(seat, 'path', this._lacked(L, cross));
    this._credit(L, cross, nowMs);
    L.harmedAt = nowMs;
    blow.w = this._word(L, -d);
    L.blows.push(blow);
    if (L.blows.length > VIT_LOG_KEPT) L.blows.shift();
    noteSeatStruck(this.room, seat, f, { dmg, raw, counted: d, attack, spell, countedBlow: blow }, nowMs);
    struck(L.g, this._book(L, seat), blow);
    if (L.hp <= 0) this._lethal(L, nowMs);
    if (frame) Object.assign(frame, { w: blow.w }, L.vt ? { ev } : {});
    return blow.w;
  }

  /** What the seat's gems leave of `points` that a round of what a foe's spell left on it takes. */
  roundLeft(seat, points, nowMs) {
    return gemGuarded(this.room, seat, null, points, 'spell', nowMs);
  }

  /** A change the client must hear of, kept for the reports that have not seen it. Answers its word. */
  _word(L, change) {
    L.word++;
    L.log.push(L.word, change);
    if (L.log.length > VIT_LOG_KEPT * 2) L.log.splice(0, 2);
    return L.word;
  }

  /** What the client has not seen of the count's changes, from word `w` on; null when the log no longer holds them. */
  _unseen(L, w) {
    let sum = 0;
    for (let k = L.log.length - 2; k >= 0 && L.log[k] > w; k -= 2) sum += L.log[k + 1];
    const oldest = L.log.length ? L.log[0] : L.word + 1;
    return w < oldest - 1 && w < L.word ? null : sum;
  }

  /** A count at 0 or under waits for its client's word. Under 0 it stays, so a guard the credit pays for is weighed against the whole blow. */
  _lethal(L, nowMs) {
    if (L.lethal) return;
    L.lethal = L.word;
    L.lethalAt = nowMs;
    this.pending.add(L);
  }

  /** One tick: each count at 0 whose client has not answered in VIT_ACK_MS is a death, then each round of Titan's
   *  Mending that fell due heals, and what a page owed and never paid is taken. Nothing else is stepped. */
  step(nowMs) {
    for (const L of this.pending) if (nowMs - L.lethalAt >= VIT_ACK_MS) this._die(L, nowMs, 'no word', false);
    for (const { ledger, heal, round } of this.mending.due(nowMs)) this._mended(ledger, heal, round, nowMs);
    for (const { ledger, points } of this.dues.overdue(nowMs)) this._unpaid(ledger, points);
  }

  /** Health the seat owed by a trade-off and its page never took: off its credit, then off the count and its page. */
  _unpaid(L, points) {
    if (!L.seat || L.seat.left === true || L.dead || L.god) return this.dues.drop(L);
    this._takeBack(L, L.seat, { h: points, m: 0, f: 0 });
  }

  /** A round of Titan's Mending due on count `L`: its heal credited and sent, while its seat stands in the room. */
  _mended(L, heal, round, nowMs) {
    const seat = L.seat;
    if (!seat || seat.left === true || L.dead || !(L.hp > 0)) return this.mending.drop(L);
    this.healSent(seat, heal, nowMs, 'mending', { mr: round });
  }

  /** The report's word `w` covers new blows: the server judges its own Titan's Mending on them (seatMending.js). */
  _mendingJudged(L, seat, w, nowMs) {
    const power = this._poolBook(L, seat).mend;
    if (power) this.mending.judge(L, power, w, nowMs);
  }

  /**
   * A death the server called. Under enforce the seat is out of the fight and its client is told, which dies by its
   * own death; one the client said itself needs no word. Without it the death is counted and logged.
   */
  _die(L, nowMs, why, told) {
    L.lethal = 0;
    this.pending.delete(L);
    const name = L.seat?.name ?? '?';
    if (!this.enforce && !told) {
      if (L.vt && L.would++ === 0) this.room.log(`vitals: ${name} in ${this.room.key} would have died (${why})`);
      return;
    }
    // Each death is said, the page's own word of one too: what the count held, and the blows that came before.
    this.room.log(`vitals: ${name} in ${this.room.key} ${fellWord(L, told ? (L.was ?? L.hp) : L.hp, nowMs, why, L.seat?.shadow?.motor)}`);
    // the staff's measure: every death, and apart the ones the server's count called (measure.js)
    fellTold(L, told ? (L.was ?? L.hp) : L.hp, nowMs, why, told);
    // and the balance log's: the character, its build and the blows that led to it
    noteSeatDied(this.room, L.seat, { why, count: told ? (L.was ?? L.hp) : L.hp, max: L.max }, nowMs);
    L.dead = true;
    L.hp = 0;
    this.dues.drop(L);
    this.recovery.drop(L);
    L.deaths++;
    // where it fell, for a Resurrect cast beside it
    const at = L.seat?.shadow?.motor?.pos;
    L.fellAt = at ? [at[0], at[1], at[2]] : null;
    L.raisedMs = -Infinity;
    // a new death is told again once, as any is
    L.unrisenAt = null;
    L.toldAgain = false;
    // what a foe's spell left on the seat ends with its life (seatMagic.js)
    this.room.spells?.magic?.died(L.seat, nowMs);
    L.diedMs = nowMs;
    // Under enforce the count's death is the character's, and its home hears of it.
    if (this.enforce) tellDeath(L.seat);
    if (told) return;
    const w = this._word(L, 0);
    this.room.log(`vitals: ${name} in ${this.room.key} died on the server's count (${why})`);
    if (L.seat && !L.seat.left) L.seat.send?.({ t: 'vit', w, d: 1 });
  }

  /**
   * A dead count's client says it rose where it fell, as the starting dungeon's respawn and an ally's raising do. Not
   * before VIT_RISE_MS past the death, and at half its maximum, as a seat that joins again after its death: the
   * seat is in the fight again, and its next report is held to that half.
   */
  _rise(L, seat, nowMs) {
    const why = this.riseWord(L, nowMs);
    // a Resurrect the server heard raises at once; any other rise waits out the death
    if (why !== 'raised' && nowMs - (L.diedMs ?? -Infinity) < VIT_RISE_MS) return;
    if (why !== RISE_UNHEARD) L.unrisenAt = null;
    else if (this._unheard(L, seat, nowMs)) return;
    L.dead = false;
    L.heard = false;
    L.joinW = L.word;
    L.max = L.cap = this._max(L, seat);
    L.hp = L.joinCap = respawnHealth(L.max);
    L.rose++;
    // when, for a respawn's landing in its cell (placeCause.js fallen)
    L.roseMs = nowMs;
    this.room.log(`vitals: ${seat.name ?? '?'} in ${this.room.key} rose where it fell, at ${L.hp} health, ${why}`);
    noteSeatRose(seat, why, L.hp, nowMs);
    // the Resurrect spares the death's toll: the home gives it back on the server's own word that it raised
    if (this.enforce && why === 'raised') tellRaised(seat);
  }

  /** A dead count whose seat joined again and whose page stands: alive at half its maximum, as a respawn leaves it. */
  _rejoined(L, seat) {
    L.dead = false;
    L.heard = false;
    L.hp = L.joinCap = respawnHealth(L.max);
    L.rose++;
    L.roseMs = this.room.nowMs;
    this.room.log(`vitals: ${seat.name ?? '?'} in ${this.room.key} joined again after its death, at ${L.hp} health`);
    noteSeatRose(seat, 'joined again', L.hp, this.room.nowMs);
  }

  /**
   * A rise in place that nothing explains. An honest page rises in its room by the starting dungeon's respawn, by
   * a mate's Resurrect, or in the open at its respawn's temple or town; from any other dungeon or a building its
   * respawn leaves. So under GS_RISE=refuse this count stays dead, said once a seat with where it fell. Under
   * `log` it rises. Answers whether it was refused.
   */
  _unheard(L, seat, nowMs) {
    // where health is only measured no death is the server's to call, so it weighs none of this
    if (!this.enforce) return false;
    if (L.unrisenAt == null) {
      L.unrisenAt = nowMs;
      L.unheard++;
      if (this.refuseRise) tell('vitals', 'rise-refused', seat, { hp: L.hp, max: L.max });
      const at = L.fellAt ? L.fellAt.map((v) => Math.round(v)).join(',') : 'a place unknown';
      if (this.refuseRise && L.unheard === 1) this.room.log(`vitals: ${seat.name ?? '?'} in ${this.room.key} said it rose where it fell, at ${at}, with no Resurrect heard: refused`);
    }
    return this.refuseRise;
  }

  /**
   * The seat sent its steps, so its page stands in this room. A page on its way out to its respawn's place also
   * says it rose, on the socket it has yet to close, and sends no step: it is told nothing. One that stays past
   * VIT_UNRISEN_MS after a rise nothing explained is called dead again, as its death was, and its page shows that
   * death. Once a death: a page whose own rule rises it again is never killed in a ring. Under `log` the count
   * rose, and the log says once a seat what `refuse` would have done.
   */
  stayed(seat, nowMs = this.room.nowMs) {
    const L = seat.vitals;
    if (!L || L.unrisenAt == null || L.toldAgain || nowMs - L.unrisenAt < VIT_UNRISEN_MS) return;
    L.toldAgain = true;
    if (this.refuseRise) this._diedAgain(L, seat);
    if (this.refuseRise) return void seat.send?.({ t: 'vit', w: this._word(L, 0), d: 1 });
    if (L.stayedN++ === 0) this.room.log(`vitals: ${seat.name ?? '?'} in ${this.room.key} stayed after it rose where it fell with no Resurrect heard: GS_RISE=refuse would have called it dead again`);
  }

  /** A rise refused is a fresh death: counted, and its home takes the death's toll again. */
  _diedAgain(L, seat) {
    tell('death', 'rise-refused', seat, { max: L.max });
    L.deaths++;
    tellDeath(seat);
  }

  /**
   * A seat's Resurrect, cast from where it stands (`from`): each dead count that fell within VIT_RAISE_M of it is
   * raised, which its rise says for VIT_RAISE_MS. Never the caster's own. Answers how many it raised.
   */
  raised(seat, from, nowMs = this.room.nowMs) {
    let n = 0;
    for (const L of this.ledgers.values()) {
      const at = L.fellAt;
      if (!L.dead || L.seat === seat || !at || Math.hypot(at[0] - from[0], at[1] - from[1], at[2] - from[2]) > VIT_RAISE_M) continue;
      L.raisedMs = nowMs;
      n++;
      this.room.log(`vitals: ${seat.name ?? '?'} in ${this.room.key} raised ${L.seat?.name ?? '?'}`);
    }
    return n;
  }

  /**
   * What lets a dead count rise in this room, for its log line: a Resurrect the server heard, the starting dungeon's
   * own respawn, the open country (where the respawn's temple or town may stand in the same room), or nothing the
   * server knows of.
   */
  riseWord(L, nowMs) {
    if (nowMs - (L.raisedMs ?? -Infinity) <= VIT_RAISE_MS) return 'raised';
    if (isPrivateersHold(this.room.level?.location)) return 'the starting dungeon';
    return this.room.led ? 'in the open' : RISE_UNHEARD;
  }

  /**
   * A seat's `vit` report (gsWire.js readGsVit): its health and its maximum, its magicka and fatigue, the last word
   * it applied and what it declared. Answers what the server made of it.
   * @param {any} seat @param {import('../../src/net/gsWire.js').GsVit} vit
   */
  report(seat, vit, nowMs = this.room.nowMs) {
    if (seat.unserved) return { refused: 'unserved' };
    const L = this.ledger(seat, nowMs);
    L.heardMs = nowMs;
    if (!take(L.bank, nowMs, VIT_REPORT_HZ, VIT_REPORT_BANK)) return { refused: 'too fast' };
    if (vit.n <= L.n) return { refused: 'stale' };
    L.n = vit.n;
    // a count that joined again dead: a page that stands came back while it was away, as a respawn does, and is no
    // rise in place to judge; one that lies dead is the same death
    if (L.dead && L.rejoined && vit.h > 0) this._rejoined(L, seat);
    L.rejoined = false;
    // a rise is a report that stands: one that says it rose and lies at no health has died again since
    if (L.dead && vit.rz && vit.h > 0) this._rise(L, seat, nowMs);
    if (this.enforce && L.dead) return { dead: true };
    // the seats' magic follows the sheet at each report, and hears each bottle the seat says it drank (seatMagic.js),
    // before the maximum is read: a bottle's Fortify of a vital raises it
    const magic = this.room.spells?.magic;
    magic?.of(seat, nowMs);
    for (const key of magic ? (vit.p ?? []) : []) magic.drank(seat, key, nowMs);
    L.max = this._max(L, seat);
    this._cap(L, seat, vit.hm);
    this._accrue(L, nowMs);
    for (const u of vit.u) this._declare(L, seat, u, nowMs);
    this._usedWaits(L, seat, nowMs);
    for (const ti of vit.it ?? []) this._used(L, seat, ti, nowMs);
    for (const code of vit.pl ?? []) this._placed(L, seat, code, nowMs);
    for (const key of vit.p ?? []) noteUsed(seat, 'potion', String(key));
    this._healers(L, seat, nowMs);
    this._claims(L, seat, vit.g, nowMs);
    this._recovers(L, seat, vit.w, nowMs);
    // the harm the page landed itself, for the balance log: before the count settles, so a death's line holds it
    if (vit.ph?.length) notePageHarms(this.room, seat, vit.ph, nowMs);
    this._pools(L, seat, vit, nowMs);
    if (vit.x) this._collapsed(L, seat, nowMs);
    const restFrom = L.restAt;
    L.restAt = nowMs;
    const w = Math.max(L.joinW, Math.min(L.word, vit.w));
    const unseen = this._unseen(L, w);
    if (unseen === null) {
      L.stale++;
      return { refused: 'stale' };
    }
    // A count's first report after a join rises no higher than the join allows: the record's maximum, or half after a death.
    const cap = L.heard ? L.cap : Math.min(L.cap, L.joinCap);
    L.heard = true;
    // a page that says it died rose nowhere, however far under 0 the killing blow took the count
    const told = vit.h + unseen - L.owed;
    const want = vit.h > 0 ? told : Math.min(told, L.hp);
    let held = want;
    if (want > L.hp) {
      const rise = want - L.hp;
      if (rise > L.credit) this._rested(L, seat, restFrom, nowMs);
      const paid = Math.min(Math.max(0, Math.min(want, cap) - L.hp), L.credit);
      L.credit -= paid;
      held = L.hp + paid;
      if (rise > paid) this._past(L, seat, rise - paid);
    }
    // what the count held before this report's word, for the line a death is said by (fellWord)
    L.was = L.hp;
    L.hp = this.enforce ? held : want;
    if (L.hp > L.was) noteHealthRegained(seat, L.hp - L.was);
    this.dues.settle(L, Math.max(0, L.was - L.hp), nowMs);
    if (vit.ph?.length) gemsPageHurt(this.room, seat, vit.ph, L.was - L.hp, nowMs);
    this._mendingJudged(L, seat, w, nowMs);
    return this._settle(L, vit, w, held, nowMs);
  }

  /** Recovery owes its share of the blows the report's word `said` covers: what of it fell due by now is credited. */
  _recovers(L, seat, said, nowMs) {
    const share = this._book(L, seat).recovery;
    if (!share) return;
    this.recovery.judge(L, share, Math.max(L.joinW, Math.min(L.word, said)));
    this._accrue(L, nowMs);
  }

  /**
   * A report's claims, by the blow each names: held to what the record reaches on it. What they keep off goes back on
   * the count, never more than the blow took from it, and a save or the guild's mercy raises the count to what it
   * leaves; a save's heal is credited. A claim of a blow the count does not hold, or holds claimed already, is refused.
   */
  _claims(L, seat, claims, nowMs) {
    if (!claims.length) return;
    const book = this._book(L, seat);
    const byBlow = new Map();
    for (const [w, code, n] of claims) {
      if (!byBlow.has(w)) byBlow.set(w, []);
      byBlow.get(w).push([code, n]);
    }
    for (const [w, said] of byBlow) {
      const blow = L.blows.find((b) => b.w === w);
      if (!blow || blow.claimed) {
        const points = said.filter(([code]) => code <= GS_DOOR_STEP.shield || code === GS_DOOR_STEP.fuse);
        this._claimPast(L, seat, points.reduce((n, [, k]) => n + k, 0), false);
        continue;
      }
      blow.claimed = true;
      const { kept, steps, to, heal, refused, denied, fused } = allow(L.g, book, blow, said, L.blows);
      if (fused >= 1) this.dues.fuse(L, Math.floor(fused), nowMs);
      const back = Math.min(kept, blow.d);
      const after = blow.hp - blow.d + back;
      const raised = to != null && after < to ? to - after : 0;
      // what the blow truly took and whether a save turned it, for Titan's Mending's judgement of it (seatMending.js)
      [blow.back, blow.raised] = [back, raised];
      L.hp += back + raised;
      noteGuarded(blow, { steps, back, raised });
      gemsKept(seat, back);
      this._credit(L, heal, nowMs);
      if (refused > 0 || denied) this._claimPast(L, seat, refused, denied);
    }
  }

  /** Claims past what the record reaches: counted for the leave line, the first logged. Under enforce they stick. */
  _claimPast(L, seat, points, denied) {
    L.claimsPast += points;
    if (denied) L.savesDenied++;
    if (L.claimsPastN++ === 0) this.room.log(`vitals: ${seat.name ?? '?'} in ${this.room.key} claimed its door kept ${Math.round(points)} health${denied ? ' and a death save' : ''} past what its record reaches`);
  }

  /** After a report: a client at 0 died on its own path; a count at 0 that the client has seen is a death; else it lives. */
  _settle(L, vit, w, held, nowMs) {
    if (vit.h <= 0) {
      if (!L.dead) this._die(L, nowMs, 'its own', true);
      return { dead: true };
    }
    if (held > 0) {
      if (L.lethal) {
        L.lethal = 0;
        this.pending.delete(L);
      }
      return { hp: L.hp };
    }
    if (!L.lethal) {
      L.lethal = L.word;
      L.lethalAt = nowMs;
      this.pending.add(L);
    }
    if (w >= L.lethal) this._die(L, nowMs, 'it rose past what it could account for', false);
    return L.dead ? { dead: true } : { hp: L.hp };
  }

  /** The ceiling a rise may reach: the client's shown maximum, at most VIT_PVE.maxSlack of the server's. One past the server's is logged once. */
  _cap(L, seat, hm) {
    if (hm > L.max && !L.maxPast) {
      L.maxPast = true;
      this.room.log(`vitals: ${seat.name ?? '?'} in ${this.room.key} shows ${Math.round(hm)} health at most, past the ${Math.round(L.max)} the server allows`);
    }
    L.cap = Math.max(L.max, Math.min(hm, L.max * VIT_PVE.maxSlack));
  }

  /** A rise past what the count can account for: under enforce it is cut, once the cuts gather to VIT_CUT_MIN; else counted. */
  _past(L, seat, n) {
    L.past += n;
    L.pastN++;
    L.pastMost = Math.max(L.pastMost, n);
    if (L.pastN === 1) this.room.log(`vitals: ${seat.name ?? '?'} in ${this.room.key} rose ${Math.round(n)} health past what the server can account for`);
    if (!this.enforce) return;
    // kept a while, for a judged act's gift that comes after the report its rounds raised (judgedGifts.js)
    notePast(L, this.room.nowMs, n);
    L.owed += n;
    if (L.owed < VIT_CUT_MIN) return;
    const c = Math.round(L.owed * 100) / 100;
    L.owed = 0;
    L.cut += c;
    L.cuts++;
    tell('vitals', 'cut', seat, { cut: c, hp: L.hp, max: L.max });
    const w = this._word(L, -c);
    seat.send?.({ t: 'vit', w, c });
  }

  /**
   * A rest since the last report: DFU's rate a rested hour (CalculateHealthRecoveryRate), each hour REST_WAIT_PER_HOUR
   * real seconds, while no hostile foe stands within RESTING_DISTANCE and no blow came. Checked only for a rise the
   * credit could not pay.
   */
  _rested(L, seat, from, nowMs) {
    // one rest a report: the pools' check (_poolsHeld) and health's read the same window
    if (L.restedAt === nowMs) return;
    if (!(nowMs > from) || L.harmedAt > from || !this._calm(seat)) return;
    L.restedAt = nowMs;
    this._restFor(L, seat, nowMs - from, nowMs);
  }

  /** What `ms` of rest gives, credited: health, magicka and fatigue. */
  _restFor(L, seat, ms, nowMs) {
    const sheet = seat.sheet;
    if (!sheet || !(ms > 0)) return;
    const hours = ms / 1000 / REST_WAIT_PER_HOUR;
    this._creditFor(L, seat, Math.min(L.max, healthRecoveryRate(sheet, { inside: true }) * VIT_PVE.restSlack * hours), nowMs, 'rest');
    // Online a rest pays every career its magicka, a career that cannot regenerate it only up to its share
    // (rest.js restMagickaCeiling's online rule).
    const mRest = Math.max(Math.floor(L.m.max / 8), 1) * VIT_PVE.restSlack * hours;
    const noRegen = hasSpecialAbility(sheet.career, SPECIAL_ABILITY.NoRegenSpellPoints);
    this._poolCredit(L.m, noRegen ? Math.min(mRest, Math.max(0, Math.ceil(L.m.max * NO_REGEN_REST_SHARE) - L.m.v)) : mRest, nowMs);
    this._poolCredit(L.f, fatigueRecoveryRate(L.f.max) * VIT_PVE.restSlack * hours, nowMs);
    // Each rested minute is a magic round its page runs (worldTick.js runMagicRoundsFor): the sky's heal, the
    // record's round gifts (poolCount.js) and its career's heals (careerHeal.js) run through them too.
    const rounds = hours * 60;
    const book = this._poolBook(L, seat);
    const career = careerHeal(sheet, L.max, nowMs - rounds * ROUND_S * 1000, nowMs, L.harmedAt);
    this._credit(L, (rounds * L.max * (this._book(L, seat).sky?.regen ?? 0)) / 1000 + roundGift(book.round.h, L.hp, L.max, rounds * ROUND_S) + career, nowMs);
    this._poolCredit(L.m, roundGift(book.round.m, L.m.v, L.m.max, rounds * ROUND_S), nowMs);
    this._poolCredit(L.f, roundGift(book.round.f, L.f.v, L.f.max, rounds * ROUND_S), nowMs);
  }

  /**
   * A collapse from exhaustion its page reports (`x`): where the server's own count of fatigue stands at none, no
   * hostile foe stands near and the body is not swimming, the hour's rest is credited as the page's collapse pays it
   * (rest.js exhaustionOutcome) and its Medical is counted (DFU CollapseFromExhaustion's TallySkill). A collapse the
   * count does not see, or a second before fatigue rises again, gives nothing and is logged.
   */
  _collapsed(L, seat, nowMs) {
    const P = L.f;
    const sheet = seat.sheet;
    const why = !this.cutPools ? 'the pools are not counted' : !P.heard || P.v > 0 ? 'its fatigue stands above none' : P.out ? 'it lies collapsed already' : P.swim ? 'it swims' : !this._calm(seat) ? 'a foe stands near' : !sheet ? 'no record' : null;
    if (why) {
      if (this.cutPools && (L.outRefusedN = (L.outRefusedN ?? 0) + 1) === 1) this.room.log(`vitals: ${seat.name ?? '?'} in ${this.room.key} said it collapsed from exhaustion, refused: ${why}`);
      return;
    }
    P.out = true;
    P.dues = [];
    const outside = /^(?:world|town):/.test(this.room.key ?? '');
    const day = !isNight(Math.floor(sharedClassicMinutes(Date.now())));
    this._creditFor(L, seat, healthRecoveryRate(sheet, { day: outside && day, inside: !outside }), nowMs, 'collapse');
    this._poolCredit(L.m, spellPointRecoveryRate(sheet), nowMs);
    this._poolCredit(P, fatigueRecoveryRate(P.max), nowMs);
    tallyUse(seat, SKILLS.Medical, 1);
  }

  /**
   * A practice bout in the arena's undercroft is its page's, fought in the training pit's ring, and its healers make
   * the fighter whole there. So a seat in the ring with no foe of the server's near and no blow of the server's since
   * its last report is credited whole: health, magicka and fatigue.
   */
  _healers(L, seat, nowMs) {
    if (!inPitRing(this.room.hall, seat.shadow?.motor?.pos ?? null) || L.harmedAt > L.restAt || !this._calm(seat)) return;
    this._creditFor(L, seat, L.max, nowMs, 'healers');
    this._poolCredit(L.m, L.m.max, nowMs);
    this._poolCredit(L.f, L.f.max, nowMs);
  }

  /** Whether no hostile foe stands within RESTING_DISTANCE of the seat. A chained beast hunts nobody. */
  _calm(seat) {
    const p = seat.shadow?.motor?.pos;
    if (!p) return false;
    const near = (f) => !f.dead && !f.chained && f.ai?.isHostile !== false && Math.hypot(f.ai.feet[0] - p[0], f.ai.feet[1] - p[1], f.ai.feet[2] - p[2]) < RESTING_DISTANCE;
    if (this.room.foes.some(near)) return false;
    for (const f of this.room.rest?.values?.() ?? []) if (near(f)) return false;
    return true;
  }

  /**
   * A declared potion (pvpVitals.js DECLARE). A health potion credits Heal True's most at the seat's level. The
   * potions the record holds and the room granted are free; past them, one in PVP_VITALS.potionMs, each logged. With
   * no bank (BANK_MODES) none past them is, and a record read again holds the potions it gained since (a purchase).
   */
  _declare(L, seat, u, nowMs) {
    L.potions ??= potionsOf(seat.sheet);
    if (this.lacking && L.potionSheet && L.potionSheet !== seat.sheet) L.potions += Math.max(0, potionsOf(seat.sheet) - potionsOf(L.potionSheet));
    L.potionSheet = seat.sheet;
    if (++L.drunk > L.potions) {
      tell('cheat', 'use-potion', seat, { held: L.potions, drunk: L.drunk });
      if (!L.potionPast) this.room.log(`vitals: ${seat.name ?? '?'} in ${this.room.key} drank past the ${L.potions} potions its record holds`);
      L.potionPast = true;
      // a drink of none it holds spends none of those it gains
      if (this.lacking) {
        L.drunk -= 1;
        return;
      }
      if (nowMs - L.potionAt < PVP_VITALS.potionMs) return;
    }
    L.potionAt = nowMs;
    noteUsed(seat, 'potion', u === DECLARE.hpPotion ? 'health' : u === DECLARE.mpPotion ? 'magicka' : 'fatigue');
    const given = (/** @type {number} */ most) => helpedHeal(most, potionHelpOf(seat.sheet).more);
    if (u === DECLARE.hpPotion) noteHealed(seat, 'potion', this._lacked(L, given(potionHealAt(L.signed))));
    if (u === DECLARE.hpPotion) this._credit(L, given(potionHealAt(L.signed)), nowMs);
    else if (u === DECLARE.mpPotion) this._poolCredit(L.m, given((L.m.max * PVP_VITALS.mpPotion) / VITAL_WHOLE), nowMs);
    else this._poolCredit(L.f, given((L.f.max * PVP_VITALS.fpPotion) / VITAL_WHOLE), nowMs);
  }

  /**
   * An item the page used that gives its pools at once, by its template (gsWire.js readGsVit `it`): a tonic, a
   * candle's kneel, a forage food, a Welkynd Stone. Credited by the item's own rule (poolCount.js itemGift) while the
   * record holds a use of it the room has not heard. One past them may be a piece the record gained since the room
   * read it: it is credited while the record is read again (seatWear.js), and taken back if the read never holds it
   * (_usedWaits). One no read can answer is logged once and credits nothing.
   */
  _used(L, seat, ti, nowMs) {
    noteItemUsed(seat, ti);
    const sheet = seat.sheet ?? null;
    if (L.usedOf !== sheet) [L.used, L.usedOf] = [new Map(), sheet];
    const n = (L.used.get(ti) ?? 0) + 1;
    L.used.set(ti, n);
    if (n > itemUsesHeld(sheet, ti)) {
      L.used.set(ti, n - 1);
      const ask = seat.sheetFrom === 'record' ? seat.wear?.reread : null;
      if (typeof ask === 'function') {
        (L.usedWait ??= []).push({ ti, at: nowMs });
        this.waiting.add(L);
        this._usedGive(L, ti, nowMs);
        if (!(nowMs - (L.usedAskAt ?? -Infinity) < WEAR_REREAD_MS)) {
          L.usedAskAt = nowMs;
          Promise.resolve(ask()).catch(() => null);
        }
        return;
      }
      this._usedUnheld(L, seat, ti);
      return;
    }
    this._usedGive(L, ti, nowMs);
  }

  /** An item's gift (poolCount.js itemGift), credited. */
  _usedGive(L, ti, nowMs) {
    this._give(L, itemGift(ti, L.m.max, L.f.max), nowMs);
  }

  /** The gift `gift` with the health of it that lands. */
  _giftLanded(ledger, gift) {
    return { ...gift, h: this.landing(ledger, gift.h) };
  }

  /** A gift of health, magicka and fatigue (`{ h, m, f }`), credited. */
  _give(ledger, gift, nowMs) {
    this._credit(ledger, gift.h, nowMs);
    this._poolCredit(ledger.m, gift.m, nowMs);
    this._poolCredit(ledger.f, gift.f, nowMs);
  }

  /**
   * A gift credited ahead of the record that never came to hold its cause (an item's use, a cast's heal), as it landed,
   * or a debt its page never paid: off the credit first, then off the count, cut from the page.
   */
  _takeBack(ledger, seat, gift) {
    const offCredit = (/** @type {any} */ count, /** @type {number} */ amount) => {
      const off = Math.min(count.credit, amount);
      count.credit -= off;
      return amount - off;
    };
    const health = Math.min(offCredit(ledger, gift.h), Math.max(0, ledger.hp - 1));
    if (health > 0) {
      ledger.hp -= health;
      this._past(ledger, seat, health);
    }
    for (const which of /** @type {const} */ (['m', 'f'])) {
      const pool = ledger[which];
      const cut = Math.min(offCredit(pool, gift[which]), pool.v);
      if (!(cut > 0) || !this.cutPools) continue;
      pool.v -= cut;
      this._poolSend(ledger, seat, which, cut);
    }
  }

  /**
   * A building's service the page used (placeUses.js placeGift): credited where the room is that building and the
   * record is owed it, with the record's rounds for the minutes it passed. Any other is logged once, and pays nothing.
   */
  _placed(L, seat, code, nowMs) {
    const gift = seat.sheetFrom === 'record' ? placeGift(this.room.level, seat.sheet, code) : null;
    if (!gift) {
      L.placePast = (L.placePast ?? 0) + 1;
      tell('cheat', 'use-service', seat, { code });
      if (L.placePast === 1) this.room.log(`vitals: ${seat.name ?? '?'} in ${this.room.key} used a service its room or its record does not give`);
      return;
    }
    const rounds = gift.minutes;
    const book = this._poolBook(L, seat);
    const sky = (rounds * L.max * (this._book(L, seat).sky?.regen ?? 0)) / 1000;
    this._creditFor(L, seat, (gift.whole ? L.max : 0) + sky + roundGift(book.round.h, L.hp, L.max, rounds * ROUND_S), nowMs, 'service');
    this._poolCredit(L.m, (gift.mFull ? L.m.max : 0) + gift.m + roundGift(book.round.m, L.m.v, L.m.max, rounds * ROUND_S), nowMs);
    this._poolCredit(L.f, gift.f + roundGift(book.round.f, L.f.v, L.f.max, rounds * ROUND_S), nowMs);
  }

  /** A use of an item the record does not hold: logged once. */
  _usedUnheld(L, seat, ti) {
    L.usedPast = (L.usedPast ?? 0) + 1;
    tell('cheat', 'use-item', seat, { ti });
    if (L.usedPast === 1) this.room.log(`vitals: ${seat.name ?? '?'} in ${this.room.key} used an item of template ${ti} its record does not hold`);
  }

  /**
   * The uses that wait for the record read again (_used): one the sheet now holds keeps its credit; one still unheld
   * past WEAR_WAIT_MS gives it back, off the credit first and then off the count, cut from the page.
   */
  _usedWaits(L, seat, nowMs) {
    if (!L.usedWait?.length) return;
    const sheet = seat.sheet ?? null;
    if (L.usedOf !== sheet) [L.used, L.usedOf] = [new Map(), sheet];
    L.usedWait = L.usedWait.filter((u) => {
      const n = (L.used.get(u.ti) ?? 0) + 1;
      if (n <= itemUsesHeld(sheet, u.ti)) {
        L.used.set(u.ti, n);
        return false;
      }
      if (nowMs - u.at < WEAR_WAIT_MS) return true;
      this._usedUnheld(L, seat, u.ti);
      this._takeBack(L, seat, this._giftLanded(L, itemGift(u.ti, L.m.max, L.f.max)));
      return false;
    });
    if (!L.usedWait.length) this.waiting.delete(L);
  }

  /** Each tick: the uses that wait run out their wait though the page reports nothing (foes.js step). */
  stepWaits(nowMs) {
    for (const L of this.waiting) {
      if (L.seat && !L.seat.left && L.seat.vitals === L) this._usedWaits(L, L.seat, nowMs);
      else this.waiting.delete(L);
    }
  }

  /** Potions the room granted the seat (loot.js _grant): they count among those it may drink. */
  granted(seat, n) {
    if (!(n > 0)) return;
    const L = this.ledger(seat);
    L.potions = (L.potions ?? potionsOf(seat.sheet)) + n;
    this.room.spells?.magic?.granted(seat, n, this.room.nowMs);
  }

  /**
   * A heal spell the seat cast that the server saw, on itself or on `target`: a Heal Health's most at the cast's level
   * and the caster's school, and a Regenerate's most each round for its rounds. A Heal Fatigue credits fatigue in the
   * count's own unit, FATIGUE_MULTIPLIER to a point, as its page lands it (effects.js), and a Heal Spell Points credits
   * magicka. A Shield raises the pool a claim of Shield is held to, with the share and cap the caster's own record
   * gives (shieldRule.js shieldRuleFor), never a rule the page sent. With `ahead` the instant heals were credited
   * already (healAhead), and only the rest is.
   */
  healCast(seat, spell, level, target = seat, nowMs = this.room.nowMs, ahead = false) {
    const L = this.ledger(target, nowMs);
    this._accrue(L, nowMs);
    if (!ahead) {
      const gift = this._instantHeals(seat, spell, level);
      noteHealed(target, `spell: ${spell?.name ?? 'a spell'}`, this._lacked(L, gift.h));
      this._give(L, gift, nowMs);
    }
    const heals = this.landing(L, this._instantHeals(seat, spell, level, MIDDLE).h);
    gemsPastFull(this.room, target, heals - this._lacked(L, heals), nowMs);
    if (target === seat) gemsHealed(this.room, seat, heals, nowMs);
    const help = castHelpOf(seat.sheet);
    for (const e of spell?.effects ?? []) {
      if (!e || !(isRegenerate(e) || isShieldEffect(e))) continue;
      const most = rollMagnitude(e, level, TOP) * this._school(seat, spell, e);
      const until = nowMs + Math.max(0, helpedRounds(e, rollDuration(e, level), help.longer)) * ROUND_MS;
      if (isShieldEffect(e)) shieldRaised(L.g, Math.round(most), until, nowMs, shieldRuleFor(seat.sheet, level));
      else {
        L.regenTo = Math.max(L.regenTo, until);
        L.regenPerS = Math.max(L.regenPerS, helpedHeal(most, help.more) / (ROUND_MS / 1000));
      }
    }
  }

  /**
   * A bottle's Fire, Frost or Lightning Shield (potionEffects.js): the pool its page raises, at its most and at most
   * ELEMENTAL_SHIELD_MAX, kept by the drinker's own rule as a Shield it cast is (shieldRaised).
   */
  bottleShield(seat, spell, level, nowMs = this.room.nowMs) {
    const L = this.ledger(seat, nowMs);
    for (const e of spell?.effects ?? []) {
      if (elementalShieldElement(e) === null) continue;
      const pool = Math.round(Math.min(ELEMENTAL_SHIELD_MAX, rollMagnitude(e, level, TOP)));
      const rounds = helpedRounds(e, rollDuration(e, level), potionHelpOf(seat.sheet).longer);
      shieldRaised(L.g, pool, nowMs + Math.max(0, rounds) * ROUND_MS, nowMs, shieldRuleFor(seat.sheet, level));
    }
  }

  /** A bottle's heal, for what the drinker's gems make of it: the count credits it as its page says it drank it. */
  bottleHeal(seat, spell, level, nowMs = this.room.nowMs) {
    const L = this.ledger(seat, nowMs);
    const { more } = potionHelpOf(seat.sheet);
    const heals = (spell?.effects ?? [])
      .filter((/** @type {any} */ effect) => effect && isHealHealth(effect))
      .reduce((/** @type {number} */ sum, /** @type {any} */ effect) => sum + helpedHeal(rollMagnitude(effect, level, MIDDLE), more), 0);
    const landing = this.landing(L, heals);
    gemsPastFull(this.room, seat, landing - this._lacked(L, landing), nowMs);
    gemsDrank(this.room, seat, landing, nowMs);
  }

  /** The caster's school multiplier on an effect of its spell, never under 1. */
  _school(seat, spell, effect) {
    return Math.max(1, schoolMult(seat.sheet, seat.sheet, castSchool(seat.sheet, spell, effect), { self: true }));
  }

  /** The heals a spell gives at once (`{ h, m, f }`), each at its most, or at `roll`: the cast's level, the caster's school
   *  and gear. */
  _instantHeals(seat, spell, level, roll = TOP) {
    const gift = { h: 0, m: 0, f: 0 };
    const { more } = castHelpOf(seat.sheet);
    for (const effect of spell?.effects ?? []) {
      const pool = !effect ? null : isHealHealth(effect) ? 'h' : isHealSpellPoints(effect) ? 'm' : isHealFatigue(effect) ? 'f' : null;
      if (!pool) continue;
      const most = helpedHeal(rollMagnitude(effect, level, roll) * this._school(seat, spell, effect), more);
      gift[pool] += pool === 'f' ? most * FATIGUE_MULTIPLIER : most;
    }
    return gift;
  }

  /**
   * A self cast that waits while its record is read again (bookWaits.js). Its page landed its heals at once and
   * reports them before the read comes back, so they are credited now. Answers what was credited, or null for none.
   */
  healAhead(seat, spell, level, nowMs = this.room.nowMs) {
    const gift = this._instantHeals(seat, spell, level);
    if (!(gift.h > 0 || gift.m > 0 || gift.f > 0)) return null;
    const ledger = this.ledger(seat, nowMs);
    this._accrue(ledger, nowMs);
    this._give(ledger, gift, nowMs);
    return gift;
  }

  /** What healAhead credited, for a cast refused after all: taken back, and cut from the page past the credit. */
  healBack(seat, gift, nowMs = this.room.nowMs) {
    const ledger = this.ledger(seat, nowMs);
    this._takeBack(ledger, seat, this._giftLanded(ledger, gift));
  }

  /**
   * An ally heal: the room's seat whose relay id is `rid`, within `reach` of `from` (the caster's body, unless a release
   * says where it left), is credited. Answers whether one was.
   */
  allyCast(seat, spell, level, rid, nowMs = this.room.nowMs, { from = seat.shadow?.motor?.pos, reach = VIT_ALLY_M } = {}) {
    const body = from && this.room.bodies.find((b) => b.seat !== seat && b.seat.rid === rid);
    if (!body || Math.hypot(body.feet[0] - from[0], body.feet[1] - from[1], body.feet[2] - from[2]) > reach) return false;
    this.healCast(seat, spell, level, body.seat, nowMs);
    return true;
  }

  /** What the server's own landing gave the seat (a `gain` frame): exactly that, credited once. Its health is what
   *  landed (landing), since the page takes the frame as it is. */
  gain(seat, { h = 0, m = 0, f = 0 }, nowMs = this.room.nowMs) {
    const L = this.ledger(seat, nowMs);
    this._landed(seat, h, nowMs, 'server spell');
    this._poolCredit(L.m, m, nowMs);
    this._poolCredit(L.f, f, nowMs);
  }

  /** Damage the seat landed on a foe: the record's leech may heal its share of it, up to one strike's life steal. */
  landed(seat, dmg, nowMs = this.room.nowMs) {
    if (!(dmg > 0)) return;
    const L = this.ledger(seat, nowMs);
    this.heal(seat, Math.min((dmg * this._book(L, seat).leech) / 100, lifeStealMost(L.max)), nowMs, 'leech');
  }

  /** A foe the seat killed: the record's kill heals may follow, and Iron Hide's ward rises. */
  killed(seat, nowMs = this.room.nowMs) {
    const L = this.ledger(seat, nowMs);
    const book = this._book(L, seat);
    wardRaised(L.g, book, nowMs);
    this.heal(seat, (L.max * book.kill) / 100, nowMs, 'onKill');
    // and its kill's magicka and fatigue, by the record's own powers (poolCount.js)
    const pools = this._poolBook(L, seat);
    this._poolCredit(L.m, shareOf(L.m.max, pools.kill.m), nowMs);
    this._poolCredit(L.f, shareOf(L.f.max, pools.kill.f), nowMs);
  }

  /**
   * A weapon blow of the seat's that landed on foe `f` for `dmg` (foes.js _land, `how` its kind and weapon): the Arcane
   * Conduit's and Azura's Prophecy's magicka, the Discipline's share of the last cast's cost the server took
   * (sigilSetPowers.js returned), and Meridia's Preservation's share of the most health.
   */
  weaponLanded(seat, nowMs = this.room.nowMs, f = null, dmg = 0, how = null) {
    const L = this.ledger(seat, nowMs);
    const blow = this._poolBook(L, seat).blow;
    this._poolCredit(L.m, blow.m + ((L.m.lastCost ?? 0) * blow.refund) / 100, nowMs);
    if (blow.h > 0) this.heal(seat, shareOf(L.max, blow.h), nowMs, 'weapon');
    // The Mace of Molag Bal's strike drains the foe's magicka up to the blow's damage into the wielder's, at its most:
    // the save its page rolls may keep it (artifactEffects.js strikes).
    const mace = how?.kind === 'melee' && dmg > 0 && (how.weapon ? hasArtifactSubtype(how.weapon, ARTIFACTS.MaceOfMolagBal) : !!seat.sheet && isWearingArtifact(seat.sheet, ARTIFACTS.MaceOfMolagBal));
    if (mace) this._poolCredit(L.m, Math.min(Math.max(0, f?.entity?.magicka ?? 0), dmg), nowMs);
    // A vampiric blade's strike heals its wielder the damage it dealt (enchantments.js VampiricEffect, WhenStrikes),
    // up to what the blow's own leech, which its page heals, left of one strike's life steal: the blow's own piece, or
    // any worn one where the blow names none. The page rolled no blow on this foe, so its own Strikes payload never
    // ran: the heal goes to it in a `gain` frame.
    const blades = how?.weapon ? [how.weapon] : (seat.sheet?.items ?? []).filter((it) => it?.equipSlot != null);
    if (how?.kind === 'melee' && dmg > 0 && blades.some(vampiric)) {
      const leftByLeech = Math.max(0, lifeStealMost(L.max) - (dmg * leechOf(how.weapon) * tradeoffLeech(seat.sheet)) / 100);
      this.healSent(seat, Math.min(dmg, leftByLeech), nowMs, 'vampiric');
    }
  }

  /**
   * Health the server's own landing gave the seat, `n`: credited once, and sent to its page in a `gain` frame, which
   * the page lands on its player (scenes/gsMagicHost.js gain). A seat out of the fight is sent none.
   * @param {any} seat @param {number} n @param {number} [nowMs] @param {string} [cause] the heal's name in the balance log
   * @param {{ mr?: number } | null} [said] what else the frame says: `mr`, the round of Titan's Mending it is
   */
  healSent(seat, n, nowMs = this.room.nowMs, cause = 'server landing', said = null) {
    const h = Math.min(GS_GAIN_MAX, Math.round(this.landing(this.ledger(seat, nowMs), n)));
    if (!(h > 0) || this.out(seat)) return;
    this._landed(seat, h, nowMs, cause);
    seat.send?.({ t: 'gain', h, ...said });
  }

  /**
   * A press of a technique of the record's path that struck its `n`th foe (seatSwing.js judgePress): Windstrike's
   * fatigue and Judgement's health, for each foe up to the path's own count (martialPowers.js martialLanded).
   */
  pressed(seat, rule, n, nowMs = this.room.nowMs) {
    const L = this.ledger(seat, nowMs);
    const press = this._poolBook(L, seat).press;
    if (!rule?.path || rule.path !== press.path || !(n >= 1 && n <= press.foes)) return;
    this.heal(seat, shareOf(L.max, press.h), nowMs, 'path');
    this._poolCredit(L.f, shareOf(L.f.max, press.f), nowMs);
  }

  /**
   * Whether the count holds a cost the server is about to take: what it counts and the credit not yet claimed. Where
   * the server only measures, every count affords anything; under enforce so does one that has heard no report, and
   * under all that one is first counted from the record's most (_poolFromRecord).
   */
  affords(seat, which, n, nowMs = this.room.nowMs) {
    if (!this.enforce || !(n > 0)) return true;
    const L = this.ledger(seat, nowMs);
    const P = L[which];
    // where the pools are the server's, one no report named is counted from the record's most, as health starts full:
    // a page that never says its magicka casts no more than its record's pool pays for
    if (!P.heard && this.cutPools) this._poolFromRecord(L, P, which, seat, nowMs);
    if (!P.heard) return true;
    this._poolAccrue(P, which, nowMs);
    return n <= P.v + P.credit + this._prepaid(P, nowMs);
  }

  /** Pool `which` heard at the record's most, with the first credit a report gives it; a seat with no record's most
   *  stays unheard. */
  _poolFromRecord(L, P, which, seat, nowMs) {
    const most = poolMaxOf(seat, which);
    if (!most) return;
    Object.assign(P, { heard: true, max: most, v: most, credit: most * this.bankShare, at: nowMs });
    P.round = this._poolBook(L, seat).round[which];
  }

  /** The magicka a cast may take now: the count, the credit not yet claimed, and what the page paid for it already. */
  magickaHeld(seat, nowMs = this.room.nowMs) {
    const P = this.ledger(seat, nowMs).m;
    return P.v + P.credit + this._prepaid(P, nowMs);
  }

  /** The health a cast may take now, by the same measure. */
  healthHeld(seat, nowMs = this.room.nowMs) {
    const L = this.ledger(seat, nowMs);
    this._accrue(L, nowMs);
    return L.hp + L.credit + this.dues.fallen(L, nowMs);
  }

  /** A cast the server refused after its page paid health for it: the page takes that back too. */
  castRefused(seat, nowMs = this.room.nowMs) {
    if (!hasTradeoff(seat.sheet, 'bloodCasting')) return;
    const L = this.ledger(seat, nowMs);
    this._credit(L, this.dues.prepaid(L, L.max, nowMs), nowMs, true);
  }

  /** What the page's reports showed spent in the moments before now: the payment of the cast it is about to tell. */
  _prepaid(P, nowMs) {
    return nowMs - P.preAt <= CAST_PREPAID_MS ? P.pre : 0;
  }

  /**
   * A cast the server read, by its number: a report made before the page applied this cast's verdict settles no
   * magicka (_pools). Answers the magicka the count holds now, or null for a count that has heard none.
   */
  castRead(seat, n, nowMs = this.room.nowMs) {
    const P = this.ledger(seat, nowMs).m;
    P.castN = n;
    // what the page paid for a cast the server refused is the count's again: the page takes it back too
    if (P.heard) P.v = Math.min(P.max, P.v + this._prepaid(P, nowMs));
    P.pre = 0;
    return P.heard ? Math.floor(P.v) : null;
  }

  /** A cost the server saw (a cast's magicka, a swing's fatigue). One past the count is counted and logged once. */
  spent(seat, which, n, nowMs = this.room.nowMs) {
    if (!(n > 0)) return;
    noteSpent(seat, which, n);
    const L = this.ledger(seat, nowMs);
    const P = L[which];
    // a cast's whole cost, which a set's Discipline returns a share of on each weapon blow after it
    if (which === 'm') P.lastCost = n;
    if (!P.heard) return;
    this._poolAccrue(P, which, nowMs);
    if (which === 'm') {
      // what its page's report already showed spent is this cast's own payment, never a second one
      const pre = this._prepaid(P, nowMs);
      P.pre = 0;
      if (pre >= n) return void (P.v = Math.min(P.max, P.v + pre - n));
      n -= pre;
    }
    if (n > P.v + P.credit && P.short++ === 0) {
      this.room.log(`vitals: ${seat.name ?? '?'} in ${this.room.key} spent ${n} ${which === 'm' ? 'magicka' : 'fatigue'} with ${Math.floor(P.v)} left on the count`);
    }
    poolTaken(P, n);
  }

  _poolAccrue(P, which, nowMs) {
    poolAccrued(P, which === 'm' ? VIT_PVE.mpRegen : VIT_PVE.fpRegen, this.bankShare, nowMs);
  }

  _poolCredit(P, n, nowMs) {
    if (!(n > 0)) return;
    P.credit = Math.min(Math.max(P.max, n), P.credit + n);
    P.creditAt = nowMs;
  }

  /** The report's magicka and fatigue: a loss taken, a rise paid from credit, and what is past it counted. The count then takes the client's word. */
  _pools(L, seat, vit, nowMs) {
    if (this.cutPools) return this._poolsHeld(L, seat, vit, nowMs);
    for (const [which, v, max, name] of [['m', vit.m, vit.mm, 'magicka'], ['f', vit.f, vit.fm, 'fatigue']]) {
      if (v == null || max == null) continue;
      const P = L[which];
      P.round = this._poolBook(L, seat).round[which];
      // a report from before the page applied the last cast's verdict: its magicka is the page's own guess of the
      // cost, so the count stands until the next one
      if (which === 'm' && vit.cv != null && vit.cv !== (P.castN ?? 0)) continue;
      const first = !P.heard;
      P.max = max;
      this._poolAccrue(P, which, nowMs);
      if (first) {
        P.heard = true;
        P.credit = max * this.bankShare;
      } else if (v > P.v) {
        const paid = Math.min(v - P.v, P.credit);
        P.credit -= paid;
        const past = v - P.v - paid;
        if (past > 0 && P.pastN++ === 0) this.room.log(`vitals: ${seat.name ?? '?'} in ${this.room.key} rose ${Math.round(past)} ${name} past what the server can account for`);
        if (past > 0) P.past += past;
      } else if (which === 'm' && v < P.v) {
        // a fall: the payment of a cast the page has begun, until the cast is told or the moment passes
        P.pre = this._prepaid(P, nowMs) + (P.v - v);
        P.preAt = nowMs;
      }
      P.v = v;
    }
  }

  /**
   * The report's magicka and fatigue under GS_VITALS=all, where the server's count is each pool's as it is health's: a
   * loss is taken, a rise is paid from what the server credited (the record's own gifts, poolCount.js, and the potions,
   * rests and spells it heard), and a rise past it is cut, gathered to VIT_CUT_MIN as health's cuts are. A cut the page
   * has not applied yet is counted off what it says. The most a pool holds is the record's, and a page's shown maximum
   * passes it by VIT_PVE.maxSlack at most.
   */
  _poolsHeld(L, seat, vit, nowMs) {
    const w = Math.max(L.joinW, Math.min(L.word, vit.w));
    for (const [which, v, max, name] of [['m', vit.m, vit.mm, 'magicka'], ['f', vit.f, vit.fm, 'fatigue']]) {
      if (v == null || max == null) continue;
      const P = L[which];
      // as _pools: a report from before the page applied the last cast's verdict settles no magicka
      if (which === 'm' && vit.cv != null && vit.cv !== (P.castN ?? 0)) continue;
      const unseen = this._poolUnseen(P, w);
      if (unseen === null) continue;
      P.round = this._poolBook(L, seat).round[which];
      const most = poolMaxOf(seat, which);
      if (most != null && max > most && !P.maxPast) {
        P.maxPast = true;
        this.room.log(`vitals: ${seat.name ?? '?'} in ${this.room.key} shows ${Math.round(max)} ${name} at most, past the ${Math.round(most)} its record holds`);
      }
      P.max = most == null ? max : Math.max(most, Math.min(max, most * VIT_PVE.maxSlack));
      this._poolAccrue(P, which, nowMs);
      const want = v - unseen - (P.owed ?? 0);
      if (!P.heard) {
        P.heard = true;
        P.credit = P.max * this.bankShare;
        P.v = Math.max(0, Math.min(want, P.max));
      } else if (want > P.v) {
        const rise = want - P.v;
        // a rise the credit cannot pay may be a rest's, as health's may (_rested), with health standing full
        if (rise > P.credit) this._rested(L, seat, L.restAt, nowMs);
        const paid = Math.min(rise, P.credit, Math.max(0, P.max - P.v));
        P.credit -= paid;
        P.v += paid;
        if (P.v > 0) P.out = false;
        if (rise > paid) this._poolPast(L, seat, which, rise - paid);
      } else {
        // a fall: for magicka, the payment of a cast the page has begun, as _pools has it
        if (which === 'm' && want < P.v) [P.pre, P.preAt] = [this._prepaid(P, nowMs) + (P.v - want), nowMs];
        // for fatigue, what its body's steps owe (exerted)
        if (which === 'f' && want < P.v) this._paidBy(P, P.v - Math.max(0, want), nowMs);
        P.v = Math.max(0, want);
      }
      if (which === 'f') this._dueLapse(L, seat, nowMs);
    }
  }

  /**
   * One replayed step of the seat's body (poolDue.js, from seatEvents.js tallyMotion). Under GS_VITALS=all the
   * fatigue the game's own band charges for it is due (DFU PlayerEntity.cs: a minute's loss and a jump's), paid by
   * the falls the page reports. One no fall paid in VIT_DUE_MS comes off the credit, and what that lacks is cut: a page
   * that runs and loses nothing shows the loss it owed.
   */
  exerted(seat, m, dt, nowMs = this.room.nowMs) {
    const L = seat.vitals;
    if (!this.cutPools || !L || L.seat !== seat || L.dead || !L.f.heard) return;
    const P = L.f;
    P.swim = !!m.swimming;
    P.x ??= exertion();
    const n = stepDue(P.x, m, dt, this._poolBook(L, seat).loss);
    if (n > 0) {
      // a fall the page reported first pays it
      if (nowMs - (P.fellAt ?? -Infinity) > VIT_DUE_MS) P.fell = 0;
      const paid = Math.min(n, P.fell ?? 0);
      P.fell = (P.fell ?? 0) - paid;
      if (n > paid) (P.dues ??= []).push(nowMs, n - paid);
    }
    this._dueLapse(L, seat, nowMs);
  }

  /** A fall of `n` fatigue the page reported: it pays the oldest dues, and what is left waits to pay the next. */
  _paidBy(P, n, nowMs) {
    const dues = (P.dues ??= []);
    while (n > 0 && dues.length) {
      const take = Math.min(n, dues[1]);
      dues[1] -= take;
      n -= take;
      if (dues[1] <= 0) dues.splice(0, 2);
    }
    if (n > 0) [P.fell, P.fellAt] = [(nowMs - (P.fellAt ?? -Infinity) > VIT_DUE_MS ? 0 : (P.fell ?? 0)) + n, nowMs];
  }

  /** The dues no fall paid in VIT_DUE_MS: off the credit, and what it lacks off the count and cut from the page. */
  _dueLapse(L, seat, nowMs) {
    const P = L.f;
    const dues = P.dues ?? [];
    let n = 0;
    while (dues.length && nowMs - dues[0] > VIT_DUE_MS) n += dues.splice(0, 2)[1];
    if (!(n > 0)) return;
    const paid = Math.min(n, P.credit);
    P.credit -= paid;
    const cut = Math.min(n - paid, P.v);
    if (!(cut > 0)) return;
    P.v -= cut;
    P.unpaid = (P.unpaid ?? 0) + cut;
    P.unpaidN = (P.unpaidN ?? 0) + 1;
    if (P.unpaidN === 1) this.room.log(`vitals: ${seat.name ?? '?'} in ${this.room.key} moved and lost none of the ${Math.round(cut)} fatigue the game's band charges: cut`);
    this._poolSend(L, seat, 'f', cut);
  }

  /** A pool's rise past what the server can account for: cut once the cuts gather to VIT_CUT_MIN, as health's are. */
  _poolPast(L, seat, which, n) {
    const P = L[which];
    P.past += n;
    if (P.pastN++ === 0) this.room.log(`vitals: ${seat.name ?? '?'} in ${this.room.key} rose ${Math.round(n)} ${which === 'm' ? 'magicka' : 'fatigue'} past what the server can account for: cut`);
    notePast(P, this.room.nowMs, n);
    this._poolSend(L, seat, which, n);
  }

  /** What a pool's page holds past the count, owed until it gathers to VIT_CUT_MIN and then sent as a cut. */
  _poolSend(L, seat, which, n) {
    const P = L[which];
    P.owed = (P.owed ?? 0) + n;
    if (P.owed < VIT_CUT_MIN) return;
    const c = Math.round(P.owed * 100) / 100;
    P.owed = 0;
    P.cut = (P.cut ?? 0) + c;
    P.cuts = (P.cuts ?? 0) + 1;
    tell('vitals', which === 'm' ? 'magicka-cut' : 'fatigue-cut', seat, { cut: c, left: P.v, max: P.max });
    const w = this._word(L, 0);
    P.log ??= [];
    P.log.push(w, c);
    if (P.log.length > VIT_LOG_KEPT * 2) P.log.splice(0, 2);
    seat.send?.({ t: 'vit', w, [which === 'm' ? 'cm' : 'cf']: c });
  }

  /** The cuts of a pool its page has not applied by word `w`; null when the log no longer holds them. */
  _poolUnseen(P, w) {
    const log = P.log ?? [];
    let sum = 0;
    for (let k = log.length - 2; k >= 0 && log[k] > w; k -= 2) sum += log[k + 1];
    return log.length && w < log[0] - 1 && log.length >= VIT_LOG_KEPT * 2 ? null : sum;
  }

  /** The seat's count for its leave line, or '' for one never counted. */
  summary(seat) {
    const L = seat.vitals;
    if (!L || this.ledgers.get(L.key) !== L) return '';
    const parts = [];
    if (L.pastN) parts.push(`${L.pastN} rises past the count (${Math.round(L.past)} health, ${Math.round(L.pastMost)} at most)`);
    if (L.cuts) parts.push(`${L.cuts} cuts (${Math.round(L.cut)} health)`);
    if (L.claimsPastN) parts.push(`${L.claimsPastN} claims past the record (${Math.round(L.claimsPast)} health, ${L.savesDenied} saves)`);
    if (L.deaths) parts.push(`${L.deaths} deaths`);
    if (this.refuseRise && L.unheard) parts.push(`${L.unheard} rises refused`);
    if (L.would) parts.push(`${L.would} deaths it would have called`);
    if (L.m.pastN || L.m.short) parts.push(`magicka ${Math.round(L.m.past)} past the count, ${L.m.short} casts past it`);
    if (L.f.pastN) parts.push(`fatigue ${Math.round(L.f.past)} past the count`);
    if (L.f.unpaidN) parts.push(`fatigue ${Math.round(L.f.unpaid)} the band charged and the page did not lose`);
    if (L.m.cuts || L.f.cuts) parts.push(`${(L.m.cuts ?? 0) + (L.f.cuts ?? 0)} pool cuts (${Math.round(L.m.cut ?? 0)} magicka, ${Math.round(L.f.cut ?? 0)} fatigue)`);
    const refused = Object.entries(L.refused).map(([k, n]) => `${n} ${k}`).join(', ');
    if (refused) parts.push(`refused while out: ${refused}`);
    return parts.join(', ');
  }
}

