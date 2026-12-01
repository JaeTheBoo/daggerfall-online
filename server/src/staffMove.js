// @ts-check
// A staff act moved a realm character's record while its player may be in play: the account service cleared the
// record's lease and signed this order, so the home holding the character lets it go now, not at its next commit,
// which the vault would refuse. The relay's law door hands the order here, never to the hub: while homes are on, a
// home is the only holder of a character in play. With homes off, the page's own next checkpoint meets the refusal.
import { askHome, charHomesOn } from './characterHome.js';

/**
 * Hands a verified service move order to its character's home. Answers `{ live }`: whether a home held the character
 * and let its checkout go, sending its page to the title screen.
 * @param {any} env @param {{ s: string, ci: string, sq: number }} claims
 * @returns {Promise<{ live: boolean }>}
 */
export async function serviceMoveTaken(env, claims) {
  if (!charHomesOn(env) || !env?.CHARACTERS) return { live: false };
  const said = await askHome(env, claims.ci, { t: 'svc', player: claims.s, sq: claims.sq });
  return { live: said?.lost === true };
}
