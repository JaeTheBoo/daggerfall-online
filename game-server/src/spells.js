// A dungeon's spells on the game server. A seat's cast is judged here from its record's book and landed on the room's
// foes; what lingers on a foe runs its rounds here; and a foe that casts decides and casts here. Each rule is the
// client's own module run on the server's bodies: the cost, the touch and the area, the save chain and the effects.
// A missile flies on the room's flight core (spellFlight.js), which hands each landing back here (`landAt`, `foeLandAt`).
import { calculateCastCost, castSchool } from '../../src/systems/spellcost.js';
import { applySpell, isSpellReflectionEffect, isComprehendLanguages, rollDuration, chanceValue } from '../../src/systems/effects.js';
import { isCreateItem, isIdentifyEffect } from '../../src/systems/effects.js';
import { identifyRefund } from '../../src/systems/spell/identifyRefund.js';
import { tellSpellLanded, schoolMult } from '../../src/systems/spell/spellPower.js';
import { castHelpOf, helpedRounds } from '../../src/systems/spell/spellHelp.js';
import { sentBack } from '../../src/systems/specialGems/reflectGem.js';
import { gemGuarded, gemReflects, gemsSpellHurt, gemWorn } from './seatGems.js';
import { dice100 } from '../../src/combat/formulas.js';
import { near } from '../../src/systems/loot/foeReach.js';
import { DURABILITY_LOSS_ON_USE } from '../../src/systems/enchantments.js';
import { servedRecord } from '../../src/systems/ownPowers.js';
import { pickTouchTarget, sweepFoes, sphereOverlapsCapsule, EXPLOSION_RADIUS, TOUCH_RANGE, PLAYER_BODY_RADIUS, MISSILE_SPEED, MISSILE_LIFESPAN_S } from '../../src/systems/spellcast.js';
import { allyCastable } from '../../src/systems/allyCast.js';
import { castingLevel } from '../../src/systems/mentorMode.js';
import { runMagicRoundsFor, CLASSIC_MINUTES_PER_SECOND } from '../../src/systems/worldTick.js';
import { killDrainedFoe, spellOnFoe } from '../../src/systems/spell/instantDeath.js';
import { drainFoeFatigue, restoreFoeFatigue } from '../../src/characters/enemy/foeFatigue.js';
import { blowTaken } from '../../src/systems/blowTaken.js';
import { assignEnemySpells } from '../../src/systems/enemySpells.js';
import { silenceBlocksCast } from '../../src/systems/mysticism.js';
import { EnemyCaster, hasMagickaToCast } from '../../src/characters/enemy/enemyCasting.js';
import { CAST_RECOVER_S } from '../../src/combat/fpsSpellCasting.js';
import { CAST_RATE_MAX } from '../../src/systems/castSpeed.js';
import { CAPSULE_HEIGHT, EYE_HEIGHT } from '../../src/player/motor.js';
import { GS_GAIN_MAX } from '../../src/net/gsWire.js';
import { take } from './bucket.js';
import { unveil } from './seatConceal.js';
import { stockSheet } from './character.js';
import { bookKey, carriedSpell } from './spellBook.js';
import { asSeat } from './seatRolls.js';
import { castTold, inCrowd } from './seatPowers.js';
import { castPayment, payCast } from './castPayment.js';
import { ledFatigueDrain } from './ledFoes.js';
import { usedItem, liveTrap } from './itemSpells.js';
import { VIT_ALLY_M } from './seatVitals.js';
import { tallyCast, noteChallenge, tellSoul } from './seatEvents.js';
import { DWARVEN_DRAGON_ID } from '../../src/characters/dwarvenDragonId.js';
import { SeatMagic, SPELL_WORD } from './seatMagic.js';
import { heldEffects, ownCasts } from './recordCasts.js';
import { BookWaits } from './bookWaits.js';
import { withSpellLanding } from './balanceLog.js';
import { bodyBurns } from './downBody.js';
import { bodyStruck, bodyRounds } from './killPay.js';

/** The quickest one cast follows another: the cast's recovery at the fastest cast speed. */
export const CAST_FLOOR_S = CAST_RECOVER_S / CAST_RATE_MAX;
/** Casts a seat may bank, so a cast that comes a little early after a slow one still stands. */
export const CAST_BANK = 2;
/** How far a client's eye may stand from the eye of the body the server believes. */
export const EYE_SLACK_M = 1;
/** A magic round: one classic minute, as the client's clock runs it. */
export const ROUND_MS = 1000 / CLASSIC_MINUTES_PER_SECOND;
/** The most rounds one step catches up after a stall. */
export const ROUNDS_AT_ONCE = 12;
/** How near a foe's feet must stand to a touch's eye to be tried: the reach, the body and a trail's walk. */
const TOUCH_NEAR_M = TOUCH_RANGE + 4;
/** A sight line's end above a seat's feet, as the room's own sight lines run. */
const CHEST_M = 1;
/** How long a foe's spell the server reflected off a seat waits for the seat's client to say its chain reached the reflection. */
export const REFLECT_WINDOW_MS = 5000;
/** The reflected spells kept per seat for its client's word to answer. */
const SENT_SPELLS_KEPT = 8;
/** How a path rider's blow lands on a foe, for its boss traits: a spell of no element. */
const RIDER_BLOW = Object.freeze({ kind: 'spell' });
/** What the balance log names a rider's blow and a spell's round by (balanceLog.js sourceOf). */
const RIDER_SOURCE = Object.freeze({ rider: true });
const ROUND_SOURCE = Object.freeze({ round: true });
/** The outcome words that keep a foe's spell off its seat whole. */
const TURNED_ASIDE = SPELL_WORD.resisted | SPELL_WORD.absorbed | SPELL_WORD.reflected | SPELL_WORD.failed;

/** A foe's spell's outcome word (seatMagic.js land, `o`) as the balance log counts it. @param {number | undefined} word */
const foeSpellOutcome = (word = 0) => ({
  landed: !(word & TURNED_ASIDE),
  resisted: word & SPELL_WORD.resisted ? 1 : 0,
  reflected: word & SPELL_WORD.reflected ? 1 : 0,
  absorbed: word & SPELL_WORD.absorbed ? 1 : 0,
});
/** How long a room keeps a character's spell state once it is not heard of, and its judged reflection has ended. */
export const SPELL_MEMORY_MS = REFLECT_WINDOW_MS;
/** The most characters' spell state a room keeps; past it the least lately heard goes first. */
export const SPELL_MEMORY_MOST = 256;
/** How long an Identify's passes or a Create Item's piece stay owed after the cast or the last pass: a window's life. */
export const SPELL_OWED_MS = 10 * 60_000;
/** The releases of gifts kept per seat for a `gift` frame to name. */
const GIFTS_KEPT = 8;
/** How long a release waits for its `gift` frame: a missile's whole flight, and a frame's lag. */
export const GIFT_WINDOW_MS = MISSILE_LIFESPAN_S * 1000 + 2000;
/** How far apart two held foes one blast reached may stand: a blast's width, and room for where each was believed. */
export const REACHED_WIDTH_M = 2 * EXPLOSION_RADIUS + 4;

/** The key a seat's spell state is kept by: its account and its record's character, or the seat alone. */
const casterKeyOf = (seat) => (seat.account == null ? seat : `${seat.account}\n${seat.ci ?? ''}`);

