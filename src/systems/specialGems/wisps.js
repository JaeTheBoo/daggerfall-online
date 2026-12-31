// @ts-check
// The wisps of Seeking Wisps. Three float out of a hit and hang for a second. Then each flies to the nearest enemy and
// picks another if that one dies first. With no enemy near it hangs on for a while, then fades.
import { apartOnGround } from '../loot/foeReach.js';
import { GEM_EFFECTS } from './effectNumbers.js';
import { gemNow } from './foeHolds.js';
import { gemStateOf } from './gemState.js';
import { foesNear, hurtWithGem, showGem } from './gemStage.js';

const WISPS = GEM_EFFECTS.seekingWisps;
/** How fast a wisp flies, in metres a second. */
const WISP_SPEED = 12;

/**
 * @typedef {object} Wisp
 * @property {number[]} at where it hangs, or set out from @property {number} hit the damage it does
 * @property {number} wakesAt when it looks for an enemy first @property {number} fadesAt when it gives up with none
 * @property {any} foe the enemy it flies to, or null @property {number} landsAt when it gets there
 */

/** Lets wisps go from an enemy, up to the most a player may have. @param {any} player @param {any} foe the enemy hit
 *  @param {number} hit the damage of the hit */
export function releaseWisps(player, foe, hit) {
  const { wisps } = gemStateOf(player);
  const count = Math.min(WISPS.wisps, WISPS.most - wisps.length);
  if (count < 1) return;
  const wakesAt = gemNow() + WISPS.float;
  for (let i = 0; i < count; i++)
    wisps.push({
      at: [...foe.ai.feet],
      hit: (hit * WISPS.share) / 100,
      wakesAt,
      fadesAt: wakesAt + WISPS.life,
      foe: null,
      landsAt: 0,
    });
  showGem('seekingWisps', { foe, count });
}

/** Sends a wisp to the nearest enemy, if one is near. @param {Wisp} wisp */
function seek(wisp) {
  const [foe] = foesNear(wisp.at, WISPS.range);
  if (!foe) return;
  const seconds = apartOnGround(foe.ai.feet, wisp.at) / WISP_SPEED;
  Object.assign(wisp, { foe, landsAt: gemNow() + seconds });
  showGem('seekingWisps', { at: wisp.at, foe, seconds });
}

/** Moves a wisp on. Answers whether it is still in the air. @param {any} player @param {Wisp} wisp */
function step(player, wisp) {
  const now = gemNow();
  if (now < wisp.wakesAt) return true;
  if (wisp.foe?.dead) Object.assign(wisp, { at: [...wisp.foe.ai.feet], foe: null, fadesAt: now + WISPS.life });
  if (!wisp.foe) seek(wisp);
  if (!wisp.foe) return now < wisp.fadesAt;
  if (now < wisp.landsAt) return true;
  hurtWithGem(player, wisp.foe, wisp.hit, 'seekingWisps', 'magic');
  return false;
}

/** Moves every wisp of a player on. @param {any} player */
export function stepWisps(player) {
  const state = gemStateOf(player);
  if (state.wisps.length) state.wisps = state.wisps.filter((wisp) => step(player, wisp));
}
