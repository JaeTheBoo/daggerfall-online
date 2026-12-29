// @ts-check
// A companion's blow on the server's foes. A crew hand or a sworn revenant stands on its player's own client and rides
// the room's own lane, so the server holds no body for it. Its client sends each swing that reaches one of the
// server's foes as an `ally` frame: the foe, the companion's number, its species and its feet, and for a spell the
// spell's index. The server takes no damage from the client. It rolls the blow itself, as DFU rolls one foe's at another
// (EnemyAttack.ApplyDamageToNonPlayer), from a stand-in of that species at the seat's level, and lands it as the
// seat's own blow: the kill, the fighters, the wrath's clock and the loot's killer are the seat's. A sworn revenant's
// frame names its record, and its stand-in wears the strength that record holds (swornRecords.js).
import { ENEMY_BASICS, enemyEntityType } from '../../src/characters/enemy/enemyBasics.js';
import { makeEnemyEntity, loadEnemyCareer } from '../../src/characters/enemy/enemyEntity.js';
import { MELEE_DISTANCE } from '../../src/characters/enemy/enemyMotor.js';
import { PRIMARY_ATTACK_ANIM_SPEED } from '../../src/characters/mobile/mobileUnit.js';
import { calculateAttackDamage, chooseEnemyWeapon, dropWeaponIfTargetImmune } from '../../src/combat/formulas.js';
import { equipEnemy, hasBowAttack } from '../../src/scenes/hostCombat.js';
import { applySpell } from '../../src/systems/effects.js';
import { assignEnemySpells } from '../../src/systems/enemySpells.js';
import { EXPLOSION_RADIUS } from '../../src/systems/spellcast.js';
import { HELD_SHAFT_M } from './heldBlows.js';
import { FOE_CAST_SLACK_M } from './heldCasts.js';
import { REACHED_WIDTH_M } from './spells.js';
import { CATCH_UP_M } from '../../src/scenes/crewAshore.js';
import { COMPANION_SLOTS } from '../../src/systems/companionSlots.js';
import { NAVAL_VENDOR, REVENANT_VENDOR } from '../../src/net/realm/realmGoldLaw.js';
import { FOE_LEVEL_MAX, HIT_HZ_MAX } from '../../src/net/wire.js';
import { take } from './bucket.js';
import { declaredMode } from './ledFoes.js';
import { countRefusal, refusalReasons } from './refusalTally.js';
import { standSworn, swornNamed } from './swornRecords.js';
import { laySwornGifts, swornElementBlow } from '../../src/systems/revenant/swornGifts.js';

/** How much a companion's swing may bunch on the wire: two at once, as a seat's may. */
export const ALLY_SWING_BANK = 2;
/** How far past its reach a companion may stand from where the server believes the foe, as a seat may. */
export const ALLY_REACH_SLACK_M = 1;
/** How far a companion's feet and the foe's may differ in height. */
export const ALLY_UP_M = 3;
/** How far past the companion's leash it may stand from where the server believes its player: the shadow lags. */
export const ALLY_LEASH_SLACK_M = 5;
/** How long a companion's number is held after its last blow. A number past the seat's slots takes an idle one's. */
export const ALLY_IDLE_MS = 5000;
/** How often a seat's refused companion blows are written to the log, with the count since the last line. */
export const ALLY_TOLD_MS = 10_000;
/** How long after a blast's first frame another foe's still names the same blast, in milliseconds: a page sends one
 *  frame for each foe its blast met, all in one pass. */
export const ALLY_BLAST_MS = 250;
/** The height of a body's chest over its feet, where the wall check runs, as the seat's own reach reads it. */
const CHEST_M = 1;
/** A spell's range by its number in SPELLS.STD (spellcast.js TARGET_TYPES). */
const RANGE = Object.freeze({ self: 0, touch: 1, bolt: 2, aboutCaster: 3, areaAtRange: 4 });

/**
 * The species a record's companions are: each crew hand ashore in the sea's record and each sworn revenant in the
 * feud's. A save's own words, each a mobile id. Empty for a record that holds none.
 * @param {any} snap the parsed save
 * @returns {number[]}
 */
