// @ts-check
// A member's blow on an Elite Breach's bodies (a lord, an add of the legion, a struck object) through the game server
// (bossDoor.js, src/net/bossBlowLaw.js), as a big boss's are. Under BOSS_BLOWS `server` a blow is rolled there on the
// striker's own record against the stand-in its page makes, then judged by the breach's law as the page's number was
// (egBlow: the hand, the purse, the lord's weight, the relay's Vestiges). The holder's own Vestiges (Searing Edge,
// Momentum, Bloodied Fury, Overcharge) are laid on the roll here, as its page lays them on its number. An Arcane Echo
// is its damage spell's roll again, never asked, once a cast, where the member holds it and this server's die says so.
// Under `log` the page's number lands, the roll asked beside it.
import { egBlow, egBlowReaches, egGeo } from '../../src/net/eliteGates/egBrain.js';
import { egBodyById, EG_ROLE } from '../../src/net/eliteGates/egBodies.js';
import { egKindLook } from '../../src/net/eliteGates/egLegion.js';
import { egHallOf } from '../../src/net/eliteGates/egLaw.js';
import { EG_BOSS_KEYS } from '../../src/net/eliteGates/egLords.js';
import { EG_ECHO_Q, EG_BLOODIED_UNDER, egHolderBlow, egVOf } from '../../src/net/eliteGates/egVestige.js';
import { HIT_KINDS } from '../../src/net/gate/gateBrain.js';
import { createBossDoor, bossModeOf } from './bossDoor.js';
import { bodyShareOf, strikerRenown } from '../../src/net/bossBlowLaw.js';
import { blowTermsOf, logged } from './gateBlows.js';

/** The casts' rolls kept for their Echoes, by member, body and blow: the most, the oldest let go first. */
const ECHO_ROLLS_MOST = 256;
/** A lord the page draws as the Kynreeve when its number names none (scenes/eliteGates/egFight.js egLookOf). */
const LORD_ELSE = EG_BOSS_KEYS.indexOf('kynreeve');

/** The breach room's door. @param {any} room @param {any} B */
export function egDoorOf(room, B) {
  const name = `eg:${B.b}`;
  if (room._egDoor?.f !== name) room._egDoor = createBossDoor({ env: room.env, room, f: name });
  return room._egDoor;
}

/**
 * Body `b` of the breach as the game server names it, by the stand-in its page makes: a lord (`l`) by its number and
 * its twin's part, an add (`g`) by the look its kind wears in the hall's band, a struck object (`o`); null for none.
 * @param {any} b @param {number} band
 */
export function egBlowBody(b, band) {
  const i = { i: b.i };
  if (b.role === EG_ROLE.lord) return { k: 'l', b: 'eg', m: (EG_BOSS_KEYS[b.k] ? b.k : LORD_ELSE) * 2 + (b.pt === 1 ? 1 : 0), ...i };
  if (b.role === EG_ROLE.add) return { k: 'g', b: 'eg', m: egKindLook(b.k, band).mobile, ...i };
  return b.role === EG_ROLE.obj ? { k: 'o', b: 'eg', ...i } : null;
}

/** Each breach's Momentum by member, as the game server's answers built it: the body, its stacks, the blow that built. */
const MOMENTUM = new WeakMap();

/**
 * The holder's Vestiges on the game server's roll `d` of member `sub`'s blow `m` (egHolderBlow): Momentum's stacks on
 * that body counted from the blows the server landed, Bloodied Fury while the room's count of the member is under half.
 * A miss stays nothing and builds no stack; a round of a lasting harm (`rd`) takes and builds none, as on its page.
 * @param {any} B @param {string} sub @param {any} m @param {number} d @param {boolean} rd
 */
export function egHeldOn(B, sub, m, d, rd) {
  const mm = B.mem?.[sub];
  if (!mm || !(d > 0)) return 0;
  let by = MOMENTUM.get(B);
  if (!by) MOMENTUM.set(B, (by = new Map()));
  const mo = by.get(sub) ?? { i: null, n: 0, q: null };
  const stacks = !rd && mo.i === m.i ? mo.n : 0;
  if (!rd && m.q !== mo.q) by.set(sub, { i: m.i, n: mo.i === m.i ? mo.n + 1 : 1, q: m.q });
  return egHolderBlow(mm.vs, d, m.r, { stacks, low: !!mm.bd && mm.bd.v < EG_BLOODIED_UNDER });
}

