// FAIR TRAPS: Daggerfall's trap actions - the hurting, spell-casting, magicka-draining and poisoning objects its
// dungeons wire to plates and levers - keep their bite, and a player can now see one coming. A trap in plain sight
// is noticed on a roll of the player's Luck and Lockpicking as they come near (once a trap a visit), and always when
// they look round. A noticed trap can be disarmed in Steal mode, by the lock law's own pick at a lock its bite sets.
import { ACTION_FLAGS } from '../../world/rdbLayout.js';
import { EFFECT_ACTION_FLAGS, interiorLockpickingChance } from '../../world/actionSystem.js';
import { laneRandom } from '../../world/dungeon/plan/seedLanes.js';
import { hash32 } from '../../world/blockHash.js';
import { fnv1a } from '../../formats/fnv1a.js';
import { utf8 } from '../../world/dungeon/plan/sha256.js';
import { POISON_START_VALUE } from '../poisons.js';
import { t } from '../textManager.js';

/** The Features row's pref, and how near a trap must stand (m) to be noticed in passing. */
export const TRAP_PREF = 'dungeonTraps';
export const TRAP_NOTICE_M = 3;
/** The notice roll's bounds (percent): never certain, never hopeless. */
export const TRAP_NOTICE_MIN = 25;
export const TRAP_NOTICE_MAX = 95;
/** A trap's glow: a warning red-orange, and a form of its own (a pulsing halo with motes), apart from the four kinds. */
export const TRAP_CSS = '#ff6a3d';
export const TRAP_FORM = Object.freeze([1.3, 0.8, 0.7]);
/** A disarmed trap's lock tops out below the magically held 20: every trap can be disarmed by hand. */
export const TRAP_LOCK_MAX = 18;

/** What a trap does, by its action flag: hurt, a spell, a magicka drain or poison; null for no trap. */
export function trapKindOf(o) {
  const f = o?.actionFlag;
  if (!EFFECT_ACTION_FLAGS.has(f)) return null;
  if (o.kind !== 'effect' && o.kind !== 'door') return null;
  if (f === ACTION_FLAGS.CastSpell) return 'spell';
  if (f === ACTION_FLAGS.DrainMagicka) return 'drain';
  if (f === ACTION_FLAGS.Poison) return 'poison';
  return 'hurt';
}

/** The traps among an action system's objects. */
export const trapsOf = (objects) => [...(objects ?? [])].filter((o) => trapKindOf(o) != null);

/** The notice chance (percent) for a player's Luck and Lockpicking: half the time at an average Luck, a point a
 *  point of Luck either way, a quarter of the Lockpicking skill on top, held to its bounds. */
export function trapNoticeChance(luck, lockpicking) {
  const c = Math.round(50 + ((Number(luck) || 0) - 50) + (Number(lockpicking) || 0) / 4);
  return Math.max(TRAP_NOTICE_MIN, Math.min(TRAP_NOTICE_MAX, c));
}

/** Is a trap noticed in passing this visit? One roll a trap a visit, the same roll however often the player passes. */
export function trapNoticed(visitSeed, trapKey, chance) {
  const r = laneRandom(hash32(visitSeed >>> 0, fnv1a(utf8(String(trapKey))))).next();
  return r * 100 < chance;
}

/** The lock a trap is disarmed at: its bite per level for a hurting trap, a fixed lock for the others, held under the
 *  magically held tier so a hand can always try. */
export function trapLock(o) {
  const kind = trapKindOf(o);
  if (kind === 'spell') return 12;
  if (kind === 'poison') return 10;
  if (kind === 'drain') return 8;
  const bite = Math.max(1, o?.isFlat ? o.magnitude ?? 1 : o?.axisRaw ?? o?.magnitude ?? 1);
  return Math.max(2, Math.min(TRAP_LOCK_MAX, Math.round(bite * 2)));
}

/** The poison a poison trap gives: one of the eight weapon poisons, picked by the trap's own number. */
export const trapPoisonType = (o) => POISON_START_VALUE + (Math.abs(o?.isFlat ? o.magnitude ?? 0 : o?.axisRaw ?? o?.magnitude ?? 0) % 8);

/** The disarm chance: the lock law's own pick (DFU's interior lockpicking chance) at the trap's lock. */
export const trapDisarmChance = (level, lock, lockpicking) => interiorLockpickingChance(level, lock, lockpicking);

/** The player's words. */
export const TRAP_TEXT = Object.freeze({
  noticed: (kind) => (TRAP_NOTICED[kind] ?? TRAP_NOTICED.hurt)(),
  disarmed: () => t('dungeon.trap.disarmed', 'You disarm the trap.'),
  name: () => t('dungeon.trap.name', 'Trap'),
  disarmHint: () => t('dungeon.trap.disarmHint', 'Steal mode to disarm'),
  what: () => t('dungeon.trap.what', 'trap'),
  poisoned: () => t('dungeon.trap.poisoned', 'You have been poisoned.'),
});
const TRAP_NOTICED = Object.freeze({
  hurt: () => t('dungeon.trap.noticed.hurt', 'You notice a trap ahead: it would hurt you.'),
  spell: () => t('dungeon.trap.noticed.spell', 'You notice a trap ahead: it would cast a spell at you.'),
  drain: () => t('dungeon.trap.noticed.drain', 'You notice a trap ahead: it would drain your magicka.'),
  poison: () => t('dungeon.trap.noticed.poison', 'You notice a trap ahead: it would poison you.'),
});
