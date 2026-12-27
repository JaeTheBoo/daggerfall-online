// @ts-check
// A receipt's spoils rolled on a judge's thread (src/net/realm/spoilBook.js): the pool's own roll, the one the page
// used to make itself, on the receipt's seed at the level the character's home holds and with the terms the receipt
// signs. The home has verified the receipt; this only rolls. What it answers is what the page shows and the home pays.
import { gateSpoilsList, titheList } from '../../src/systems/gate/gateSpoils.js';
import { raidSpoilsList } from '../../src/systems/raidSpoils.js';
import { staffSpoilsList } from '../../src/systems/staffEventSpoils.js';
import { dragonSpoilsList } from '../../src/systems/dragon/dragonSpoils.js';
import { serpentSpoilsList } from '../../src/systems/serpent/serpentSpoils.js';
import { ketchSpoilsList } from '../../src/systems/ketch/ketchSpoils.js';
import { sdSpoilsList } from '../../src/systems/superDungeon/sdSpoils.js';
import { starSpoilsList } from '../../src/systems/starfall/starSpoils.js';
import { egSpoilsList, egReliquaryList, EG_EMBERS_MAX, EG_RELIQUARIES_MAX } from '../../src/systems/eliteGates/egSpoils.js';
import { egSpoilsPasses } from '../../src/net/eliteGates/egPay.js';
import { delveVaultList, vaultLocationOf } from './delveVaultRoll.js';
import { starOk } from '../../src/net/starfall/starfallLaw.js';
import { RAID_TYPES } from '../../src/net/raid/raidLaw.js';
import { STAFF_EVENT_BOARD_MAX } from '../../src/net/staffEvent/staffEventLaw.js';
import { SPOIL_ROLL_KIND, SPOIL_POOLS, SPOIL_EARNED, SPOIL_LEVEL_MOST, SPOIL_SLOTS_MAX } from '../../src/net/realm/spoilBook.js';
import { asOnlinePage } from './lootRolls.js';
import { earnedRolledBody } from './earnedRolls.js';
import { errandRolledBody } from './errandRolls.js';
import { siteRolledBody } from './siteRolls.js';
import { SITE_POOLS } from '../../src/net/realm/siteTerms.js';

const SHAPE = Object.freeze({ ok: false, why: 'shape' });
const FAILED = Object.freeze({ ok: false, why: 'error' });
/** A roll whose dungeon's day's roll is not in hand: the home asks again (vaultDayRoll.js reads it first). */
const UNLAID = Object.freeze({ ok: false, why: 'day' });
const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);
const whole = (/** @type {unknown} */ v, /** @type {number} */ lo, /** @type {number} */ hi) => Number.isInteger(v) && /** @type {number} */ (v) >= lo && /** @type {number} */ (v) <= hi;
const EARNED = ['dealt', 'stood'];

/**
 * Each pool's terms, checked, and its roll: null where it cannot be rolled yet. `dayRoll` is the day's roll the judge's
 * main thread read for a delve vault's room (vaultDayRoll.js), never the ask's own.
 * @type {Record<string, { ok: (t: any) => boolean, roll: (seed: number, lv: number, t: any, dayRoll: ?{ day: number, roll: object }) => any[] | null }>}
 */
const ROLLS = {
  gate: {
    ok: (t) => [...EARNED, 'rite'].includes(t.x) && (t.r === undefined || t.r === 1) && (t.p === undefined || whole(t.p, 1, 7)),
    roll: (seed, lv, t) => gateSpoilsList(seed, lv, { x: t.x, ...(t.r === 1 ? { r: 1 } : {}), ...(t.p ? { p: t.p } : {}) }),
  },
  raid: { ok: (t) => whole(t.y, 0, RAID_TYPES - 1) && (t.hd === 0 || t.hd === 1), roll: (seed, lv, t) => raidSpoilsList(seed, lv, t.y, t.hd === 1) },
  staff: { ok: (t) => whole(t.r, 0, STAFF_EVENT_BOARD_MAX), roll: (seed, lv, t) => staffSpoilsList(seed, lv, t.r) },
  dragon: { ok: (t) => EARNED.includes(t.x), roll: (seed, lv, t) => dragonSpoilsList(seed, lv, t.x) },
  serpent: { ok: (t) => EARNED.includes(t.x), roll: (seed, lv, t) => serpentSpoilsList(seed, lv, t.x) },
  ketch: { ok: () => true, roll: (seed, lv) => ketchSpoilsList(seed, lv) },
  sd: { ok: () => true, roll: (seed, lv) => sdSpoilsList(seed, lv) },
  tithe: { ok: () => true, roll: (seed, lv) => titheList(seed, lv) },
  star: { ok: (t) => starOk(t.n, t.k), roll: (seed, lv, t) => starSpoilsList(seed, lv, t.n, t.k) },
  eg: { ok: (t) => egTermsOk(t), roll: (seed, lv, t) => (t.q === 'x' ? egReliquaryList(seed, lv, t.rl) : egSpoilsList(seed, lv, t.w, { lord: t.lk, pity: t.pi, goldOnly: t.go === 1, embers: t.em })) },
  // a delve's vault, over the pile of the dungeon its room is laid from
  delve: { ok: (t) => typeof t.w === 'string' && (t.t === 0 || t.t === 1), roll: (seed, lv, t, dayRoll) => delveVaultRolled(seed, lv, t, dayRoll) },
};