/** When the server first saw each record's sheet: a Spell Reflection the record saved runs its rounds from then. */
const opened = new WeakMap();
/** Notes the time a seat's sheet opened, if it had none; answers the time it holds. */
export function sheetOpened(sheet, nowMs) {
  let at = opened.get(sheet);
  if (at === undefined) opened.set(sheet, (at = nowMs));
  return at;
}

/** A self cast's Spell Reflection chance, as the client's landing freezes it: its school past 100 on the caster. */
function ownWardChance(sheet, spell, e, level) {
  const chance = chanceValue(e, level);
  const k = schoolMult(sheet, sheet, castSchool(sheet, spell, e), { self: true });
  return k !== 1 ? Math.min(100, Math.round(chance * k)) : chance;
}

/** How many rounds an effect lasts that the record casts, on itself or on a mate. */
const castRounds = (sheet, e, level) => helpedRounds(e, rollDuration(e, level), castHelpOf(sheet).longer);

/** Whether effect `e` is of the kind an entry names: the two kinds the server reads off a record's saved entries. */
const ofKind = (kind, e) => (kind === 'spellReflection' ? isSpellReflectionEffect(e) : isComprehendLanguages(e));

/**
 * The most the record casts of `kind` on itself at its casting level, its chance and its rounds (recordCasts.js
 * ownCasts). A saved entry is the page's word, so it holds no more than this; a ward's chance is its school's past
 * 100, as a self cast freezes it.
 */
function ownCap(sheet, kind, std) {
  const level = castingLevel(sheet);
  const cap = { chance: 0, rounds: 0 };
  for (const spell of ownCasts(sheet, std)) {
    for (const e of spell?.effects ?? []) {
      if (!e || !ofKind(kind, e)) continue;
      cap.chance = Math.max(cap.chance, kind === 'spellReflection' ? ownWardChance(sheet, spell, e, level) : chanceValue(e, level));
      cap.rounds = Math.max(cap.rounds, castRounds(sheet, e, level));
    }
  }
  return cap;
}

/**
 * A `kind` entry the record saved that still runs at `nowMs`, its chance and rounds held to what the record casts on
 * itself (ownCap, `std` SPELLS.STD by index): the first of the seat's own (no gift, no duel), which a recast renews,
 * or the best of any. Its rounds run from the time the server first saw the sheet. Answers `{ chance, until }`, or null.
 */
function savedEntry(sheet, kind, nowMs, std, own = false) {
  let best = null;
  let cap = null;
  for (const a of sheet.activeEffects ?? []) {
    if (a?.kind !== kind || a.ended || a.heldItem || (own && (a.bundleAlly || a.bundleDuel))) continue;
    cap ??= ownCap(sheet, kind, std);
    const rounds = Math.min(cap.rounds, Number.isFinite(a.roundsRemaining) ? a.roundsRemaining : 0);
    const entry = { chance: Math.min(cap.chance, Number.isFinite(a.chance) ? a.chance : 0), until: sheetOpened(sheet, nowMs) + rounds * ROUND_MS };
    if (nowMs >= entry.until) continue;
    if (own) return entry;
    if (!best || entry.chance > best.chance) best = entry;
  }
  return best;
}

/** A judged entry `t` (`{ chance, until }`) that a like-kind cast lands on: a live one renews its rounds and its chance stands (effects.js renewRounds), else it holds `start`'s. */
function renew(t, rounds, nowMs, start) {
  if (nowMs >= t.until) Object.assign(t, start());
  t.until = Math.max(t.until, nowMs + rounds * ROUND_MS);
}

/** The spell a cast names in a book: the one at its place when the key agrees, else the first with its key, else null. */
export function bookSpell(book, k, h) {
  if (!Array.isArray(book)) return null;
  if (book[k] && bookKey(book[k]) === h) return book[k];
  return book.find((spell) => spell && bookKey(spell) === h) ?? null;
}

/** The middle of a foe's body, where its cast leaves from. */
const centreOf = (f) => [f.ai.feet[0], f.ai.feet[1] + (f.ai.centreOffset ?? (f.ai.height ?? CAPSULE_HEIGHT) / 2), f.ai.feet[2]];
/** What a landing took off a foe, never past the health it had: the client's own measure for a rider. */
const tookOf = (r, before) => {
  const d = Number.isFinite(r?.damage) ? r.damage : 0;
  return Number.isFinite(before) ? Math.max(0, Math.min(d, before)) : d;
};
export class RoomSpells {
  /** @param {any} room the RoomFoes whose foes the spells land on. */
  constructor(room) {
    this.room = room;
    /** SPELLS.STD by index, as the client's loader reads it: a foe's book comes from it. Null until the room stands. */
    this.book = null;
    /** The door its missiles fly through (spellFlight.js): `spell({ seat, shot, land })` and `foeSpell(...)`. Null in a
     *  room with no flight core: there a seat's missile flies nowhere and no foe casts at range. */
    this.flight = null;
    /** Per character (casterKeyOf): its cast bank, its counts, its judged reflection and the foes' spells the server
     *  lately reflected off it, the least lately heard first. Its magicka is the room's count's (seatVitals.js). */
    this.seats = new Map();
    /** Each seat by the sheet it casts from, so a round names the seat whose effect it is. */
    this.casters = new WeakMap();
    /** The foes that hold an effect. Only they run rounds, so a room with none pays nothing. */
    this.held = new Set();
    this.minute = 0;
    this.roundAt = -Infinity;
    /** Each Soul Trap a seat's spell laid, by its effect: the seat the soul goes to when the foe dies (`fell`). */
    this.traps = new WeakMap();
    /** The seats' live magic (seatMagic.js): the wards and the buffs on each. Null until the room keeps it. */
    this.magic = null;
    /** Whether the server lands a foe's spell on a seat itself (GS_FOE_SPELLS). Else the seat's page does. */
    this.landsFoes = false;
    /** The casts whose spell a seat's book does not hold yet, waiting while its record is read again. */
    this.waits = new BookWaits(this);
  }

  /** From here the server keeps what a seat's own casts, its mates' gifts and its bottles lay on it. */
  keepsSeats() {
    this.magic ??= new SeatMagic({ rolls: () => this.room.rolls(), std: () => this.book, openedOf: sheetOpened, vitals: this.room.vitals, roundMs: ROUND_MS, log: this.room.log, room: this.room.key });
  }

  /** GS_FOE_SPELLS=server: from here a foe's spell lands on the server's own target for the seat it meets. */
  landsOnSeats() {
    this.keepsSeats();
    this.landsFoes = true;
  }

  /**
   * The seat's spell state, kept by its character, so a socket that joins again finds its bank and the reflection it
   * cast as it left them. A room forgets a character not heard of for SPELL_MEMORY_MS once its judged reflection ended.
   */
  _seat(seat, nowMs) {
    const key = casterKeyOf(seat);
    let s = this.seats.get(key);
    if (s) this.seats.delete(key);
    else {
      this._forget(nowMs);
      s = { bank: { n: CAST_BANK, at: nowMs }, cast: 0, landed: 0, refused: 0, past: 0, waited: 0, sent: [], gifts: [], mirror: { chance: 0, until: -Infinity }, mateMirror: { chance: 0, until: -Infinity }, tongue: { chance: 0, until: -Infinity }, mateTongue: { chance: 0, until: -Infinity }, unreflected: 0, struck: 0, unheld: 0, worn: 0, uses: new WeakMap(), heardMs: nowMs };
    }
    s.heardMs = Math.max(s.heardMs, nowMs);
    this.seats.set(key, s);
    return s;
  }