export function recordCompanions(snap) {
  const kinds = [];
  const crew = snap?.modData?.[NAVAL_VENDOR]?.party?.party;
  for (const hand of Array.isArray(crew) ? crew : []) if (Number.isInteger(hand?.mobile)) kinds.push(hand.mobile);
  // a hand of any of the record's crews may be taken ashore after the record was read, and the record is read again
  // only at the next save: each crewed boat's roster is the crew the server holds
  for (const boat of Object.values(snap?.modData?.[NAVAL_VENDOR]?.boats ?? {})) {
    const hands = boat?.mates?.hands;
    for (const hand of Array.isArray(hands) ? hands : []) if (Number.isInteger(hand?.mobile) && !kinds.includes(hand.mobile)) kinds.push(hand.mobile);
  }
  const feud = snap?.modData?.[REVENANT_VENDOR]?.list;
  for (const revenant of Array.isArray(feud) ? feud : [])
    if (revenant?.sworn && !revenant.defeated && !revenant.gone && Number.isInteger(revenant.mobileType)) kinds.push(revenant.mobileType);
  return kinds;
}

/** The species a seat's companions may be: its record's, and each held revenant that knelt to it since (ledRevenant.js noteOath). */
const companionKinds = (/** @type {any} */ seat) => [...(Array.isArray(seat.companions) ? seat.companions : []), ...(seat.oaths ?? [])];

/** Whether the server can stand a species: a monster or a class with a row, as the roster's build asks. */
const standable = (/** @type {number} */ species) => {
  const basics = ENEMY_BASICS[species];
  const kind = basics ? enemyEntityType(species) : null;
  return !!basics && (kind === 'monster' || kind === 'class');
};

/**
 * The quickest a companion of a species can swing, in seconds: its shortest attack row at the attack's frame rate
 * (MobileUnit's `PRIMARY_ATTACK_ANIM_SPEED`). A blow lands once an attack, so no honest companion lands faster.
 * @param {any} basics
 */
export function allySwingS(basics) {
  const rows = [basics?.primaryAttackAnimFrames ?? [0, 1, 2, 3, 4]];
  for (const n of [2, 3, 4, 5]) if (basics?.[`primaryAttackAnimFrames${n}`]) rows.push(basics[`primaryAttackAnimFrames${n}`]);
  return Math.min(...rows.map((row) => row.length)) / PRIMARY_ATTACK_ANIM_SPEED;
}

/** A companion's blow as the room's landing names it (foes.js _land): one the record does not list stands on its page's
 *  word, as an ally it called does (unprovedKills.js). */
const companionSource = (/** @type {number} */ species, /** @type {boolean} */ listed) => ({ companion: species, ...(listed ? {} : { called: true }) });

/** The id of the revenant's record a blow names, or null for a crew hand's. */
const revenantOf = (/** @type {{ rv?: string }} */ blow) => blow.rv ?? null;

const ground = (/** @type {ArrayLike<number>} */ a, /** @type {ArrayLike<number>} */ b) => Math.hypot(a[0] - b[0], a[2] - b[2]);
const apart = (/** @type {ArrayLike<number>} */ a, /** @type {ArrayLike<number>} */ b) => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);
/** The chest of a body whose feet are at `feet`. */
const chestOf = (/** @type {ArrayLike<number>} */ feet) => [feet[0], feet[1] + CHEST_M, feet[2]];

export class AllyBlows {
  /** @param {any} foes the room's foes (foes.js RoomFoes) */
  constructor(foes) {
    this.foes = foes;
    /** Per seat: its companions by number, its blows landed and refused, and its log's clock. */
    this.seats = new WeakMap();
  }

  _state(seat) {
    let state = this.seats.get(seat);
    if (!state) this.seats.set(seat, (state = { companions: new Map(), landed: 0, refused: 0, why: new Map(), toldAt: -Infinity, untold: 0 }));
    return state;
  }

