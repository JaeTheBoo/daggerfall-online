// @ts-check
// The Sky Ketch's blows through the game server (bossDoor.js, src/net/bossBlowLaw.js), as Dagon's Breach's are
// (gateBlows.js). Under BOSS_BLOWS `server` a blow on the Tonal Warden, one of her forks or a construct is rolled there
// on the striker's own record against the page's stand-in; the voyage's own law then judges that number as it judged
// the page's (the pace, the purse, the ward, the reach, the storey), from where the striker stood when it came. The
// count's changes go to the game server's count of the character. Under `log` the page's number lands as before.
import { HIT_KINDS } from '../../src/net/gate/gateBrain.js';
import { KW_ID, KW_FORK_ID0 } from '../../src/net/ketch/ketchWarden.js';
import { createBossDoor, bossModeOf } from './bossDoor.js';
import { blowTermsOf, bodiesTold, logged } from './gateBlows.js';

/** The forks a song can raise: a hit's `o` past KW_FORK_ID0 by fewer than this is a fork's. */
const KT_FORK_IDS = 16;

/** The ship's door, made once a voyage. @param {any} room @param {any} V */
export function ktDoorOf(room, V) {
  const name = `kt:${V.key}`;
  if (room._ktDoor?.f !== name) room._ktDoor = createBossDoor({ env: room.env, f: name });
  return room._ktDoor;
}

/** The body a `hit` strikes, as the game server names it, or null for none standing. @param {any} V @param {any} w */
function bodyOf(V, w) {
  if (w.o === KW_ID) return V.wf ? { k: 'w', b: 'kt' } : null;
  if (w.o >= KW_FORK_ID0 && w.o < KW_FORK_ID0 + KT_FORK_IDS) return V.wf ? { k: 'f', b: 'kt', m: w.o - KW_FORK_ID0 } : null;
  const B = V.bodies.find((/** @type {any} */ q) => q.id === w.o);
  return B ? { k: 'k', b: 'kt', m: B.k } : null;
}

/**
 * A ship's word `w` as the voyage's law should hear it under the room's mode: a `hit` the game server rolls carries
 * its answer for `d`; one that lands nothing is null (voyageWord hears nothing). Every other word, and every blow under
 * `page` or `log`, is the page's as it came (a blow for nothing is none there).
 * @param {any} room @param {any} V @param {any} a the socket's attachment @param {any} w the word (validKetchIn)
 * @param {any} pose the striker's pose in the deck's frame, or null @param {number} now
 */
export async function ktBlowAsked(room, V, a, w, pose, now) {
  if (w.k !== 'hit') return w;
  const mode = bossModeOf(room);
  const page = w.d > 0 ? w : null;
  if (mode === 'page') return page;
  const server = mode === 'server';
  const terms = blowTermsOf(w);
  const named = w.r !== HIT_KINDS.Spell || !!(terms.sp || terms.it || terms.rd);
  const t = bodyOf(V, w);
  if (!t || !pose || pose.dead || typeof a.ci !== 'string' || !a.ci || !named) return server ? null : page;
  const door = ktDoorOf(room, V);
  const blow = { s: a.sub, ci: a.ci, r: w.r, t, at: now, ...terms };
  if (!server) {
    void door.blow(blow).then((d) => logged(door, a.ci, w.d, d));
    return page;
  }
  const d = await door.blow(blow);
  return room._kt === V && d > 0 ? { ...w, d } : null;
}

/** Under `server`, a ship's body counts told to the game server's (gateBodiesTold's law). @param {any} room
 *  @param {any} V @param {number} now */
export const ktBodiesTold = (/** @type {any} */ room, /** @type {any} */ V, /** @type {number} */ now) =>
  bossModeOf(room) === 'server' ? bodiesTold(room, V, now, ktDoorOf(room, V), 'kt') : undefined;