  /**
   * The characters not heard of for SPELL_MEMORY_MS whose judged reflection ended and who are owed nothing let go, and
   * the least lately heard past SPELL_MEMORY_MOST. A caster browsing a window is quiet, so what it owes outlasts that.
   */
  _forget(nowMs) {
    for (const [key, s] of this.seats) {
      const live = nowMs < s.mirror.until || nowMs < s.mateMirror.until || nowMs < s.tongue.until || nowMs < s.mateTongue.until;
      const owed = (s.idfy != null || s.conj?.length > 0) && nowMs - s.owedMs <= SPELL_OWED_MS;
      if (this.seats.size < SPELL_MEMORY_MOST && (nowMs - s.heardMs <= SPELL_MEMORY_MS || live || owed)) break;
      this.seats.delete(key);
    }
  }

  _refuse(s, why) {
    s.refused++;
    return { refused: why };
  }

  /**
   * A seat's cast, as its `cast` frame names it (gsWire.js readGsCast): the spell at `k` in its record's book with the
   * key `h`, aimed down `d` from the eye `e`. A curse's spell granted since the record was read is the one the frame
   * carries (spellBook.js carriedSpell), counted and logged as past the record. A seat with no record casts nothing.
   * A missile in a room full of others' flights is refused first, before the bank or the count is touched. The cast
   * must come no quicker than the cast floor allows, and its cost comes off the seat's magicka count (seatVitals.js),
   * which counts and logs a cast past it and refuses none. Self lands nothing here, nor a touch whose frame says it
   * met a body the server does not run (`o`), nor a gift to a party mate (`a`); a heal in either is credited to the
   * one it healed. Touch and area land now, and a missile goes to the flight core. Each landing of one cast shares
   * one token, `{ cost }`, as the client's release does. An item's cast names its piece (`it`): the record, or the
   * room's grant since, must hold that piece with that Cast When Used spell, and it is free (`_use`). A spell its
   * book does not hold may be one made or bought since the record was read: the cast waits while the record is read
   * again (bookWaits.js), and its word goes once it is judged. With `waited` it waited already, and with `ahead` its
   * heals were credited as it waited. Answers `{ landed }`, `{ flew }`, `{ held }` or `{ refused }`.
   * @param {any} seat @param {any} cast @param {number} [nowMs] @param {{ waited?: boolean, ahead?: boolean }} [how]
   */
  cast(seat, cast, nowMs = this.room.nowMs, how = {}) {
    const told = { c: 0 };
    const out = this._cast(seat, cast, nowMs, told, how);
    if (out?.held) return out;
    if (out?.refused) this.room.vitals.castRefused(seat, nowMs);
    // the cast's word goes to its seat at once: what it cost on the server's count, or that it was refused
    const m = this.room.vitals.castRead(seat, cast.n, nowMs);
    seat.send?.({ t: 'spell', n: cast.n, c: told.c, ...(m != null ? { m } : {}), ...(out?.refused ? { no: 1 } : {}) });
    return out;
  }

  /** The cast itself (cast, above). `told.c` takes the magicka it cost. */
  _cast(seat, cast, nowMs, told, how) {
    const s = this._seat(seat, nowMs);
    const m = seat.shadow?.anchored ? seat.shadow.motor : null;
    if (!m) return this._refuse(s, 'no body');
    // a Resurrect at a fallen mate's body: the count hears it, whatever comes of the cast itself
    if (cast.rz) this.room.vitals.raised(seat, m.pos, nowMs);
    const item = cast.it ? usedItem(seat.sheet, cast.it, (uid) => this.room.shots?.grantedPiece(seat, uid)) : null;
    if (cast.it && !(item && this.book?.get(cast.it.s))) return this._unheld(seat, s);
    const book = seat.sheet?.spells;
    let spell = item ? this.book.get(cast.it.s) : bookSpell(book, cast.k, cast.h);
    const place = item ? -1 : spell ? book.indexOf(spell) : cast.k;
    const carried = !spell && servedRecord(seat.sheet);
    if (carried) spell = carriedSpell(cast, cast.h, this.book);
    if (!spell && !how.waited && this.waits.hold(seat, cast, nowMs)) {
      s.waited++;
      return { held: true };
    }
    if (!spell) return this._refuse(s, 'not in the book');
    const ranged = !cast.a && (spell.rangeType === 2 || spell.rangeType === 4);
    if (ranged && this.flight?.refuses?.(seat)) return this._refuse(s, 'a room full of missiles');
    if (!take(s.bank, nowMs, 1 / CAST_FLOOR_S, CAST_BANK)) return this._refuse(s, 'too soon');
    if (carried && s.past++ === 0) this.room.log(`spells: ${seat.name ?? '?'} in ${this.room.key} cast ${spell.name || spell.index}, past its record's book`);
    // a cast the seat's magicka count cannot pay for is refused where the server holds the count: it lands nothing
    const cost = item ? 0 : calculateCastCost(spell, seat.sheet, { online: true }).sp;
    const payment = item ? null : castPayment(this.room.vitals, seat, spell, cost, nowMs);
    if (!item && !payment) return this._refuse(s, 'no magicka');
    // a seat the server holds silenced casts nothing that costs magicka, as its page's own rule has it
    if (!item && this.magic?.silenced(seat)) {
      // its page cast through a silence it does not show: what lingers is said again before the refusal, so the
      // page knows why and holds its next cast itself
      this.magic.welcomed(seat);
      return this._refuse(s, 'silenced');
    }
    const worn = s.worn;
    const token = { cost: item ? this._use(seat, s, item) : cost };
    if (payment) payCast(this.room.vitals, seat, cost, payment, nowMs);
    // the cast's number rides its token to each landing, for the landing's word to its seat
    token.n = cast.n;
    told.c = token.cost;
    if (seat.sheet) castTold(seat.sheet, spell, token.cost);
    s.cast++;
    // the Identify window is shut before its caster can cast again, so the passes it was held for end here
    s.idfy = null;
    tallyCast(seat, spell, nowMs, s.worn === worn);
    const level = castingLevel(seat.sheet);
    if (cast.a) return { landed: this._ally(seat, spell, level, cast.a, nowMs) ? 1 : 0 };
    if (cast.on) return { landed: this._reached(seat, s, spell, level, place, token, cast.on, m.pos) };
    if (spell.rangeType !== 0 && allyCastable(spell)) this._gives(seat, s, cast.n, spell, level, m.pos, nowMs);
    const eye = this._eye(m.pos, cast.e);
    if (spell.rangeType === 0) {
      this.room.vitals.healCast(seat, spell, level, seat, nowMs, !!how.ahead);
      this.magic?.selfCast(seat, spell, level, nowMs);
      return this._self(seat, s, spell, level, nowMs, !item);
    }
    if (spell.rangeType === 1 && cast.o) return { landed: 0 };
    if (spell.rangeType === 1) {
      const f = this._touch(eye, cast.d);
      // a touch that meets no foe is a cast all the same: spent, as its page spent it, and it lands on nothing
      if (!f) return { landed: 0 };
      this._strike(f, seat, spell, level, place, token);
      s.landed++;
      return { landed: 1 };
    }
    if (spell.rangeType === 3) {
      const struck = sweepFoes(eye, EXPLOSION_RADIUS, this._live()).filter((f) => this.room._clear(m.pos, f.ai.feet));
      for (const f of struck) this._strike(f, seat, spell, level, place, token);
      s.landed += struck.length;
      return { landed: struck.length };
    }
    if (!ranged) return this._refuse(s, 'no range');
    // A cell and a building have no ground of the server's to fly a missile over. Its page flies it, and says whom
    // it reached: a mate by `gift`, a held foe by `on`.
    if (!this.flight?.spell || !this._hasGround()) return { flew: false };
    const shot = { n: cast.n, spell, level, place, token, from: eye, dir: cast.d };
    return { flew: !!this.flight.spell({ seat, shot, land: (hit) => this.landAt(seat, shot, hit) }) };
  }

