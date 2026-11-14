// A seat's live magic in a room whose foes the server runs, under GS_FOE_SPELLS=server. A foe's spell lands here, on
// the server's own target for the seat, by the client's own rules (effects.js applySpell) and the room's dice: the
// save, the damage and what lingers are the server's, and the seat's page shows them. The target is the seat's sheet
// with a list of its own: the wards the server can see (the record's saved ones, held to what the record casts, and a
// self cast it judged), and what a foe's spell left. A ward the server cannot see keeps nothing off. What lingers
// runs in the room's rounds, and holds the seat: a paralysed seat's blows, shots and movement, a silenced seat's casts.
import { applySpell, tickActiveEffects, entityIsParalyzed, hasActiveEffect, isSpellResistanceEffect, isSpellAbsorptionEffect, isElementalResistance, isCureParalyzation, isDispelMagic, rollDuration, chanceValue } from '../../src/systems/effects.js';
import { itemEnchantments, ENCHANTMENT_TYPES } from '../../src/systems/enchantments.js';
import { castingLevel } from '../../src/systems/mentorMode.js';
import { GS_LINGER, GS_SPELL_WORD } from '../../src/net/gsWire.js';

/** GS_FOE_SPELLS: `page` lands a foe's spell on the seat's page, as it was; `server` lands it here. */
export const FOE_SPELL_MODES = Object.freeze(['page', 'server']);
/** What lingers on a seat that its page is told of, by the code the frame carries, and the bits of a landing's word. */
export const LINGER_CODE = GS_LINGER;
export const SPELL_WORD = GS_SPELL_WORD;
/** The most rounds one step catches up after a stall. */
const ROUNDS_AT_ONCE = 12;

/** Free Action: while it runs its holder is immune to paralysis (effects.js isImmuneToParalysis). */
const isFreeAction = (/** @type {any} */ e) => e?.type === 26;
/** The wards a foe's spell meets, by the kind their entry is kept under and the effect that makes one. */
const WARDS = Object.freeze([
  ['spellResistance', isSpellResistanceEffect],
  ['spellAbsorption', isSpellAbsorptionEffect],
  ['elementalResistance', isElementalResistance],
  ['freeAction', isFreeAction],
]);
const wardOf = (/** @type {any} */ e) => WARDS.some(([, is]) => is(e));
const keyOf = (/** @type {any} */ seat) => (seat.account == null ? seat : `${seat.account}\n${seat.ci ?? ''}`);

/**
 * The most of a ward the record casts on itself at its casting level, its chance and its rounds: each spell of its
 * book, and each its pieces cast when used. A saved entry is the page's word, so it holds no more than this.
 */
function ownMost(sheet, is, std) {
  const level = castingLevel(sheet);
  const spells = Array.isArray(sheet.spells) ? [...sheet.spells] : [];
  for (const item of Array.isArray(sheet.items) ? sheet.items : []) {
    for (const e of (item && itemEnchantments(item)) ?? []) {
      const spell = e?.type === ENCHANTMENT_TYPES.CastWhenUsed ? std?.get(e.param) : null;
      if (spell) spells.push(spell);
    }
  }
  const most = { chance: 0, rounds: 0 };
  for (const spell of spells) {
    for (const e of spell?.effects ?? []) {
      if (!e || !is(e)) continue;
      const chance = chanceValue(e, level);
      most.chance = Math.max(most.chance, Number.isFinite(chance) ? chance : 0);
      most.rounds = Math.max(most.rounds, rollDuration(e, level));
    }
  }
  return most;
}

/**
 * The wards the record saved that still run at `nowMs`, each held to what the record casts on itself. Their rounds
 * run from `openedMs`, when the server first saw the sheet. One a worn piece holds, or one with no end, is not read.
 */
export function savedWards(sheet, openedMs, nowMs, std, roundMs) {
  const out = [];
  const gone = Math.max(0, Math.floor((nowMs - openedMs) / roundMs));
  const most = new Map();
  for (const a of sheet?.activeEffects ?? []) {
    const ward = WARDS.find(([kind]) => kind === a?.kind);
    if (!ward || a.ended || a.heldItem || a.permanent) continue;
    if (!most.has(ward[0])) most.set(ward[0], ownMost(sheet, ward[1], std));
    const cap = most.get(ward[0]);
    const rounds = Math.min(cap.rounds, Number.isFinite(a.roundsRemaining) ? a.roundsRemaining : 0) - gone;
    if (!(rounds > 0)) continue;
    /** @type {any} */
    const entry = { kind: a.kind, roundsRemaining: rounds, saved: true };
    if (a.kind === 'elementalResistance') entry.element = a.element;
    if (Number.isFinite(a.chance)) entry.chance = Math.min(cap.chance, a.chance);
    out.push(entry);
  }
  return out;
}