  /**
   * One `ally` frame: a seat's companion `blow.n`, of species `blow.m`, standing at `blow.f`, swings at foe `blow.i`.
   * `blow.rv` names a sworn revenant's record.
   * Answers the damage that reached the foe, a promise of it while the companion's stand-in is still built, or null
   * for a blow refused or on no live foe.
   * @param {any} seat @param {{ i: number, n: number, m: number, f: number[], xs?: true, sh?: true, sp?: number, rv?: string }} blow
   */
  blow(seat, blow, nowMs = this.foes.nowMs) {
    const foes = this.foes;
    const state = this._state(seat);
    const body = seat.shadow?.anchored ? seat.shadow.motor : null;
    if (!body) return this._refuse(seat, state, 'no body', nowMs);
    const foe = blow.xs ? foes.rest.get(blow.i) : foes.foes[blow.i];
    if (!foe || foe.dead) return null;
    const kinds = companionKinds(seat);
    const listed = kinds.includes(blow.m);
    // on a held foe, where the page's own number stood under GS_DECLARED=log, a species the server does not know of
    // yet still fights under log, and the log says so
    if ((!listed && (declaredMode() === 'refuse' || !foe.led)) || !standable(blow.m)) return this._refuse(seat, state, 'a species none of its record\'s companions is', nowMs);
    if (!take(foes._seat(seat, nowMs).bank, nowMs, HIT_HZ_MAX, HIT_HZ_MAX)) return this._refuse(seat, state, 'past the frame rate', nowMs);
    if (!listed) this._unlisted(seat, state, blow.m, nowMs);
    const companion = this._companion(seat, state, blow, Math.min(COMPANION_SLOTS, listed ? kinds.length : COMPANION_SLOTS), nowMs);
    if (!companion) return this._refuse(seat, state, 'past its companion slots', nowMs);
    if (companion.species !== blow.m) return this._refuse(seat, state, 'a number another species holds', nowMs);
    if (companion.revenant !== revenantOf(blow)) return this._refuse(seat, state, 'a number another companion holds', nowMs);
    this._wears(seat, companion, swornNamed(seat, blow));
    if (ground(blow.f, body.pos) > CATCH_UP_M + ALLY_LEASH_SLACK_M) return this._refuse(seat, state, 'too far from its player', nowMs);
    const source = companionSource(blow.m, listed);
    if (blow.sp != null) return this._spell(seat, state, foe, companion, blow, nowMs, source);
    const shaft = blow.sh === true;
    if (shaft && !hasBowAttack(ENEMY_BASICS[blow.m])) return this._refuse(seat, state, 'a shaft from a kind with no bow', nowMs);
    if (!(shaft ? this._shoots(blow.f, foe) : this._reaches(blow.f, foe))) return this._refuse(seat, state, 'out of reach', nowMs);
    if (!take(companion.bank, nowMs, 1 / companion.swingS, ALLY_SWING_BANK)) return this._refuse(seat, state, 'quicker than its swing', nowMs);
    companion.at = nowMs;
    state.landed++;
    if (companion.entity) return this._strike(seat, foe, companion.entity, nowMs, source, shaft);
    return companion.ready.then((entity) => (entity ? this._strike(seat, foe, entity, this.foes.nowMs, source, shaft) : null));
  }

  /**
   * A companion's spell at a foe (`blow.sp`, its index in SPELLS.STD): one its stand-in's kind casts at another, that
   * reaches the foe by its own range, no quicker than the companion swings. It lands as the seat's spell on a foe
   * does, through the room's spells, and its rounds are the room's to run.
   */
  _spell(seat, state, foe, companion, blow, nowMs, source) {
    const land = (/** @type {any} */ entity, /** @type {number} */ at) => {
      const spell = entity.spells?.find((s) => s?.index === blow.sp && s.rangeType !== RANGE.self) ?? null;
      if (!spell) return this._refuse(seat, state, 'a spell its kind does not cast', at);
      if (!this._carries(spell, blow.f, foe)) return this._refuse(seat, state, 'out of its spell’s reach', at);
      if (!this._casts(companion, spell, foe, at)) return this._refuse(seat, state, 'quicker than its cast', at);
      companion.at = at;
      state.landed++;
      return this._cast(seat, foe, entity, spell, source);
    };
    if (companion.entity) return land(companion.entity, nowMs);
    return companion.ready.then((entity) => (entity ? land(entity, this.foes.nowMs) : null));
  }

  /**
   * Whether `spell` from a companion at `feet` reaches the foe by its range. A touch has a swing's reach, since its
   * page casts one from there, and a bolt a shaft's flight. An area about the companion is its sphere. An area at
   * range flies as a bolt does, and its blast reaches a foe out of sight beside one it could be cast at.
   */
  _carries(spell, feet, foe) {
    if (spell.rangeType === RANGE.touch) return this._reaches(feet, foe);
    if (spell.rangeType === RANGE.bolt) return this._shoots(feet, foe);
    if (spell.rangeType === RANGE.aboutCaster) return this._bursts(feet, foe);
    return spell.rangeType === RANGE.areaAtRange && (this._shoots(feet, foe) || this._blastBeside(feet, foe));
  }

  /**
   * Whether a companion may cast now, spending one swing of its bank a cast. A blast comes as one frame for each foe
   * it met, so a frame of the same area within ALLY_BLAST_MS is the same cast: each foe once, no further from the
   * first than a blast is wide.
   */
  _casts(companion, spell, foe, nowMs) {
    const { blast } = companion;
    const same = blast?.index === spell.index && nowMs - blast.at <= ALLY_BLAST_MS && !blast.met.has(foe) && apart(foe.ai.feet, blast.first) <= REACHED_WIDTH_M;
    if (same) {
      blast.met.add(foe);
      return true;
    }
    if (!take(companion.bank, nowMs, 1 / companion.swingS, ALLY_SWING_BANK)) return false;
    const area = spell.rangeType === RANGE.aboutCaster || spell.rangeType === RANGE.areaAtRange;
    companion.blast = area ? { index: spell.index, at: nowMs, first: Array.from(foe.ai.feet), met: new Set([foe]) } : null;
    return true;
  }

