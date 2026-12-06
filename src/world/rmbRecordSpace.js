// @ts-check
// WHERE A BLOCK'S RECORDS STAND, IN METRES: DFU's record law (RMBLayout: a misc record at
// (XPos, ZPos + RMBDimension) * GlobalScale, turned by -YRotation / RotationDivisor degrees) as conversions both ways,
// and a gate's frame - its origin and outward normal - for things laid out along a wall and out from it. Every system
// that places records by hand (the carriage stops, the walls' gates past the Bay, the capitals' gates, the Arena) reads
// and writes them through here, so the law is written once.

import { GLOBAL_SCALE } from './meshReader.js';
import { RMB_DIMENSION, ROTATION_DIVISOR } from '../formats/blocksFile.js';

/** Rotation units in a radian: RotationDivisor units a degree, 2048 a full turn. */
export const ROTATION_UNITS_PER_RADIAN = ROTATION_DIVISOR * (180 / Math.PI);

/**
 * A misc record's place in its block, in the block's own metres (x east, z north).
 * @param {{ XPos: number, ZPos: number }} record a record in DFU's world-data shape
 * @returns {[number, number]} [x, z]
 */
export const recordToBlockMetres = (record) => [
  record.XPos * GLOBAL_SCALE,
  (record.ZPos + RMB_DIMENSION) * GLOBAL_SCALE,
];

/**
 * The record coordinates that stand a misc record at (x, z) of its block's own metres.
 * @param {number} x @param {number} z
 * @returns {{ XPos: number, ZPos: number }}
 */
export const blockMetresToRecord = (x, z) => ({
  XPos: Math.round(x / GLOBAL_SCALE),
  ZPos: Math.round(z / GLOBAL_SCALE) - RMB_DIMENSION,
});

/**
 * A gate's frame: `at` its origin and `out` its unit outward normal, both [x, z] in one plane's metres. A point of the
 * frame is [along, out]: `along` the wall, positive to the right of a traveller walking out, and `out` from the gate,
 * positive away from the town.
 * @typedef {{ at: readonly number[], out: readonly number[] }} GateFrame
 */

/** The right of a traveller walking out of `frame`'s gate, as a unit [x, z]. @param {GateFrame} frame */
export const rightOfTraveller = (frame) => [frame.out[1], -frame.out[0]];

/**
 * A point of `frame` as [x, z] metres of the frame's own plane.
 * @param {GateFrame} frame @param {number} along @param {number} out
 * @returns {[number, number]}
 */
export function frameToPlane(frame, along, out) {
  const right = rightOfTraveller(frame);
  return [frame.at[0] + along * right[0] + out * frame.out[0], frame.at[1] + along * right[1] + out * frame.out[1]];
}

/**
 * The point (x, z) of the frame's plane as [along, out] in `frame`.
 * @param {GateFrame} frame @param {number} x @param {number} z
 * @returns {[number, number]}
 */
export function planeToFrame(frame, x, z) {
  const right = rightOfTraveller(frame);
  const dx = x - frame.at[0],
    dz = z - frame.at[1];
  return [dx * right[0] + dz * right[1], dx * frame.out[0] + dz * frame.out[1]];
}

/**
 * The YRotation that turns a model so its own front (+z) faces `direction` ([x, z] of the block's metres).
 * @param {readonly number[]} direction
 */
export const rotationFacing = (direction) =>
  Math.round(-Math.atan2(direction[0], direction[1]) * ROTATION_UNITS_PER_RADIAN);

/**
 * The rotation units to add to a record's YRotation when it moves from a gate facing `fromNormal` to one facing
 * `toNormal` (each a unit [x, z]), so it keeps its bearing to the gate.
 * @param {readonly number[]} fromNormal @param {readonly number[]} toNormal
 */
export const rotationBetweenNormals = (fromNormal, toNormal) =>
  Math.round(
    Math.atan2(
      fromNormal[0] * toNormal[1] - fromNormal[1] * toNormal[0],
      fromNormal[0] * toNormal[0] + fromNormal[1] * toNormal[1],
    ) * ROTATION_UNITS_PER_RADIAN,
  );

/** Rotation units in a full turn (BlocksFile.RotationDivisor's 2048). */
export const ROTATION_UNITS_PER_TURN = 2048;
/**
 * A sprite the game places with a heading of its own - a carriage stand's team, which faces the way it pulls - carries
 * the heading in its record's `Position`, past this base: the base plus the heading in rotation units, as a model's
 * YRotation. A classic record's Position is its offset in BLOCKS.BSA, far under the base, so it carries none.
 */
export const PLACED_HEADING_BASE = 0x7ff00000;
/** The `Position` a placed sprite carries for a heading of `rotationUnits` (YRotation's units, any whole number).
 *  @param {number} rotationUnits */
export const placedHeadingPosition = (rotationUnits) =>
  PLACED_HEADING_BASE +
  (((Math.round(rotationUnits) % ROTATION_UNITS_PER_TURN) + ROTATION_UNITS_PER_TURN) % ROTATION_UNITS_PER_TURN);
/** The heading a placed sprite's `Position` carries, in rotation units, or null where it carries none.
 *  @param {unknown} position */
export function placedHeadingUnits(position) {
  if (!Number.isInteger(position)) return null;
  const units = /** @type {number} */ (position) - PLACED_HEADING_BASE;
  return units >= 0 && units < ROTATION_UNITS_PER_TURN ? units : null;
}
/** A placed sprite's heading as a body's yaw, or null: radians in [0, 2π), 0 facing +z, turned the way DFU turns a
 *  record (by -YRotation), so a placed horse's yaw lies where a hashed one's does (world/standFlats.js).
 *  @param {unknown} position */
export function placedHeadingYaw(position) {
  const units = placedHeadingUnits(position);
  if (units == null) return null;
  const unitsClockwise = (ROTATION_UNITS_PER_TURN - units) % ROTATION_UNITS_PER_TURN;
  return (unitsClockwise * Math.PI) / (ROTATION_UNITS_PER_TURN / 2);
}
/** `position` turned by `turnUnits` where it carries a heading (a stand carried to another gate turns with its gate),
 *  any other Position as it was. @param {number} position @param {number} turnUnits */
export function turnPlacedHeading(position, turnUnits) {
  const units = placedHeadingUnits(position);
  return units == null ? position : placedHeadingPosition(units + turnUnits);
}
