// @ts-check
// The Dwarven Dragon's blows through the game server (bossDoor.js, src/net/bossBlowLaw.js), as Dagon's Breach's are
// (gateBlows.js). Under BOSS_BLOWS `server` a blow on it is rolled there on the striker's own record against the page's
// stand-in, then judged by the dragon's law as the page's number was (its ward, the pace, the pose, its reach, the cap
// and the purse), from where the striker stood when it came. The count's changes go to the game server's count of the
// character, whose death is the fight's. Under `log` the page's number lands as before, the server's rolled beside it.
import { DRAGON_SEAM } from '../../src/net/bossSeam.js';
import { HIT_KINDS, MELEE_REACH, POSE_SLACK } from '../../src/net/gate/gateBrain.js';
import { dragonPlaceAt, dragonGroundedAt, DRAGON_SHOT_R } from '../../src/net/dragon/dragonBrain.js';
import { DRAGON_BODY_R } from '../../src/net/dragon/dragonBody.js';
import { dragonFightId } from '../../src/net/dragon/dragonLaw.js';
import { creditDragonBlow } from './refereeCredit.js';
import { createBossDoor, bossModeOf } from './bossDoor.js';
import { bodyShareOf, strikerRenown } from '../../src/net/bossBlowLaw.js';
import { blowTermsOf, bodiesTold, logged } from './gateBlows.js';

/** The most dragon fights' doors a cell keeps: the dragons it can hold, and room for the ones just forgotten. */
const DRAGON_DOORS_MOST = 8;

/** The fight's door, one a dragon fight in the cell. @param {any} room @param {any} f */
export function dragonDoorOf(room, f) {
  const name = `dragon:${dragonFightId(f.w, f.sx, f.sz)}`;
  const doors = (room._dragonDoors ??= new Map());
  let door = doors.get(name);
  if (!door) {
    if (doors.size >= DRAGON_DOORS_MOST) doors.delete(doors.keys().next().value);
    doors.set(name, (door = createBossDoor({ env: room.env, room, f: name })));
  }
  return door;
}

/**
 * Whether the dragon's law takes a blow of kind `r` from `pose` at `now`: a swing while it stands grounded within reach,
 * a shaft or a spell within DRAGON_SHOT_R (dragonBrain.js applyDragonHit). Asked before the game server rolls, as the
 * gate's are (gateBlows.js gateReaches). @param {any} f @param {number} r @param {any} pose @param {number} now
 */
export function dragonReaches(f, r, pose, now) {
  if (!pose || !Number.isFinite(pose.x) || !Number.isFinite(pose.z)) return false;
  const at = dragonPlaceAt(f, now);
  const gap = Math.hypot(pose.x - at.x, pose.z - at.z) - DRAGON_BODY_R;
  return r === HIT_KINDS.Melee ? dragonGroundedAt(f, now) && gap <= MELEE_REACH + POSE_SLACK : gap <= DRAGON_SHOT_R;
}

/**
 * A dragon `hit` under the room's mode (gateBlowAsked's law): true when it was the game server's to roll, landed on its
 * answer; false leaves it to the page's number. A blow with no character, no pose, on a fight over, or a spell it does
 * not name lands nothing under `server`. `level` the fight's challenge, for the striker's uses.
 * @param {any} room @param {Map<string, any>} fights @param {string} id @param {any} f @param {any} a the socket's
 *   attachment @param {any} m the frame @param {any} pose the striker's pose in the site's frame, or null
 * @param {number} now @param {number} level
 */
export async function dragonBlowAsked(room, fights, id, f, a, m, pose, now, level) {
  const mode = bossModeOf(room);
  if (mode === 'page') return false;
  const server = mode === 'server';
  const terms = blowTermsOf(m);
  const named = m.r !== HIT_KINDS.Spell || !!(terms.sp || terms.it || terms.rd);
  if (f.fell || f.gone || !pose || typeof a.ci !== 'string' || !a.ci || typeof a.sub !== 'string' || !named || !f.players[a.sub]) return server;
  const door = dragonDoorOf(room, f);
  const blow = { s: a.sub, ci: a.ci, ...strikerRenown(a.lv), r: m.r, t: { k: 'd', b: 'dragon' }, at: now, ...bodyShareOf(f.hp, f.max), ...terms };
  if (!server) {
    void door.blow(blow).then((d) => logged(door, a.ci, m.d, d));
    return false;
  }
  // judged first: a blow the dragon's law refuses from where it stood is never rolled, so a cast lays nothing
  if (!terms.rd && !dragonReaches(f, m.r, pose, now)) return true;
  const d = await door.blow(blow);
  if (fights.get(id) === f && d > 0 && DRAGON_SEAM.hit(f, a.sub, d, m.r, pose, Date.now()) > 0) await creditDragonBlow(room, a, m.r, Date.now(), level);
  return true;
}

/** Under `server`, a dragon fight's body counts told to the game server's (gateBodiesTold's law). @param {any} room
 *  @param {any} f @param {number} now */
export const dragonBodiesTold = (/** @type {any} */ room, /** @type {any} */ f, /** @type {number} */ now) =>
  bossModeOf(room) === 'server' ? bodiesTold(room, f, now, dragonDoorOf(room, f), 'dragon') : undefined;
