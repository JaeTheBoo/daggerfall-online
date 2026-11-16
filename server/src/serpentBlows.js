// @ts-check
// A hand's own blow on the sea serpent (a shaft, a spell) through the game server (bossDoor.js, src/net/bossBlowLaw.js),
// as the Dwarven Dragon's are (dragonBlows.js). Under BOSS_BLOWS `server` each such blow its page sends alone is rolled
// there on the striker's own record against the page's stand-in, then judged by the serpent's law as the page's number
// was (its ward, the pace, the pose, its reach, the cap and the hand's purse), from where the striker stood when it
// came. A ship's guns stay the page's: a gun is the ship's, never the character's record. Under `log` the page's number
// lands, the roll asked beside it.
import { SERPENT_SEAM } from '../../src/net/bossSeam.js';
import { HIT_KINDS } from '../../src/net/gate/gateBrain.js';
import { serpentHandReaches } from '../../src/net/serpent/serpentBrain.js';
import { createBossDoor, bossModeOf } from './bossDoor.js';
import { bodyShareOf } from '../../src/net/bossBlowLaw.js';
import { blowTermsOf, logged } from './gateBlows.js';

/** The most serpent fights' doors a cell keeps: the sites it can hold, and room for the ones just forgotten. */
const SERPENT_DOORS_MOST = 8;
/** The serpent as the game server names it. */
export const SERPENT_BODY = Object.freeze({ k: 's', b: 'serpent' });

/** The fight's door, one a serpent fight in the cell (`id`, its fight's id). @param {any} room @param {string} id */
export function serpentDoorOf(room, id) {
  const name = `serpent:${id}`;
  const doors = (room._serpentDoors ??= new Map());
  let door = doors.get(name);
  if (!door) {
    if (doors.size >= SERPENT_DOORS_MOST) doors.delete(doors.keys().next().value);
    doors.set(name, (door = createBossDoor({ env: room.env, f: name })));
  }
  return door;
}

/**
 * A serpent `hit` (`m`) from the socket's attachment `a`, its pose in the site's frame `pose`, under the room's mode:
 * the frames its landing says. A gun's word, or any under `page`, is the page's number. Under `server` a hand's word
 * that is no one blow (a gathered sum), one with no character, or a spell it does not name, lands nothing.
 * @param {any} room @param {Map<string, any>} fights @param {string} id @param {any} f @param {any} a @param {any} m
 * @param {any} pose @param {number} now @returns {Promise<any[]>}
 */
export async function serpentHitHeard(room, fights, id, f, a, m, pose, now) {
  const page = () => SERPENT_SEAM.hit(f, a.sub, m.d, m.r, pose, now, null, { z: m.z });
  const mode = bossModeOf(room);
  if (mode === 'page' || m.r !== 1) return page();
  const server = mode === 'server';
  const terms = blowTermsOf(m);
  const named = m.h !== HIT_KINDS.Spell || !!(terms.sp || terms.it || terms.rd);
  if (m.h === undefined || typeof a.ci !== 'string' || !a.ci || !named || !f.players[a.sub]) return server ? [] : page();
  const door = serpentDoorOf(room, id);
  const blow = { s: a.sub, ci: a.ci, r: m.h, t: SERPENT_BODY, at: now, ...bodyShareOf(f.hp, f.max), ...terms };
  if (!server) {
    void door.blow(blow).then((d) => logged(door, a.ci, m.d, d));
    return page();
  }
  // judged first: a blow the serpent's law refuses from where it stood is never rolled, so it spends no arrow
  if (!terms.rd && !serpentHandReaches(f, a.sub, pose, now)) return [];
  const d = await door.blow(blow);
  if (fights.get(id) !== f || !(d > 0)) return [];
  return SERPENT_SEAM.hit(f, a.sub, d, 1, pose, Date.now(), null, { z: m.z });
}
