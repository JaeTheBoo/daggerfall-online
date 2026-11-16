// @ts-check
// THE DRIVER ON A BENCH WAGON'S BENCH, IN THE FORGE'S DRESS. On the Open Wagon's or the Caravan's bench in third
// person, a sprite in the forge's dress sits in its seated look (forgePersonLook.js DRIVE_MOVES), both fists on the
// reins: the bench's stopped move while the wagon stands, its rolling move while it rolls, faced down the wagon's
// heading. The mod's tables run on under it; only the picture and the facing are the bench's. The forge draws the
// seat's feet at the strip's root, so the sprite stands where it always stood on the bench. A sprite in no dress (the
// art off, a class skin, the mod's own sets) stands on the footboard as before. DFU draws no player in the world.
import { benchTeam } from '../../systems/horse/benchView.js';
import { FRAME_TIME_ON_FOOT } from './eotbBillboard.js';
import { DRIVE_MOVES } from '../../systems/studioArt/forgePersonLook.js';
import { dressedLookOf } from '../../systems/studioArt/forgeDressed.js';

/** The bench's two tables, which the seated look's moves are keyed by: the wagon stopped, and rolling. */
export const BENCH_TABLES = Object.freeze({ stopped: 'IdleBench', rolling: 'MoveBench' });
/** One turn of the rolling move, seconds: its four frames at the walk's pace on foot. */
export const BENCH_CYCLE_S = 4 * FRAME_TIME_ON_FOOT;

/** @typedef {{ yaw: number, moving: boolean }} Bench */

/**
 * The bench a body sits this frame: `{ yaw, moving }`, the seat's heading in the camera's radians and whether the wagon
 * rolls, while it is `seated` and a team is told (the cart pool's word for my driven bench wagon,
 * systems/horse/benchView.js benchTeam); else null.
 * @param {boolean} seated @param {{ yaw?: number, moving?: boolean } | null} [team] @returns {Bench | null}
 */
export function benchOf(seated, team = benchTeam()) {
  if (!seated || !team) return null;
  return { yaw: Number.isFinite(team.yaw) ? /** @type {number} */ (team.yaw) : 0, moving: !!team.moving };
}

/** The bench's table: rolling while the wagon rolls, else stopped. @param {{ moving?: boolean } | null | undefined} bench */
export const benchTable = (bench) => (bench?.moving ? BENCH_TABLES.rolling : BENCH_TABLES.stopped);

/** The rolling clock `clock` (seconds) stepped `dt`: round its turn while the wagon rolls, at its start while it stands.
 *  @param {number} clock @param {number} dt @param {boolean} rolling */
export const stepBenchClock = (clock, dt, rolling) =>
  (rolling ? ((Number.isFinite(clock) ? clock : 0) + Math.max(0, dt || 0)) % BENCH_CYCLE_S : 0);

/** The clock's share of a turn, 0 to under 1. @param {number} clock */
export const benchShare = (clock) => Math.min(Math.max((Number.isFinite(clock) ? clock : 0) / BENCH_CYCLE_S, 0), 0.999999);

/** The way the seat faces, as a sprite's facing (forward: sin, cos). @param {Bench} bench */
export const benchForward = (bench) => [Math.sin(bench.yaw), 0, Math.cos(bench.yaw)];

/** Whether a dressed archive draws the seated look. @param {number | null | undefined} archive */
export const seatedLook = (archive) => archive != null && !!dressedLookOf(archive)?.seated;

/**
 * The flat fields a seated look is drawn by (eotbSprite.js spriteFor): its archive and class base, the bench's table and
 * the rolling clock's share.
 * @param {{ archive: number, base: number }} look @param {{ moving?: boolean } | null} bench @param {number} clock
 */
export const benchDressFields = (look, bench, clock) => ({ dressedBench: look.archive, dressedBenchBase: look.base,
  dressBench: benchTable(bench), dressBenchAt: benchShare(clock) });

/**
 * Every frame a seated look draws, as the fields spriteFor reads beside its look: each bench table at the middle of each
 * of its frames, so a look newly composed is fetched whole before it plays.
 * @param {number} archive @returns {Array<{ dressBench: string, dressBenchAt: number }>}
 */
export function benchFrames(archive) {
  const own = dressedLookOf(archive)?.own ?? [];
  return Object.entries(DRIVE_MOVES).flatMap(([table, anim]) => {
    const n = own.find((/** @type {any} */ rec) => rec.anim === anim)?.frames ?? 0;
    return Array.from({ length: n }, (_, frame) => ({ dressBench: table, dressBenchAt: (frame + 0.5) / n }));
  });
}
