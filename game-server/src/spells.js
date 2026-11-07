// A dungeon's spells on the game server. A seat's cast is judged here from its record's book and landed on the room's
// foes; what lingers on a foe runs its rounds here; and a foe that casts decides and casts here. Each rule is the
// client's own module run on the server's bodies: the cost, the touch and the area, the save chain and the effects.
// A missile flies on the room's flight core (spellFlight.js), which hands each landing back here (`landAt`, `foeLandAt`).
import { calculateCastCost } from '../../src/systems/spellcost.js';
import { applySpell, isSpellReflectionEffect, rollDuration } from '../../src/systems/effects.js';
import { tellSpellLanded } from '../../src/systems/spell/spellPower.js';
import { near } from '../../src/systems/loot/lootPowers.js';
import { equipTableOf } from '../../src/systems/equip.js';
import { itemEnchantments, ENCHANTMENT_TYPES } from '../../src/systems/enchantments.js';
import { servedRecord } from '../../src/systems/ownPowers.js';
import { pickTouchTarget, sweepFoes, sphereOverlapsCapsule, EXPLOSION_RADIUS, TOUCH_RANGE, PLAYER_BODY_RADIUS } from '../../src/systems/spellcast.js';
import { castingLevel } from '../../src/systems/mentorMode.js';
import { runMagicRoundsFor, CLASSIC_MINUTES_PER_SECOND } from '../../src/systems/worldTick.js';
import { killIfAnyLiveStatZero, maxFatigue } from '../../src/systems/statMods.js';
import { blowTaken } from '../../src/systems/blowTaken.js';
import { assignEnemySpells } from '../../src/systems/enemySpells.js';
import { silenceBlocksCast } from '../../src/systems/mysticism.js';
import { EnemyCaster, hasMagickaToCast } from '../../src/characters/enemy/enemyCasting.js';
import { CAST_RECOVER_S } from '../../src/combat/fpsSpellCasting.js';
import { CAST_RATE_MAX } from '../../src/systems/castSpeed.js';
import { CAPSULE_HEIGHT, EYE_HEIGHT } from '../../src/player/motor.js';
import { GS_GAIN_MAX } from '../../src/net/gsWire.js';
import { take } from './bucket.js';
import { stockSheet } from './character.js';
import { bookKey, carriedSpell } from './spellBook.js';
import { asSeat } from './seatRolls.js';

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
/** How long a foe's spell sent to a seat may be answered by the seat's reflection of it. */
export const REFLECT_WINDOW_MS = 5000;
/** The foes' spells kept per seat for a reflection to answer. */
const SENT_SPELLS_KEPT = 8;
/** How a path rider's blow lands on a foe, for its boss traits: a spell of no element. */
const RIDER_BLOW = Object.freeze({ kind: 'spell' });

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
/** Whether a spell holds a Spell Reflection effect. */
const reflects = (spell) => (spell?.effects ?? []).some((e) => e && isSpellReflectionEffect(e));

export class RoomSpells {
  /** @param {any} room the RoomFoes whose foes the spells land on. */
  constructor(room) {
    this.room = room;
    /** SPELLS.STD by index, as the client's loader reads it: a foe's book comes from it. Null until the room stands. */
    this.book = null;
    /** The door its missiles fly through (spellFlight.js): `spell({ seat, shot, land })` and `foeSpell(...)`. Null in a
     *  room with no flight core: there a seat's missile flies nowhere and no foe casts at range. */
    this.flight = null;
    /** Per seat: its cast bank, its magicka meter, its counts and the foes' spells lately sent it. */
    this.seats = new WeakMap();
    /** Each seat by the sheet it casts from, so a round names the seat whose effect it is. */
    this.casters = new WeakMap();
    /** The foes that hold an effect. Only they run rounds, so a room with none pays nothing. */
    this.held = new Set();
    this.minute = 0;
    this.roundAt = -Infinity;
  }

  _seat(seat, nowMs) {
    let s = this.seats.get(seat);
    if (!s) this.seats.set(seat, (s = { bank: { n: CAST_BANK, at: nowMs }, sheet: null, magicka: 0, cast: 0, landed: 0, refused: 0, short: 0, past: 0, sent: [], reflectUntil: -Infinity, unreflected: 0 }));
    return s;
  }

