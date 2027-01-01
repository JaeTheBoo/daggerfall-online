// @ts-check
// BOW-BLOOM (2026-10-30: "could we do a accruacy circle", "so if u shoot to fast it way less accuyrat", "like bloom",
// "in a gun"): a player's bow shot flies anywhere inside a circle that each quick shot widens and a rest shrinks. The
// first shot after a rest flies true; a slow archer never blooms. The crosshair draws it (ui/bowBloomRing.js). Pure but
// for its own clock. A departure: DFU's arrows fly true.

/** Degrees a shot adds, the widest the circle grows, degrees a second it shrinks back. */
export const BOW_BLOOM = Object.freeze({ step: 2, most: 8, settle: 3 });

let _deg = 0,
  _at = 0,
  _settle = BOW_BLOOM.settle;
const bloomClock = () => (typeof performance !== 'undefined' ? performance.now() : Date.now()) / 1000;

/** The circle's radius now, degrees. */
export const bowBloomNow = (now = bloomClock()) => Math.max(0, _deg - _settle * Math.max(0, now - _at));

/** A shot loosed along `dir` (a unit vector): where it flies inside the circle as it stands, and the circle widened
 *  (`kind` the bow's, BOW_KINDS). */
export function bowBloomShot(dir, now = bloomClock(), rand = Math.random, kind = null) {
  const r = bowBloomNow(now);
  _deg = Math.min(BOW_BLOOM.most, r + BOW_BLOOM.step);
  _at = now;
  _settle = kind?.settle ?? BOW_BLOOM.settle;
  if (!(r > 0)) return [dir[0], dir[1], dir[2]];
  const off = (r * Math.sqrt(rand()) * Math.PI) / 180,
    turn = rand() * 2 * Math.PI; // a point spread evenly over the disc
  const up = Math.abs(dir[1]) < 0.9 ? [0, 1, 0] : [1, 0, 0];
  const u = bloomNorm(bloomCross(dir, up)),
    v = bloomCross(dir, u);
  const s = Math.sin(off),
    c = Math.cos(off),
    a = Math.cos(turn) * s,
    b = Math.sin(turn) * s;
  return bloomNorm([
    dir[0] * c + u[0] * a + v[0] * b,
    dir[1] * c + u[1] * a + v[1] * b,
    dir[2] * c + u[2] * a + v[2] * b,
  ]);
}

// BOW-FAST (2026-10-30: "stackable damage reduction if you shoot too fast"): a shot within `within` s of the last adds a
// stack, at most `most`, each taking `cut` per cent off its damage; a shot after a longer rest has none. The stacks ride
// the shaft from its loose (`fast`) and are read where it lands (bowFastDamage), PvE and PvP alike.
export const BOW_FAST = Object.freeze({ cut: 20, most: 4, within: 1 });
let _stacks = 0,
  _last = -Infinity,
  _within = BOW_FAST.within,
  _landing = /** @type {any} */ (null);

// BOW-KINDS (2026-10-30: "how do we balance short ad long bow"): the short bow is whole at 0.75 s and its circle closes
// 4 a second; the long bow is whole at 1.25 s and lands x1.5 (`pull`). Paced, the two land about the same a second.
// Any other bow keeps BOW_FAST's and BOW_BLOOM's own. By template (combat/enemyEquipment.js: Short Bow 129, Long Bow 130).
export const BOW_KINDS = Object.freeze({
  129: Object.freeze({ within: 0.75, settle: 4, pull: 1 }),
  130: Object.freeze({ within: 1.25, settle: 3, pull: 1.5 }),
});
const BOW_PLAIN = Object.freeze({ within: BOW_FAST.within, settle: BOW_BLOOM.settle, pull: 1 });
/**
 * The kind of bow `weapon` is, in the hands of an archer whose attacks come `quickerPct` per cent faster: whole again and
 * steady that much sooner.
 * @param {any} weapon @param {number} [quickerPct]
 */
export function bowKindOf(weapon, quickerPct = 0) {
  const kind = BOW_KINDS[weapon?.templateIndex] ?? BOW_PLAIN;
  if (!(quickerPct > 0)) return kind;
  const times = 1 + quickerPct / 100;
  return { within: kind.within / times, settle: kind.settle * times, pull: kind.pull };
}
let _quicker = () => 0;
/** Who says how much faster the player's own shots come, in per cent (systems/loot/attackSpeed.js). @param {(() => number) | null} fn */
export function registerBowQuickness(fn) {
  _quicker = typeof fn === 'function' ? fn : () => 0;
}
/** The kind of the bow `weapon` in the player's own hands. @param {any} weapon */
export const ownBowKind = (weapon) => bowKindOf(weapon, _quicker());

