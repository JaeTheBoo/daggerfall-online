// A seat's live magic in a room whose foes the server runs, on the server's own target for the seat: its sheet with a
// list of its own. Under both words of GS_FOE_SPELLS the target holds the wards and buffs the server can see: the
// record's saved ones, held to what the record casts, its worn pieces', a self cast, a mate's gift and a bottle of its
// pack. Under `server` a foe's spell lands on it too, by the client's own rules (effects.js applySpell) and the room's
// dice, and the seat's page shows what it did. What lingers runs in the room's rounds, and holds the seat: a paralysed
// seat's blows, shots and movement, a silenced seat's casts.
import { applySpell, tickActiveEffects, entityIsParalyzed, hasActiveEffect, isSpellResistanceEffect, isSpellAbsorptionEffect, isElementalResistance, isCureParalyzation, isDispelMagic, rollDuration, chanceValue } from '../../src/systems/effects.js';
import { castingLevel } from '../../src/systems/mentorMode.js';
import { allyCastSpell } from '../../src/systems/allyCast.js';
import { isFeastRecord } from '../../src/systems/cookItems.js';
import { potionBundle } from '../../src/systems/potions.js';
import { mixBundle, mixKeyOf, mixRecordOk } from '../../src/net/mixLaw.js';
import { signatureSelfWard } from '../../src/systems/arcanePowers.js';
import { isPotion } from '../../src/systems/item/itemKinds.js';
import { elementalShieldElement } from '../../src/systems/spell/potionEffects.js';
import { castHelpOf, helpedRounds, potionHelpOf } from '../../src/systems/spell/spellHelp.js';
import { GS_LINGER, GS_SPELL_WORD } from '../../src/net/gsWire.js';
import { HOLD_MARGIN_MS } from './windups.js';
import { isBuffEffect, isBuffEntry, wearBuffs, savedBuffs, heldBuffs, roundsOnArrival } from './seatBuffs.js';
import { heldEffects, ownCasts, MOST } from './recordCasts.js';
import { hides, hidingEntry } from './seatConceal.js';

/** GS_FOE_SPELLS: `page` lands a foe's spell on the seat's page, as it was; `server` lands it here. */
export const FOE_SPELL_MODES = Object.freeze(['page', 'server']);
/** What lingers on a seat that its page is told of, by the code the frame carries, and the bits of a landing's word. */
export const LINGER_CODE = GS_LINGER;
export const SPELL_WORD = GS_SPELL_WORD;
/** The most rounds one step catches up after a stall. */
const ROUNDS_AT_ONCE = 12;
/** The letter of the count's pool each vital a temporary Drain holds back is credited to. */
const POOL_LETTER = Object.freeze({ health: 'h', magicka: 'm', fatigue: 'f' });

/**
 * Lays the count's numbers on a target as its own fields. The sheet's maxima are accessors whose setters write the
 * record's stored maximum, so an assignment that reached them through the target's prototype raised that store by
 * every online term at each landing.
 */
function lend(/** @type {any} */ t, /** @type {Record<string, number>} */ fields) {
  for (const [k, v] of Object.entries(fields)) Object.defineProperty(t, k, { value: v, writable: true, configurable: true, enumerable: true });
}
/** Takes the lent maxima off, so between landings the target reads the sheet's own, with its live Fortify. */
function unlendMaxima(/** @type {any} */ t) {
  for (const k of ['maxHealth', 'maxMagicka']) if (Object.hasOwn(t, k)) delete t[k];
}
/** The round trip a seat with no measured one is given for a hold's grace, and the longest grace: all a forged lag buys. */
export const HOLD_GRACE_TRIP_MS = 200;
export const HOLD_GRACE_MAX_MS = 400;

/**
 * How long after a hold lands the seat's steps are still replayed with their own input. Its page hears of the hold
 * half a trip later and walks until then, and those steps are half a trip more in coming: the seat's round trip
 * (seatLag.js) and one batch's margin. Without it an honest page on a slow line was put back as each hold began.
 * The cost: a page that ignores a hold moves for this long, once a hold.
 */
