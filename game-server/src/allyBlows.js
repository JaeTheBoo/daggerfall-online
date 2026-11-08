// @ts-check
// A companion's blow on the server's foes. A crew hand or a sworn revenant stands on its player's own client and rides
// the room's own lane, so the server holds no body for it. Its client sends each swing that reaches one of the
// server's foes as an `ally` frame: the foe, the companion's number, its species and its feet. The server takes no
// damage from the client. It rolls the blow itself, as DFU rolls one foe's blow at another
// (EnemyAttack.ApplyDamageToNonPlayer), from a stand-in of that species at the seat's level, and lands it as the
// seat's own blow: the kill, the fighters, the wrath's clock and the loot's killer are the seat's.
import { ENEMY_BASICS, enemyEntityType } from '../../src/characters/enemy/enemyBasics.js';
import { makeEnemyEntity, loadEnemyCareer } from '../../src/characters/enemy/enemyEntity.js';
import { MELEE_DISTANCE } from '../../src/characters/enemy/enemyMotor.js';
import { PRIMARY_ATTACK_ANIM_SPEED } from '../../src/characters/mobile/mobileUnit.js';
import { calculateAttackDamage, chooseEnemyWeapon, dropWeaponIfTargetImmune } from '../../src/combat/formulas.js';
import { equipEnemy } from '../../src/scenes/hostCombat.js';
import { CATCH_UP_M } from '../../src/scenes/crewAshore.js';
import { COMPANION_SLOTS } from '../../src/systems/companionSlots.js';
import { NAVAL_VENDOR, REVENANT_VENDOR } from '../../src/net/realm/realmGoldLaw.js';
import { FOE_LEVEL_MAX, HIT_HZ_MAX } from '../../src/net/wire.js';
import { take } from './bucket.js';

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
/** The height of a body's chest over its feet, where the wall check runs, as the seat's own reach reads it. */
const CHEST_M = 1;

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
  const feud = snap?.modData?.[REVENANT_VENDOR]?.list;
  for (const revenant of Array.isArray(feud) ? feud : [])
    if (revenant?.sworn && !revenant.defeated && !revenant.gone && Number.isInteger(revenant.mobileType)) kinds.push(revenant.mobileType);
  return kinds;
}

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