  _refuse(s, why) {
    s.refused++;
    return { refused: why };
  }

  /**
   * A seat's cast, as its `cast` frame names it (gsWire.js readGsCast): the spell at `k` in its record's book with the
   * key `h`, aimed down `d` from the eye `e`. A spell bought or made since the record was saved is the one the frame
   * carries (spellBook.js carriedSpell), counted and logged as past the record. A seat with no record casts nothing.
   * The cast must come no quicker than the cast floor allows, and its cost is spent from the record's magicka. A cast
   * past what the meter holds is counted and logged, not refused. Self lands nothing here, nor a touch whose frame
   * says it met a body the server does not run (`o`). Touch and area land now, and a missile goes to the flight core,
   * which refuses one in a room full of others' flights. Each landing of one cast shares one token, `{ cost }`, as
   * the client's release does. Answers `{ landed }`, `{ flew }` or `{ refused }`.
   */
  cast(seat, cast, nowMs = this.room.nowMs) {
    const s = this._seat(seat, nowMs);
    const m = seat.shadow?.anchored ? seat.shadow.motor : null;
    if (!m) return this._refuse(s, 'no body');
    const book = seat.sheet?.spells;
    let spell = bookSpell(book, cast.k, cast.h);
    const place = spell ? book.indexOf(spell) : cast.k;
    const carried = !spell && servedRecord(seat.sheet);
    if (carried) spell = carriedSpell(cast, cast.h, this.book, seat.sheet);
    if (!spell) return this._refuse(s, 'not in the book');
    if (!take(s.bank, nowMs, 1 / CAST_FLOOR_S, CAST_BANK)) return this._refuse(s, 'too soon');
    if (carried && s.past++ === 0) this.room.log(`spells: ${seat.name ?? '?'} in ${this.room.key} cast ${spell.name || spell.index}, past its record's book`);
    const token = { cost: this._spend(seat, s, spell) };
    s.cast++;
    const level = castingLevel(seat.sheet);
    const eye = this._eye(m.pos, cast.e);
    if (spell.rangeType === 0) return this._self(s, spell, level, nowMs);
    if (spell.rangeType === 1 && cast.o) return { landed: 0 };
    if (spell.rangeType === 1) {
      const f = this._touch(eye, cast.d);
      if (!f) return this._refuse(s, 'past reach');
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
    if (spell.rangeType !== 2 && spell.rangeType !== 4) return this._refuse(s, 'no range');
    if (!this.flight?.spell) return { flew: false };
    const shot = { n: cast.n, spell, level, place, token, from: eye, dir: cast.d };
    if (!this.flight.spell({ seat, shot, land: (hit) => this.landAt(seat, shot, hit) })) return this._refuse(s, 'a room full of missiles');
    return { flew: true };
  }

  /**
   * A seat's self cast, which its client lands. A Spell Reflection in it is kept for its duration at the cast's level,
   * as a source the seat's reflection of a foe's spell may answer from.
   */
  _self(s, spell, level, nowMs) {
    for (const e of spell.effects ?? []) {
      if (e && isSpellReflectionEffect(e)) s.reflectUntil = Math.max(s.reflectUntil, nowMs + rollDuration(e, level) * ROUND_MS);
    }
    return { landed: 0 };
  }

  /** The cast's cost off the seat's meter, which starts at its record's magicka and starts again with a new record. Answers the cost. */
  _spend(seat, s, spell) {
    if (s.sheet !== seat.sheet) {
      s.sheet = seat.sheet;
      s.magicka = Number.isFinite(seat.sheet.magicka) ? seat.sheet.magicka : 0;
    }
    const cost = calculateCastCost(spell, seat.sheet, { online: true }).sp;
    if (cost > s.magicka && s.short++ === 0) {
      this.room.log(`spells: ${seat.name ?? '?'} in ${this.room.key} cast ${spell.name ?? spell.index} for ${cost} with ${Math.floor(s.magicka)} magicka left on its record`);
    }
    s.magicka = Math.max(0, s.magicka - cost);
    return cost;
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
  _strike(f, seat, spell, level, place = -1, token = null) {
    if (f.dead) return null;
    this.casters.set(seat.sheet, seat);
    const sinks = this._sinks(f, seat, seat.sheet, spell.element ?? null);
    const gain = { health: 0, fatigue: 0, magicka: 0, rider: null, riderN: 0 };
    const caster = { entity: seat.sheet, sinks: { heal: (n) => (gain.health += n), restoreFatigue: (n) => (gain.fatigue += n) } };
    const before = f.entity.health;
    const r = asSeat(seat.sheet, () => {
      const landed = applySpell(spell, level, f.entity, sinks, this.room.rolls, caster);
      if (landed) tellSpellLanded({ caster: seat.sheet, target: f.entity, foe: f, spell, r: landed, self: false, took: tookOf(landed, before), cast: token, acts: this._acts(seat, gain) });
      return landed;
    });
    if (r?.pacify && !f.entity.pacifyImmune) f.ai.isHostile = false;
    if (r?.drained) f.drainBy = seat;
    if (r?.reflected && place >= 0) seat.send?.({ t: 'harm', i: f.i, dmg: 0, bk: place, bh: bookKey(spell), sl: level, ...(f.enc ? { xs: 1 } : {}) });
    this._gain(seat, gain);
    this._hold(f, seat);
    return r;
  }

  /** What a landing gave its caster, as one `gain` frame: health, fatigue and magicka, and a rider's bundle by its path. */
  _gain(seat, gain) {
    const whole = (n) => Math.min(GS_GAIN_MAX, Math.round(n));
    const frame = { t: 'gain' };
    if (whole(gain.health) > 0) frame.h = whole(gain.health);
    if (whole(gain.fatigue) > 0) frame.f = whole(gain.fatigue);
    if (whole(gain.magicka) > 0) frame.m = whole(gain.magicka);
    if (gain.rider) {
      frame.r = gain.rider;
      if (whole(gain.riderN) > 0) frame.rn = whole(gain.riderN);
    }
    if (Object.keys(frame).length > 1) seat.send?.(frame);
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
        if (f && !f.dead && n >= 1) room._land(f, seat, n, room.nowMs, RIDER_BLOW);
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
   */
  _sinks(f, seat, striker, element, { rounds = false } = {}) {
    const e = f.entity;
    return {
      hurt: (n, o) => {
        const round = !!o?.round;
        const d = o?.whole || round ? n : blowTaken(n, striker, e, null, { kind: 'spell', element });
        const by = round ? (o.fromPlayer ? (this.casters.get(o.caster) ?? f.fxBy ?? null) : null) : rounds && o?.whole ? (f.drainBy ?? null) : seat;
        this.room._land(f, by, d, this.room.nowMs, { kind: 'spell', element, whole: !!o?.whole });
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
      drainFatigue: (n) => {
        if (n > 0) e.fatigue = Math.max(0, (e.fatigue ?? 0) - n);
      },
      restoreFatigue: (n) => {
        if (n > 0) e.fatigue = Math.min(maxFatigue(e), (e.fatigue ?? 0) + n);
      },
    };
  }

  /** A foe that holds an effect runs rounds from now on, and the seat whose spell stuck is whose blows they land. */
  _hold(f, seat) {
    if (f.dead || !f.entity.activeEffects?.length) return;
    if (seat) f.fxBy = seat;
    this.held.add(f);
    if (this.roundAt === -Infinity) this.roundAt = this.room.nowMs + ROUND_MS;
  }

  /**
   * One tick for the foes that hold an effect: each classic minute their rounds run by the client's round rule, and a
   * live stat drained to nothing kills, as the client checks each frame. A foe that holds nothing more, or died, drops
   * out. A room with no such foe returns at once.
   */
  step(nowMs, dt) {
    if (!this.held.size) return;
    let rounds = 0;
    if (nowMs >= this.roundAt) {
      rounds = Math.min(ROUNDS_AT_ONCE, 1 + Math.floor((nowMs - this.roundAt) / ROUND_MS));
      this.roundAt = Math.max(this.roundAt + rounds * ROUND_MS, nowMs);
    }
    const from = this.minute;
    this.minute += rounds;
    for (const f of this.held) {
      if (!f.dead) {
        const sinks = this._sinks(f, null, null, null, { rounds: true });
        if (rounds) runMagicRoundsFor(f.entity, from, from + rounds, { sinks, rolls: this.room.rolls });
        if (!f.dead) killIfAnyLiveStatZero(f.entity, sinks, dt);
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

  /** A caster's choice, made in its tactics scope after its attack steps, as the client's frame makes it: at the seat it hunts. */
  decide(f, body, dt) {
    body.seat.sheet ??= stockSheet();
    const dec = f.caster.update(dt, f.ai, f.attack, body.feet, body.seat.sheet);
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

  /** A foe's spell at a seat: one `harm` frame naming the spell and its level, which the seat's client lands. It is kept a while for the seat's reflection to answer. */
  _harm(seat, f, spell) {
    seat.send?.({ t: 'harm', i: f.i, dmg: 0, sp: spell.index, sl: f.entity.level, ...(f.enc ? { xs: 1 } : {}) });
    const sent = this._seat(seat, this.room.nowMs).sent;
    sent.push({ f, spell, at: this.room.nowMs });
    if (sent.length > SENT_SPELLS_KEPT) sent.shift();
  }

  /**
   * A seat's word that its player reflected foe `back.i`'s spell `back.sp` (gsWire.js readGsReflect). It must answer a
   * `harm` the server sent this seat for that spell of that foe in the last REFLECT_WINDOW_MS, and answers each once.
   * The server must see a reflection on the seat (`_reflects`), else the word is refused and counted. The spell then
   * lands on its caster, as the client's reflection lands one. Answers whether it landed.
   */
  reflect(seat, back, nowMs = this.room.nowMs) {
    const s = this._seat(seat, nowMs);
    const f = back.xs ? this.room.rest.get(back.i) : this.room.foes[back.i];
    const at = f ? s.sent.findIndex((x) => x.f === f && x.spell.index === back.sp && nowMs - x.at <= REFLECT_WINDOW_MS) : -1;
    if (at < 0 || f.dead) return false;
    if (!this._reflects(seat, s, nowMs)) {
      if (s.unreflected++ === 0) this.room.log(`spells: ${seat.name ?? '?'} in ${this.room.key} reflected a spell with no reflection the server sees`);
      return false;
    }
    const { spell } = s.sent.splice(at, 1)[0];
    const caster = { entity: f.entity, sinks: this._sinks(f, null, f.entity, spell.element ?? null) };
    applySpell(spell, f.entity.level, f.entity, caster.sinks, this.room.rolls, caster, { reflectedCount: 1 });
    this._hold(f, null);
    return true;
  }

  /**
   * Whether the server sees a Spell Reflection on a seat: a self cast of one it judged, still in its duration; an
   * item the record holds that casts one while held; or one in the record's live effects.
   */
  _reflects(seat, s, nowMs) {
    if (nowMs < s.reflectUntil) return true;
    const sheet = seat.sheet;
    if (!sheet) return false;
    if ((sheet.activeEffects ?? []).some((a) => a?.kind === 'spellReflection' && !a.ended)) return true;
    for (const item of sheet.equip ? equipTableOf(sheet) : []) {
      for (const e of (item && itemEnchantments(item)) ?? []) {
        if (e.type === ENCHANTMENT_TYPES.CastWhenHeld && reflects(this.book?.get(e.param))) return true;
      }
    }
    return false;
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
   * area at range where it burst (`{ point }`), each foe in the sphere with no wall between. `shot` is what `cast`
   * handed the flight. Answers how many foes it landed on, and counts them for the seat's leave line.
   */
  landAt(seat, shot, { foe = null, point = null } = {}) {
    let n = 0;
    if (foe) n = this._strike(foe, seat, shot.spell, shot.level, shot.place, shot.token) ? 1 : 0;
    else if (point && shot.spell.rangeType === 4) {
      const struck = sweepFoes(point, EXPLOSION_RADIUS, this._live()).filter((f) => this.room.sees(point, centreOf(f)));
      for (const f of struck) this._strike(f, seat, shot.spell, shot.level, shot.place, shot.token);
      n = struck.length;
    }
    const s = this.seats.get(seat);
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
    const s = this.seats.get(seat);
    return s ? `${s.cast} casts, ${s.landed} landed, ${s.refused} refused${s.short ? `, ${s.short} past the record's magicka` : ''}${s.past ? `, ${s.past} past the record's book` : ''}${s.unreflected ? `, ${s.unreflected} reflections refused` : ''}` : '';
  }
}
