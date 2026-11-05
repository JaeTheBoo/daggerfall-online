// @ts-check
// THE ROAD LINE'S LAW: its dials and its distance byte, the one home of both the terrain worker's line (roadLine.js) and
// the terrain programs' read of it (render/roadEdgeGlsl.js). It imports only the road's and the ground's records, so
// the renderer's path reaches nothing more through it.
import { GROUND_KIND } from '../terrain/groundEdge.js';
import { ROAD_PAVING } from './roadEdge.js';

/** The law's dials, in tiles (6.4 m). */
export const ROAD_LINE = Object.freeze({
  /** a tile's samples a side: the shapes rasterised, and the distance carried, every half tile */
  sub: 2,
  /** the smoothing of the line (a Gaussian's sigma): the paving's, two tiles wide or more, loses a tile's step and keeps a
   *  bend; a track's, a tile wide, is smoothed less, so its middle stays well inside it */
  sigma: Object.freeze({ paved: 0.7, dirt: 0.25 }),
  /** the most of a tile the smoothing may take from a strip's end tile (one with a single painted side): a lane, a way's
   *  or a street's end, rounded but never lost, where a one-wide end would otherwise draw as none of it */
  keep: 0.1,
  /** a byte's steps a tile: the distance carried 4 tiles either side of the line */
  scale: 32,
  /** within this many tiles of a line the road is drawn by it; past it the tiles' own blend stands */
  near: 2,
  /** the slack on the samples' lower bound (rlField): more than a straight edge's own gap to it, so the bound never
   *  ripples an edge, and less than a lane's middle stands inside it */
  bound: 0.15,
  /** the edge's half width */
  soft: 0.08,
  /** a grass blade stands where the road's share is no more than this */
  grass: 0.2,
  /** the least width a settlement's street is drawn, metres: a lane narrower than the samples' spacing would break up */
  least: 3.6,
  /** a settlement's street at least this wide is paved; a narrower one, a lane, is worn dirt (metres) */
  paved: 4,
  /** the edge's wander: value noise, each octave its lattice's cells a pixel's side and an amplitude (tiles) */
  wander: Object.freeze([Object.freeze({ cells: 32, amp: 0.07 }), Object.freeze({ cells: 128, amp: 0.03 }), Object.freeze({ cells: 512, amp: 0.02 })]),
  /** the wander's hash salt (each later octave's one more) */
  salt: 0x7a5,
  /** the dirt's wander, a share of the paving's: a track or a lane is narrow, and its middle must never break */
  dirtWander: 0.6,
  /** a thin strip's skeleton, its half width (tiles): a paved street's points (its tiles' middles) joined at the tile's
   *  own half, a track's (the corners its dirt was laid through) a little narrower, so a one-wide street or a diagonal
   *  track draws as one line where the smoothing alone would leave beads */
  skeleton: Object.freeze({ paved: 0.5, dirt: 0.4 }),
  /** the share of the snow a track's dirt sheds, trodden: the winter set's dirt is snow, so a track would be lost */
  trod: 0.55,
  /** a track's dirt is packed earth, its picture this much of its own: a desert's or the south's dirt is its sand's
   *  colour, and a track drawn in it would not show */
  packed: 0.8,
});
/** The record a road's paving draws, the track's dirt. */
export const LINE_PAVING = ROAD_PAVING, LINE_DIRT = GROUND_KIND.dirt;
/** A distance byte: 128 on the line's edge, 0 four tiles out (and a texture with no field: none near), 255 well inside. */
export const lineByte = (/** @type {number} */ tiles) => Math.max(0, Math.min(255, Math.round(128 - tiles * ROAD_LINE.scale)));
/** The byte under which no line is near. */
export const LINE_FAR = lineByte(ROAD_LINE.near);