/**
 * A delve vault's roll over the dungeon its receipt's room `t.w` is laid from, or null while that room's day's roll is
 * not in hand. @param {number} seed @param {number} level @param {any} terms @param {?{ day: number, roll: object }} dayRoll
 */
function delveVaultRolled(seed, level, terms, dayRoll) {
  const location = vaultLocationOf(terms.w, dayRoll);
  return location && delveVaultList(seed, level, { location, elite: terms.t === 1 });
}

/** An Elite Breach's terms, as the home reads them off the account service's claim (server/src/homeEgSpoils.js): a
 *  Redoubt's number, lord, forced passes, gold alone and embers, or an end's opened circles. @param {any} t */
function egTermsOk(t) {
  if (t.q === 'x') return Array.isArray(t.rl) && t.rl.length >= 1 && t.rl.length <= EG_RELIQUARIES_MAX && t.rl.every((/** @type {unknown} */ w) => whole(w, 1, 19_999));
  if (t.q !== 'w' || !whole(t.w, 1, 19_999) || typeof t.lk !== 'string' || !/^[a-z]{0,16}$/.test(t.lk)) return false;
  const passes = egSpoilsPasses(t.w);
  return Array.isArray(t.pi) && t.pi.every((/** @type {unknown} */ p) => whole(p, 0, passes - 1)) && (t.go === 0 || t.go === 1) && whole(t.em, 0, EG_EMBERS_MAX);
}

/** Whether `m` asks a roll: a pool, its seed, the level and the pool's terms. @param {any} m */
const askOk = (m) =>
  record(m) &&
  typeof m.p === 'string' &&
  SPOIL_POOLS.includes(m.p) &&
  Object.hasOwn(ROLLS, m.p) &&
  whole(m.c, 0, 0xffffffff) &&
  whole(m.lv, 1, SPOIL_LEVEL_MOST) &&
  record(m.t) &&
  ROLLS[m.p].ok(m.t);

/**
 * A pool's roll as the wire carries it: the list's things, plain data, or null where it cannot be rolled yet.
 * @param {any} m @param {?{ day: number, roll: object }} [dayRoll] the day's roll read for a delve vault's room
 */
export function spoilRolled(m, dayRoll = null) {
  const list = ROLLS[m.p].roll(m.c >>> 0, m.lv, m.t, dayRoll);
  return list ? JSON.parse(JSON.stringify(list.slice(0, SPOIL_SLOTS_MAX))) : null;
}

/**
 * The answer to a roll's body, as the judge answers an act: never a save.
 * @param {any} m @param {?{ day: number, roll: object }} [dayRoll] the day's roll read for a delve vault's room
 */
export function spoilRolledBody(m, dayRoll = null) {
  if (SPOIL_EARNED.includes(m?.p)) return earnedRolledBody(m);
  if (m?.p === 'errand') return errandRolledBody(m);
  if (SITE_POOLS.includes(m?.p)) return siteRolledBody(m);
  if (!askOk(m)) return { status: 400, body: SHAPE, k: SPOIL_ROLL_KIND, id: '-' };
  try {
    const list = asOnlinePage(() => spoilRolled(m, dayRoll));
    if (!list) return { status: 503, body: UNLAID, k: SPOIL_ROLL_KIND, id: '-' };
    return { status: 200, body: { ok: true, ls: list }, k: SPOIL_ROLL_KIND, id: '-' };
  } catch (e) {
    return { status: 500, body: FAILED, k: SPOIL_ROLL_KIND, id: '-', note: /** @type {any} */ (e)?.name ?? 'Error' };
  }
}
