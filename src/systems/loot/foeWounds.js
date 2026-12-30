// @ts-check
// The wounds that go on hurting an enemy after a hit of the player's: poison, a bleed or a burn, of an affix, a special
// gem or a technique (damageWounds.js lays them). A wound pays its points evenly over its time, in whole points, once a beat. A
// new one of the same kind adds what the last had left and starts the time again. The page keeps one book of them for its
// player, and a game server one for each player in a room.
import { marksBlood } from '../../combat/blood/bloodDecals.js';
import { TECHNIQUES } from '../../combat/technique/techniqueRoster.js';
import { GEM_EFFECTS } from '../specialGems/effectNumbers.js';
import { ARROW_POISON_S, BLEED_S, POISON_JUMP_M, VENOM_S } from './damageRules.js';
import { apartOnGround, elementShare, near } from './foeReach.js';

/** How often a wound hurts, in milliseconds. */
export const WOUND_BEAT_MS = 1000;
/** How long each kind of wound lasts, in milliseconds, and what it is, in the order they hurt. */
const WOUNDS = Object.freeze({
  venomStrike: Object.freeze({ lastsMs: VENOM_S * 1000, is: 'poison' }),
  openWound: Object.freeze({ lastsMs: BLEED_S * 1000, is: 'bleed' }),
  poisonArrows: Object.freeze({ lastsMs: ARROW_POISON_S * 1000, is: 'poison' }),
  phantomBlades: Object.freeze({ lastsMs: GEM_EFFECTS.phantomBlades.bleedSeconds * 1000, is: 'bleed' }),
  dragonBreath: Object.freeze({ lastsMs: TECHNIQUES.dragonBreath.burnSeconds * 1000, is: 'fire' }),
  fireTornado: Object.freeze({ lastsMs: TECHNIQUES.fireTornado.burnSeconds * 1000, is: 'fire' }),
});
/** How much of a kind of wound an enemy takes: none of a bleed without blood, and an element by its own share.
 *  @param {any} entity @param {WoundKind} kind */
export const woundShare = (entity, kind) => {
  const { is } = WOUNDS[kind];
  return is === 'bleed' ? Number(marksBlood(entity.basics?.bloodIndex)) : elementShare(entity, is);
};

/**
 * @typedef {keyof typeof WOUNDS} WoundKind
 * @typedef {{ left: number, due: number, settledAt: number, until: number, beatAt: number }} Wound the points still to
 *   come, the points due and not paid, when both were last worked out, when it ends and when it hurts next
 * @typedef {{ metres: number, told: (dead: any, next: any) => void }} WoundJump how far a wound jumps, and who hears of it
 */

/** Moves what came due by `nowMs` from what is still to come. @param {Wound} wound @param {number} nowMs */
function settle(wound, nowMs) {
  const at = Math.min(nowMs, wound.until);
  const span = wound.until - wound.settledAt;
  const passed = span > 0 ? wound.left * ((at - wound.settledAt) / span) : wound.left;
  wound.left -= passed;
  wound.due += passed;
  wound.settledAt = at;
}

/** Every wound one player has laid, by the enemy that carries it. */
export class FoeWounds {
  /** @type {Map<any, Map<WoundKind, Wound>>} */
  #carried = new Map();

  /** How many enemies carry a wound. */
  get size() {
    return this.#carried.size;
  }

  /**
   * Lays `points` of a wound on `foe`, a record of the scene's.
   * @param {any} foe @param {WoundKind} kind @param {number} points @param {number} nowMs
   * @param {number} [lastsMs] how long it goes on: its kind's time, or what one that jumped had left
   */
  lay(foe, kind, points, nowMs, lastsMs = WOUNDS[kind].lastsMs) {
    if (!(points > 0)) return;
    const wounds = this.#carried.get(foe) ?? new Map();
    this.#carried.set(foe, wounds);
    const wound = wounds.get(kind) ?? {
      left: 0,
      due: 0,
      settledAt: nowMs,
      until: nowMs,
      beatAt: nowMs + WOUND_BEAT_MS,
    };
    settle(wound, nowMs);
    wound.left += points;
    wound.settledAt = nowMs;
    wound.until = Math.max(wound.until, nowMs + lastsMs);
    wounds.set(kind, wound);
  }