  /** The stand-in's spell landed on the foe as the seat's, as a foe's spell lands on another (spells.js `_strikeFoe`). */
  _cast(seat, foe, entity, spell, source) {
    if (foe.dead) return 0;
    this._gifted(seat, entity);
    const spells = this.foes.spells;
    const before = foe.entity.health;
    applySpell(spell, entity.level, foe.entity, spells._sinks(foe, seat, entity, spell.element ?? null, { source }), this.foes.rolls, { entity, sinks: {} });
    spells._hold(foe, seat);
    return Math.max(0, before - foe.entity.health);
  }

  /** The seat's companion `blow.n`, held or taken now: an idle one's slot is given up for it when the seat's are full. */
  _companion(seat, state, blow, slots, nowMs) {
    const held = state.companions.get(blow.n) ?? this._renumbered(state, blow);
    if (held) return held;
    if (state.companions.size >= slots) {
      let idle = null;
      for (const [n, companion] of state.companions) if (nowMs - companion.at >= ALLY_IDLE_MS && (!idle || companion.at < idle[1].at)) idle = [n, companion];
      if (!idle) return null;
      state.companions.delete(idle[0]);
    }
    const level = Math.max(1, Math.min(FOE_LEVEL_MAX, Math.trunc(seat.level ?? seat.sheet?.level ?? 1) || 1));
    const companion = { species: blow.m, revenant: revenantOf(blow), sworn: null, level, swingS: allySwingS(ENEMY_BASICS[blow.m]), bank: { n: ALLY_SWING_BANK, at: nowMs }, blast: null, at: nowMs, entity: null, ready: Promise.resolve(null) };
    this._stand(seat, companion, swornNamed(seat, blow));
    state.companions.set(blow.n, companion);
    return companion;
  }

  /**
   * The sworn revenant `blow` names, where the seat holds it under another number: its page stood it again, with a new
   * one. It takes the new number with its swing bank, so one revenant never swings under two. Null for none.
   */
  _renumbered(state, blow) {
    if (blow.rv == null) return null;
    for (const [n, companion] of state.companions) {
      if (companion.revenant !== blow.rv || companion.species !== blow.m) continue;
      state.companions.delete(n);
      state.companions.set(blow.n, companion);
      return companion;
    }
    return null;
  }

  /** Stands `companion` again where the seat's record of it is another than its stand-in wears: the record was read again. */
  _wears(seat, companion, sworn) {
    if (companion.sworn !== sworn) this._stand(seat, companion, sworn);
  }

  /** Builds `companion`'s stand-in, with the strength of its record `sworn` where it is a sworn revenant. */
  _stand(seat, companion, sworn) {
    companion.sworn = sworn;
    companion.entity = null;
    companion.ready = this._standIn(companion.species, companion.level, sworn).then(
      (entity) => {
        // a stand-in built from a record read before this one is not its own any more
        if (companion.sworn === sworn) companion.entity = entity;
        return entity;
      },
      (err) => {
        this.foes.log(`ally: ${this.foes.key} could not stand a ${companion.species} for ${seat.name ?? '?'}: ${err?.message ?? err}`);
        return null;
      },
    );
  }

  /** A companion's stand-in: its species built at the seat's level, with the kit the roster's build puts on a foe, and a
   *  sworn revenant's strength over them as its page's body wears it. */
  async _standIn(species, level, sworn = null) {
    const foes = this.foes;
    const career = await loadEnemyCareer(species, foes.level.bytes);
    const entity = makeEnemyEntity(species, ENEMY_BASICS[species], career, level, foes.rolls);
    entity.items = [];
    equipEnemy(entity, species, level, foes.rolls);
    // and the spells its kind casts, as the client's build gives them, for a companion's spell at a foe
    if (foes.spells?.book) assignEnemySpells(entity, foes.spells.book);
    if (sworn) standSworn(entity, sworn);
    return entity;
  }

  /** Whether a companion's shaft or bolt from `feet` meets the foe along its trail: no further than one flies, nothing between. */
  _shoots(feet, foe) {
    return this._along(foe, (at) => apart(at, feet) <= HELD_SHAFT_M && this.foes.sees(chestOf(feet), chestOf(at)));
  }