  /**
   * A seat's self cast, which its client lands. A Spell Reflection in it is judged as the client's landing keeps one
   * (effects.js renewRounds): onto a live one of the seat's own, judged here or saved on its record, it renews the
   * rounds and the chance stands; else it holds the chance the cast froze, for the cast's rounds. `paid` is whether
   * the cast was paid in magicka.
   */
  _self(seat, s, spell, level, nowMs, paid = true) {
    for (const e of spell.effects ?? []) {
      // a Create Item the server saw land is one piece its seat may pick, for the rounds its page's picker reads
      if (e && isCreateItem(e)) (s.conj ??= []).push(Math.max(0, rollDuration(e, level) - 1));
      // and an Identify holds its window's passes at the chance the cast froze, each at the price the window charges:
      // the cast's magicka paid the first (Identify.cs IdentifySpellCost)
      if (e && isIdentifyEffect(e)) s.idfy = { chance: chanceValue(e, level), cost: identifyRefund(spell, e, seat.sheet, { online: true }), paid };
      if (e && (isCreateItem(e) || isIdentifyEffect(e))) s.owedMs = nowMs;
      if (e && isComprehendLanguages(e)) this._tongue(seat, s, e, level, nowMs);
      if (!e || !isSpellReflectionEffect(e)) continue;
      const rounds = castRounds(seat.sheet, e, level);
      if (rounds <= 0) continue;
      renew(s.mirror, rounds, nowMs, () => savedEntry(seat.sheet, 'spellReflection', nowMs, this.book, true) ?? { chance: ownWardChance(seat.sheet, spell, e, level), until: -Infinity });
    }
    return { landed: 0 };
  }

  /**
   * One Create Item the seat cast and has not picked yet (`_self`), taken: its rounds, or null for none.
   * @param {any} seat @returns {number | null}
   */
  conjureTaken(seat) {
    const conj = this.seats.get(casterKeyOf(seat))?.conj;
    return conj?.length ? conj.shift() : null;
  }

  /**
   * One pass of the Identify the seat holds (`_self`): its chance, or why it has none. Each pass after the one the
   * cast paid for costs the window's price off the seat's magicka count, refused where the count cannot pay it.
   * @param {any} seat @returns {{ chance: number } | { refused: string }}
   */
  identifyTaken(seat, nowMs = this.room.nowMs) {
    const s = this.seats.get(casterKeyOf(seat));
    const held = s?.idfy;
    if (!held) return { refused: 'no Identify cast' };
    if (!held.paid) {
      if (!this.room.vitals.affords(seat, 'm', held.cost, nowMs)) return { refused: 'no magicka' };
      this.room.vitals.spent(seat, 'm', held.cost, nowMs);
    }
    held.paid = false;
    s.owedMs = nowMs;
    return { chance: held.chance };
  }

  /**
   * A self cast's Comprehend Languages, which the seat's language checks read (seatSenses.js): its chance at the
   * caster's level for its rounds, onto the seat's own live one, judged here or saved, as `_self` lands a ward.
   */
  _tongue(seat, s, e, level, nowMs) {
    const rounds = castRounds(seat.sheet, e, level);
    if (rounds > 0) renew(s.tongue, rounds, nowMs, () => savedEntry(seat.sheet, 'comprehendLanguages', nowMs, this.book, true) ?? { chance: chanceValue(e, level), until: -Infinity });
  }

  /**
   * A cast or a gift that reached the mate `rid`: its heal credited to the mate (seatVitals.js allyCast), and its
   * Comprehend Languages and Spell Reflection kept on the mate's state at the caster's level with no school, apart
   * from the mate's own, as the page never merges a gift with its own cast (effects.js findInc). Answers whether it
   * landed.
   */
  _ally(seat, spell, level, rid, nowMs, near = undefined) {
    if (!this.room.vitals.allyCast(seat, spell, level, rid, nowMs, near)) return false;
    const to = this.room.bodies.find((b) => b.seat !== seat && b.seat.rid === rid)?.seat;
    // its wards and its cure stand on the mate's target, where a foe's spell lands (seatMagic.js)
    if (to) this.magic?.selfCast(to, { ...spell, help: castHelpOf(seat.sheet) }, level, nowMs, true);
    for (const e of to ? (spell.effects ?? []) : []) {
      const kept = !e ? null : isComprehendLanguages(e) ? 'mateTongue' : isSpellReflectionEffect(e) ? 'mateMirror' : null;
      const rounds = kept ? castRounds(seat.sheet, e, level) : 0;
      if (rounds > 0) renew(this._seat(to, nowMs)[kept], rounds, nowMs, () => ({ chance: chanceValue(e, level), until: -Infinity }));
    }
    return true;
  }

  /**
   * The Comprehend Languages chance the server sees on a seat, the best of its sources as the page's check reads its
   * best live one: its own cast and a mate's, as judged here, in their rounds; one the record saved, held to what
   * the record casts on itself; and each worn item that casts one while held.
   */
  tongueChance(seat, nowMs = this.room.nowMs) {
    const s = this.seats.get(casterKeyOf(seat));
    let best = 0;
    for (const t of s ? [s.tongue, s.mateTongue] : []) if (nowMs < t.until) best = Math.max(best, t.chance);
    const sheet = seat.sheet;
    if (!sheet) return best;
    return Math.max(best, savedEntry(sheet, 'comprehendLanguages', nowMs, this.book)?.chance ?? 0, this._heldChance(sheet, isComprehendLanguages));
  }

  /**
   * A release made only of gifts, kept for its `gift` frame. An area of them lands on its caster too, once, at the
   * cast, as a self cast of the same effects (hostMagic.js giveAreaToCaster): its heals are credited now, its wards
   * and its buffs stand on the caster, and its tongue and its reflection are judged.
   */
  _gives(seat, s, n, spell, level, from, nowMs) {
    if (spell.rangeType === 3 || spell.rangeType === 4) {
      this.room.vitals.healCast(seat, spell, level, seat, nowMs);
      const own = { ...spell, rangeType: 0 };
      this.magic?.selfCast(seat, own, level, nowMs);
      this._self(seat, s, own, level, nowMs);
    }
    s.gifts.push({ n, spell, level, from: from.slice(), at: nowMs, flies: spell.rangeType === 2 || spell.rangeType === 4, given: new Set() });
    if (s.gifts.length > GIFTS_KEPT) s.gifts.shift();
  }

  /**
   * A seat's `gift` frame (gsWire.js readGsGift): its release `n` reached the players `as`. Each is credited once a
   * release, where it stands within reach of the release: a missile's flight so far past VIT_ALLY_M. Answers how many.
   */
  gift(seat, gift, nowMs = this.room.nowMs) {
    const s = this._seat(seat, nowMs);
    const r = s.gifts.findLast((g) => g.n === gift.n && nowMs - g.at <= GIFT_WINDOW_MS);
    if (!r) return { given: 0 };
    const reach = VIT_ALLY_M + (r.flies ? (MISSILE_SPEED * Math.max(0, nowMs - r.at)) / 1000 : 0);
    let given = 0;
    for (const rid of gift.as) {
      if (r.given.has(rid) || !this._ally(seat, r.spell, r.level, rid, nowMs, { from: r.from, reach })) continue;
      r.given.add(rid);
      given++;
    }
    return { given };
  }