export class SeatMagic {
  /**
   * @param {{ rolls: () => number, std: () => Map<number, any> | null, openedOf: (sheet: any, nowMs: number) => number, vitals: any, roundMs: number, log?: (line: string) => void, room?: string }} deps
   *   the room's dice; SPELLS.STD by index; when the server first saw a sheet; the room's count (seatVitals.js); a
   *   round in milliseconds.
   */
  constructor({ rolls, std, openedOf, vitals, roundMs, log = () => {}, room = '?' }) {
    Object.assign(this, { rolls, std, openedOf, vitals, roundMs, log, room });
    /** Per character: `{ seat, sheet, target, said }`, the target its spells land on. @type {Map<unknown, any>} */
    this.seats = new Map();
    this.roundAt = -Infinity;
    this.threw = 0;
  }

  /** The seat's target: its sheet with a list of its own. A new sheet (a re-read record) reads the saved wards again. */
  of(seat, nowMs) {
    const key = keyOf(seat);
    let M = this.seats.get(key);
    if (!M) this.seats.set(key, (M = { seat, sheet: undefined, target: null, said: '' }));
    M.seat = seat;
    const sheet = seat.sheet ?? null;
    if (M.sheet !== sheet || !M.target) {
      const kept = (M.target?.activeEffects ?? []).filter((/** @type {any} */ a) => !a.saved);
      M.sheet = sheet;
      M.target = Object.create(sheet ?? {});
      M.target.activeEffects = [...kept, ...(sheet ? savedWards(sheet, this.openedOf(sheet, nowMs), nowMs, this.std(), this.roundMs) : [])];
      if (M.target.activeEffects.length) this._wake(nowMs);
    }
    return M;
  }

  _wake(nowMs) {
    if (this.roundAt === -Infinity) this.roundAt = nowMs + this.roundMs;
  }

  /** The sinks a landing or a round writes what it took into: health, magicka and fatigue. Nothing heals here. */
  _sinks(took) {
    const add = (/** @type {'dmg'|'m'|'f'} */ k) => (/** @type {number} */ n) => {
      if (n > 0) took[k] += n;
    };
    return { hurt: add('dmg'), drainMagicka: add('m'), drainFatigue: add('f'), heal() {}, restoreMagicka() {}, restoreFatigue() {}, say() {} };
  }

  /**
   * What lingers on the seat that its page is told of: `[code, rounds]`, the longest of each kind. A paralysis a ward
   * keeps off holds nothing, so it is not said until the ward ends.
   */
  lingering(M) {
    const out = [];
    for (const [kind, code] of Object.entries(LINGER_CODE)) {
      if (kind === 'paralyze' && !entityIsParalyzed(M.target)) continue;
      let rounds = 0;
      // an entry in its last round still holds, so it is said with one round left
      for (const a of M.target.activeEffects) if (a.kind === kind && !a.ended) rounds = Math.max(rounds, 1, a.roundsRemaining ?? 0);
      if (rounds > 0) out.push([code, rounds]);
    }
    return out;
  }

  /**
   * Foe `f`'s spell lands on the seat: the chain, the saves, the magnitudes and what lingers, by the room's dice.
   * `foeSinks` are the foe's own, so a Transfer gives its caster its share here. The target reads the count's health
   * and magicka, not the record's. Answers `{ dmg, m, f, o, fx }`: the health, magicka and fatigue it took, its word
   * (SPELL_WORD) and what lingers now. A spell that throws lands nothing, and is logged once.
   */
  land(seat, f, spell, nowMs, foeSinks) {
    const M = this.of(seat, nowMs);
    const t = M.target;
    const L = seat.vitals;
    if (L) Object.assign(t, { health: L.hp, maxHealth: L.max }, L.m?.heard ? { magicka: L.m.v, maxMagicka: L.m.max } : {});
    t._mentor = seat.events?.tally?._mentor ?? null;
    const took = { dmg: 0, m: 0, f: 0 };
    let r = null;
    try {
      r = applySpell(spell, f.entity.level, t, this._sinks(took), this.rolls, { entity: f.entity, sinks: foeSinks }, { reflectVerdict: false });
    } catch (e) {
      if (this.threw++ === 0) this.log(`spells: ${this.room} could not land ${spell?.name || spell?.index} on ${seat.name ?? '?'}: ${/** @type {any} */ (e)?.message ?? e}`);
    }
    if (t.activeEffects.length) this._wake(nowMs);
    const W = SPELL_WORD;
    const o = (r?.saved ? W.saved : 0) | (r?.resisted ? W.resisted : 0) | (r?.absorbed ? W.absorbed : 0) | (r?.chanceFailed ? W.failed : 0) | (r?.paralyzed ? W.held : 0);
    const fx = this.lingering(M);
    M.said = JSON.stringify(fx);
    return { dmg: Math.round(took.dmg), m: took.m, f: took.f, o, fx };
  }

