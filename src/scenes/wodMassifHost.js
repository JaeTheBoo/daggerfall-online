// @ts-check
// THE PIXEL BUILD'S MASSIFS. A World of Daggerfall Mountains pick's pieces are gathered as its objects are
// read - each as the mod laid it, its box asked of the roads and of a breach's clearing as a rock field's piece is - and
// each pick then stands as one massif (world/worldOfDaggerfall/wodMassifStand.js) through the build's own doors: its near
// model drawn with its far twin, its collision form solid, its box the pixel's, its rows the woods' and Mining's rock.
import { hugePiece, massifPieceMatrix } from '../world/worldOfDaggerfall/wodMassif.js';
import {
  floatPrint,
  isWodMassifPrefab,
  massifGround,
  standWodMassif,
} from '../world/worldOfDaggerfall/wodMassifStand.js';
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
 * @param {Map<number, any[]>} massifs @param {any} placed - a placement's model (worldOfDaggerfall.js placements)
 * @param {{ positions: ArrayLike<number>, indices: ArrayLike<number> }} cpu
 * @param {(id: number, positions: ArrayLike<number>) => number[]} aabbOf
 * @param {(box: number[]) => boolean} nearRoad @param {(box: number[]) => boolean} nearGate
 */
export function gatherMassifPiece(massifs, placed, cpu, aabbOf, nearRoad, nearGate) {
  const matrix = massifPieceMatrix(placed.pos, placed.rot, placed.scale);
  if (hugePiece(matrix)) return 'huge';
  const box = transformedAabb(aabbOf(placed.modelId, cpu.positions), matrix);
  if (nearRoad(box)) return 'road';
  if (nearGate(box)) return 'gate';
  let list = massifs.get(placed.pick);
  if (!list) massifs.set(placed.pick, (list = []));
  list.push({ positions: cpu.positions, indices: cpu.indices, matrix, key: `${placed.modelId}.${placed.objectID}` });
  return 'kept';
}

/**
 * Stand each gathered pick's massif: `opts` the pixel's build (its place, its picks and their levels, its samples and
 * climate, the snow lane, the ground's epoch, the kernel and the build's doors to the models); `doors` where it stands.
 * @param {Map<number, any[]>} massifs @param {any} opts
 * @param {{ remap: Function, draw: Function, solid: Function, grow: Function, reach: Function, rocks: Function }} doors
 */
export async function standWodMassifs(massifs, opts, doors) {
  const snowArchive =
    groundIsSnowy(opts.climate, SEASON.Winter) && !winterSetSnowless(opts.climate.groundArchive + 1)
      ? opts.climate.groundArchive + 1
      : null;
  const snowLine = opts.snowLane ? capLineOfPixel(opts.px, opts.py, opts.climateAt) : CAP_NONE; // the summits' caps ride the snow lane, as the ground's do
  const print = floatPrint(opts.samples);
  for (const [pick, pieces] of massifs) {
    const site = opts.stood[pick];
    const base = Math.fround(opts.averages[pick] * WOD_TERRAIN_HEIGHT_MAX);
    const job = {
      pieces,
      ground: massifGround(opts.samples, opts.px, opts.py, opts.kernelAt),
      base,
      seed: worldPixelKey(opts.px, opts.py) * 31 + pick,
      snowLine,
      seaY: SEA_LEVEL_M,
      snowArchive,
    };
    const groundKey = [print, opts.epoch, base, snowArchive, snowLine, pieces.map((piece) => piece.key).join(',')].join(
      '|',
    );
    const stood = await standWodMassif({
      key: `${opts.px},${opts.py}:${site?.locationID}:${site?.prefabName}`,
      groundKey,
      job,
      getGpuMesh: opts.getGpuMesh,
      breathe: opts.breathe,
    });
    if (!stood) continue;
    await doors.remap(stood.gpu);
    doors.draw(stood.gpu, stood.massif.box, stood.id);
    doors.solid(stood.massif.collide);
    doors.grow(stood.massif.box);
    doors.reach(stood.massif.box);
    doors.rocks(stood.massif.rocks);
  }
}
