// @ts-check
// What a blow of mine gives me when a game server rolled and landed it. On a foe the server runs the page rolls no blow
// (combat/playerWeapon.js resolveHit, `served`), so the formula's strike listeners and a technique's rider never hear
// it. The server's verdict says the damage that landed (scenes/gsBlowHost.js), and each power that gives me health,
// magicka or fatigue for a blow gives it here, by the same law as on the page's own blow. What a power adds to the
// blow's damage is rolled on the server, with the seat's own stacks and counts there. The page keeps the same ones for
// what it gives and shows itself: the shot a tolling weapon's kill returns, the Undertow's heal, the HUD's stacks, and
// the special gems' hits in a row, which quicken its swing.
import { lootStrikeGifts, lootStrikeKept } from './loot/lootPowers.js';
import { setBlowSpent, setStrikeGifts, setStrikeKept } from './sigil/sigilSetPowers.js';
import { martialStrike, martialLanded } from './martialPowers.js';
import { OFF_HAND_BLOW } from '../combat/twoHands/handsLaw.js';
import { noteWeaponHit } from './specialGems/attackNotes.js';

/**
 * Gives `player` the gifts of one blow of theirs that a game server landed on the foe record `foe`: the loot's leech
 * and Conduit, the Realm Defender, the Discipline, the Berserker's leech and a melee press's rider. Nothing for a peer
 * or a blow that took no health. `blow` is what the swing or the shot kept: its piece (null for a fist), a fist's wraps,
 * the technique's blow, the foe's health before it, and `quiet` for one of a fast series, which gives its share alone.
 * @param {any} player @param {any} foe @param {number} damage the damage the server's verdict says landed
 * @param {{ weapon?: any, wraps?: any, offHand?: boolean, technique?: any, healthBefore?: number, quiet?: boolean, rolls?: () => number }} [blow]
 */
export function giveServedStrikeGifts(
  player,
  foe,
  damage,
  {
    weapon = null,
    wraps = null,
    offHand = false,
    technique = null,
    healthBefore = undefined,
    quiet = false,
    rolls = Math.random,
  } = {},
) {
  const target = foe?.entity;
  if (!player?.isPlayer || player.peer || !target || target.isPlayer || !(damage > 0)) return;
  // an off hand's blow counts whole only its share of the time, as the page's own blow does (formulas.js `whole`)
  const whole = !quiet && (!offHand || rolls() < OFF_HAND_BLOW.blowWeight);
  // the blow's leeches share one strike's limit (lifeSteal.js)
  const strike = {};
  const info = { blow: whole, wraps, strike };
  lootStrikeGifts(player, target, damage, weapon, info);
  setStrikeGifts(player, target, damage, weapon, info);
  lootStrikeKept(player, target, damage, weapon, info);
  setBlowSpent(player, weapon);
  if (!quiet) noteWeaponHit(player, weapon ?? wraps);
  setStrikeKept(player, target, damage, weapon, info);
  martialStrike(player, target, damage, weapon, { blow: whole, giftsOnly: true, healthBefore, strike });
  if (technique) martialLanded({ blow: technique, foe, damage, giftsOnly: true });
}
