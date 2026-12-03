// @ts-check
// A blow on a siege's own fighters (a Barracks guard, a rebel, the Rebel Captain) through the game server (bossDoor.js,
// src/net/bossBlowLaw.js), as a big boss's are. Under BOSS_BLOWS `server` a swing or a shaft on one is rolled there on
// the striker's own record, as its page rolls a blow between players (game-server/src/siegeBlows.js), then judged by
// the siege's referee as the page's number was (the bucket, the weapon its look holds, the reach, the clip). A cast
// on one names its spell in the book and is rolled there as a cast on any boss is, then judged as a cast. Under `log`
// the page's number lands, the roll asked beside it.
// A blow between two players stays the page's, judged by the referee alone.
import { createBossDoor, bossModeOf } from './bossDoor.js';
import { logged } from './gateBlows.js';
import { HAND_TEMPLATE_MAX } from '../../src/net/bossBlowLaw.js';
import { refereeBlow, refereeCast, siegeBlowReaches, siegeCastReaches, SIEGE_NPC, SIEGE_HIT } from '../../src/net/siege/siegeRef.js';

/** The room's door, one a siege's room (`key`, its name). @param {any} room @param {string} key */
export function siegeDoorOf(room, key) {
  const name = `sg:${key}`;
  if (room._sgDoor?.f !== name) room._sgDoor = createBossDoor({ env: room.env, room, f: name });
  return room._sgDoor;
}

/** One of the siege's fighters as the game server names it: its kind's code, and its own number. @param {any} n */
export const siegeNpcBody = (n) => ({ k: 'n', b: 'sg', m: SIEGE_NPC[n.kind]?.code ?? 2, i: Math.max(0, Number(String(n.id).slice(1)) || 0) });

/**
 * What a siege's swing says of itself for the game server's roll (bossBlowLaw.js readBossTerms): its way, the off hand
 * of a pair, and the piece its look holds by template and material, or the bare hand. A shaft says none of these.
 * @param {any} m the frame (validSiegeIn)
 */
export function siegeSwingOf(m) {
  if (m.r !== SIEGE_HIT.Melee) return {};
  const hand = m.w === -1 ? { hb: 1 } : m.w <= HAND_TEMPLATE_MAX ? { hw: [m.w, m.m] } : {};
  return { ...(m.sw != null ? { sw: m.sw } : {}), ...(m.oh === 1 ? { oh: 1 } : {}), ...hand };
}

/** What the referee answers a blow under `server` it never judged: nothing. */
const NONE = Object.freeze({ ok: false, dealt: 0, fell: false, why: 'served' });

/**
 * A blow or a cast `m` from fighter `by` (attachment `a`) on the siege's fighter `n`, standing at `at`, `held` the
 * weapon its look holds: the referee's answer (refereeBlow's), on the game server's roll under `server`.
 * @param {any} room @param {any} a @param {any} by @param {any} n @param {any} m @param {any} at @param {any} held
 * @param {number} now
 */
export async function siegeNpcStruck(room, a, by, n, m, at, held, now) {
  const mode = bossModeOf(room);
  const judged = (/** @type {number} */ d) =>
    m.k === 'cast'
      ? refereeCast(by, n, { from: by.pose, at, d }, now)
      : refereeBlow(by, n, { from: by.pose, at, held, d, r: m.r, wa: a.wa ?? null }, now);
  if (mode === 'page') return judged(m.d);
  // a cast is rolled only where it names its spell in the book; a cast that names none lands nothing
  const cast = m.k === 'cast';
  const ok = (cast ? !!m.sp : m.k === 'blow') && typeof a.ci === 'string' && !!a.ci && typeof a.sub === 'string';
  const door = ok ? siegeDoorOf(room, a.key) : null;
  const terms = cast ? { r: SIEGE_HIT.Spell, sp: m.sp } : { r: m.r, ...siegeSwingOf(m) };
  const blow = { s: a.sub, ci: a.ci, t: siegeNpcBody(n), at: now, ...terms };
  if (mode === 'log') {
    if (door) void door.blow(blow).then((d) => logged(door, a.ci, m.d, d));
    return judged(m.d);
  }
  // judged first: a blow or a cast the referee refuses from where it stood is never rolled, so it spends no arrow and
  // no magicka
  const reaches = cast
    ? siegeCastReaches(by, n, { from: by.pose, at }, now)
    : siegeBlowReaches(by, n, { from: by.pose, at, held, r: m.r, wa: a.wa ?? null }, now);
  if (!door || !reaches) return NONE;
  return judged(await door.blow(blow));
}