export function holdGraceMs(seat) {
  return Math.min((seat?.lagMs ?? HOLD_GRACE_TRIP_MS) + HOLD_MARGIN_MS, HOLD_GRACE_MAX_MS);
}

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
/** Whether a live entry is a ward, by the kind it is kept under. */
const isWardEntry = (/** @type {any} */ a) => WARDS.some(([kind]) => kind === a?.kind);
/** The most wards a character carries to its next room. */
const WARDS_CARRIED = 16;
/** And the most buffs: a Fortify of each attribute from its own cast, a mate's and a bottle, with room to spare. */
const BUFFS_CARRIED = 32;
/** How long a character that left is remembered here, for a bottle its page says it drank as its socket dropped. */
export const LEFT_KEPT_MS = 60_000;
/** A ward's entry as a cast lands one (effects.js): Spell Absorption keeps its effect's own chance numbers, the rest a chance. */
function wardEntry(kind, e, chance) {
  if (kind === 'spellAbsorption') return { kind, chanceBase: e.chanceBase, chanceMod: e.chanceMod, chancePerLevel: e.chancePerLevel };
  return { kind, ...(kind === 'elementalResistance' ? { element: e.subType } : {}), ...(Number.isFinite(chance) ? { chance } : {}) };
}
const keyOf = (/** @type {any} */ seat) => (seat.account == null ? seat : `${seat.account}\n${seat.ci ?? ''}`);

/**
 * The most of a ward the record casts on itself at its casting level, its chance and its rounds: each spell of its
 * book, and each its pieces cast when used. A saved entry is the page's word, so it holds no more than this.
 */
