// @ts-check
// What the affixes that add damage (systems/loot/damageAffixes.js) add to a kit's might as the account service's judge
// reads it (net/kitMight.js): the most of each that pieces worn at once give, held to the kind's top, and what a chance
// adds counted at its odds. It imports only what the account Worker bundles.
import { isBow, isShieldPiece } from '../systems/loot/affixShape.js';
import { DAMAGE_ELEMENTS, mostDamageOf } from '../systems/loot/damageAffixes.js';
import { ARROW_POISON_SHARE, OUTNUMBERED_FOES, outnumberedMore } from '../systems/loot/damageRules.js';
import { brawnStrength, lineWorth } from '../systems/loot/lineWorth.js';
import { SKILLS } from '../systems/skills.js';
import { kindLinesOf, sumOf, wornBest } from './kitPieces.js';

/** What a critical strike adds for each step of its skill, and how many points a step is (combat/pcaao.js). */
const CRITICAL_PER_STEP = 0.05;
const CRITICAL_STEP = 5;

/** What one piece's lines of a kind pay. @param {any} piece @param {string} id @param {string} [param] */
const paidBy = (piece, id, param) =>
  sumOf(
    kindLinesOf(piece, id)
      .filter((line) => param === undefined || line.param === param)
      .map((line) => lineWorth(line.id, line.param, line.value)),
  );

/** The most the hands give of `valueOf`: the held weapon's, and the best of those the other hand may hold with it.
 *  @param {any[]} inHand the held weapon first @param {(piece: any) => number} valueOf */
const handsBest = ([weapon, ...others], valueOf) =>
  weapon ? valueOf(weapon) + Math.max(0, ...others.map(valueOf)) : 0;

/**
 * The most a kit gives of a kind: its worn pieces' best and what the hands hold, at the kind's top at most.
 * @param {any[]} worn @param {any[]} inHand @param {string} id @param {string} [param]
 */
function kitGives(worn, inHand, id, param) {
  const paid = (/** @type {any} */ piece) => paidBy(piece, id, param);
  return Math.min(mostDamageOf(id, param), wornBest(worn, paid) + handsBest(inHand, paid));
}

/** The weapon's own points of a kind that counts for its own hits alone. @param {any} weapon @param {string} id */
const weaponGives = (weapon, id) =>
  weapon ? Math.min(mostDamageOf(id), sumOf(kindLinesOf(weapon, id).map((line) => line.value))) : 0;

/** The Strength of a save with its worn gear's points and shares on it. @param {any} save @param {any[]} worn @param {any[]} inHand */
function strengthOf(save, worn, inHand) {
  const own = Number(save?.stats?.strength) || 0;
  const points = (/** @type {any} */ piece) =>
    sumOf(
      kindLinesOf(piece, 'stat')
        .filter((line) => line.param === 'strength')
        .map((line) => line.value),
    );
  const flat = wornBest(worn, points) + handsBest(inHand, points);
  return (own + flat) * (1 + kitGives(worn, inHand, 'statPct', 'strength') / 100);
}

/**
 * What a kit's affixes add to a blow beside what its other loot does, in per cent: Brawn for its wearer's
 * Strength, Outnumbered with every enemy it counts, and Shield Counter where the kit holds a shield.
 * @param {any} save @param {any[]} worn @param {any[]} inHand the held weapon first, then what the other hand may hold
 */
export function affixBlow(save, worn, inHand) {
  const brawn = weaponGives(inHand[0], 'brawn');
  return (
    (brawn > 0 ? strengthOf(save, worn, inHand) / brawnStrength(brawn) : 0) +
    outnumberedMore(kitGives(worn, inHand, 'outnumbered'), OUTNUMBERED_FOES) +
    (worn.some(isShieldPiece) ? kitGives(worn, inHand, 'shieldCounter') : 0)
  );
}

/**
 * What a kit's affixes add to the whole of a blow that landed, in per cent: what Ruthless makes a critical strike of the
 * save's skill do over one without it, and the wounds the blow leaves.
 * @param {any} save @param {any[]} worn @param {any[]} inHand the held weapon first, then what the other hand may hold
 */
export function affixWhole(save, worn, inHand) {
  const [weapon] = inHand;
  const skill = Number(save?.skills?.[SKILLS.CriticalStrike]) || 0;
  const critical = 1 + Math.trunc(skill / CRITICAL_STEP) * CRITICAL_PER_STEP;
  const ruthless = kitGives(worn, inHand, 'ruthless') / critical;
  const poison = 1 + kitGives(worn, inHand, 'elementPower', 'poison') / 100;
  const arrows = isBow(weapon) ? (weaponGives(weapon, 'poisonArrows') * ARROW_POISON_SHARE) / 100 : 0;
  const wounds = (kitGives(worn, inHand, 'venomStrike') + arrows) * poison + kitGives(worn, inHand, 'openWound');
  return ((1 + ruthless / 100) * (1 + wounds / 100) - 1) * 100;
}

/** What a kit's affixes add to a damage spell, in per cent: its best element's, and Outnumbered.
 *  @param {any[]} worn @param {any[]} inHand the held weapon first */
export function affixSpell(worn, inHand) {
  const elements = DAMAGE_ELEMENTS.map((element) => kitGives(worn, inHand, 'elementPower', element));
  return Math.max(...elements) + outnumberedMore(kitGives(worn, inHand, 'outnumbered'), OUTNUMBERED_FOES);
}
