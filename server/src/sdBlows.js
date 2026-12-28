// @ts-check
// The Shattered Hour's blows through the game server (bossDoor.js, src/net/bossBlowLaw.js), as Dagon's Breach's are
// (gateBlows.js). Under BOSS_BLOWS `server` a blow on the Brass Remnant, an Echo or a Heart of the Reset is rolled there
// on the striker's own record, then judged by the Remnant's law as the page's number was (reach, the hand, the purse),
// from where the striker stood when it came. The count's changes go to the game server's count of the character, and
// a death there is the Hour's one life. Under `log` the page's number lands as before, the server's rolled beside it.
import { applyEchoHit, applyHeartHit, heartsOpen, remnantOpen, poseIn, SD_REM, SD_ECHO, SD_HEART } from '../../src/net/superDungeon/sdRemnant.js';
import { HIT_KINDS, MELEE_REACH, POSE_SLACK } from '../../src/net/gate/gateBrain.js';
import { SD_SEAM } from '../../src/net/bossSeam.js';
import { createBossDoor, bossModeOf } from './bossDoor.js';
import { bodyShareOf, strikerRenown } from '../../src/net/bossBlowLaw.js';
import { blowTermsOf, bodiesTold, logged } from './gateBlows.js';

/** The fight's door, made afresh for each fight the realm numbers. @param {any} room @param {any} f */
export function sdDoorOf(room, f) {
  const name = `sd:${f.s}.${f.fi}`;
  if (room._bossDoor?.f !== name) room._bossDoor = createBossDoor({ env: room.env, room, f: name });
  return room._bossDoor;
}

/** The body an SD frame strikes, as the game server names it, or null for none standing now. @param {any} f @param {any} m @param {number} now */
function bodyOf(f, m, now) {
  if (m.k === 'ehit') return f.phase === 2 && f.ec?.[m.e]?.h > 0 && now >= f.ec[m.e].up ? { k: 'e', b: 'sd', m: m.e } : null;
  if (m.k === 'xhit') return heartsOpen(f, now) && f.cx?.c?.[m.c]?.h > 0 ? { k: 'h', b: 'sd', m: m.c, i: f.cx.i } : null;
  return remnantOpen(f, now) ? { k: 'r', b: 'sd' } : null;
}

/**
 * Whether the Remnant's law takes a blow on the body frame `m` names from `pose`: from the arena, a melee blow within
 * reach of that body (sdRemnant.js applyRemnantHit, applyEchoHit, applyHeartHit). Asked before the game server rolls,
 * as the gate's are (gateBlows.js gateReaches). @param {any} f @param {any} m @param {any} pose
 */
export function sdReaches(f, m, pose) {
  if (!poseIn(pose)) return false;
  if (m.r !== HIT_KINDS.Melee) return true;
  const [b, r] = m.k === 'ehit' ? [f.ec?.[m.e]?.body, SD_ECHO.r] : m.k === 'xhit' ? [f.cx?.c?.[m.c], SD_HEART.r] : [f.rem, SD_REM.r];
  return !!b && Math.hypot(pose.x - b.x, pose.z - b.z) - r <= MELEE_REACH + POSE_SLACK;
}

/** The answer's roll landed through the Remnant's law, as the page's number was before. */
async function land(/** @type {any} */ room, /** @type {any} */ f, /** @type {any} */ a, /** @type {any} */ m, /** @type {number} */ d, /** @type {any} */ pose) {
  const now = Date.now();
  if (m.k === 'ehit') return room._sdFightFan(applyEchoHit(f, a.sub, m.e, d, m.r, pose, now, m.q));
  if (m.k === 'xhit') return room._sdFightFan(applyHeartHit(f, a.sub, m.c, d, m.r, pose, now, m.q));
  SD_SEAM.hit(f, a.sub, d, m.r, pose, now, m.q);
  if (f.fell && !f.said) await room._sdFightFall(f, now);
}

/**
 * A blow frame (`hit`, `ehit`, `xhit`) in a realm under the room's mode (gateBlowAsked's law): true when it was the game
 * server's to roll, landed on its answer; false leaves it to the page's number. A blow with no character, no pose, on a
 * body not standing or a spell it does not name lands nothing under `server`.
 * @param {any} room @param {any} f @param {any} a the socket's attachment @param {any} m the frame @param {any} pose
 *   the striker's pose in the arena's frame, or null @param {number} now
 */
export async function sdBlowAsked(room, f, a, m, pose, now) {
  const mode = bossModeOf(room);
  if (mode === 'page') return false;
  const server = mode === 'server';
  const t = bodyOf(f, m, now);
  const terms = blowTermsOf(m);
  const named = m.r !== HIT_KINDS.Spell || !!(terms.sp || terms.it || terms.rd);
  if (!t || !pose || typeof a.ci !== 'string' || !a.ci || typeof a.sub !== 'string' || !named || !f.players[a.sub]) return server;
  const door = sdDoorOf(room, f);
  const E = m.k === 'ehit' ? f.ec?.[m.e] : null;
  const share = m.k === 'ehit' ? bodyShareOf(E?.h, E?.m) : m.k === 'xhit' ? bodyShareOf(f.cx?.c?.[m.c]?.h, f.cx?.m) : bodyShareOf(f.hp, f.max);
  const blow = { s: a.sub, ci: a.ci, ...strikerRenown(a.lv), r: m.r, t, at: now, ...share, ...terms };
  if (!server) {
    void door.blow(blow).then((d) => logged(door, a.ci, m.d, d));
    return false;
  }
  // judged first, as the gate's are (gateBlows.js): a blow from off the arena is never rolled, so a cast lays nothing
  if (!terms.rd && !sdReaches(f, m, pose)) return true;
  const d = await door.blow(blow);
  if (room._sdFight === f && d > 0) await land(room, f, a, m, d, pose);
  return true;
}

/** Whether the Hour's realm let fighter `sub` back in after a death: a friend raised it, and it neither lies nor stands
 *  dead there now. The Hour's one new life. @param {any} room @param {any} f @param {string} sub */
export function sdRaised(room, f, sub) {
  const realm = room._sdRealm?.s === f.s ? room._sdRealm : null;
  return !!realm && !realm.dead.includes(sub) && !realm.down.some((/** @type {any[]} */ [x]) => x === sub);
}

/** Under `server`, the Hour's body counts told to the game server's (gateBodiesTold's law); a death there is the
 *  realm's own fall of the fighter, and a raise its one new life. @param {any} room @param {any} f @param {number} now */
export const sdBodiesTold = (/** @type {any} */ room, /** @type {any} */ f, /** @type {number} */ now) =>
  bossModeOf(room) === 'server'
    ? bodiesTold(room, f, now, sdDoorOf(room, f), 'sd', (/** @type {string} */ sub) => room._sdMarkFallenAt(f.s, sub), (/** @type {string} */ sub) => sdRaised(room, f, sub))
    : undefined;