  /**
   * Pays every beat that came due by `nowMs`, each through `hurt`. The arrow's poison of an enemy that died moves on, and
   * an enemy that is no longer in the scene is forgotten.
   * @param {any} door the scene the player stands in (playerDoor.js) @param {number} nowMs
   * @param {(foe: any, points: number, kind: WoundKind) => void} hurt
   * @param {WoundJump | null} [jump] what has every other wound jump from an enemy that died
   */
  pay(door, nowMs, hurt, jump = null) {
    if (!this.#carried.size) return;
    const standing = new Set(door.foes());
    for (const [foe, wounds] of [...this.#carried]) {
      if (foe.dead) {
        this.#carried.delete(foe);
        this.#spread(door, foe, wounds.get('poisonArrows'), nowMs);
        if (jump) this.#jump(door, foe, wounds, nowMs, jump);
      } else if (!standing.has(foe)) this.#carried.delete(foe);
      else if (!this.#beat(foe, wounds, nowMs, hurt)) this.#carried.delete(foe);
    }
  }

  /** Every wound is forgotten. */
  clear() {
    this.#carried.clear();
  }

  /** Pays `foe`'s beats. Answers whether it still carries a wound, or died of one and has it to pass on.
   * @param {any} foe @param {Map<WoundKind, Wound>} wounds @param {number} nowMs
   * @param {(foe: any, points: number, kind: WoundKind) => void} hurt */
  #beat(foe, wounds, nowMs, hurt) {
    for (const [kind, wound] of [...wounds]) {
      const over = nowMs >= wound.until;
      if (foe.dead || (nowMs < wound.beatAt && !over)) continue;
      settle(wound, nowMs);
      while (wound.beatAt <= nowMs) wound.beatAt += WOUND_BEAT_MS;
      const points = over ? Math.round(wound.due) : Math.floor(wound.due);
      wound.due -= points;
      if (over) wounds.delete(kind);
      if (points >= 1) hurt(foe, points, kind);
    }
    return wounds.size > 0;
  }

  /** What an arrow's poison had left on a dead enemy starts again on the nearest one it can harm. It never grows.
   * @param {any} door @param {any} dead @param {Wound | undefined} poison @param {number} nowMs */
  #spread(door, dead, poison, nowMs) {
    const points = poison ? poison.left + poison.due : 0;
    if (points >= 1) this.#pass(door, dead, 'poisonArrows', points, nowMs, POISON_JUMP_M);
  }

  /** The other wounds of a dead enemy go on where they stood, on the nearest one that can take each.
   * @param {any} door @param {any} dead @param {Map<WoundKind, Wound>} wounds @param {number} nowMs
   * @param {WoundJump} jump */
  #jump(door, dead, wounds, nowMs, { metres, told }) {
    for (const [kind, { left, due, until }] of wounds) {
      if (kind === 'poisonArrows' || until <= nowMs) continue;
      const next = this.#pass(door, dead, kind, left + due, nowMs, metres, until - nowMs);
      if (next) told(dead, next);
    }
  }

  /** `points` of a wound go from a dead enemy to the nearest one within `metres` that can take it, which it answers.
   * @param {any} door @param {any} dead @param {WoundKind} kind @param {number} points @param {number} nowMs
   * @param {number} metres @param {number} [lastsMs] */
  #pass(door, dead, kind, points, nowMs, metres, lastsMs) {
    const feet = dead.ai?.feet;
    if (!feet) return null;
    const [next] = near(door, feet, metres, dead.entity)
      .filter((foe) => woundShare(foe.entity, kind) > 0)
      .sort((a, b) => apartOnGround(a.ai.feet, feet) - apartOnGround(b.ai.feet, feet));
    if (next) this.lay(next, kind, points * woundShare(next.entity, kind), nowMs, lastsMs);
    return next ?? null;
  }
}
