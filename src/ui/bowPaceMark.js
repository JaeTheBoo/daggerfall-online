// @ts-check
// The bow's pace at the crosshair: after a bow's own shot, a ring fills clockwise from the top until the next shot
// would land its full damage (BOW-FAST, combat/bowBloom.js), with one pip under it for each 20% that shot would lose.
// It shows only while a shot would lose damage. The bow's first shot starts it (bowBloomRing.js bowShotAim), so no
// host wires it.
import { BOW_FAST, bowFastPace } from '../combat/bowBloom.js';

/** The ring's radius as a share of the view's height: the crosshair's arm is at most a fiftieth of it (hud.js scale). */
export const PACE_MARK_RADIUS_SHARE = 0.03;
/** The smallest radius in CSS pixels, so the ring stays clear of the crosshair on a small view. */
export const PACE_MARK_RADIUS_LEAST = 12;
/** The ring's line width in CSS pixels, as thin as the accuracy ring's. */
export const PACE_MARK_LINE = 2;
/** The pips' diameter, the gap between two and their distance under the ring, CSS pixels. */
export const PACE_PIP = Object.freeze({ size: 4, gap: 3, below: 5 });
/** The ring's colours: the crosshair's cream, its unfilled track fainter, and the pips a warning red. */
export const PACE_MARK_COLOURS = Object.freeze({
  filled: 'rgba(240, 230, 210, 0.85)',
  track: 'rgba(240, 230, 210, 0.25)',
  pip: 'rgba(225, 95, 70, 0.95)',
});

/**
 * The mark's parts: its square, its track and filled ring, and its pips, each with `setAttribute` and a `style`.
 * @typedef {{ setAttribute: (name: string, value: string) => void, style: Record<string, any> }} MarkPart
 * @typedef {{ root: MarkPart, track: MarkPart, arc: MarkPart, pips: MarkPart[] }} MarkParts
 */

const SVG_NAMESPACE = 'http://www.w3.org/2000/svg';

/**
 * What the mark shows for `pace` (bowBloom.js bowFastPace) on a view `height` CSS pixels tall: nothing for a whole
 * shot, else the ring's radius, the share of it filled and the number of pips.
 * @param {{ stacks: number, filled: number }} pace @param {number} height
 * @returns {{ shown: boolean, radius: number, filled: number, pips: number }}
 */
export function paceMarkLayout(pace, height) {
  if (!(pace.stacks > 0) || !(pace.filled < 1)) return { shown: false, radius: 0, filled: 1, pips: 0 };
  const radius = Math.max(PACE_MARK_RADIUS_LEAST, Math.round(height * PACE_MARK_RADIUS_SHARE));
  const pips = Math.min(BOW_FAST.most, Math.trunc(pace.stacks));
  return { shown: true, radius, filled: Math.max(0, pace.filled), pips };
}

/** The side of the mark's square in CSS pixels for a ring of `radius`: room for the ring and the pips under it. */
export const paceMarkSide = (radius) => 2 * (radius + PACE_PIP.below + PACE_PIP.size + PACE_MARK_LINE);

/**
 * Draws `layout` (paceMarkLayout) into `parts`: hidden when not shown, else the ring centred in its square with
 * `filled` of its length drawn from the top, and the first `pips` pips shown in a row under it.
 * @param {MarkParts} parts @param {{ shown: boolean, radius: number, filled: number, pips: number }} layout
 */
export function paintBowPaceMark(parts, layout) {
  parts.root.style.display = layout.shown ? 'block' : 'none';
  if (!layout.shown) return;
  const side = paceMarkSide(layout.radius);
  const centre = side / 2;
  const length = 2 * Math.PI * layout.radius;
  for (const attribute of ['width', 'height']) parts.root.setAttribute(attribute, String(side));
  parts.root.setAttribute('viewBox', `0 0 ${side} ${side}`);
  for (const ring of [parts.track, parts.arc]) {
    ring.setAttribute('cx', String(centre));
    ring.setAttribute('cy', String(centre));
    ring.setAttribute('r', String(layout.radius));
  }
  parts.arc.setAttribute('stroke-dasharray', `${(layout.filled * length).toFixed(2)} ${length.toFixed(2)}`);
  parts.arc.setAttribute('transform', `rotate(-90 ${centre} ${centre})`);
  const rowWidth = layout.pips * PACE_PIP.size + (layout.pips - 1) * PACE_PIP.gap;
  const pipY = centre + layout.radius + PACE_PIP.below + PACE_PIP.size / 2;
  parts.pips.forEach((pip, index) => {
    pip.style.display = index < layout.pips ? 'inline' : 'none';
    pip.setAttribute('cx', String(centre - rowWidth / 2 + PACE_PIP.size / 2 + index * (PACE_PIP.size + PACE_PIP.gap)));
    pip.setAttribute('cy', String(pipY));
  });
}

let started = false;

/** An SVG element of `tag` with `attributes`. */
function svgPart(/** @type {string} */ tag, /** @type {Record<string, string>} */ attributes) {
  const part = document.createElementNS(SVG_NAMESPACE, tag);
  for (const [name, value] of Object.entries(attributes)) part.setAttribute(name, value);
  return part;
}

/** Puts the mark on the page once and repaints it every frame from the bow's pace. Does nothing without a window. */
export function startBowPaceMark() {
  if (
    started ||
    typeof window === 'undefined' ||
    typeof document === 'undefined' ||
    !document.body ||
    typeof requestAnimationFrame === 'undefined'
  )
    return;
  started = true;
  const root = svgPart('svg', { 'aria-hidden': 'true' });
  Object.assign(root.style, {
    position: 'fixed',
    left: '50%',
    top: '50%',
    transform: 'translate(-50%, -50%)',
    pointerEvents: 'none',
    zIndex: '30',
    display: 'none',
    filter: 'drop-shadow(0 0 1px rgba(0, 0, 0, 0.8))',
  });
  const ringLook = { fill: 'none', 'stroke-width': String(PACE_MARK_LINE) };
  const track = svgPart('circle', { ...ringLook, stroke: PACE_MARK_COLOURS.track });
  const arc = svgPart('circle', { ...ringLook, stroke: PACE_MARK_COLOURS.filled, 'stroke-linecap': 'round' });
  const pips = Array.from({ length: BOW_FAST.most }, () =>
    svgPart('circle', { r: String(PACE_PIP.size / 2), fill: PACE_MARK_COLOURS.pip }),
  );
  root.append(track, arc, ...pips);
  document.body.appendChild(root);
  const parts = /** @type {MarkParts} */ (/** @type {unknown} */ ({ root, track, arc, pips }));
  const frame = () => {
    paintBowPaceMark(parts, paceMarkLayout(bowFastPace(), window.innerHeight));
    requestAnimationFrame(frame);
  };
  requestAnimationFrame(frame);
}
