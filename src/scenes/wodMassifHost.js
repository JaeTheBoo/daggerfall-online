// @ts-check
// WOD-MASSIF: THE PIXEL BUILD'S MASSIFS. A World of Daggerfall Mountains pick's pieces are gathered as its objects are
// read - each as the mod laid it, its box asked of the roads and of a breach's clearing as a rock field's piece is - and
// each pick then stands as one massif (world/worldOfDaggerfall/wodMassifStand.js) through the build's own doors: its near
// model drawn with its far twin, its collision form solid, its box the pixel's, its rows the woods' and Mining's rock.
import { hugePiece, massifPieceMatrix } from '../world/worldOfDaggerfall/wodMassif.js';
import { floatPrint, isWodMassifPrefab, massifGround, standWodMassif } from '../world/worldOfDaggerfall/wodMassifStand.js';
import { transformedAabb } from '../render/frustum.js';
import { WOD_TERRAIN_HEIGHT_MAX } from '../world/worldOfDaggerfall/wodLocationLoader.js';
import { CAP_NONE, capLineOfPixel } from '../world/peaks/snowcap.js';
import { SEA_LEVEL_M } from '../systems/weather/airTemperature.js';
import { worldPixelKey } from '../world/worldWide/worldGrid.js';
import { groundIsSnowy, SEASON, winterSetSnowless } from '../world/climateSwaps.js';

export { isWodMassifPrefab };

/**
 * A Mountains pick's piece read for its massif, into `massifs` (pick -> pieces). Answers why it is left out - 'huge' (the
 * layout's lost object), 'road', 'gate' - or 'kept'.
 * @param {Map<number, any[]>} massifs @param {any} m - a placement's model (worldOfDaggerfall.js placements)
 * @param {{ positions: ArrayLike<number>, indices: ArrayLike<number> }} cpu
 * @param {(id: number, positions: ArrayLike<number>) => number[]} aabbOf
 * @param {(box: number[]) => boolean} nearRoad @param {(box: number[]) => boolean} nearGate
 */
export function gatherMassifPiece(massifs, m, cpu, aabbOf, nearRoad, nearGate) {
  const matrix = massifPieceMatrix(m.pos, m.rot, m.scale);
  if (hugePiece(matrix)) return 'huge';
  const box = transformedAabb(aabbOf(m.modelId, cpu.positions), matrix);
  if (nearRoad(box)) return 'road';
  if (nearGate(box)) return 'gate';
  let list = massifs.get(m.pick);
  if (!list) massifs.set(m.pick, (list = []));
  list.push({ positions: cpu.positions, indices: cpu.indices, matrix, key: `${m.modelId}.${m.objectID}` });
  return 'kept';
}

/**
 * Stand each gathered pick's massif.
 * @param {Map<number, any[]>} massifs
 * @param {{ px: number, py: number, stood: any[], averages: number[], samples: Float32Array, climate: any,
 *   climateAt: (x: number, y: number) => number, snowLane: boolean, epoch: string,
 *   kernelAt: (px: number, py: number) => (x: number, y: number) => number,
 *   getGpuMesh: (id: number) => Promise<any>, breathe: () => Promise<any> }} o
 * @param {{ remap: (gpu: any) => Promise<any>, draw: (gpu: any, box: number[], id: number) => void,
 *   solid: (s: { positions: Float32Array, indices: Uint32Array }) => void, grow: (box: number[]) => void,
 *   reach: (box: number[]) => void, rocks: (boxes: number[][]) => void }} doors
 */
export async function standWodMassifs(massifs, o, doors) {
  const snowArchive = groundIsSnowy(o.climate, SEASON.Winter) && !winterSetSnowless(o.climate.groundArchive + 1) ? o.climate.groundArchive + 1 : null;
  const snowLine = o.snowLane ? capLineOfPixel(o.px, o.py, o.climateAt) : CAP_NONE; // PEAKS1: the caps ride the snow lane
  const print = floatPrint(o.samples);
  for (const [pick, pieces] of massifs) {
    const site = o.stood[pick];
    const base = Math.fround(o.averages[pick] * WOD_TERRAIN_HEIGHT_MAX);
    const job = { pieces, ground: massifGround(o.samples, o.px, o.py, o.kernelAt), base, seed: worldPixelKey(o.px, o.py) * 31 + pick, snowLine, seaY: SEA_LEVEL_M, snowArchive };
    const groundKey = [print, o.epoch, base, snowArchive, snowLine, pieces.map((p) => p.key).join(',')].join('|');
    const wm = await standWodMassif({ key: `${o.px},${o.py}:${site?.locationID}:${site?.prefabName}`, groundKey, job, getGpuMesh: o.getGpuMesh, breathe: o.breathe });
    if (!wm) continue;
    await doors.remap(wm.gpu);
    doors.draw(wm.gpu, wm.massif.box, wm.id);
    doors.solid(wm.massif.collide);
    doors.grow(wm.massif.box);
    doors.reach(wm.massif.box);
    doors.rocks(wm.massif.rocks);
  }
}