function ownMost(sheet, is, std) {
  const level = castingLevel(sheet);
  /** @type {{ chance: number, rounds: number, effect: any }} */
  const most = { chance: 0, rounds: 0, effect: null };
  for (const spell of ownCasts(sheet, std)) {
    for (const e of spell?.effects ?? []) {
      if (!e || !is(e)) continue;
      const chance = chanceValue(e, level);
      if (!most.effect || chance > most.chance) most.effect = e;
      most.chance = Math.max(most.chance, Number.isFinite(chance) ? chance : 0);
      most.rounds = Math.max(most.rounds, helpedRounds(e, rollDuration(e, level), castHelpOf(sheet).longer));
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
    // a saved Spell Absorption reads the numbers of the best one the record casts
    if (a.kind === 'spellAbsorption' && cap.effect) Object.assign(entry, wardEntry(a.kind, cap.effect, 0));
    out.push(entry);
  }
  return out;
}

/**
 * The wards the record's worn pieces cast while held, at the record's level and with no school, as the page's held
 * cast lands them. Each stands while its piece is worn (`held`), and runs out of no rounds.
 */
export function heldWards(sheet, std) {
  const out = [];
  for (const fx of heldEffects(sheet, std)) {
    const ward = WARDS.find(([, is]) => is(fx));
    if (ward) out.push({ ...wardEntry(ward[0], fx, chanceValue(fx, sheet.level ?? 1)), permanent: true, held: true });
  }
  return out;
}

/** The bottles a sheet carries, by recipe: every stack counted. */
export function bottlesOf(sheet) {
  const out = new Map();
  for (const it of sheet?.items ?? []) {
    if (!isPotion(it) || !Number.isInteger(it.potionRecipeKey)) continue;
    out.set(it.potionRecipeKey, (out.get(it.potionRecipeKey) ?? 0) + (Number.isInteger(it.stackCount) && it.stackCount > 0 ? it.stackCount : 1));
  }
  return out;
}

/**
 * The mixed potions a sheet carries, by key: each bottle's own record as a bundle (net/mixLaw.js). A record no mix
 * could make, or one whose key is not its own, is no bottle. @param {any} sheet
 * @returns {Map<number, any>}
 */
export function mixedBundlesOf(sheet) {
  const out = new Map();
  for (const it of sheet?.items ?? []) {
    if (isPotion(it) && mixRecordOk(it.mix) && mixKeyOf(it.mix) === it.potionRecipeKey) out.set(it.potionRecipeKey, mixBundle(it.mix));
  }
  return out;
}

/**
 * What lingers on `entity` that a page is told of: `[code, rounds]`, the longest of each kind. A paralysis a ward
 * keeps off holds nothing, so it is not said until the ward ends.
 */
export function lingerList(entity) {
  const out = [];
  const list = entity?.activeEffects ?? [];
  for (const [kind, code] of list.length ? Object.entries(LINGER_CODE) : []) {
    if (kind === 'paralyze' && !entityIsParalyzed(entity)) continue;
    let rounds = 0;
    // an entry in its last round still holds, so it is said with one round left
    for (const a of list) if (a.kind === kind && !a.ended) rounds = Math.max(rounds, 1, a.roundsRemaining ?? 0);
    if (rounds > 0) out.push([code, rounds]);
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

  /**
   * The seat's target: its sheet with a list of its own. A new sheet (a re-read record), or a new seat of a character
   * that left, reads the saved wards and buffs again.
   */
  of(seat, nowMs) {
    const key = keyOf(seat);
    let M = this.seats.get(key);
    if (!M) {
      this._forget(nowMs);
      M = { seat, sheet: undefined, target: null, said: '', bottles: new Map(), gone: new Map(), owed: new Map(), mixed: new Map(), spare: 0, past: 0, heldAt: -Infinity, parked: null, leftAt: null };
      this.seats.set(key, M);
    }
    M.seat = seat;
    const sheet = seat.sheet ?? null;
    if (M.sheet !== sheet || !M.target || (M.parked && M.parked !== seat)) {
      M.parked = null;
      const kept = (M.target?.activeEffects ?? []).filter((/** @type {any} */ a) => !a.saved);
      if (sheet) this._pack(M, bottlesOf(sheet));
      // a mixed bottle drunk may be gone from the next sheet before the seat says so: its record is kept
      for (const [k, bundle] of mixedBundlesOf(sheet)) M.mixed.set(k, bundle);
      M.sheet = sheet;
      M.target = Object.create(sheet ?? {});
      M.target.activeEffects = [...kept, ...(sheet ? this._saved(sheet, nowMs) : [])];
      this._worn(M);
      if (M.target.activeEffects.length) this._wake(nowMs);
      this._wear(M);
    }
    return M;
  }

  /**
   * The seat's pack as a newer sheet says it. A bottle that left it is one the seat may say it drank (`gone`), unless
   * the seat said so first and was taken on trust (`owed`): the two are matched. A bottle that came is no longer a
   * spare one the room granted.
   */
  _pack(M, now) {
    let came = 0;
    for (const key of new Set([...M.bottles.keys(), ...now.keys()])) {
      const left = (M.bottles.get(key) ?? 0) - (now.get(key) ?? 0);
      if (left < 0) came -= left;
      if (!(left > 0)) continue;
      const matched = Math.min(left, M.owed.get(key) ?? 0);
      M.owed.set(key, (M.owed.get(key) ?? 0) - matched);
      M.gone.set(key, (M.gone.get(key) ?? 0) + left - matched);
    }
    if (M.sheet) M.spare = Math.max(0, M.spare - came);
    M.bottles = now;
  }

  /**
   * A bottle the seat says it drank, by its key: DFU's recipe's, or a mixed bottle a sheet of its showed. One that
   * left its pack counts. So does one its pack still holds, on trust until a newer sheet shows it gone, and one the
   * room granted. Its wards and its cure then land on the seat's target as its page lands a bottle: no save, no
   * chance roll. Any other is refused, and logged once a seat.
   */
  drank(seat, key, nowMs) {
    const M = this.of(seat, nowMs);
    const bundle = potionBundle(key) ?? M.mixed.get(key);
    if (!bundle) return false;
    const n = (/** @type {Map<number, number>} */ map) => map.get(key) ?? 0;
    if (n(M.gone) > 0) M.gone.set(key, n(M.gone) - 1);
    else if (n(M.owed) < n(M.bottles)) M.owed.set(key, n(M.owed) + 1);
    else if (M.spare > 0) M.spare--;
    else {
      if (M.past++ === 0) this.log(`spells: ${seat.name ?? '?'} in ${this.room} drank a potion its record does not hold`);
      return false;
    }
    const level = castingLevel(M.sheet ?? {});
    this.selfCast(seat, bundle, level, nowMs, false, true);
    // an elemental shield's pool is the count's, as a Shield spell's is (seatVitals.js bottleShield)
    this.vitals?.bottleShield?.(seat, bundle, level, nowMs);
    this.vitals?.bottleHeal?.(seat, bundle, level, nowMs);
    return true;
  }

  /** Potions the room granted the seat: each may be drunk before its record shows it. */
  granted(seat, n, nowMs) {
    if (n > 0) this.of(seat, nowMs).spare += n;
  }

  /** The wards and the buffs the record saved, held to what it casts on itself. */
  _saved(sheet, nowMs) {
    const from = [sheet, this.openedOf(sheet, nowMs), nowMs, this.std(), this.roundMs];
    return [...savedWards(...from), ...savedBuffs(...from)];
  }

  /**
   * The characters that left more than LEFT_KEPT_MS ago let go, once nothing of theirs runs here: a room that never
   * empties would keep the sheet of each one that passed through it.
   */
  _forget(nowMs) {
    for (const [key, M] of this.seats) {
      M.leftAt = M.seat.left ? (M.leftAt ?? nowMs) : null;
      if (M.leftAt !== null && nowMs - M.leftAt > LEFT_KEPT_MS && (M.parked || !M.target?.activeEffects.length)) this.seats.delete(key);
    }
  }

  /**
   * The seat's sheet wears its target's buffs. One that left wears none of this room's: its sheet may stand in the
   * character's next room.
   */
  _wear(M) {
    if (!M.seat.left) wearBuffs(M.sheet, M.target);
  }

  /** What the seat's worn pieces cast while held, read afresh: a piece put on or taken off counts from here. */
  _worn(M) {
    const t = M.target;
    const held = M.sheet && !M.seat.left ? [...heldWards(M.sheet, this.std()), ...heldBuffs(M.sheet, this.std())] : [];
    if (!held.length && !t.activeEffects.some((/** @type {any} */ a) => a.held)) return;
    t.activeEffects = [...t.activeEffects.filter((/** @type {any} */ a) => !a.held), ...held];
    this._wear(M);
  }

  /** The server laid a worn set on the seat's sheet (seatWear.js): what its pieces cast while held is read at once. */
  wore(seat, nowMs) {
    const M = this.seats.get(keyOf(seat));
    if (!M?.target || M.sheet !== seat.sheet) return;
    this._worn(M);
    if (M.target.activeEffects.length) this._wake(nowMs);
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
   * A bottle's sinks: what it takes is its page's to report, and what a Fortify of a vital raises is credited to the
   * count, as its page raises it.
   */
  _bottleSinks(seat, nowMs) {
    return {
      ...this._sinks({ dmg: 0, m: 0, f: 0 }),
      heal: (/** @type {number} */ n) => this.vitals?.heal?.(seat, n, nowMs, 'potion'),
      restoreMagicka: (/** @type {number} */ n) => this.vitals?.gain?.(seat, { m: n }, nowMs),
      restoreFatigue: (/** @type {number} */ n) => this.vitals?.gain?.(seat, { f: n }, nowMs),
    };
  }

  /** The count's health, magicka and fatigue, as far as it heard them: what a bottle's temporary Drain takes from. */
  _currents(seat) {
    const L = seat.vitals;
    if (!L) return {};
    return { health: L.hp, ...(L.m?.heard ? { magicka: L.m.v } : {}), ...(L.f?.heard ? { fatigue: L.f.v } : {}) };
  }

  /** What the temporary Drains in `gone` took, credited to the count: its page gives it back as each ends. */
  _givenBack(seat, gone, nowMs) {
    const back = { h: 0, m: 0, f: 0 };
    for (const a of gone ?? []) {
      const k = a?.kind === 'tempDrainPool' ? POOL_LETTER[a.pool] : null;
      if (k && a.taken > 0) back[k] += a.taken;
    }
    if (back.h > 0 || back.m > 0 || back.f > 0) this.vitals?.gain?.(seat, back, nowMs);
  }

  /** What lingers on the seat that its page is told of (lingerList). */
  lingering(M) {
    return lingerList(M.target);
  }

  /**
   * Foe `f`'s spell lands on the seat: the chain, the saves, the magnitudes and what lingers, by the room's dice.
   * `foeSinks` are the foe's own, so a Transfer gives its caster its share here. The target reads the count's health
   * and magicka, not the record's. Answers `{ dmg, m, f, o, fx }`: the health, magicka and fatigue it took, its word
   * (SPELL_WORD) and what lingers now. A spell that throws lands nothing, and is logged once.
   */
  land(seat, f, spell, nowMs, foeSinks) {
    const M = this.of(seat, nowMs);
    this._worn(M);
    const t = M.target;
    const L = seat.vitals;
    if (L) lend(t, { health: L.hp, maxHealth: L.max, ...(L.m?.heard ? { magicka: L.m.v, maxMagicka: L.m.max } : {}) });
    t._mentor = seat.events?.tally?._mentor ?? null;
    const had = t.magicka ?? 0;
    const took = { dmg: 0, m: 0, f: 0 };
    const free = !this.paralysed(seat);
    let r = null;
    try {
      r = applySpell(spell, f.entity.level, t, this._sinks(took), this.rolls, { entity: f.entity, sinks: foeSinks }, { reflectVerdict: false });
    } catch (e) {
      if (this.threw++ === 0) this.log(`spells: ${this.room} could not land ${spell?.name || spell?.index} on ${seat.name ?? '?'}: ${/** @type {any} */ (e)?.message ?? e}`);
    }
    unlendMaxima(t);
    // a hold begins here: one that lands on a seat already held begins nothing
    if (free && this.paralysed(seat)) M.heldAt = nowMs;
    // What a Spell Absorption gave back. The chain wrote it on the target's magicka: the room reads it once
    // (absorbed), credits the count and tells the page.
    M.gave = Math.max(0, Math.floor((t.magicka ?? 0) - had));
    if (t.activeEffects.length) this._wake(nowMs);
    const W = SPELL_WORD;
    const o = (r?.saved ? W.saved : 0) | (r?.resisted ? W.resisted : 0) | (r?.absorbed ? W.absorbed : 0) | (r?.chanceFailed ? W.failed : 0) | (r?.paralyzed ? W.held : 0);
    const fx = this.lingering(M);
    M.said = JSON.stringify(fx);
    return { dmg: Math.round(took.dmg), m: took.m, f: took.f, o, fx };
  }

  /** The magicka the seat's last landing gave it back by Spell Absorption, read once. */
  absorbed(seat) {
    const M = this.seats.get(keyOf(seat));
    const n = M?.gave ?? 0;
    if (M) M.gave = 0;
    return n;
  }

  /**
   * A self cast the server judged: its wards go on the seat's target, as its page lands them, and a Cure Paralyzation
   * or a Dispel Magic ends what the server holds, as it ends the page's. The rest of the spell is the page's. A party
   * mate's gift (`ally`) lands as its page lands one: as a self cast of the effects a gift may carry (allyCastSpell),
   * apart from the seat's own, so the two never merge. A bottle (`bottle`) lands with no save and no chance roll, and
   * so does the ward a path's rider lands with the seat's own signature self cast (arcanePowers.js).
   */
  selfCast(seat, given, level, nowMs, ally = false, bottle = false) {
    const spell = ally ? allyCastSpell(given) : given;
    const all = (spell?.effects ?? []).filter(Boolean);
    const mine = all.filter((e) => wardOf(e) || isCureParalyzation(e));
    // a Fortify the seat cast or drank lands on its target too, and so do a bottle's keyed effects; its sheet wears
    // them (seatBuffs.js)
    mine.push(...all.filter(isBuffEffect));
    // and its concealments, which hide the seat from the room's foes (seatConceal.js)
    mine.push(...all.filter(hides));
    // and a bottle's elemental shield, whose ward stands on the target beside the wards (potionEffects.js)
    if (bottle) mine.push(...all.filter((e) => elementalShieldElement(e) !== null));
    const dispels = all.some((e) => isDispelMagic(e));
    const rider = ally || bottle || !seat.sheet ? null : signatureSelfWard(seat.sheet, given);
    if (!mine.length && !dispels && !rider) return;
    const M = this.of(seat, nowMs);
    if (dispels) {
      this._givenBack(seat, M.target.activeEffects, nowMs);
      M.target.activeEffects = [];
    }
    const saved = M.target.activeEffects.filter((/** @type {any} */ a) => a.saved).map((/** @type {any} */ a) => [a, a.roundsRemaining]);
    try {
      const by = ally || bottle ? null : { entity: M.target, sinks: {} };
      // a bottle lands as its page lands one online: one potion of each Fortify in force (potionEffects.js)
      const ctx = bottle ? { bypassSavingThrows: true, bypassChance: true, onePotion: true, help: potionHelpOf(seat.sheet) } : ally ? { allyCast: true } : { help: castHelpOf(seat.sheet) };
      // a party feast's gift adds as a dish does, as on the page (hostMagic.js applySpellToPlayer)
      if (ally && isFeastRecord(spell)) Object.assign(ctx, { feast: true });
      if (bottle) lend(M.target, this._currents(seat));
      const sinks = bottle ? this._bottleSinks(seat, nowMs) : this._sinks({ dmg: 0, m: 0, f: 0 });
      if (mine.length) applySpell({ ...spell, effects: mine }, level, M.target, sinks, bottle ? MOST : this.rolls, by, ctx);
      if (rider) applySpell(rider, castingLevel(M.sheet), M.target, this._sinks({ dmg: 0, m: 0, f: 0 }), this.rolls, null, { bypassSavingThrows: true, bypassChance: true, powerCast: true });
    } catch (e) {
      if (this.threw++ === 0) this.log(`spells: ${this.room} could not keep ${seat.name ?? '?'}'s ${spell?.name || spell?.index}: ${/** @type {any} */ (e)?.message ?? e}`);
    }
    // a cast that renewed an entry the record saved makes it the server's own, which goes with the seat
    for (const [entry, rounds] of saved) if (entry.roundsRemaining > rounds) delete entry.saved;
    if (M.target.activeEffects.length) this._wake(nowMs);
    this._wear(M);
    this._tell(M, { dmg: 0, m: 0, f: 0 }, nowMs);
  }

  /**
   * The seat leaves the room. The wards the server judged on it that still run (a self cast, a mate's gift, a
   * bottle) go with its character, as plain data in its carries with the wall time, and stand here no more. A saved
   * one and a worn piece's, which runs no rounds, are the record's, read again where it sits next. Answers how
   * many wards went.
   */
  park(seat, wallMs) {
    const carry = seat?.events?.carry;
    const M = carry ? this.seats.get(keyOf(seat)) : null;
    const t = M?.target;
    if (!t) return 0;
    M.parked = seat;
    const goes = (/** @type {any} */ a) => isWardEntry(a) && !a.saved && !a.ended && a.roundsRemaining > 0;
    carry.wards = t.activeEffects.filter(goes).slice(0, WARDS_CARRIED).map((/** @type {any} */ a) => ({ ...a, at: wallMs }));
    // a concealment the server judged goes with the character too, with the rounds it has left (seatConceal.js)
    carry.wards.push(...t.activeEffects.filter(hidingEntry).map((/** @type {any} */ a) => ({ ...a, at: wallMs })));
    t.activeEffects = t.activeEffects.filter((/** @type {any} */ a) => !goes(a));
    t.activeEffects = t.activeEffects.filter((/** @type {any} */ a) => !hidingEntry(a));
    // the buffs go too, beside the wards, and the sheet the next room reads wears none of this room's
    carry.buffs = t.activeEffects.filter((/** @type {any} */ a) => isBuffEntry(a) && !a.saved && a.roundsRemaining > 0).slice(0, BUFFS_CARRIED).map((/** @type {any} */ a) => ({ ...a, at: wallMs }));
    t.activeEffects = t.activeEffects.filter((/** @type {any} */ a) => !isBuffEntry(a));
    wearBuffs(M.sheet, t);
    return carry.wards.length;
  }

  /**
   * The seat arrives: its target stands from here, with what its record saved and its worn pieces cast. The wards its
   * character carried from the room it left stand on it too, each once, less the rounds the way took on the wall
   * clock. So a bottle drunk before a dungeon's door counts inside it. Answers how many stand.
   */
  arrive(seat, wallMs, nowMs) {
    const carry = seat?.events?.carry;
    const wards = Array.isArray(carry?.wards) ? carry.wards : [];
    this.of(seat, nowMs);
    this._buffsArrive(seat, carry, wallMs, nowMs);
    if (!wards.length) return 0;
    carry.wards = null;
    const t = this.of(seat, nowMs).target;
    let n = 0;
    for (const { at, ...ward } of wards) {
      const rounds = ward.roundsRemaining - Math.floor(Math.max(0, wallMs - at) / this.roundMs);
      // a carried concealment stands again as a ward does
      if (!isWardEntry(ward) && hidingEntry({ ...ward, roundsRemaining: rounds })) {
        t.activeEffects.push({ ...ward, roundsRemaining: rounds });
        n++;
      }
      if (!isWardEntry(ward) || !(rounds > 0)) continue;
      t.activeEffects.push({ ...ward, roundsRemaining: rounds });
      n++;
    }
    if (n) this._wake(nowMs);
    return n;
  }

  /**
   * The seat died: what a foe's spell left on it ends with its life, and its page is told. Its wards, its buffs and
   * its concealments stay, as they stay on its page (deathRespawn.js reviveForPlay).
   */
  died(seat, nowMs) {
    const M = this.seats.get(keyOf(seat));
    if (!M?.target?.activeEffects.length) return;
    M.target.activeEffects = M.target.activeEffects.filter((/** @type {any} */ a) => isWardEntry(a) || isBuffEntry(a) || hidingEntry(a));
    this._worn(M);
    this._wear(M);
    this._tell(M, { dmg: 0, m: 0, f: 0 }, nowMs);
  }

  /** The seat's target as it stands, or null where nothing the server judged has landed on it yet. */
  targetOf(seat) {
    return this.seats.get(keyOf(seat))?.target ?? null;
  }

  /** Whether the server holds the seat paralysed: its blows and shots are refused and its body does not move. */
  paralysed(seat) {
    const t = this.seats.get(keyOf(seat))?.target;
    return !!t && t.activeEffects.length > 0 && entityIsParalyzed(t);
  }

  /** How long the server has held the seat paralysed, in milliseconds. */
  heldFor(seat, nowMs) {
    return this.paralysed(seat) ? nowMs - this.seats.get(keyOf(seat)).heldAt : 0;
  }

  /** Ends the paralysis on the seat, as a Cure Paralyzation does, and tells its page. */
  cured(seat, nowMs) {
    const M = this.of(seat, nowMs);
    M.target.activeEffects = M.target.activeEffects.filter((/** @type {any} */ a) => a.kind !== 'paralyze');
    this._tell(M, { dmg: 0, m: 0, f: 0 }, nowMs);
  }

  /** Takes `points` of magicka that no cast cost: the Discipline's share stays the last cast's. */
  drained(seat, points, nowMs) {
    if (!(points > 0)) return;
    const pool = this.vitals?.ledger(seat, nowMs).m;
    const lastCost = pool?.lastCost;
    this._tell(this.of(seat, nowMs), { dmg: 0, m: points, f: 0 }, nowMs);
    if (pool) pool.lastCost = lastCost;
  }

  /** Whether a step of the seat that came at `atMs` is replayed with no input: it is held, past its hold's grace. */
  stilled(seat, atMs) {
    return this.paralysed(seat) && !(atMs <= this.seats.get(keyOf(seat)).heldAt + holdGraceMs(seat));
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
  /** A seat was welcomed: what still lingers on its count is said at once, so a page that joined again in a hold
   *  is held from its first frame and not from the next round's word. */
  welcomed(seat) {
    const M = this.seats.get(keyOf(seat));
    if (!M?.target) return;
    // the rounds' words follow the seat that is here
    M.seat = seat;
    const fx = this.lingering(M);
    M.said = JSON.stringify(fx);
    if (fx.length) seat.send?.({ t: 'fx', l: fx });
  }

  _tell(M, took, nowMs) {
    // Health is told and taken in whole points. What a round took under one is carried to the next round, so a
    // frame never names a health of nought, which its page would refuse whole, and the list with it.
    const whole = Math.floor((took.dmg ?? 0) + (M.part ?? 0));
    M.part = (took.dmg ?? 0) + (M.part ?? 0) - whole;
    const seat = M.seat;
    took = { ...took, dmg: whole > 0 ? (this.vitals?.roundLeft?.(seat, whole, nowMs) ?? whole) : whole };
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

  /** The buffs the seat's character carried from the room it left: on its target here, for the rounds they have left. */
  _buffsArrive(seat, carry, wallMs, nowMs) {
    const buffs = Array.isArray(carry?.buffs) ? carry.buffs : [];
    if (!buffs.length) return;
    carry.buffs = null;
    const M = this.of(seat, nowMs);
    for (const { at, ...buff } of buffs) {
      const rounds = roundsOnArrival(buff, Math.floor(Math.max(0, wallMs - at) / this.roundMs), M.sheet);
      if (isBuffEntry(buff) && rounds > 0) M.target.activeEffects.push({ ...buff, roundsRemaining: rounds });
    }
    this._wake(nowMs);
    this._wear(M);
  }

  /** The room's rounds for every seat that holds an effect: each runs, takes what it takes and ends when its rounds do. */
  step(nowMs) {
    if (this.roundAt === -Infinity || nowMs < this.roundAt) return;
    const rounds = Math.min(ROUNDS_AT_ONCE, 1 + Math.floor((nowMs - this.roundAt) / this.roundMs));
    this.roundAt += rounds * this.roundMs;
    let live = false;
    for (const [key, M] of this.seats) {
      const t = M.target;
      if (t) this._worn(M);
      if (!t?.activeEffects.length) {
        if (M.seat.left) this.seats.delete(key);
        continue;
      }
      const took = { dmg: 0, m: 0, f: 0 };
      const sinks = this._sinks(took);
      const before = [...t.activeEffects];
      for (let k = 0; k < rounds && t.activeEffects.length; k++) tickActiveEffects(t, sinks, this.rolls);
      this._givenBack(M.seat, before.filter((a) => !t.activeEffects.includes(a)), nowMs);
      this._wear(M);
      this._tell(M, took, nowMs);
      if (t.activeEffects.length) live = true;
    }
    if (!live) this.roundAt = -Infinity;
  }
}