  /** Whether an area about a companion at `feet` meets the foe along its trail: its sphere and the foe's body, nothing between. */
  _bursts(feet, foe) {
    const centre = chestOf(feet);
    return this._along(foe, (at) => apart(chestOf(at), centre) <= EXPLOSION_RADIUS + ALLY_REACH_SLACK_M && this.foes.sees(centre, chestOf(at)));
  }

  /** Whether an area at range from `feet` may have met the foe by its blast alone: another live foe stands in its
   *  flight, within a blast of this one with nothing between the two. */
  _blastBeside(feet, foe) {
    return this.foes.spells._live().some((/** @type {any} */ other) => other !== foe && apart(other.ai.feet, foe.ai.feet) <= EXPLOSION_RADIUS + FOE_CAST_SLACK_M && this._shoots(feet, other) && this.foes.sees(chestOf(other.ai.feet), chestOf(foe.ai.feet)));
  }

  /** Whether `meets` holds where the foe stands or anywhere along its trail. */
  _along(foe, meets) {
    const n = Math.min(foe.trailN ?? 0, (foe.trail?.length ?? 0) / 3);
    for (let k = -1; k < n; k++) if (meets(k < 0 ? foe.ai.feet : foe.trail.subarray(k * 3, k * 3 + 3))) return true;
    return false;
  }

  /** Whether a companion at `feet` reaches the foe anywhere along its trail, with no wall between their chests. */
  _reaches(feet, foe) {
    const foes = this.foes;
    const n = Math.min(foe.trailN, foe.trail.length / 3);
    for (let k = -1; k < n; k++) {
      const at = k < 0 ? foe.ai.feet : foe.trail.subarray(k * 3, k * 3 + 3);
      if (ground(at, feet) > MELEE_DISTANCE + ALLY_REACH_SLACK_M || Math.abs(at[1] - feet[1]) > ALLY_UP_M) continue;
      if (foes.sees([feet[0], feet[1] + CHEST_M, feet[2]], [at[0], at[1] + CHEST_M, at[2]])) return true;
    }
    return false;
  }

  /** A sworn revenant's stand-in wears what the seat's gear gives it now, by the rule its page's body wears it. */
  _gifted(seat, entity) {
    if (entity.revenant?.sworn) laySwornGifts(entity, seat.sheet);
  }

  /** The blow rolled from the stand-in, as DFU rolls a foe's blow at another foe, and landed as the seat's own. A
   *  shaft is rolled on its bow, as a held foe's shaft at another is (heldBlows.js). */
  _strike(seat, foe, entity, nowMs, source, shaft = false) {
    if (foe.dead) return 0;
    this._gifted(seat, entity);
    const weapon = shaft ? entity.weapon : chooseEnemyWeapon(dropWeaponIfTargetImmune(entity.weapon, foe.entity), ENEMY_BASICS[entity.mobileType]);
    const rolled = swornElementBlow(entity, foe.entity, calculateAttackDamage(entity, foe.entity, { weapon, rolls: this.foes.rolls }));
    return this.foes._land(foe, seat, Math.max(0, Number(rolled) || 0), nowMs, { kind: shaft ? 'arrow' : 'melee', weapon }, source);
  }

  /** A refused blow, counted for the seat's leave line and written to the log once an `ALLY_TOLD_MS` with its reason. */
  _refuse(seat, state, why, nowMs) {
    countRefusal(state, why);
    state.untold++;
    if (nowMs - state.toldAt >= ALLY_TOLD_MS) {
      this.foes.log(`ally: ${seat.name ?? '?'} in ${this.foes.key}: ${state.untold} companion blows refused, the last for ${why}`);
      state.toldAt = nowMs;
      state.untold = 0;
    }
    return null;
  }

  /** A blow by a species the seat's record does not list, let stand under GS_DECLARED=log: logged once an `ALLY_TOLD_MS`. */
  _unlisted(seat, state, species, nowMs) {
    state.unlisted = (state.unlisted ?? 0) + 1;
    if (nowMs - (state.unlistedAt ?? -Infinity) < ALLY_TOLD_MS) return;
    this.foes.log(`ally: ${seat.name ?? '?'} in ${this.foes.key}: ${state.unlisted} blows by a companion of species ${species} its record does not list, which GS_DECLARED=refuse refuses`);
    state.unlistedAt = nowMs;
    state.unlisted = 0;
  }

  /** A seat's companion blows, for its leave line; empty when it sent none. */
  summary(seat) {
    const state = this.seats.get(seat);
    if (!state || !(state.landed || state.refused)) return '';
    return `, ${state.landed} companion blows landed, ${state.refused} refused${refusalReasons(state.why)}`;
  }
}
