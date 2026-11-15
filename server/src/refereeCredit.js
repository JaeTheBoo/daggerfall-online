// @ts-check
// The skill uses the relay's referees count. A blow a referee believed (siegeRef.js refereeBlow for the duels, the
// sieges, their foes and the Wild Zone; the arena's refBlow; the dragon's applyDragonHit) earns its striker's realm
// character the weapon's skill and Critical Strike (src/net/refereeUses.js), through one bucket a striker across all
// its targets in the room. Each credit names its weapon's skill and its target's level, and a room hands them to the
// home once a REFEREE_SEND_MS with their send time (characterHome.js _relayed). The home paces them again with the
// seats and weighs each past 100 by its target's level (ownUses.js). The referees test reach on the page's poses,
// with no wall between. In the rooms no game server seats (a siege's, a gate's, a breach's) a believed cast earns its
// school, a relay foe's blow its target's Dodging, and a blow on a foe facing away Backstabbing (creditCast,
// creditDodge), sent beside the swings as `x`.
import { takeSwingCredit, swingSkillOf, pairedHands, SWING_SKILLS, SWING_CREDIT_BANK, SWING_FLOOR_S, SWING_PAIR_FLOOR_S, REFEREE_SEND_MS, REFEREE_CREDITS_MAX } from '../../src/net/refereeUses.js';
import { REFEREE_SKILLS, CAST_CREDIT_FLOOR_S, CAST_CREDIT_BANK } from '../../src/net/refereeUses.js';
import { SIEGE_HAND_SLOTS } from '../../src/net/siege/siegeRef.js';
import { askHome } from './characterHome.js';

export { REFEREE_SEND_MS };
/** The highest level a credit names (ownSeats.js useMarksValid). */
const LEVEL_MAX = 1000;
/** A blow's kinds as every referee numbers them (siegeRef.js SIEGE_HIT, arenaLaw.js ARENA_HIT, gateBrain.js HIT_KINDS). */
export const BLOW_KINDS = Object.freeze({ Melee: 0, Shaft: 1, Spell: 2 });
/** The strikers a room keeps buckets for; past it the one heard least lately is let go. */
export const STRIKERS_MAX = 256;

/** The skill a believed blow of kind `r` counts beside Critical Strike: a shaft's Archery, else its weapon's (`w`, -1 bare hands, null unnamed). */
export const blowSkillOf = (/** @type {number} */ r, /** @type {number | null} */ w) =>
  r === BLOW_KINDS.Shaft ? SWING_SKILLS.Archery : swingSkillOf(w);

/**
 * The level a struck player's credit names: the character level its token signed (`cl`) where the relay holds it,
 * else the level its referee fights it at (`lv`).
 * @param {any} att the struck socket's attachment @param {unknown} lv
 */
export const targetLevelOf = (att, lv) =>
  Number.isSafeInteger(att?.cl) && att.cl >= 1 ? att.cl : Math.max(0, Math.trunc(Number(lv) || 0));

/** The weapon template a look holds in hand `slot`, -1 for none. @param {any} look @param {number} slot */
const handOf = (look, slot) =>
  (look?.items ?? []).find((/** @type {any} */ i) => i?.group === 'Weapons' && i.equipSlot === slot)?.templateIndex ?? -1;

/** The swing floor of the hands a striker's look holds (siegeRef.js SIEGE_HAND_SLOTS): a pair's, or one weapon's. @param {any} look */
function floorOfLook(look) {
  return pairedHands(handOf(look, SIEGE_HAND_SLOTS[0]), handOf(look, SIEGE_HAND_SLOTS[1])) ? SWING_PAIR_FLOOR_S : SWING_FLOOR_S;
}

/**
 * The weapon in the lead hand of the look the relay holds for striker `a`: -1 for an empty hand, null with no look. A
 * room that woke without the look reads it from its storage, where index.js keeps it at `look:<id>`.
 * @param {any} room @param {any} a
 */
