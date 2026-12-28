// @ts-check
// The Sky Ketch's blows through the game server (bossDoor.js, src/net/bossBlowLaw.js), as Dagon's Breach's are
// (gateBlows.js). Under BOSS_BLOWS `server` a blow on the Tonal Warden, one of her forks or a construct is rolled there
// on the striker's own record against the page's stand-in; the voyage's own law then judges that number as it judged
// the page's (the pace, the purse, the ward, the reach, the storey), from where the striker stood when it came. The
// count's changes go to the game server's count of the character. Under `log` the page's number lands as before.
import { HIT_KINDS, MELEE_REACH, POSE_SLACK } from '../../src/net/gate/gateBrain.js';
import { KW_ID, KW_FORK_ID0, KW_BODY, KW_FORK, poseIn } from '../../src/net/ketch/ketchWarden.js';
import { KT_KINDS, KT_KIND_BY_K, constructAt } from '../../src/net/ketch/ketchConstructs.js';
import { createBossDoor, bossModeOf } from './bossDoor.js';
import { bodyShareOf, strikerRenown } from '../../src/net/bossBlowLaw.js';
import { blowTermsOf, bodiesTold, logged } from './gateBlows.js';

/** The forks a song can raise: a hit's `o` past KW_FORK_ID0 by fewer than this is a fork's. */
const KT_FORK_IDS = 16;

/** The ship's door, made once a voyage. @param {any} room @param {any} V */
export function ktDoorOf(room, V) {
  const name = `kt:${V.key}`;
  if (room._ktDoor?.f !== name) room._ktDoor = createBossDoor({ env: room.env, room, f: name });
  return room._ktDoor;
}

/** The body a `hit` strikes, as the game server names it, or null for none standing: a fork by its place in its song,
 *  a construct by its kind and its own number. @param {any} V @param {any} w */
function bodyOf(V, w) {
  if (w.o === KW_ID) return V.wf ? { k: 'w', b: 'kt' } : null;
  if (w.o >= KW_FORK_ID0 && w.o < KW_FORK_ID0 + KT_FORK_IDS) return V.wf?.fk ? { k: 'f', b: 'kt', m: w.o - KW_FORK_ID0, i: V.wf.fk.i } : null;
  const B = V.bodies.find((/** @type {any} */ q) => q.id === w.o);
  const K = kindOf(B);
  return B && K ? { k: 'k', b: 'kt', m: K.k, i: B.id } : null;
}

/** A construct's kind: the voyage's body names it by its key (ketchConstructs.js newConstruct), the wire's by its
 *  number. @param {any} B */
const kindOf = (B) => (B ? (KT_KINDS[/** @type {keyof typeof KT_KINDS} */ (B.kind)] ?? KT_KIND_BY_K[B.k] ?? null) : null);

/**
 * Whether the voyage's law takes a blow on body `t` from `pose` at `now`: the Warden and her forks from the bridge, a
 * construct from its own storey, a melee blow within reach of that body (ketchWarden.js applyWardenHit, applyForkHit,
 * ketchConstructs.js hitConstruct). Asked before the game server rolls, as the gate's are (gateBlows.js gateReaches).
 * @param {any} V @param {any} w @param {any} t @param {any} pose @param {number} now
 */
export function ktReaches(V, w, t, pose, now) {
  const B = t.k === 'k' ? V.bodies.find((/** @type {any} */ q) => q.id === w.o) : null;
  if (B ? !pose || !Number.isFinite(pose.x) || !Number.isFinite(pose.z) || !Number.isFinite(pose.y) || Math.abs(pose.y - B.y) > 4 : !poseIn(pose)) return false;
  if (w.r !== HIT_KINDS.Melee) return true;
  const q = t.k === 'f' ? V.wf?.fk?.c?.[t.m] : null;
  const [bx, bz] = B ? constructAt(B, now) : q ? [q.x, q.z] : constructAt(V.wf?.wd, now);
  const r = B ? (kindOf(B)?.r ?? 0) : q ? KW_FORK.r : KW_BODY.r;
  return Math.hypot(pose.x - bx, pose.z - bz) - r <= MELEE_REACH + POSE_SLACK;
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
  // a stranger to the voyage, or to the Warden's fight, is heard by none of its law: never asked of the game server
  const inFight = !!V.players[a.sub] && (t?.k === 'k' || !!V.wf?.players?.[a.sub]);
  if (!t || !pose || pose.dead || typeof a.ci !== 'string' || !a.ci || !named || !inFight) return server ? null : page;
  const door = ktDoorOf(room, V);
  const B = t.k === 'k' ? V.bodies.find((/** @type {any} */ q) => q.id === w.o) : null;
  const share = t.k === 'w' ? bodyShareOf(V.wf?.hp, V.wf?.max) : t.k === 'f' ? bodyShareOf(V.wf?.fk?.c?.[t.m]?.h, V.wf?.fk?.m) : bodyShareOf(B?.h, B?.m);
  const blow = { s: a.sub, ci: a.ci, ...strikerRenown(a.lv), r: w.r, t, at: now, ...share, ...terms };
  if (!server) {
    void door.blow(blow).then((d) => logged(door, a.ci, w.d, d));
    return page;
  }
  // judged first: a blow the voyage's law refuses from where it stood is never rolled, so a cast lays nothing
  if (!terms.rd && !ktReaches(V, w, t, pose, now)) return null;
  const d = await door.blow(blow);
  return room._kt === V && d > 0 ? { ...w, d } : null;
}

/** Under `server`, a ship's body counts told to the game server's (gateBodiesTold's law); a crewmate's Resurrect the
 *  voyage heard since a death is its new life. @param {any} room @param {any} V @param {number} now */
export const ktBodiesTold = (/** @type {any} */ room, /** @type {any} */ V, /** @type {number} */ now) =>
  bossModeOf(room) === 'server'
    ? bodiesTold(room, V, now, ktDoorOf(room, V), 'kt', null, (/** @type {string} */ sub, /** @type {number} */ diedAt) => (V.players[sub]?.rzAt ?? -Infinity) >= diedAt)
    : undefined;
