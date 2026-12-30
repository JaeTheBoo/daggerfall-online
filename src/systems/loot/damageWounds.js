// @ts-check
// What the affixes that wound (damageAffixes.js) do when a hit of the player's lands: Venom Strike's poison, Open Wound's
// bleed, and the poison and the explosion of an arrow. A special gem lays its wounds here too. None of them runs the
// attack formula, so none sets off a gem, a strike enchantment or another wound. The scene's door says who keeps the
// wounds: the page for a hit it rolled, a game server's room for one it rolled. An enemy that no scene holds, whom the
// relay runs, takes a wound whole at once.
import { showFollowUp } from '../../ui/hitNumbers.js';
import { TECHNIQUES } from '../../combat/technique/techniqueRoster.js';
import { entityMight } from '../entityMods.js';
import { GEM_EFFECTS } from '../specialGems/effectNumbers.js';
import { gemEffectName } from '../specialGems/effectWords.js';
import { showGem } from '../specialGems/gemStage.js';
import { workingEffects } from '../specialGems/workingGems.js';
import { oweFoe, playerDoor } from '../playerDoor.js';
import { isBow } from './affixShape.js';
import { DAMAGE_NAMES } from './damageAffixes.js';
import { elementTimes, strikeMight } from './damagePowers.js';
import { ARROW_POISON_SHARE, blastReach } from './damageRules.js';
import { elementShare, near } from './foeReach.js';
import { FoeWounds, woundShare } from './foeWounds.js';

/** The page player's own wounds, for a door that keeps none: a game server's names its room's book and time in ms as
 *  `wounds` ({ book, at }). */
const pageWounds = new FoeWounds();
let pageClock = () => performance.now();
/** The time a scene's wounds run on: a game server's room its own, the page its clock. @param {any} door */
const timeAt = (door) => door?.wounds?.at ?? pageClock();

/** @typedef {import('./foeWounds.js').WoundKind} WoundKind */

/** How the gem of Contagion has a dead enemy's wounds jump. @type {import('./foeWounds.js').WoundJump} */
const CONTAGION = Object.freeze({
  metres: GEM_EFFECTS.contagion.range,
  told: (dead, next) => showGem('contagion', { at: dead.ai.feet, foe: next }),
});

/** The name a harm shows under: its technique's, its gem's or its affix's. @param {WoundKind | 'blastArrows'} kind */
function harmName(kind) {
  if (kind === 'dragonBreath' || kind === 'fireTornado') return TECHNIQUES[kind].name;
  return kind === 'phantomBlades' ? gemEffectName(kind) : DAMAGE_NAMES[kind]();
}

/** One harm lands and shows its number, by its name.
 * @param {any} door @param {any} foe @param {number} points @param {WoundKind | 'blastArrows'} kind */
function hurt(door, foe, points, kind) {
  const word = harmName(kind);
  showFollowUp(points, word, foe.entity);
  door.hurtFoe(foe, points, word);
}

/**
 * Lays `points` of a wound on an enemy, or none on one that cannot take its kind.
 * @param {any} target its entity @param {WoundKind} kind @param {number} points
 */
export function layWound(target, kind, points) {
  if (!(points > 0) || !(woundShare(target, kind) > 0)) return;
  const door = playerDoor();
  const foe = door?.foes().find((/** @type {any} */ one) => one.entity === target);
  if (foe) {
    (door.wounds?.book ?? pageWounds).lay(foe, kind, points, timeAt(door));
    return;
  }
  const whole = Math.round(points);
  if (whole < 1) return;
  showFollowUp(whole, harmName(kind), target);
  oweFoe(target, whole);
}

/** An arrow explodes: every enemy near the struck one takes `share` per cent of the hit as fire.
 * @param {any} door @param {any} attacker @param {any} target @param {number} hit @param {number} share */
function blast(door, attacker, target, hit, share) {
  const struck = door?.foes().find((/** @type {any} */ one) => one.entity === target);
  if (!struck?.ai?.feet) return;
  const fire = (hit * share * elementTimes(attacker, 'fire')) / 100;
  for (const foe of near(door, struck.ai.feet, blastReach(share), target)) {
    const points = Math.round(fire * elementShare(foe.entity, 'fire'));
    if (points >= 1) hurt(door, foe, points, 'blastArrows');
  }
}

/**
 * A hit of the player's landed on `target` for `damage`: the wounds it leaves and the explosion it sets off.
 * @param {any} attacker @param {any} target @param {number} damage the formula's damage @param {any} held the weapon, or
 *   a fist's wraps @param {{ behind?: boolean, landing?: { times?: number, later?: boolean } | null } | null} info whether
 *   the hit came from behind, how many times the formula's damage it lands with, and whether its arrow struck another before
 * @param {() => number} rolls
 */
export function woundStrike(attacker, target, damage, held, info, rolls) {
  const door = playerDoor();
  const hit = damage * (info?.landing?.times ?? 1);
  const poison = elementTimes(attacker, 'poison') * elementShare(target, 'poison');
  layWound(target, 'venomStrike', (hit * entityMight(attacker, 'venomStrike') * poison) / 100);
  if (info?.behind) layWound(target, 'openWound', (hit * entityMight(attacker, 'openWound')) / 100);
  if (!isBow(held)) return;
  const chance = strikeMight(held, 'poisonArrows');
  if (chance > 0 && rolls() * 100 < chance)
    layWound(target, 'poisonArrows', (hit * ARROW_POISON_SHARE * poison) / 100);
  const share = info?.landing?.later ? 0 : strikeMight(held, 'blastArrows');
  if (share > 0) blast(door, attacker, target, hit, share);
}

/** Pays the wounds due in the scene the player stands in: the page once a frame, a game server's room once a step. With
 *  the gem of Contagion at work, those of an enemy that died go on to the next. */
export function payWounds() {
  const door = playerDoor();
  const book = door?.wounds?.book ?? pageWounds;
  if (!door || !book.size) return;
  const jump = workingEffects(door.player?.()).has('contagion') ? CONTAGION : null;
  book.pay(door, timeAt(door), (foe, points, kind) => hurt(door, foe, points, kind), jump);
}

/** Tests only: no wounds, on a clock of the test's own in milliseconds. @param {(() => number) | null} [clock] */
export function _resetWoundsForTests(clock = null) {
  pageWounds.clear();
  pageClock = clock ?? (() => performance.now());
}
