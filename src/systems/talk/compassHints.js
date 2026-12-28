// @ts-check
// The compass words TalkManager answers a direction with. A leaf: the towns' building names reach it from the map's
// workers, which have no use for the talk window's faction, crime and save systems.
import { localizedStrings } from '../textManager.js';

/** The eight compass words (Internal_Strings_en 383-390) and the never-mind (425): directionHintString's answers. */
export const DIRECTION_HINTS = localizedStrings({
  east: 'east',
  northeast: 'northeast',
  north: 'north',
  northwest: 'northwest',
  west: 'west',
  southwest: 'southwest',
  south: 'south',
  southeast: 'southeast',
  resolvingError: '...never mind...',
  thisPlace: 'this place',
});

/**
 * DirectionVector2DirectionHintString (TalkManager.cs:1163-1187), verbatim: eight 45-degree bands off east, measured
 * counter-clockwise. Acos answers 0 to 180, so the lower half-plane is recovered as C# does it, not with atan2. Two of
 * its edges are kept: a zero vector is 0/0, so "exactly where you are" falls to the never-mind, and the bands are half
 * open upwards, with east taking both ends.
 * @param {number} x target.x - player.x
 * @param {number} y target.y - player.y, already inverted by the caller where C# inverts it
 */
export function directionHintString(x, y) {
  const magnitude = Math.sqrt(x * x + y * y);
  // Vector2.Dot(v, Vector2.right) is v.x
  let angle = (Math.acos(x / magnitude) / Math.PI) * 180.0;
  if (y < 0) angle = 180.0 + (180.0 - angle);
  if ((angle >= 0.0 && angle < 22.5) || (angle >= 337.5 && angle <= 360.0)) return DIRECTION_HINTS.east;
  if (angle >= 22.5 && angle < 67.5) return DIRECTION_HINTS.northeast;
  if (angle >= 67.5 && angle < 112.5) return DIRECTION_HINTS.north;
  if (angle >= 112.5 && angle < 157.5) return DIRECTION_HINTS.northwest;
  if (angle >= 157.5 && angle < 202.5) return DIRECTION_HINTS.west;
  if (angle >= 202.5 && angle < 247.5) return DIRECTION_HINTS.southwest;
  if (angle >= 247.5 && angle < 292.5) return DIRECTION_HINTS.south;
  if (angle >= 292.5 && angle < 337.5) return DIRECTION_HINTS.southeast;
  return DIRECTION_HINTS.resolvingError;
}
