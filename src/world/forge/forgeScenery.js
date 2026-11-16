// @ts-check
// THE FORGE'S SCENERY AND TRAPS, by its dungeon's type. Scenery: a few of Daggerfall's own dungeon flats - skulls, bones,
// gravestones, statues, torture frames, cave rock - stood on a room's floor against its wall, never a light, a person,
// a container or a thing to take. Each record is one Daggerfall's dungeons stand on their floors, no wider than a cell,
// with its lift: half its classic height (m, to the cm), as an RDB flat's position is its centre. A trap: a pressure
// plate of the Forge's own in a passage, an effect Daggerfall's action system runs when it is walked on.
import { DUNGEON_TYPES } from '../../formats/mapsFile.js';
import { ACTION_FLAGS } from '../rdbLayout.js';
import { meshBuilder } from './forgeMesh.js';
import { box } from './forgeRiddle.js';

/** The scenery sets: [archive, record, lift]. */
const SETS = Object.freeze({
  tomb: [
    [206, 8, 0.4],
    [206, 1, 0.19],
    [206, 6, 0.21],
    [206, 29, 0.4],
    [206, 19, 0.93],
    [206, 20, 0.71],
    [206, 21, 0.71],
    [100, 17, 0.4],
  ],
  hold: [
    [206, 8, 0.4],
    [206, 17, 1.09],
    [206, 32, 0.43],
    [206, 33, 0.13],
    [206, 14, 0.5],
    [211, 35, 0.51],
    [100, 9, 0.43],
  ],
  keep: [
    [211, 35, 0.51],
    [211, 18, 0.4],
    [211, 16, 0.31],
    [211, 14, 1.45],
    [206, 8, 0.4],
    [206, 33, 0.13],
    [206, 35, 0.48],
  ],
  cells: [
    [211, 18, 0.4],
    [211, 19, 0.4],
    [211, 26, 1.23],
    [211, 28, 1.54],
    [206, 10, 1.25],
    [206, 8, 0.4],
    [206, 34, 0.1],
  ],
  shrine: [
    [202, 3, 1.98],
    [202, 4, 1.26],
    [202, 5, 0.5],
    [206, 19, 0.93],
    [206, 16, 1.8],
    [206, 8, 0.4],
    [206, 33, 0.13],
  ],
  coven: [
    [211, 12, 0.78],
    [211, 13, 1.39],
    [211, 14, 1.45],
    [202, 5, 0.5],
    [202, 6, 0.5],
    [206, 17, 1.09],
    [206, 5, 0.34],
  ],
  haunt: [
    [206, 20, 0.71],
    [206, 21, 0.71],
    [202, 4, 1.26],
    [206, 16, 1.8],
    [206, 33, 0.13],
    [206, 34, 0.1],
    [206, 8, 0.4],
  ],
  study: [
    [211, 35, 0.51],
    [211, 12, 0.78],
    [211, 14, 1.45],
    [206, 10, 1.25],
    [202, 6, 0.5],
    [206, 29, 0.4],
    [206, 8, 0.4],
  ],
  mine: [
    [211, 35, 0.51],
    [211, 23, 0.28],
    [211, 16, 0.31],
    [300, 11, 0.48],
    [300, 13, 0.4],
    [300, 8, 0.31],
    [206, 8, 0.4],
  ],
  cave: [
    [300, 6, 0.56],
    [300, 7, 0.63],
    [300, 9, 0.6],
    [300, 10, 0.85],
    [300, 11, 0.48],
    [300, 13, 0.4],
    [206, 8, 0.4],
    [206, 29, 0.4],
  ],
  lair: [
    [300, 7, 0.63],
    [300, 11, 0.48],
    [300, 14, 0.28],
    [206, 8, 0.4],
    [206, 29, 0.4],
    [206, 32, 0.43],
    [206, 35, 0.48],
    [206, 14, 0.5],
  ],
});

/** What a trap does: its action flag and the range of its bite (the action's axis byte: a hurt's damage a level, a
 *  poison's pick of the eight, a drain's magicka). */
const BITES = Object.freeze({
  hurt: { flag: ACTION_FLAGS.Hurt22, bite: [1, 1] },
  poison: { flag: ACTION_FLAGS.Poison, bite: [0, 7] },
  drain: { flag: ACTION_FLAGS.DrainMagicka, bite: [4, 12] },
});

const TYPE = DUNGEON_TYPES;
/** Each type's scenery set, its trap, and the chance each of a block's tries at a trap lays one.
 *  @type {Map<number, [keyof typeof SETS, keyof typeof BITES, number]>} */
const BY_TYPE = new Map([
  [TYPE.Crypt, ['tomb', 'hurt', 0.4]],
  [TYPE.Cemetery, ['tomb', 'hurt', 0.3]],
  [TYPE.OrcStronghold, ['hold', 'hurt', 0.3]],
  [TYPE.GiantStronghold, ['hold', 'hurt', 0.3]],
  [TYPE.BarbarianStronghold, ['hold', 'hurt', 0.3]],
  [TYPE.HumanStronghold, ['keep', 'hurt', 0.3]],
  [TYPE.RuinedCastle, ['keep', 'hurt', 0.35]],
  [TYPE.Prison, ['cells', 'hurt', 0.45]],
  [TYPE.DesecratedTemple, ['shrine', 'drain', 0.4]],
  [TYPE.Coven, ['coven', 'drain', 0.4]],
  [TYPE.VampireHaunt, ['haunt', 'drain', 0.35]],
  [TYPE.Laboratory, ['study', 'drain', 0.4]],
  [TYPE.Mine, ['mine', 'hurt', 0.3]],
  [TYPE.NaturalCave, ['cave', 'hurt', 0.3]],
  [TYPE.VolcanicCaves, ['cave', 'hurt', 0.35]],
  [TYPE.HarpyNest, ['lair', 'hurt', 0.3]],
  [TYPE.DragonsDen, ['lair', 'hurt', 0.35]],
  [TYPE.SpiderNest, ['lair', 'poison', 0.4]],
  [TYPE.ScorpionNest, ['lair', 'poison', 0.4]],
]);

/** A type's scenery set (a type the table does not know: a keep's). @param {number | null | undefined} type */
export function forgeSceneryOf(type) {
  const [set] = BY_TYPE.get(type ?? -1) ?? ['keep'];
  return SETS[set];
}

/** A type's trap: `{ flag, bite: [lo, hi], share }`. @param {number | null | undefined} type */
export function forgeTrapOf(type) {
  const [, bite, share] = BY_TYPE.get(type ?? -1) ?? ['keep', 'hurt', 0.3];
  return { ...BITES[bite], share };
}

/** Every record any set stands, once (for the tests). */
export const FORGE_SCENERY = Object.freeze([...new Map(Object.values(SETS).flat().map((e) => [e.join(), e])).values()]);

/** The pressure plate: a square of iron 5 cm over the floor, its middle at the origin. */
export const PLATE = Object.freeze({ w: 1.4, h: 0.05, iron: Object.freeze([0, 90]) });

/** The plate's model. */
export function trapPlateModel() {
  const mesh = meshBuilder();
  const half = PLATE.w / 2;
  box(mesh, PLATE.iron, [-half, half], [0, PLATE.h], [-half, half]);
  return mesh.model();
}