const ground = (/** @type {ArrayLike<number>} */ a, /** @type {ArrayLike<number>} */ b) => Math.hypot(a[0] - b[0], a[2] - b[2]);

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
   * Answers the damage that reached the foe, a promise of it while the companion's stand-in is still built, or null
   * for a blow refused or on no live foe.
   * @param {any} seat @param {{ i: number, n: number, m: number, f: number[], xs?: true }} blow
   */
  blow(seat, blow, nowMs = this.foes.nowMs) {
    const foes = this.foes;
    const state = this._state(seat);
    const body = seat.shadow?.anchored ? seat.shadow.motor : null;
    if (!body) return this._refuse(seat, state, 'no body', nowMs);
    const foe = blow.xs ? foes.rest.get(blow.i) : foes.foes[blow.i];
    if (!foe || foe.dead) return null;
    const kinds = Array.isArray(seat.companions) ? seat.companions : [];
    if (!kinds.includes(blow.m) || !standable(blow.m)) return this._refuse(seat, state, 'a species none of its record\'s companions is', nowMs);
    if (!take(foes._seat(seat, nowMs).bank, nowMs, HIT_HZ_MAX, HIT_HZ_MAX)) return this._refuse(seat, state, 'past the frame rate', nowMs);
    const companion = this._companion(seat, state, blow, Math.min(COMPANION_SLOTS, kinds.length), nowMs);
    if (!companion) return this._refuse(seat, state, 'past its companion slots', nowMs);
    if (companion.species !== blow.m) return this._refuse(seat, state, 'a number another species holds', nowMs);
    if (ground(blow.f, body.pos) > CATCH_UP_M + ALLY_LEASH_SLACK_M) return this._refuse(seat, state, 'too far from its player', nowMs);
    if (!this._reaches(blow.f, foe)) return this._refuse(seat, state, 'out of reach', nowMs);
    if (!take(companion.bank, nowMs, 1 / companion.swingS, ALLY_SWING_BANK)) return this._refuse(seat, state, 'quicker than its swing', nowMs);
    companion.at = nowMs;
    state.landed++;
    if (companion.entity) return this._strike(seat, foe, companion.entity, nowMs);
    return companion.ready.then((entity) => (entity ? this._strike(seat, foe, entity, this.foes.nowMs) : null));
  }

  /** The seat's companion `blow.n`, held or taken now: an idle one's slot is given up for it when the seat's are full. */
  _companion(seat, state, blow, slots, nowMs) {
    const held = state.companions.get(blow.n);
    if (held) return held;
    if (state.companions.size >= slots) {
      let idle = null;
      for (const [n, companion] of state.companions) if (nowMs - companion.at >= ALLY_IDLE_MS && (!idle || companion.at < idle[1].at)) idle = [n, companion];
      if (!idle) return null;
      state.companions.delete(idle[0]);
    }
    const level = Math.max(1, Math.min(FOE_LEVEL_MAX, Math.trunc(seat.level ?? seat.sheet?.level ?? 1) || 1));
    const companion = { species: blow.m, level, swingS: allySwingS(ENEMY_BASICS[blow.m]), bank: { n: ALLY_SWING_BANK, at: nowMs }, at: nowMs, entity: null, ready: Promise.resolve(null) };
    companion.ready = this._standIn(blow.m, level).then(
      (entity) => (companion.entity = entity),
      (err) => {
        this.foes.log(`ally: ${this.foes.key} could not stand a ${blow.m} for ${seat.name ?? '?'}: ${err?.message ?? err}`);
        return null;
      },
    );
    state.companions.set(blow.n, companion);
    return companion;
  }

  /** A companion's stand-in: its species built at the seat's level, with the kit the roster's build puts on a foe. */
  async _standIn(species, level) {
    const foes = this.foes;
    const career = await loadEnemyCareer(species, foes.level.bytes);
    const entity = makeEnemyEntity(species, ENEMY_BASICS[species], career, level, foes.rolls);
    entity.items = [];
    equipEnemy(entity, species, level, foes.rolls);
    return entity;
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

  /** The blow rolled from the stand-in, as DFU rolls a foe's blow at another foe, and landed as the seat's own. */
  _strike(seat, foe, entity, nowMs) {
    if (foe.dead) return 0;
    const weapon = chooseEnemyWeapon(dropWeaponIfTargetImmune(entity.weapon, foe.entity), ENEMY_BASICS[entity.mobileType]);
    const rolled = calculateAttackDamage(entity, foe.entity, { weapon, rolls: this.foes.rolls });
    return this.foes._land(foe, seat, Math.max(0, Number(rolled) || 0), nowMs, { kind: 'melee', weapon });
  }

  /** A refused blow, counted for the seat's leave line and written to the log once an `ALLY_TOLD_MS` with its reason. */
  _refuse(seat, state, why, nowMs) {
    state.refused++;
    state.untold++;
    state.why.set(why, (state.why.get(why) ?? 0) + 1);
    if (nowMs - state.toldAt >= ALLY_TOLD_MS) {
      this.foes.log(`ally: ${seat.name ?? '?'} in ${this.foes.key}: ${state.untold} companion blows refused, the last for ${why}`);
      state.toldAt = nowMs;
      state.untold = 0;
    }
    return null;
  }

  /** A seat's companion blows, for its leave line; empty when it sent none. */
  summary(seat) {
    const state = this.seats.get(seat);
    if (!state || !(state.landed || state.refused)) return '';
    const why = [...state.why].map(([reason, n]) => `${n} for ${reason}`).join(', ');
    return `, ${state.landed} companion blows landed, ${state.refused} refused${why ? ` (${why})` : ''}`;
  }
}