  /**
   * A self cast the server judged: its wards go on the seat's target, as its page lands them, and a Cure Paralyzation
   * or a Dispel Magic ends what the server holds, as it ends the page's. The rest of the spell is the page's.
   */
  selfCast(seat, spell, level, nowMs) {
    const all = (spell?.effects ?? []).filter(Boolean);
    const mine = all.filter((e) => wardOf(e) || isCureParalyzation(e));
    const dispels = all.some((e) => isDispelMagic(e));
    if (!mine.length && !dispels) return;
    const M = this.of(seat, nowMs);
    if (dispels) M.target.activeEffects = [];
    try {
      if (mine.length) applySpell({ ...spell, effects: mine }, level, M.target, this._sinks({ dmg: 0, m: 0, f: 0 }), this.rolls, { entity: M.target, sinks: {} }, {});
    } catch (e) {
      if (this.threw++ === 0) this.log(`spells: ${this.room} could not keep ${seat.name ?? '?'}'s ${spell?.name || spell?.index}: ${/** @type {any} */ (e)?.message ?? e}`);
    }
    if (M.target.activeEffects.length) this._wake(nowMs);
    this._tell(M, { dmg: 0, m: 0, f: 0 }, nowMs);
  }

  /** The seat died: what a foe's spell left on it ends with its life, the wards stay, and its page is told. */
  died(seat, nowMs) {
    const M = this.seats.get(keyOf(seat));
    if (!M?.target?.activeEffects.length) return;
    M.target.activeEffects = M.target.activeEffects.filter((/** @type {any} */ a) => WARDS.some(([kind]) => kind === a.kind));
    this._tell(M, { dmg: 0, m: 0, f: 0 }, nowMs);
  }

  /** Whether the server holds the seat paralysed: its blows and shots are refused and its body does not move. */
  paralysed(seat) {
    const t = this.seats.get(keyOf(seat))?.target;
    return !!t && t.activeEffects.length > 0 && entityIsParalyzed(t);
  }

  /** Whether the server holds the seat silenced: a cast that costs magicka is refused. */
  silenced(seat) {
    const t = this.seats.get(keyOf(seat))?.target;
    return !!t && t.activeEffects.length > 0 && hasActiveEffect(t, 'silenced');
  }

  /**
   * What a round took and what lingers now, told to the seat when either is news: an `fx` frame with the list (`l`)
   * and the round's fatigue, magicka and health. The pools come off the count; health comes off it as a blow does.
   */
  _tell(M, took, nowMs) {
    const seat = M.seat;
    const fx = this.lingering(M);
    const said = JSON.stringify(fx);
    const news = said !== M.said;
    M.said = said;
    if (!news && !(took.dmg > 0) && !(took.m > 0) && !(took.f > 0)) return;
    /** @type {any} */
    const frame = { t: 'fx', l: fx };
    if (took.f > 0) this.vitals?.spent?.(seat, 'f', (frame.f = took.f), nowMs);
    if (took.m > 0) this.vitals?.spent?.(seat, 'm', (frame.m = took.m), nowMs);
    if (took.dmg > 0) {
      frame.dmg = Math.round(took.dmg);
      this.vitals?.harm?.(seat, null, frame.dmg, nowMs, frame, true);
    }
    if (!seat.left) seat.send?.(frame);
  }

  /** The room's rounds for every seat that holds an effect: each runs, takes what it takes and ends when its rounds do. */
  step(nowMs) {
    if (this.roundAt === -Infinity || nowMs < this.roundAt) return;
    const rounds = Math.min(ROUNDS_AT_ONCE, 1 + Math.floor((nowMs - this.roundAt) / this.roundMs));
    this.roundAt += rounds * this.roundMs;
    let live = false;
    for (const [key, M] of this.seats) {
      const t = M.target;
      if (!t?.activeEffects.length) {
        if (M.seat.left) this.seats.delete(key);
        continue;
      }
      const took = { dmg: 0, m: 0, f: 0 };
      const sinks = this._sinks(took);
      for (let k = 0; k < rounds && t.activeEffects.length; k++) tickActiveEffects(t, sinks, this.rolls);
      this._tell(M, took, nowMs);
      if (t.activeEffects.length) live = true;
    }
    if (!live) this.roundAt = -Infinity;
  }
}