export async function leadWeaponOf(room, a) {
  let look = room?._looks?.get?.(a?.id) ?? null;
  if (!look && a?.id && room?.state?.storage) {
    look = (await room.state.storage.get(`look:${a.id}`)) ?? null;
    if (look) room._looks?.set?.(a.id, look);
  }
  return look ? handOf(look, SIEGE_HAND_SLOTS[0]) : null;
}

/**
 * A blow on the dragon its referee believed. Its frame names no weapon, so a melee one counts the lead hand's in the
 * striker's look (leadWeaponOf), and a shaft Archery. Answers whether it earned a credit.
 * @param {any} room @param {any} a @param {number} r @param {number} now @param {number} lv
 */
export async function creditDragonBlow(room, a, r, now, lv) {
  const w = r === BLOW_KINDS.Melee && a?.ci ? await leadWeaponOf(room, a) : null;
  return creditBlow(room, a, r, w, now, lv);
}

/** The credits a room gathers, made the first time it credits one. @param {any} room */
const creditsOf = (room) =>
  /** @type {{ by: Map<string, { n: number, at: number }>, due: Map<string, number[][]>, timer: any, casts?: Map<string, { n: number, at: number }>, xdue?: Map<string, number[][]> }} */ (
    (room._refCredits ??= { by: new Map(), due: new Map(), timer: null })
  );

/** The level a credit names, whole and bounded. @param {unknown} lv */
const levelOf = (lv) => Math.min(LEVEL_MAX, Math.max(0, Math.trunc(Number(lv) || 0)));

/** One of the referees' other credits (REFEREE_SKILLS) gathered for character `ci`, sent with the swings. */
function creditOther(/** @type {any} */ room, /** @type {string} */ ci, /** @type {number} */ skill, /** @type {unknown} */ lv) {
  const c = creditsOf(room);
  c.xdue ??= new Map();
  const due = c.xdue.get(ci) ?? [];
  if (due.length < REFEREE_CREDITS_MAX) due.push([skill, levelOf(lv)]);
  c.xdue.set(ci, due);
  c.timer ??= setTimeout(() => void flushCredits(room), REFEREE_SEND_MS);
}

/** A character's realm id, else null. @param {any} a */
const ciOf = (a) => (typeof a?.ci === 'string' && a.ci ? a.ci : null);

/**
 * A cast a referee in `room` believed: striker `a`'s damaging spell, or its heal (`heal`), on a target of level `lv`.
 * Its school's use, through one bucket a striker at the game server's cast pace. Answers whether it earned one.
 * @param {any} room @param {any} a @param {boolean} heal @param {number} now @param {number} lv
 */
export function creditCast(room, a, heal, now, lv) {
  const ci = ciOf(a);
  if (!ci || !room?.env?.CHARACTERS) return false;
  const c = creditsOf(room);
  c.casts ??= new Map();
  let bank = c.casts.get(ci);
  if (bank) c.casts.delete(ci);
  else {
    bank = { n: CAST_CREDIT_BANK, at: now };
    if (c.casts.size >= STRIKERS_MAX) c.casts.delete(/** @type {string} */ (c.casts.keys().next().value));
  }
  c.casts.set(ci, bank);
  if (!takeSwingCredit(bank, now, CAST_CREDIT_FLOOR_S)) return false;
  creditOther(room, ci, heal ? REFEREE_SKILLS.Restoration : REFEREE_SKILLS.Destruction, lv);
  return true;
}

/**
 * A relay foe's blow in reach of player `a`, of level `lv`: its Dodging, as each foe's blow at a player in reach
 * counts one, hit or miss. The foe's own pace bounds it. @param {any} room @param {any} a @param {number} lv
 */
export function creditDodge(room, a, lv) {
  const ci = ciOf(a);
  if (!ci || !room?.env?.CHARACTERS) return false;
  creditOther(room, ci, REFEREE_SKILLS.Dodging, lv);
  return true;
}

