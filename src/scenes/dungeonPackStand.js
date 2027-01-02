// @ts-check
// How a dungeon pack's objects stand in the page's dungeon where Daggerfall's own have no such thing: a model that goes
// through an animation, and a flat of its own size. dungeonContext.js asks here as it stands each block.
import { isClimateFreeModel, NO_CLIMATE_REMAP } from '../world/customModels.js';

/**
 * Stands a pack's animated model and says so; false for any other. Its walls and its look move together, and the map
 * draws it where it was made.
 * @param {any} actions the dungeon's ActionSystem @param {number} ns its block's place @param {any} p the placement
 * @param {any} matrix @param {any} aabb @param {any} cpu @param {any} gpu
 * @param {any[]} dynamicDraws @param {any[]} automapEntries @param {(key: string, aabb: any, hasAction: boolean, cpu: any, matrix: any) => any} amapRow
 */
export function standPackAnimated(actions, ns, p, matrix, aabb, cpu, gpu, dynamicDraws, automapEntries, amapRow) {
  if (!p.pack?.animation) return false;
  const object = actions.addAnimated(ns, p.position, cpu, matrix, { animation: p.pack.animation, action: p.action, solid: !p.pack.passable });
  object.aabb = aabb;
  dynamicDraws.push(isClimateFreeModel(p.modelIdNum) ? { gpu, object, texRemap: NO_CLIMATE_REMAP } : { gpu, object });
  automapEntries.push(amapRow(object.key, aabb, true, cpu, matrix));
  return true;
}

/**
 * The batch a flat is drawn in: its picture's, and its own size's where a pack gave it one.
 * @param {{ archive: number, record: number, pack?: import('../world/dungeonPacks/packFormat.js').PackExtras }} flat
 */
export const packFlatKey = ({ archive, record, pack }) =>
  `${archive}_${record}${pack?.scale ? `_${pack.scale[0]}_${pack.scale[1]}` : ''}`;

/** A flat's size with its key's two last numbers on it. @param {{ w: number, h: number }} size @param {number} [wide] @param {number} [tall] */
export const packFlatSize = (size, wide = 1, tall = 1) => (wide === 1 && tall === 1 ? size : { ...size, w: size.w * wide, h: size.h * tall });