  /**
   * A missile its page flew, in a room where the server has no ground to fly one over: the held foes the page says
   * the missile, or its blast, reached (`on`). Each is struck by the server's roll if it is held and alive, within a
   * missile's flight of the seat's body, and within a blast's width of the first one struck. A Troll's body that may
   * yet get up is struck as its page strikes one. A spell at one target strikes one. Answers how many it struck.
   */
  _reached(seat, s, spell, level, place, token, on, from) {
    if (spell.rangeType !== 2 && spell.rangeType !== 4) return 0;
    const far = (/** @type {number[]} */ a, /** @type {ArrayLike<number>} */ b) => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);
    let first = null;
    let struck = 0;
    for (const i of spell.rangeType === 2 ? on.slice(0, 1) : on) {
      const f = this.room.rest?.get(i);
      if (!f?.led || (f.dead && !bodyBurns(f)) || far(f.ai.feet, from) > MISSILE_SPEED * MISSILE_LIFESPAN_S) continue;
      if (first && far(f.ai.feet, first) > REACHED_WIDTH_M) continue;
      first ??= Array.from(f.ai.feet);
      if (f.dead) this._strikeBody(f, seat, spell, level);
      else this._strike(f, seat, spell, level, place, token);
      struck++;
    }
    s.landed += struck;
    return struck;
  }

  /**
   * An item's cast, free of magicka: its use comes off the seat's meter of that piece, which starts at the piece's
   * condition in the record or as granted, as CastWhenUsed.cs spends DURABILITY_LOSS_ON_USE a use. A use past that is
   * counted and logged, not refused: a repair since the save is not in the record. Answers the cast's cost, 0.
   */
  _use(seat, state, item) {
    const left = state.uses.get(item) ?? (Number.isFinite(item.currentCondition) ? item.currentCondition : 0);
    if (left <= 0 && state.worn++ === 0) this.room.log(`spells: ${seat.name ?? '?'} in ${this.room.key} used ${item.shortName ?? item.name ?? 'an item'} past its record's condition`);
    state.uses.set(item, Math.max(0, left - DURABILITY_LOSS_ON_USE));
    return 0;
  }

  /** An item's cast from a piece neither the record nor the room's grant holds: refused, counted and logged once. */
  _unheld(seat, state) {
    if (state.unheld++ === 0) this.room.log(`spells: ${seat.name ?? '?'} in ${this.room.key} cast from an item its record does not hold`);
    return this._refuse(state, 'an item its record does not hold');
  }

  /** Whether the room is one the server laid out, and so has the ground a missile flies over: a dungeon. */
  _hasGround() {
    return this.room.level?.dungeon?.blocks?.length > 0;
  }

  /** The eye a cast leaves from: the client's when it stands near the believed body's with no wall between, else the believed body's. */
  _eye(feet, e) {
    const eye = [feet[0], feet[1] + EYE_HEIGHT, feet[2]];
    if (!e || Math.hypot(e[0] - eye[0], e[1] - eye[1], e[2] - eye[2]) > EYE_SLACK_M) return eye;
    return this.room.sees(eye, e) ? e : eye;
  }

  /** The live foes: the layout's and the rest encounters'. */
  _live() {
    const out = [];
    for (const f of this.room.foes) if (!f.dead) out.push(f);
    if (this.room.rest.size) for (const f of this.room.rest.values()) if (!f.dead) out.push(f);
    return out;
  }

  /**
   * The foe a touch from `eye` down `dir` meets, by the client's touch pick, at the foe's feet now or anywhere on its
   * trail (the half second a client's puppet lags it), with no wall between. Null when none is in reach.
   */
  _touch(eye, dir) {
    const bodies = [];
    for (const f of this._live()) {
      const at = f.ai.feet;
      if (Math.hypot(at[0] - eye[0], at[1] - eye[1], at[2] - eye[2]) > TOUCH_NEAR_M) continue;
      const n = Math.min(f.trailN, f.trail.length / 3);
      for (let k = -1; k < n; k++) bodies.push({ dead: false, ai: { feet: k < 0 ? at : f.trail.subarray(k * 3, k * 3 + 3), height: f.ai.height }, foe: f });
    }
    if (!bodies.length) return null;
    return pickTouchTarget(eye, dir, bodies, (c) => this.room.sees(eye, c))?.foe ?? null;
  }

  /**
   * A seat's spell landed on foe `f` through the client's chain (absorption, reflection, resistance, the save), on
   * the server's entity. Its damage lands as the seat's blow, a pacify turns the brain, and a drain marks the seat as
   * the one a drained stat's kill is credited to. A spell the foe reflects goes back to the seat as a `harm` frame
   * naming the seat's own spell at `place` in its book, for its client to land on itself. The paths' riders answer
   * the landing, as on the client, before a pacify turns the brain (`token` the cast's). The landing runs with the
   * seat's own memory of its paths (seatRolls.js asSeat). What a Transfer or a rider gives its caster goes to the seat
   * as one `gain` frame, for its client to land.
   */
  _strike(f, seat, spell, level, place = -1, token = null, via = 'cast') {
    if (f.dead) return null;
    this.casters.set(seat.sheet, seat);
    const sinks = this._sinks(f, seat, seat.sheet, spell.element ?? null, { source: { spell, via } });
    const gain = { health: 0, fatigue: 0, magicka: 0, rider: null, riderN: 0 };
    const caster = { entity: seat.sheet, sinks: { heal: (n) => (gain.health += n), restoreFatigue: (n) => (gain.fatigue += n) } };
    const before = f.entity.health;
    const r = withSpellLanding(
      this.room,
      { seat, target: f, foe: null, spell, via },
      () =>
        inCrowd(this.room, seat, () =>
          asSeat(seat.sheet, () => {
            const landed = applySpell(spellOnFoe(spell, level, f.entity), level, f.entity, sinks, this.room.rolls, caster);
            if (landed) tellSpellLanded({ caster: seat.sheet, target: f.entity, foe: f, spell, r: landed, self: false, took: tookOf(landed, before), cast: token, acts: this._acts(seat, gain) });
            return landed;
          }),
        ),
      (landed) => ({ landed: !!landed, resisted: landed?.resisted, reflected: landed?.reflected, absorbed: landed?.absorbed }),
    );
    noteChallenge(seat, f, this.room.nowMs, this.room);
    if (r?.pacify && !f.entity.pacifyImmune) f.ai.isHostile = false;
    if (r?.drained) f.drainBy = seat;
    const trap = r?.trapAlert === 'trapActive' ? liveTrap(f.entity) : null;
    if (trap) this.traps.set(trap, seat);
    if (r?.reflected && place >= 0) seat.send?.({ t: 'harm', i: f.i, dmg: 0, bk: place, bh: bookKey(spell), sl: level, ...(f.enc ? { xs: 1 } : {}) });
    this._gain(seat, gain);
    this._hold(f, seat);
    // a cast's landing is told to its seat as a blow's verdict is: what it took off the foe's health, for the page's number
    if (token?.n != null) seat.send?.({ t: 'blow', i: f.i, d: Math.max(0, Math.round((before - f.entity.health) * 100) / 100), sp: token.n, ...(f.enc ? { xs: 1 } : {}), ...(r ? {} : { no: 1 }) });
    return r;
  }

  /** A seat's missile met a body that may yet get up (killPay.js): what lasts of its spell runs rounds from now on. */
  _strikeBody(f, seat, spell, level) {
    const landed = bodyStruck(this.room, f, seat, spell, level);
    if (bodyBurns(f)) this._runs(f, f.down.entity);
    return landed;
  }

  /**
   * A seat's weapon's Cast When Strikes spell on `foe`, as its blow or shot lands (itemSpells.js strikeCtx). It lands
   * as the seat's spell does, saves rolled (CastWhenStrikes.cs AssignBundle), at the record's level, as the client's
   * strike casts it. It names no place in the book, so one the foe reflects goes back to no one.
   */
  strikeSpell(seat, foe, spell) {
    this._seat(seat, this.room.nowMs).struck++;
    return this._strike(foe, seat, spell, seat.sheet?.level ?? 1, -1, null, 'strike');
  }

  /**
   * Whose Soul Trap `foe` held as it fell, for its record's `j` and `q` (foes.js `_record`): the seat whose spell laid
   * it, whoever struck the last blow. The trap is rolled here, at the kill, against the chance its cast froze
   * (mysticism.js attemptSoulTrap), and `q` carries the roll settled: 100 taken, 0 failed, so a page that fills its
   * own gem fills it by this roll. The trapper's home hears it and fills the gem it holds (homeServedPieces.js).
   */
  fell(foe) {
    const trap = liveTrap(foe.entity);
    foe.trapBy = (trap && this.traps.get(trap)) ?? null;
    if (!foe.trapBy) return void (foe.trapQ = 0);
    const chance = Math.max(0, Math.min(100, Math.trunc(Number(trap.chance) || 0)));
    const ok = foe.t !== DWARVEN_DRAGON_ID && Math.floor(this.room.rolls() * 100) < chance;
    foe.trapQ = ok ? 100 : 0;
    tellSoul(foe.trapBy, foe, ok);
  }

  /**
   * What a landing gave its caster, as one `gain` frame: health, fatigue and magicka, and a rider's bundle by its path.
   * The seat's count is credited what the frame gives, once. A seat out of the fight is sent none.
   */
  _gain(seat, gain) {
    if (this.room.vitals.out(seat)) return;
    const whole = (n) => Math.min(GS_GAIN_MAX, Math.round(n));
    const frame = { t: 'gain' };
    const health = whole(this.room.vitals.landing(this.room.vitals.ledger(seat), gain.health));
    if (health > 0) frame.h = health;
    if (whole(gain.fatigue) > 0) frame.f = whole(gain.fatigue);
    if (whole(gain.magicka) > 0) frame.m = whole(gain.magicka);
    if (gain.rider) {
      frame.r = gain.rider;
      if (whole(gain.riderN) > 0) frame.rn = whole(gain.riderN);
    }
    if (Object.keys(frame).length < 2) return;
    this.room.vitals.gain(seat, frame);
    seat.send?.(frame);
  }

  /**
   * What a path's rider acts through for a seat's spell (arcanePowers.js pathLanded): the foes near the struck one are
   * the room's live ones in its reach with no wall between, a blow lands as the seat's, and what the rider gives its
   * caster rides the landing's `gain`.
   */
  _acts(seat, gain) {
    const room = this.room;
    const door = { foes: () => this._live(), clear: (a, b) => room._clear(a, b) };
    return {
      near: (struck, metres) => {
        const at = struck?.ai?.feet;
        if (!at) return [];
        const flat = (f) => Math.hypot(f.ai.feet[0] - at[0], f.ai.feet[2] - at[2]);
        return near(door, at, metres, struck.entity)
          .filter((f) => f !== struck)
          .sort((a, b) => flat(a) - flat(b));
      },
      hurt: (f, n) => {
        if (f && !f.dead && n >= 1) room._land(f, seat, n, room.nowMs, RIDER_BLOW, RIDER_SOURCE);
      },
      onMe: (id, magnitude = 0) => {
        gain.rider = id;
        gain.riderN = magnitude;
      },
      heal: (_caster, n) => {
        if (n > 0) gain.health += n;
      },
      mana: (_caster, n) => {
        if (n > 0) gain.magicka += n;
      },
    };
  }

  /** A foe's spell landed on foe `t` (the caster itself for a self spell), as the client lands one foe's spell on another. */
  _strikeFoe(t, f, spell) {
    if (t.dead) return null;
    const caster = { entity: f.entity, sinks: this._sinks(f, null, f.entity, spell.element ?? null) };
    const sinks = t === f ? caster.sinks : this._sinks(t, null, f.entity, spell.element ?? null);
    const r = applySpell(spell, f.entity.level, t.entity, sinks, this.room.rolls, caster);
    if (r?.reflected && t !== f) applySpell(spell, f.entity.level, f.entity, caster.sinks, this.room.rolls, caster, { reflectedCount: 1 });
    this._hold(t, null);
    this._hold(f, null);
    return r;
  }

  /**
   * The sinks a spell on foe `f` lands through, as the client's foe sinks are. Damage at a landing is weighed by what
   * the foe takes (blowTaken) and lands as `seat`'s blow. A round's lands as the blow of the seat that cast its
   * effect, or for an effect a player cast with no seat named, the last seat whose spell stuck to the foe; a foe's
   * effect is no one's. On the `rounds` sinks, a drained stat's kill is the blow of the seat whose drain last took.
   * `source` names the landing's blows for the balance log (foes.js _land); a round's are named a round.
   */
  _sinks(f, seat, striker, element, { rounds = false, source = null } = {}) {
    const e = f.entity;
    return {
      hurt: (n, o) => {
        const round = !!o?.round;
        const d = o?.whole || round ? n : blowTaken(n, striker, e, null, { kind: 'spell', element });
        const by = round ? (o.fromPlayer ? (this.casters.get(o.caster) ?? f.fxBy ?? null) : null) : rounds && o?.whole ? (f.drainBy ?? null) : seat;
        // a spell's damage from a seat ends its normal concealments, as on its page (effects.js handleAttackFromSource)
        if (by && d > 0) unveil(this.room, by, this.room.nowMs);
        this.room._land(f, by, d, this.room.nowMs, { kind: 'spell', element, whole: !!o?.whole }, round || rounds ? ROUND_SOURCE : source);
      },
      heal: (n) => {
        if (n > 0 && !f.dead) e.health = Math.min(e.maxHealth ?? Infinity, e.health + n);
      },
      drainMagicka: (n) => {
        if (n > 0) e.magicka = Math.max(0, (e.magicka ?? 0) - n);
      },
      restoreMagicka: (n) => {
        if (n > 0) e.magicka = Math.min(e.maxMagicka ?? Infinity, (e.magicka ?? 0) + n);
      },
      drainFatigue: (n) => (f.led ? ledFatigueDrain(f, n) : drainFoeFatigue(f, n)), // a led foe's brain is its page's
      restoreFatigue: (n) => restoreFoeFatigue(f, n),
    };
  }

  /** A foe that holds an effect runs rounds from now on, and the seat whose spell stuck is whose blows they land. */
  _hold(f, seat) {
    if (f.dead || !f.entity.activeEffects?.length) return;
    if (seat) f.fxBy = seat;
    this._runs(f, f.entity);
  }

  /** Foe `f`'s rounds run while `entity`, its own or its body's, holds an effect. */
  _runs(f, entity) {
    if (!entity.activeEffects.length) return;
    this.held.add(f);
    if (this.roundAt === -Infinity) this.roundAt = this.room.nowMs + ROUND_MS;
  }

  /**
   * One tick for the foes that hold an effect: each classic minute their rounds run by the client's round rule, and a
   * live stat drained to nothing kills, as the client checks each frame. A foe that holds nothing more, died or left
   * the room drops out; a body that may yet get up runs its own. A room with no such foe returns at once.
   */
  step(nowMs, dt) {
    this.magic?.step(nowMs);
    if (!this.held.size) return;
    let rounds = 0;
    if (nowMs >= this.roundAt) {
      rounds = Math.min(ROUNDS_AT_ONCE, 1 + Math.floor((nowMs - this.roundAt) / ROUND_MS));
      this.roundAt = Math.max(this.roundAt + rounds * ROUND_MS, nowMs);
    }
    const from = this.minute;
    this.minute += rounds;
    for (const f of this.held) {
      if (!this.room.rest.holds(f)) {
        this.held.delete(f);
        continue;
      }
      if (bodyBurns(f)) {
        if (!bodyRounds(this.room, f, from, from + rounds)) this.held.delete(f);
        continue;
      }
      if (!f.dead) {
        const sinks = this._sinks(f, null, null, null, { rounds: true });
        if (rounds) runMagicRoundsFor(f.entity, from, from + rounds, { sinks, rolls: this.room.rolls });
        if (!f.dead) killDrainedFoe(f.entity, sinks, dt);
      }
      if (f.dead || !f.entity.activeEffects?.length) this.held.delete(f);
    }
    if (!this.held.size) this.roundAt = -Infinity;
  }

  /** A foe built with its kind's spells and magicka, as the client's build gives them, and a caster when it has any. */
  arm(foe) {
    foe.castN = 0;
    foe.castIdx = 0;
    foe.caster = null;
    if (!this.book) return;
    assignEnemySpells(foe.entity, this.book);
    if (foe.entity.spells?.length) foe.caster = new EnemyCaster(foe.entity, this.room.rolls);
  }

  /** The motor's two spell questions, as the client's build wires them. Only a flight core casts at range. */
  motorDeps(entity, foeOf) {
    return {
      canCastRangedSpell: () => !!this.flight?.foeSpell && !!foeOf()?.caster?.canCastRangedSpell(),
      hasMagickaToCast: () => hasMagickaToCast(entity),
    };
  }

  /**
   * A caster's choice, made in its tactics scope after its attack steps, as the client's frame makes it: at the seat
   * it hunts. The chooser casts no spell whose effects all stand on its target already. Where the server lands a
   * foe's spell that target is the seat's live one (seatMagic.js), so a hold the server keeps is not cast again. Else
   * it is the record's sheet, since only the page knows what a foe's spell left.
   */
  decide(f, body, dt) {
    body.seat.sheet ??= stockSheet();
    const target = this.landsFoes ? this.magic.of(body.seat, this.room.nowMs).target : body.seat.sheet;
    const dec = f.caster.update(dt, f.ai, f.attack, body.feet, target);
    if (dec) this._foeCast(f, dec.spell, body.seat);
  }

  /**
   * A foe's cast, as castEnemySpell runs it: the silence gate, the price off the seat it aims at, the foe's magicka
   * spent, and the cast streamed (`c`, `s`) for every client's one-shot. Self lands on the foe; touch is the touch pick
   * from the foe's middle at the seat; an area around it meets every body in the sphere with no wall between. A seat
   * it meets is told by a `harm` frame naming the spell, which its client lands. A ranged spell with no flight core,
   * or one the flights refuse, is let go: nothing spent, nothing streamed.
   */
  _foeCast(f, spell, seat) {
    const ranged = spell.rangeType === 2 || spell.rangeType === 4;
    if ((ranged && !this.flight?.foeSpell) || silenceBlocksCast(f.entity)) return;
    const from = centreOf(f);
    if (ranged && !this.flight.foeSpell({ foe: f, seat, spell, level: f.entity.level, from, land: (hit) => this.foeLandAt(f, spell, hit) })) return;
    const cost = calculateCastCost(spell, seat.sheet, { portMods: false, online: true }).sp;
    f.entity.magicka = Math.max(0, (f.entity.magicka ?? 0) - cost);
    f.castN = (f.castN + 1) & 0xffff;
    f.castIdx = spell.index | 0;
    if (spell.rangeType === 0) this._strikeFoe(f, f, spell);
    else if (spell.rangeType === 1) {
      if (this._touchesSeat(from, seat)) this._harm(seat, f, spell);
    } else if (spell.rangeType === 3) this._burst(f, spell, from, f);
  }

  /** Whether a touch from `from` toward the seat's middle meets its body within reach, with no wall between. */
  _touchesSeat(from, seat) {
    const m = seat.shadow?.anchored ? seat.shadow.motor : null;
    if (!m) return false;
    const d = [m.pos[0] - from[0], m.pos[1] + CAPSULE_HEIGHT / 2 - from[1], m.pos[2] - from[2]];
    const len = Math.hypot(d[0], d[1], d[2]) || 1;
    const body = { dead: false, ai: { feet: m.pos, height: CAPSULE_HEIGHT, radius: PLAYER_BODY_RADIUS } };
    return !!pickTouchTarget(from, [d[0] / len, d[1] / len, d[2] / len], [body], (p) => this.room.sees(from, p));
  }

  /**
   * A foe's spell at a seat: one `harm` frame naming the spell and its level, which the seat's client lands. When the
   * server sees a Spell Reflection on the seat it rolls it here, each effect's chance in turn, as DFU's chain meets
   * them, and the frame says whether the spell reflects (`rf`). The gem of Reflect rolls once for the whole spell after
   * it (`rf` 2). One it reflected is kept a while for the seat's word.
   */
  _harm(seat, f, spell) {
    const nowMs = this.room.nowMs;
    noteChallenge(seat, f, nowMs, this.room);
    const s = this._seat(seat, nowMs);
    const chance = this._wardChance(seat, s, nowMs);
    let rf = -1;
    if (chance > 0) {
      rf = 0;
      for (const e of spell.effects ?? []) if (rf === 0 && e && (e.type > -1 || e.key) && dice100(chance, this.room.rolls())) rf = 1;
    }
    if (rf !== 1 && gemWorn(seat, 'reflect')) rf = gemReflects(this.room, seat, f, spell, nowMs) ? 2 : 0;
    if (this.landsFoes) return void this._landed(seat, f, spell, rf, nowMs);
    seat.send?.({ t: 'harm', i: f.i, dmg: 0, sp: spell.index, sl: f.entity.level, ...(f.enc ? { xs: 1 } : {}), ...(rf >= 0 ? { rf } : {}) });
    if (!(rf > 0)) return;
    s.sent.push({ f, spell, whole: rf === 2, at: nowMs });
    if (s.sent.length > SENT_SPELLS_KEPT) s.sent.shift();
  }

  /**
   * A foe's spell the server lands itself (seatMagic.js): a reflected one (`rf` 1, or 2 for the gem's) turns on its
   * caster at once, with no word asked of the page. Otherwise it lands on the seat's target, and what it took comes off
   * the room's count: the health as a blow, with its word and its seed, the magicka and the fatigue from the pools. The
   * `harm` frame says all of it (`dmg`, `sv`), and the page shows it. A spell the seat absorbed gives it magicka by a
   * `gain` after.
   */
  _landed(seat, f, spell, rf, nowMs) {
    const sinks = this._sinks(f, null, f.entity, spell.element ?? null);
    /** @type {any} */
    const frame = { t: 'harm', i: f.i, dmg: 0, sp: spell.index, sl: f.entity.level, ...(f.enc ? { xs: 1 } : {}) };
    if (rf > 0) {
      const back = sentBack(spell, f.entity, rf === 2);
      if (back) applySpell(spell, f.entity.level, f.entity, sinks, this.room.rolls, { entity: f.entity, sinks }, back);
      frame.sv = { o: SPELL_WORD.reflected, fx: this.magic.lingering(this.magic.of(seat, nowMs)) };
    } else {
      // the balance log sums the landing as one blow, its health taken through the count's own harm
      const got = withSpellLanding(
        this.room,
        { seat, target: null, foe: f, spell, via: 'foe' },
        () => {
          const taken = this.magic.land(seat, f, spell, nowMs, sinks);
          taken.dmg = gemGuarded(this.room, seat, f, taken.dmg, 'spell', nowMs);
          if (taken.dmg > 0) gemsSpellHurt(this.room, seat, this.room.vitals.harm(seat, f, taken.dmg, nowMs, frame, true), nowMs);
          return taken;
        },
        (taken) => foeSpellOutcome(taken?.o),
      );
      frame.dmg = got.dmg;
      if (got.m > 0) this.room.vitals.spent(seat, 'm', got.m, nowMs);
      if (got.f > 0) this.room.vitals.spent(seat, 'f', got.f, nowMs);
      frame.sv = { o: got.o, ...(got.m > 0 ? { m: got.m } : {}), ...(got.f > 0 ? { f: got.f } : {}), fx: got.fx };
    }
    this._hold(f, null);
    seat.send?.(frame);
    // what a Spell Absorption gave back follows as a `gain`: the count is credited it, and the page restores it
    const back = this.magic.absorbed(seat);
    if (back > 0) this._gain(seat, { health: 0, fatigue: 0, magicka: back, rider: null, riderN: 0 });
  }

  /**
   * A seat's word that its client's chain reached the reflection the server rolled for foe `back.i`'s spell `back.sp`
   * (gsWire.js readGsReflect). It must answer a `harm` the server reflected (`rf`) for this seat in the last
   * REFLECT_WINDOW_MS, and answers each once. Any other word, for a foe that stands, is refused, counted and logged
   * once. The spell then lands on its caster, as the client's reflection lands one. Answers whether it landed.
   */
  reflect(seat, back, nowMs = this.room.nowMs) {
    const s = this._seat(seat, nowMs);
    const f = back.xs ? this.room.rest.get(back.i) : this.room.foes[back.i];
    if (!f || f.dead) return false;
    const at = s.sent.findIndex((x) => x.f === f && x.spell.index === back.sp && nowMs - x.at <= REFLECT_WINDOW_MS);
    if (at < 0) {
      if (s.unreflected++ === 0) this.room.log(`spells: ${seat.name ?? '?'} in ${this.room.key} reflected a spell the server did not reflect`);
      return false;
    }
    const { spell, whole } = s.sent.splice(at, 1)[0];
    const caster = { entity: f.entity, sinks: this._sinks(f, null, f.entity, spell.element ?? null) };
    const turned = sentBack(spell, f.entity, whole);
    if (turned) applySpell(spell, f.entity.level, f.entity, caster.sinks, this.room.rolls, caster, turned);
    this._hold(f, null);
    return true;
  }

  /**
   * The Spell Reflection chance the server sees on a seat, the best of its sources, as the client's chain takes the
   * best live one: a self cast and a mate's gift it judged, in their rounds; one the record saved, held to what the
   * record casts on itself; and each worn item that casts one while held.
   */
  _wardChance(seat, s, nowMs) {
    let best = 0;
    for (const t of [s.mirror, s.mateMirror]) if (nowMs < t.until) best = Math.max(best, t.chance);
    const sheet = seat.sheet;
    if (!sheet) return best;
    return Math.min(100, Math.max(best, savedEntry(sheet, 'spellReflection', nowMs, this.book)?.chance ?? 0, this._heldChance(sheet, isSpellReflectionEffect)));
  }

  /** The best chance of an effect `is` picks that a worn item casts while held: at the record's level and with no school, as the client's held cast lands. */
  _heldChance(sheet, is) {
    let best = 0;
    for (const fx of heldEffects(sheet, this.book)) if (is(fx)) best = Math.max(best, chanceValue(fx, sheet.level ?? 1));
    return best;
  }

  /** A foe's area spell going off at `at`: every seat the room stepped and every foe but `skip` in the sphere, no wall between. */
  _burst(f, spell, at, skip = null) {
    for (const b of this.room.bodies) {
      const chest = [b.feet[0], b.feet[1] + CHEST_M, b.feet[2]];
      if (sphereOverlapsCapsule(at, EXPLOSION_RADIUS, b.feet, CAPSULE_HEIGHT, PLAYER_BODY_RADIUS) && this.room.sees(at, chest)) this._harm(b.seat, f, spell);
    }
    for (const t of sweepFoes(at, EXPLOSION_RADIUS, this._live())) if (t !== skip && this.room.sees(at, centreOf(t))) this._strikeFoe(t, f, spell);
  }

  /**
   * Where a seat's missile landed, for the flight core's hit handler: on the foe it struck (`{ foe }`), or for an
   * area at range where it burst (`{ point }`), each foe in the sphere with no wall between. A body it met that may
   * yet get up (`{ body }`) takes the spell itself, and an area bursts there as well. `shot` is what `cast` handed the
   * flight. Answers how many foes it landed on, and counts them for the seat's leave line.
   */
  landAt(seat, shot, { foe = null, point = null, body = null } = {}) {
    let n = 0;
    if (body) this._strikeBody(body, seat, shot.spell, shot.level);
    if (foe) n = this._strike(foe, seat, shot.spell, shot.level, shot.place, shot.token) ? 1 : 0;
    else if (point && shot.spell.rangeType === 4) {
      const struck = sweepFoes(point, EXPLOSION_RADIUS, this._live()).filter((f) => this.room.sees(point, centreOf(f)));
      for (const f of struck) this._strike(f, seat, shot.spell, shot.level, shot.place, shot.token);
      n = struck.length;
    }
    const s = this.seats.get(casterKeyOf(seat));
    if (s) s.landed += n;
    return n;
  }

  /**
   * Where a foe's missile landed, for the flight core: on a seat (`{ seat }`), on another foe (`{ foe }`), or for an
   * area at range where it burst (`{ point }`), every body in the sphere as `_burst` meets it.
   */
  foeLandAt(f, spell, { seat = null, foe = null, point = null } = {}) {
    if (seat) this._harm(seat, f, spell);
    else if (foe) this._strikeFoe(foe, f, spell);
    else if (point && spell.rangeType === 4) this._burst(f, spell, point);
  }

  /** A seat's casts in this room, for its leave line, or '' for a seat that cast none. */
  summary(seat) {
    const s = this.seats.get(casterKeyOf(seat));
    return s ? `${s.cast} casts, ${s.landed} landed, ${s.refused} refused${s.past ? `, ${s.past} past the record's book` : ''}${s.waited ? `, ${s.waited} waited for the record read again` : ''}${s.unreflected ? `, ${s.unreflected} reflections refused` : ''}${s.struck ? `, ${s.struck} strike spells` : ''}${s.unheld ? `, ${s.unheld} from an item its record does not hold` : ''}${s.worn ? `, ${s.worn} past an item's condition` : ''}` : '';
  }
}
