// @ts-check
// The vista's clock: one frame at most every 1/VISTA_FPS of a second, the parallax eased toward where the pointer
// aims, nothing at all while paused. A still vista (reduced motion, or a frozen instant) draws once per size and then
// rests. The same loop runs in the worker and on the page's thread, so the two cannot pace differently.
import { VISTA_FPS } from './vistaLayout.js';

/** How fast the scene follows the pointer: the share of the gap closed each second is 1 - e^-k. */
export const PARALLAX_EASE = 2.2;
/** A frame is due once this many milliseconds have passed - a touch under the cap, so a 60 Hz beat lands on every other. */
export const FRAME_MS = 1000 / VISTA_FPS - 2;

const unit = (v) => (Number.isFinite(v) ? Math.max(-1, Math.min(1, v)) : 0);

/**
 * @param {{ size: (w: number, h: number) => void, frame: (ms: number, par: number[]) => boolean, readonly failed: string|null,
 *   readonly lost?: boolean, onRestored?: (() => void)|null, dispose: () => void }} r
 * @param {{ still?: boolean, at?: number|null, raf?: ((f: (t: number) => void) => unknown)|null, now?: () => number,
 *   clock?: () => number, onReady?: () => void, onFail?: (why: string) => void }} [opts]
 */
export function createVistaLoop(r, opts = {}) {
  const now = opts.now ?? (() => globalThis.performance?.now?.() ?? Date.now());
  const clock = opts.clock ?? (() => Date.now());
  const raf = opts.raf ?? ((f) => setTimeout(() => f(now()), 1000 / VISTA_FPS));
  const at = opts.at;
  const frozen = typeof at === 'number' && Number.isFinite(at);
  const still = !!opts.still || frozen;
  const onReady = opts.onReady ?? (() => {});
  const onFail = opts.onFail ?? (() => {});
  const par = [0, 0],
    aim = [0, 0];
  let running = true,
    want = true,
    pending = false,
    dead = false,
    ready = false,
    last = -Infinity,
    frames = 0;

  const kick = () => {
    if (pending || dead || !running || r.lost || (still && !want)) return;
    pending = true;
    raf(tick);
  };
  // a lost context asks for nothing; back, it is a blank canvas - the next frame is owed even to a still vista
  r.onRestored = () => {
    want = true;
    kick();
  };
  function tick(t) {
    pending = false;
    if (dead || !running) return;
    if (r.failed) {
      dead = true;
      onFail(r.failed);
      return;
    }
    if (t - last >= FRAME_MS) {
      const dt = Math.min(0.25, Math.max(0, (t - last) / 1000));
      last = t;
      if (!still) for (let i = 0; i < 2; i++) par[i] += (aim[i] - par[i]) * (1 - Math.exp(-dt * PARALLAX_EASE));
      if (r.frame(frozen ? at : clock(), par)) {
        frames++;
        want = false;
        if (!ready) {
          ready = true;
          onReady();
        }
      }
    }
    kick();
  }
  kick();
  return {
    /** The art grid changed: a still vista draws once more. */
    size(w, h) {
      r.size(w, h);
      want = true;
      kick();
    },
    /** Where the pointer aims, -1..1 each way; a still vista never eases toward it. */
    aim(x, y) {
      aim[0] = unit(x);
      aim[1] = unit(y);
    },
    /** Paused, no frame is asked for at all. */
    run(on) {
      running = !!on;
      kick();
    },
    dispose() {
      dead = true;
      r.dispose();
    },
    get ready() {
      return ready;
    },
    get frames() {
      return frames;
    },
    get still() {
      return still;
    },
  };
}
