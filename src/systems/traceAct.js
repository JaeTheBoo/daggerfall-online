// @ts-check
// HUNTING'S ACT: the Skinning Knife at a body the player's own blow felled, a machine the host feeds a frame at a time.
// Pure: the host hands in the frame's time, whether the use key is held (`held`: attack held would be the weapon's), and
// where the player's feet are; the machine answers where the act stands and, at its end, the report the harvest carries.
//
//   THE CUT. The knife opens the hide along the body's top, from the neck to the tail, through professionLaw
//   tracePoints(tier) points (5 at tier 1 to 9) laid on the body (scenes/gatherMarks.js onBody). While the key is held
//   it works on by itself, one point each professionLaw tracePointS (quicker with the rank and the knife's band); let go,
//   it waits in the cut. A foot moved TRACE_ACT.tearM from where the cut began jerks the knife and tears the pelt (`torn`,
//   once); a cut finished with the feet planted is a clean pelt. Neither fails the harvest: a torn pelt gives less.
//
// Gentle acts: the key held TRACE_ACT.gentleS completes it plainly - no clean pelt, no tear. Esc ends it, nothing lost.
import { TRACE_ACT, tracePoints, tracePointS } from '../net/professionLaw.js';

/** The cut's line of `n` points: along the body's top from left to right, curving with its back. Pure. */
export function traceLine(n) {
  const out = [];
  for (let i = 0; i < n; i++) {
    const along = i / Math.max(1, n - 1);
    const x = -TRACE_ACT.spanYawDeg / 2 + TRACE_ACT.spanYawDeg * along;
    out.push(Object.freeze([x, Math.sin(Math.PI * along) * TRACE_ACT.spanPitchDeg * 0.5]));
  }
  return Object.freeze(out);
}

/**
 * @param {{ tier: number, rank?: number, band?: number, gentle?: boolean }} o `band` the knife's attribute band's widening
 *   (professionLaw knifeBand)
 */
export function createTraceAct({ tier, rank = 0, band = 1, gentle = false }) {
  const line = traceLine(tracePoints(tier));
  const pointS = tracePointS(rank, band);
  const st = {
    kind: 'trace',
    /** the cut's line on the body: its points, degrees from the body's centre as the eye stood when it began */
    line,
    points: /** @type {ReadonlyArray<ReadonlyArray<number>>} */ (line),
    gentle,
    t: 0,
    done: false,
    cancelled: false,
    /** the knife in the cut: whether it is working now, how far along the line (points, fractional), the points passed */
    tracing: false,
    along: 0,
    reached: 0,
    /** where the feet stood as the cut began, and whether a step has torn the pelt */
    from: /** @type {{ x: number, z: number } | null} */ (null),
    torn: false,
    /** where the crosshair stands on the body, degrees from its centre - the reticle lays the line from it */
    aim: /** @type {{ yaw: number, pitch: number }|null} */ (null),
    /** times the knife was let go mid-cut, and the gentle hold */
    slips: 0,
    held: 0,
    seconds: 0,
  };
  const last = line.length - 1;

  return {
    state: st,
    /** How far the cut has come, 0 to 1. */
    get progress() {
      return st.done
        ? 1
        : gentle
          ? Math.min(1, st.held / TRACE_ACT.gentleS)
          : Math.min(1, st.along / Math.max(1, last));
    },
    /**
     * One frame. `held` - the use key held; `pos` - the player's feet, `{ x, z }` metres; `aim` and `points` - the
     * crosshair's bearing from the body's centre and the line where it lies on the body now, degrees (the reticle's).
     * @param {number} dt @param {{ held?: boolean, pos?: { x: number, z: number } | null, aim?: { yaw: number, pitch: number } | null,
     *   points?: ReadonlyArray<ReadonlyArray<number>> | null }} input
     */
    tick(dt, { held = false, pos = null, aim = null, points = null } = {}) {
      if (st.done || st.cancelled) return;
      const step = Math.max(0, Math.min(0.25, Number(dt) || 0));
      st.t += step;
      st.aim = aim && Number.isFinite(aim.yaw) && Number.isFinite(aim.pitch) ? aim : null;
      st.points = Array.isArray(points) && points.length === line.length ? points : line;
      if (gentle) {
        st.held = held ? st.held + step : 0;
        if (st.held >= TRACE_ACT.gentleS) st.done = true;
        return;
      }
      if (!held) {
        if (st.tracing) st.slips++;
        st.tracing = false;
        return;
      }
      if (!st.from && pos) st.from = { x: pos.x, z: pos.z };
      if (st.from && pos && Math.hypot(pos.x - st.from.x, pos.z - st.from.z) > TRACE_ACT.tearM) st.torn = true;
      st.tracing = true;
      st.seconds += step;
      st.along = Math.min(last, st.along + step / pointS);
      st.reached = Math.floor(st.along + 1e-9);
      if (st.along >= last) {
        st.done = true;
        st.tracing = false;
      }
    },
    /** Esc: ended, nothing lost. */
    cancel() {
      st.cancelled = true;
      st.tracing = false;
    },
    /** The act's report, once it is done: `{ clean, torn, seconds, slips }` - clean when no step tore it. */
    report() {
      if (!st.done) return null;
      if (gentle) return { clean: false, torn: false, seconds: 0, slips: 0 };
      return { clean: !st.torn, torn: st.torn, seconds: Math.round(st.seconds * 100) / 100, slips: st.slips };
    },
  };
}
