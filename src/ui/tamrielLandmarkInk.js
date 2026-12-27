// @ts-check
// The held map's names for the land past the Bay that is no city: the landmarks (world/tamriel/tamrielLandmarks.js), the
// carved lakes and the rivers (world/tamriel/tamrielWaters.js). They are lettered once the sheet is in to the Bay's own
// scale, in the seas' soft italic hand, and a hover on the land names the one under the pointer. Both read the waters'
// static tables, never the compiled law: its compile is the terrain worker's, and must never land on the map's open.
import { LANDMARKS, landmarkPoint, landmarkAt } from '../world/tamriel/tamrielLandmarks.js';
import { LAKES, CARVED_RIVERS } from '../world/tamriel/tamrielWaters.js';
import { pictureToBay, bayToPicture, inBay, tamrielFit } from '../world/tamriel/tamrielFrame.js';
import { PEN, NAME_FACE, HALO_PEN, toPaper } from './ink/inkMap.js';

/** A river answers a hover within this many paper pixels of its course. */
export const RIVER_HIT_PX = 6;
/** The names' size in paper pixels: the land's, and the waters' a little smaller. */
export const LANDMARK_FONT = Object.freeze({ land: 13, water: 12 });

/**
 * A course's middle by its length, map squares: where its name is lettered.
 * @param {ReadonlyArray<ReadonlyArray<number>>} pts
 * @returns {[number, number]}
 */
export function courseMiddle(pts) {
  let total = 0;
  for (let i = 1; i < pts.length; i++) total += Math.hypot(pts[i][0] - pts[i - 1][0], pts[i][1] - pts[i - 1][1]);
  let left = total / 2;
  for (let i = 1; i < pts.length; i++) {
    const step = Math.hypot(pts[i][0] - pts[i - 1][0], pts[i][1] - pts[i - 1][1]);
    if (step >= left && step > 0) {
      const t = left / step;
      return [pts[i - 1][0] + (pts[i][0] - pts[i - 1][0]) * t, pts[i - 1][1] + (pts[i][1] - pts[i - 1][1]) * t];
    }
    left -= step;
  }
  return [pts[pts.length - 1][0], pts[pts.length - 1][1]];
}

/**
 * The names the map letters past the Bay, in the sheet's (Bay) coordinates: each landmark at its point, each lake at its
 * centre, each named river at its course's middle.
 * @returns {Array<{ name: string, kind: string, x: number, y: number }>}
 */
export function landmarkNames() {
  const names = [];
  /** @param {string} name @param {string} kind @param {ReadonlyArray<number>} at map squares */
  const add = (name, kind, at) => {
    const [x, y] = pictureToBay(at[0], at[1]);
    if (!inBay(x, y)) names.push({ name, kind, x, y });
  };
  for (const landmark of LANDMARKS) add(landmark.name, landmark.kind, landmarkPoint(landmark));
  for (const lake of LAKES) add(lake.name, 'lake', lake.at);
  for (const river of CARVED_RIVERS) if (river.name) add(river.name, 'river', courseMiddle(river.pts));
  return names;
}

/**
 * The names onto the sheet: a peak with a caret under its name, every name on a halo of the parchment.
 * @param {CanvasRenderingContext2D} ctx @param {{ ox: number, oy: number, scale: number }} view
 * @param {ReturnType<typeof landmarkNames>} names @param {(x: number, y: number, pad?: number) => boolean} visible
 */
export function paintLandmarkNames(ctx, view, names, visible) {
  ctx.save();
  ctx.textAlign = 'center';
  ctx.textBaseline = 'middle';
  for (const item of names) {
    if (!visible(item.x, item.y, 40)) continue;
    const [x, y] = toPaper(view, item.x, item.y);
    const water = item.kind === 'lake' || item.kind === 'river';
    const peak = item.kind === 'peak';
    if (peak) {
      ctx.strokeStyle = PEN.relief;
      ctx.lineWidth = 1.2;
      ctx.beginPath();
      ctx.moveTo(x - 5, y + 3);
      ctx.lineTo(x, y - 4);
      ctx.lineTo(x + 5, y + 3);
      ctx.stroke();
    }
    const at = peak ? y + 12 : y;
    ctx.font = `italic 300 ${water ? LANDMARK_FONT.water : LANDMARK_FONT.land}px ${NAME_FACE}`;
    ctx.strokeStyle = PEN.halo;
    ctx.lineWidth = 2 * HALO_PEN;
    ctx.strokeText(item.name, x, at);
    ctx.fillStyle = PEN.soft;
    ctx.fillText(item.name, x, at);
  }
  ctx.restore();
}

/** A map-square point's distance to a course, map squares. */
function courseDistance(pts, u, v) {
  let best = Infinity;
  for (let i = 1; i < pts.length; i++) {
    const [ax, ay] = pts[i - 1],
      [bx, by] = pts[i];
    const dx = bx - ax,
      dy = by - ay,
      length = dx * dx + dy * dy || 1;
    const t = Math.max(0, Math.min(1, ((u - ax) * dx + (v - ay) * dy) / length));
    best = Math.min(best, Math.hypot(u - ax - t * dx, v - ay - t * dy));
  }
  return best;
}

/**
 * The name a hover on the land past the Bay answers, or null: a lake the point is in, else a river within
 * RIVER_HIT_PX, else a landmark within its reach.
 * @param {number} mx @param {number} my sheet coordinates @param {number} scale the view's paper pixels a Bay pixel
 */
export function landmarkNameAt(mx, my, scale) {
  const fit = tamrielFit();
  if (!fit) return null;
  const [u, v] = bayToPicture(mx, my);
  for (const { at, r, axis, name } of LAKES) {
    const du = u - at[0],
      dv = v - at[1];
    const along = (du * axis[0] + dv * axis[1]) / r[0],
      across = (dv * axis[0] - du * axis[1]) / r[1];
    if (along * along + across * across <= 1) return name;
  }
  const reach = RIVER_HIT_PX / (scale * fit.ppu);
  let river = null,
    nearest = reach;
  for (const course of CARVED_RIVERS) {
    if (!course.name) continue;
    const distance = courseDistance(course.pts, u, v);
    if (distance <= nearest) {
      nearest = distance;
      river = course.name;
    }
  }
  return river ?? landmarkAt(u, v)?.name ?? null;
}