/**
 * A blow on a relay boss its referee believed, whose frame names no weapon: a melee one the lead hand's in the
 * striker's look (leadWeaponOf), a shaft Archery, a spell its school; `behind` a melee blow on the boss's back.
 * @param {any} room @param {any} a @param {number} r @param {number} now @param {number} lv @param {boolean} [behind]
 */
export async function creditBossBlow(room, a, r, now, lv, behind = false) {
  if (r === BLOW_KINDS.Spell) return creditCast(room, a, false, now, lv);
  const w = r === BLOW_KINDS.Melee && a?.ci ? await leadWeaponOf(room, a) : null;
  return creditBlow(room, a, r, w, now, lv, behind);
}

/**
 * A blow a referee in `room` believed: striker attachment `a` (its realm character `a.ci`), of kind `r` with weapon
 * template `w`, on a target of level `lv` (targetLevelOf); `behind` a melee one on a foe facing away. Answers whether
 * it earned a credit.
 * @param {any} room the relay's Room @param {any} a @param {number} r @param {number | null} w @param {number} now
 * @param {number} lv @param {boolean} [behind]
 */
export function creditBlow(room, a, r, w, now, lv, behind = false) {
  const ci = typeof a?.ci === 'string' && a.ci ? a.ci : null;
  if (!ci || r === BLOW_KINDS.Spell || !room?.env?.CHARACTERS) return false;
  /** @type {{ by: Map<string, { n: number, at: number }>, due: Map<string, number[][]>, timer: any }} */
  const c = creditsOf(room);
  let bank = c.by.get(ci);
  if (bank) c.by.delete(ci);
  else {
    bank = { n: SWING_CREDIT_BANK, at: now };
    if (c.by.size >= STRIKERS_MAX) c.by.delete(/** @type {string} */ (c.by.keys().next().value));
  }
  c.by.set(ci, bank);
  if (!takeSwingCredit(bank, now, floorOfLook(room._looks?.get?.(a.id)))) return false;
  const due = c.due.get(ci) ?? [];
  if (due.length < REFEREE_CREDITS_MAX) due.push([blowSkillOf(r, w) ?? -1, levelOf(lv)]);
  c.due.set(ci, due);
  c.timer ??= setTimeout(() => void flushCredits(room), REFEREE_SEND_MS);
  if (behind && r === BLOW_KINDS.Melee) creditOther(room, ci, REFEREE_SKILLS.Backstabbing, lv);
  return true;
}

/**
 * The uses a batch of credits counts unweighed: Critical Strike for each swing, the weapon's skill where it is known,
 * and each other credit's skill. @param {number[][]} credits @param {number[][]} [others]
 */
export function creditUses(credits, others = []) {
  /** @type {Record<string, number>} */
  const u = credits.length ? { [SWING_SKILLS.CriticalStrike]: credits.length } : {};
  for (const [s] of [...credits, ...others]) if (s >= 0) u[s] = (u[s] ?? 0) + 1;
  return u;
}

/**
 * Hands each character's gathered credits to its home, once, stamped with the relay's time: a home that does not answer
 * loses them.
 * @param {any} room
 */
export async function flushCredits(room) {
  const c = room?._refCredits;
  if (!c) return;
  c.timer = null;
  const due = [...c.due];
  c.due.clear();
  const others = new Map(c.xdue ?? []);
  c.xdue?.clear();
  for (const ci of others.keys()) if (!due.some(([at]) => at === ci)) due.push([ci, []]);
  const m = Date.now();
  await Promise.all(
    due.map(([ci, cr]) => {
      const x = others.get(ci) ?? [];
      const ev = { ci, k: 'use', u: creditUses(cr, x), r: 1, m, ...(cr.length ? { c: cr } : {}), ...(x.length ? { x } : {}) };
      return askHome(room.env, ci, { t: 'rel', evs: [ev] });
    }),
  );
}