/** The stacks of a shot loosed `since` s after the last one, which carried `stacks`, from a bow of `kind`. */
export const bowFastStacks = (stacks, since, kind = null) =>
  since < (kind?.within ?? BOW_FAST.within) ? Math.min(BOW_FAST.most, stacks + 1) : 0;
/** A shot loosed now from a bow of `kind`: its stacks. */
export function bowFastShot(now = bloomClock(), kind = null) {
  _stacks = bowFastStacks(_stacks, now - _last, kind);
  _last = now;
  _within = kind?.within ?? BOW_FAST.within;
  return _stacks;
}

/**
 * The bow's pace now, as the crosshair shows it: the stacks a bow's own shot loosed now would carry (0 for a whole
 * one), and the share of the last shot's window that has passed, 0 to 1. A shot is whole again once it reaches 1.
 * @param {number} [now] seconds on the bloom's clock
 * @returns {{ stacks: number, filled: number }}
 */
export function bowFastPace(now = bloomClock()) {
  const since = now - _last;
  if (!(since < _within)) return { stacks: 0, filled: 1 };
  return { stacks: Math.min(BOW_FAST.most, _stacks + 1), filled: Math.max(0, since / _within) };
}

/**
 * A bow's own shot as a server hears it at `nowMs`: its stacks and the clock it leaves. It is whole when it comes no
 * sooner than its due time less `slackMs`, so a paced shot a network brings early stays whole. How early a whole shot
 * came is owed until a whole shot comes on time, a quick one between: early shots never add up to a quicker pace.
 * @param {{ stacks: number, lastMs: number, earlyMs?: number }} clock the last such shot: stacks, heard, how early
 * @param {number} nowMs @param {{ within: number }|null} kind the bow's (`bowKindOf`) @param {number} slackMs
 * @returns {{ stacks: number, lastMs: number, earlyMs: number }} with no slack, `bowFastStacks` on the server's gap
 */
export function bowFastHeard(clock, nowMs, kind, slackMs) {
  const earlyMs = clock.earlyMs ?? 0;
  const dueMs = clock.lastMs + earlyMs + (kind?.within ?? BOW_FAST.within) * 1000;
  if (nowMs >= dueMs - slackMs) return { stacks: 0, lastMs: nowMs, earlyMs: Math.max(0, dueMs - nowMs) };
  return { stacks: Math.min(BOW_FAST.most, clock.stacks + 1), lastMs: nowMs, earlyMs };
}
/** What a player's shot from `weapon` carries, loosed now: its stacks, its bow's pull, and the speed its arrow gains from
 *  a quicker archer. */
export function bowShotStamp(weapon, now = bloomClock()) {
  const kind = ownBowKind(weapon);
  const quicker = _quicker();
  return { fast: bowFastShot(now, kind), pull: kind.pull, ...(quicker > 0 ? { speedScale: 1 + quicker / 100 } : {}) };
}
/** How many times its damage shaft `m` lands with, by its bow's pull and its stacks. @param {any} m @returns {number} */
export function bowFastTimes(m) {
  const k = Math.max(0, Math.min(BOW_FAST.most, Math.trunc(Number(m?.fast) || 0)));
  const pull = Number(m?.pull) > 0 ? Number(m.pull) : 1;
  return (pull * (100 - BOW_FAST.cut * k)) / 100;
}
/** `dmg` after the stacks and the pull shaft `m` carries - at least 1 where it was over 0. */
export function bowFastDamage(m, dmg) {
  const times = bowFastTimes(m);
  return times !== 1 && dmg > 0 ? Math.max(1, Math.round(dmg * times)) : dmg;
}
/** Run `fn` while shaft `m` lands, so a door that rolls the blow itself (combat/duelCombat.js) reads its stacks. */
export function whileShaftLands(m, fn) {
  const was = _landing;
  _landing = m;
  try {
    return fn();
  } finally {
    _landing = was;
  }
}
/** The shaft landing now, or null. */
export const landingShaft = () => _landing;

/** Tests: the circle closed, the stacks cleared. */
export function _resetBowBloomForTests() {
  _deg = 0;
  _at = 0;
  _settle = BOW_BLOOM.settle;
  _stacks = 0;
  _last = -Infinity;
  _within = BOW_FAST.within;
  _landing = null;
}

/** @param {number[]} a @param {number[]} b */
const bloomCross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
/** @param {number[]} a */
const bloomNorm = (a) => {
  const l = Math.hypot(a[0], a[1], a[2]) || 1;
  return [a[0] / l, a[1] / l, a[2] / l];
};
