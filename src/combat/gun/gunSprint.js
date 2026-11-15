// @ts-check
// A gun carried at a run: while the body runs on the ground and the gun stands idle, the rig draws the gun's sprint
// (tools/sprite-forge/specs/THUNDERLOCK.json and PISTOLET.json, record 1) - the Thunderlock carried low across the chest,
// its muzzle down, the Pistolet held up - a frame a sixth of the stride, on the head bob's clock as the running hands are
// (twoHands/handsLaw.js runPhaseOfBob). Into and out of it the gun dips below the view and comes up in its new hold, so
// no picture swaps in sight.

import { forgeGunStrip } from './gunForge.js';
import { stripCellRect, cropImage, hardenAlpha } from './pistolStrip.js';
import { decodePng } from '../../systems/textureReplacement.js';
import { toScreenOrder } from '../../formats/color32Order.js';
import { APP_ROOT } from '../../systems/appRoot.js';

/** Each gun's sprint strip: six frames a stride, each the forge's canvas on the 320 x 200 screen (its spec's record 1),
 *  the Thunderlock's the screen's width, the Pistolet's its right side. Shipped beside the firing strips. */
export const SPRINT_STRIPS = Object.freeze({
  thunderlock: Object.freeze({ frames: 6, cellW: 320, cellH: 170, file: 'thunderlock-sprint.png' }),
  pistolet: Object.freeze({ frames: 6, cellW: 200, cellH: 170, file: 'pistol-sprint.png' }),
});
/** How deep the carry sits under the view's foot, design pixels: the stride's dip never shows the cut. */
export const SPRINT_RAISE = -4;

/** How fast the carry comes up and goes down, a whole change a second times this. */
export const SPRINT_EASE = 5;
/** How far the gun dips at the swap, in design pixels of the 200-high view. */
export const SPRINT_DIP = 70;

/**
 * The art a sprint draws: the gun's own `art` with its sprint's frames, boxes and pose in their place, so every rect and
 * mirror the rig lays a gun by lays the carry. Null when the art has no sprint.
 * @param {any} art
 */
export function sprintArt(art) {
  const sprint = art?.sprint;
  if (!sprint) return null;
  return {
    ...art,
    records: [sprint.record, sprint.record],
    anchor: sprint.anchor,
    unionBox: sprint.unionBox,
    native: sprint.native,
    pose: sprint.pose,
    muzzle: null,
  };
}

/** The stride's frame at `phase` (radians, a whole stride 2 pi) of `n`. @param {number} phase @param {number} n */
export const sprintFrameAt = (phase, n) => {
  const turn = (Number.isFinite(phase) ? phase : 0) / (2 * Math.PI);
  return Math.min(n - 1, Math.floor((((turn % 1) + 1) % 1) * n));
};

/** The sprint's clock: its weight (0 the gun's own hold, 1 the carry) and the stride's phase. */
export function createGunSprint() {
  const clock = { w: 0, phase: 0 };
  return {
    /**
     * One frame: the carry comes up while `running` on the `grounded` body with the gun `idle`, and goes down else.
     * @param {number} dt @param {{ running?: boolean, grounded?: boolean, idle?: boolean, phase?: number | null }} body
     */
    step(dt, { running = false, grounded = true, idle = true, phase = null } = {}) {
      const want = running && grounded && idle;
      const change = Math.max(0, Math.min(0.1, dt || 0)) * SPRINT_EASE;
      clock.w = Math.max(0, Math.min(1, clock.w + (want ? change : -change)));
      if (Number.isFinite(phase)) clock.phase = /** @type {number} */ (phase);
    },
    get weight() {
      return clock.w;
    },
    /**
     * What to draw this frame: the carry's art and frame once it is past halfway up, else null (the gun's own); and
     * how far to dip it, design pixels - the most at the swap, none at either end.
     * @param {any} art
     */
    shot(art) {
      const carry = clock.w >= 0.5 ? sprintArt(art) : null;
      const dip = art?.sprint ? SPRINT_DIP * (1 - Math.abs(2 * clock.w - 1)) : 0;
      return { carry, frame: carry ? sprintFrameAt(clock.phase, carry.records[0].frames.length) : 0, dip };
    },
    reset() {
      clock.w = 0;
      clock.phase = 0;
    },
  };
}

/** A gun's sprint: the forge's layers (record 1) in the gauntlets worn, or the shipped strip, cut at half alpha and
 *  uploaded, its canvas the anchor, flush in the corner; null when neither is in. `tint` an enchanted look per frame.
 * @param {any} renderer @param {'thunderlock' | 'pistolet'} kind
 * @param {{ gilded?: boolean, tint?: ((img: any) => any) | null, key?: string, hand?: string | null,
 *   handDye?: number | null, palette?: any, ask?: any, fetch?: ((file: string) => Promise<Uint8Array>) | null,
 *   decode?: (bytes: Uint8Array) => Promise<any> }} [opts] */
export async function loadGunSprint(
  renderer,
  kind,
  {
    gilded = false,
    tint = null,
    key = '',
    hand = null,
    handDye = null,
    palette = null,
    ask = undefined,
    fetch: fetchStrip = null,
    decode = decodePng,
  } = {},
) {
  const spec = SPRINT_STRIPS[kind];
  const forged = await forgeGunStrip(kind, spec, { gilded, hand, handDye, palette, ask, record: 1 });
  let strip = forged;
  if (!strip) {
    const file = `art/${spec.file}`;
    try {
      const bytes = fetchStrip
        ? await fetchStrip(file)
        : await (async () => {
            const response = await fetch(
              new URL(file, APP_ROOT ?? globalThis.document?.baseURI ?? 'http://localhost/').href,
            );
            if (!response.ok) throw new Error(`${file}: ${response.status}`);
            return new Uint8Array(await response.arrayBuffer());
          })();
      strip = await decode(bytes);
    } catch {
      return null; // no sprint drawn yet: the gun keeps its own hold at a run
    }
  }
  return sprintOfStrip(renderer, strip, spec, `${kind}:sprint${key}`, tint);
}

/** A sprint strip cut into its frames and uploaded under `key`, its canvas the anchor, flush in the corner at its own
 *  size; null when the strip is not the spec's size. Any carried thing's: a gun's, the crossbow's (crossbowSprint.js).
 * @param {any} renderer @param {any} strip @param {{ frames: number, cellW: number, cellH: number }} spec
 * @param {string} key @param {((img: any) => any) | null} [tint] */
export function sprintOfStrip(renderer, strip, spec, key, tint = null) {
  if (!strip?.data || strip.width !== spec.frames * spec.cellW || strip.height !== spec.cellH) return null;
  const frames = Array.from({ length: spec.frames }, (_, i) => {
    const cell = cropImage(strip, stripCellRect(i, /** @type {any} */ (spec)));
    hardenAlpha(cell, 128);
    return renderer.uploadTexture('img', `${key}:${i}`, toScreenOrder(tint ? tint(cell) : cell));
  });
  const canvas = { x: 0, y: 0, w: spec.cellW, h: spec.cellH };
  return {
    record: { width: spec.cellW, height: spec.cellH, frames },
    anchor: canvas,
    unionBox: { ...canvas },
    native: { w: spec.cellW, h: spec.cellH },
    pose: { widthPct: spec.cellW / 320, raise: SPRINT_RAISE, offset: 0, designScale: true },
  };
}