/** `v` kept in `map` by `k`, the oldest let go past ECHO_ROLLS_MOST. @param {Map<string, any>} map @param {string} k @param {any} v */
function kept(map, k, v) {
  map.set(k, v);
  if (map.size > ECHO_ROLLS_MOST) map.delete(map.keys().next().value);
}

/**
 * Whether member `sub`'s cast `q` echoes: only where the member holds Arcane Echo, at its chance on this server's die,
 * rolled once a cast so every body the cast met echoes or none does. The page's own roll says nothing.
 * @param {any} room @param {any} B @param {string} sub @param {number} q @param {() => number} [die]
 */
export function egEchoed(room, B, sub, q, die = Math.random) {
  const v = egVOf(B.mem?.[sub]?.vs, 'echo');
  if (!(v > 0)) return false;
  const dice = (room._egEchoes ??= new Map());
  const k = `${sub}|${q}`;
  if (!dice.has(k)) kept(dice, k, die() < v);
  return dice.get(k);
}

/** A blow refused before it was rolled: nothing landed, told to its striker as the room tells one. */
const refused = (/** @type {any} */ m, /** @type {string} */ sub) => [{ k: 'eland', i: m.i, d: 0, to: sub }];

/**
 * A member's `hit` (`m`) on the breach `B` from the socket's attachment `a`, its pose `pose`, under the room's mode:
 * the frames its landing says. Under `server` a blow with no character, a spell it does not name, or one on no body
 * lands nothing.
 * @param {any} room @param {any} B @param {any} a @param {any} m @param {any} pose @param {number} now
 * @returns {Promise<any[]>}
 */
export async function egBlowHeard(room, B, a, m, pose, now) {
  const mode = bossModeOf(room);
  if (mode === 'page') return egBlow(B, a.sub, m, pose, now);
  const server = mode === 'server';
  const terms = blowTermsOf(m);
  const named = m.r !== HIT_KINDS.Spell || !!(terms.sp || terms.it || terms.rd);
  const b = B.F && B.h > 0 ? egBodyById(B.F, m.i) : null;
  const t = b ? egBlowBody(b, egHallOf(B.seed, B.h, egGeo(B), B.egv).band ?? 0) : null;
  if (!t || typeof a.ci !== 'string' || !a.ci || !named) return server ? refused(m, a.sub) : egBlow(B, a.sub, m, pose, now);
  const door = egDoorOf(room, B);
  const echo = m.q >= EG_ECHO_Q && m.q < 2 * EG_ECHO_Q;
  const rolls = (room._egRolls ??= new Map());
  const key = (/** @type {number} */ q) => `${a.sub}|${m.i}|${q}`;
  const ask = () => door.blow({ s: a.sub, ci: a.ci, ...strikerRenown(a.lv), r: m.r, t, at: now, ...bodyShareOf(b.hp, b.max), ...terms });
  if (!server) {
    if (!echo) void ask().then((d) => logged(door, a.ci, m.d, egHeldOn(B, a.sub, m, d, !!terms.rd)));
    return egBlow(B, a.sub, m, pose, now);
  }
  // judged first: a blow the breach's law refuses from where it stood is never rolled, so it spends no arrow
  if (!terms.rd && !egBlowReaches(B, a.sub, m, pose, now)) return refused(m, a.sub);
  let rolled = null;
  if (echo) {
    // a cast's kept roll is let go at its Echo, landed or not: one Echo a cast on each body it met
    rolled = rolls.get(key(m.q - EG_ECHO_Q)) ?? null;
    rolls.delete(key(m.q - EG_ECHO_Q));
    if (!rolled || !egEchoed(room, B, a.sub, m.q - EG_ECHO_Q)) return refused(m, a.sub);
  } else {
    rolled = ask().then((d) => egHeldOn(B, a.sub, m, d, !!terms.rd));
    // only a damage spell its cast named may echo, never a round of a lasting harm
    if (m.r === HIT_KINDS.Spell && !terms.rd && (terms.sp || terms.it)) kept(rolls, key(m.q), rolled);
  }
  const d = await rolled;
  return room._eg === B ? egBlow(B, a.sub, { ...m, d }, pose, Date.now()) : refused(m, a.sub);
}
