// @ts-check
// The lanes the bestiary build rolls, and the places the page offers. A lane is every enemy's bodies at one Luck,
// level, Renown and place (simulateLane.mjs LaneSpec); a place is the lane a staff member picks by where the body fell.
import { LUCK_STEPS } from './gameRules.mjs';

/** The player levels a class foe's grid is measured at: its level is the player's, and it is a boss from 18. */
export const GRID_LEVELS = Object.freeze([1, 5, 10, 14, 16, 18, 20, 25, 30, 35, 40, 45]);
/** The room levels an online dungeon is measured at. */
export const SERVER_LEVELS = Object.freeze([1, 5, 10, 15, 20, 25, 30, 35, 40, 45]);
/** One Renown inside each Renown stage, Faint to Ascendant. */
export const RENOWN_SAMPLES = Object.freeze([5, 15, 25, 35, 45]);
/** The single-player dungeons by their metal quality (unleveledLoot.js dungeonQuality), the best first. */
export const DUNGEON_PLACES = Object.freeze([
  [16, 'Coven, Volcanic Caves'],
  [14, "Desecrated Temple, Dragon's Den"],
  [8, 'Vampire Haunt, Barbarian Stronghold'],
  [0, 'Crypt'],
  [1, 'Orc Stronghold'],
  [9, 'Laboratory, Harpy Nest'],
  [13, 'Giant Stronghold'],
  [5, 'Mine, cave, nest, Cemetery'],
]);

/** The places the page offers, each the lane it reads: `page` and `variant` are rolled by the player's own game,
 *  `dungeon` too, `server` by the game server. */
export const PLACES = Object.freeze([
  { id: 'outdoors', lane: 'luck50', label: 'Outdoors and towns', kind: 'page' },
  { id: 'wildOuter', lane: 'wildOuter', label: 'Wild zone, outer ring', kind: 'variant' },
  { id: 'wildHeart', lane: 'wildHeart', label: 'Wild zone, heart', kind: 'variant' },
  ...DUNGEON_PLACES.map(([type, label]) => ({ id: `dungeon${type}`, lane: `dungeon${type}`, label: `Dungeon: ${label}`, kind: 'dungeon' })),
  { id: 'elite', lane: 'elite', label: 'Elite Dungeon', kind: 'elite' },
  ...SERVER_LEVELS.map((level) => ({ id: `server${level}`, lane: `server${level}`, label: `Online dungeon, level ${level}`, kind: 'server' })),
]);

/**
 * Every lane, with each one's bodies an enemy at `scale` (1 for the published numbers; a quick check runs less).
 * @param {number} [scale] @returns {import('./simulateLane.mjs').LaneSpec[]}
 */
export function bestiaryLanes(scale = 1) {
  const bodies = (count) => Math.max(40, Math.round(count * scale));
  /** @type {import('./simulateLane.mjs').LaneSpec[]} */
  const lanes = [];
  const outdoors = { place: /** @type {const} */ ('outdoor'), luck: 50, level: 15, renown: null };
  for (const luck of LUCK_STEPS) lanes.push({ ...outdoors, id: `luck${luck}`, luck, bodies: bodies(luck === 50 ? 20000 : 8000) });
  lanes.push({ ...outdoors, id: 'elite', place: 'elite', bodies: bodies(6000) });
  lanes.push({ ...outdoors, id: 'wildOuter', place: 'wild', ring: 1, bodies: bodies(6000) });
  lanes.push({ ...outdoors, id: 'wildHeart', place: 'wild', ring: 4, bodies: bodies(6000) });
  for (const [type] of DUNGEON_PLACES) lanes.push({ ...outdoors, id: `dungeon${type}`, place: 'dungeon', dungeonType: Number(type), bodies: bodies(4000) });
  for (const level of SERVER_LEVELS) lanes.push({ ...outdoors, id: `server${level}`, place: 'server', level, bodies: bodies(4000) });
  for (const renown of RENOWN_SAMPLES) lanes.push({ ...outdoors, id: `renown${renown}`, renown, bodies: bodies(20000) });
  for (const renown of RENOWN_SAMPLES) {
    for (const level of GRID_LEVELS) {
      lanes.push({ ...outdoors, id: `renownGrid${renown}_${level}`, level, gateOpen: true, renown, enemies: 'class', bodies: bodies(3000) });
    }
  }
  for (const level of GRID_LEVELS) {
    for (const luck of LUCK_STEPS) {
      lanes.push({ ...outdoors, id: `levelGrid${level}_${luck}`, level, luck, gateOpen: true, enemies: 'class', bodies: bodies(3000) });
    }
  }
  return lanes;
}
