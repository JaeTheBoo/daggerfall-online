// @ts-check
// What a press of each technique that only a gem gives does, in one phrase: the card's block and the gem's words add
// its price after it (techniqueRoster.js techniqueParts).
import { t } from '../../systems/textManager.js';

/**
 * @typedef {object} ZoneShares the technique's shares of a hit at its line's power, each as the card prints it
 * @property {string} hit @property {string} burn @property {string} bands from the inside out
 */

/** By the technique's id: its phrase, from its roster entry and its shares.
 *  @type {Readonly<Record<string, (technique: any, shares: ZoneShares) => string>>} */
export const ZONE_TECHNIQUE_DOES = Object.freeze({
  tornado: ({ radius, hits, every }, { hit }) =>
    t(
      'technique.does.tornado',
      'A tornado around you hits all within {radius} meters {hits} times in {seconds} seconds, {hit} each',
      { radius, hits, hit, seconds: hits * every },
    ),
  dragonBreath: ({ reach, burnSeconds }, { hit, burn }) =>
    t(
      'technique.does.dragonBreath',
      'Fire in a cone of {reach} meters for {hit}, then a burn of {burn} over {seconds} seconds',
      { reach, hit, burn, seconds: burnSeconds },
    ),
  fireTornado: ({ radius, burnSeconds }, { hit, burn }) =>
    t(
      'technique.does.fireTornado',
      'Fire spreads {radius} meters around you for {hit}, then a burn of {burn} over {seconds} seconds',
      { radius, hit, burn, seconds: burnSeconds },
    ),
  basaltWave: ({ range }, { bands }) =>
    t(
      'technique.does.basaltWave',
      'Aim: leap up to {range} meters and raise three rings of pillars, {bands} from the inside out',
      { range: range[1], bands },
    ),
  stoneGaze: ({ reach, stone }) =>
    t(
      'technique.does.stoneGaze',
      'Turn all in a cone of {reach} meters to stone for {seconds} seconds, where they take 25% more damage',
      { reach, seconds: stone },
    ),
  smokescreen: ({ radius, seconds }) =>
    t(
      'technique.does.smokescreen',
      'Smoke within {radius} meters hides you for {seconds} seconds, and every hit from inside it counts as from behind',
      { radius, seconds },
    ),
});
