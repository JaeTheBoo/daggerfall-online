// @ts-check
// PUDDLE-DRY: A BLOCK'S STANDING WATER IS DRY GROUND, PUDDLES AND PONDS, ON BOTH SKINS. THE PORT'S DEPARTURE.
// A patch (a block's 4-connected wet tiles, a pond's shore ring in it) dries but a moat or a ship's sea (`keepsWater`)
// and a waterway, open water reaching its block's edge to run on past it; a puddle (one tile, or shallow-water art
// alone) dries even so. It takes one ground, the byte most of its border stands on (each dry tile once, turn and flip
// kept, a tie to the walk's first): the land's own whole ground first, the paving with none, then an edge's art, which
// would run on as a stripe; ringed by edges alone, its shores' land. It runs where a block is served (getBlock), so
// every reader sees one ground; readClassicBlock keeps the file's.
import { waterCorners, WATER_DRAW_MASK_TABLE, SHORE_FAMILIES } from './water/waterCorners.js';
import { PUDDLE_RECORDS } from './puddleMask.js'; // the shallow-water art's records, one list
import { convertTile } from './terrain/terrainSurface.js';
import { GROUND_RECORD_LIMIT as RECORD_LIMIT, WHOLE_GROUND } from './terrain/terrainTiles.js'; // MeshReader.cs:487's marker, one home
import { ROAD_PAVING } from './road/roadEdge.js';

/** The shallow-water art: a patch made of these alone is a puddle, whatever its size. */
const PUDDLE = new Set(PUDDLE_RECORDS);
/** The land's own whole ground, one kind to every corner: dirt, grass, stone. */
const NATURAL = new Set(WHOLE_GROUND);
/** A shore's land by its record: the water-dirt family's dirt, the water-grass twins' grass, the water-stone's stone. */
const SHORE_LAND = new Map(SHORE_FAMILIES.flatMap((family, k) => family.map((record) => [record, WHOLE_GROUND[k]])));
/** An RMB block's ground is 16 tiles a side. */
const DIM = 16;
const NEIGHBOURS = Object.freeze([
  [-1, -1],
  [0, -1],
  [1, -1],
  [-1, 0],
  [1, 0],
  [-1, 1],
  [0, 1],
  [1, 1],
]);
const STEPS = Object.freeze([
  [1, 0],
  [-1, 0],
  [0, 1],
  [0, -1],
]);

/** The blocks whose ponds stay: the castles' (CAST, CARN), the ruined castles' (RUIN) and Castle Daggerfall's
 *  (CUSTAA05), whose water is a moat, and the ships' (SHIP), whose water is the sea under the hull. Its garden's pond
 *  (CUSTAA04) is a pond. */
const KEEPS_WATER = /^(?:(?:CAST|CARN|RUIN|SHIP)\w{4}|CUSTAA05)\.RMB$/i;

/** Whether a block keeps its ponds, by its name. */
export const keepsWater = (blockName) => typeof blockName === 'string' && KEEPS_WATER.test(blockName);

/** Whether one RMB ground tile carries water as the draw sees it (the zero byte is record 0 whether or not it rides
 *  the stamps' 0xFF sentinel: convertTile answers 0 for both). */
export function groundTileWet(tile) {
  if (!tile || tile.textureRecord >= RECORD_LIMIT) return false;
  return waterCorners(convertTile(tile.tileBitfield), WATER_DRAW_MASK_TABLE) !== 0;
}

/** The reader's tile shape for a byte (formats/blocksFile.js _readRmbGroundTilesData). */
const tileOf = (bitfield) => ({
  tileBitfield: bitfield,
  textureRecord: bitfield & 0x3f,
  isRotated: (bitfield & 0x40) === 0x40,
  isFlipped: (bitfield & 0x80) === 0x80,
});

const _dried = new WeakSet();
/** A dried ground's placing grid (`groundAsPlaced`). */
const _placed = new WeakMap();

/** The ground a town's places were laid on, as the block was served before its ponds dried: its puddles dried as
 *  they always were (each tile its dry neighbours' most common byte), its ponds kept. The yards, the ports, the
 *  fabric, the walls' streets and the capitals' blocks read it, so a dried pond moves none of them; any ground not
 *  dried is its own. @param {any} groundTiles */
export const groundAsPlaced = (groundTiles) => _placed.get(groundTiles) ?? groundTiles;

/** A puddle's tile as the placing ground has it: the most common byte of its dry neighbours, any byte, a tie to the
 *  first; null with none. */
function placedByte(at, px, py) {
  const count = new Map();
  for (const [dx, dy] of NEIGHBOURS) {
    const n = at(px + dx, py + dy);
    if (!n || n.textureRecord >= RECORD_LIMIT || groundTileWet(n)) continue;
    count.set(n.tileBitfield, (count.get(n.tileBitfield) ?? 0) + 1);
  }
  let best = null,
    most = 0;
  for (const [bits, n] of count)
    if (n > most) {
      most = n;
      best = bits;
    }
  return best;
}

/**
 * Dry a block's water, in place, once (a ground already dried is left). `groundTiles` is the reader's [x][y] grid;
 * `blockName` says whether its ponds stay (`keepsWater`). A patch with no dry ground round it stays wet.
 * @param {Array<Array<{tileBitfield:number,textureRecord:number}>>} groundTiles
 * @param {string} [blockName]
 * @returns {number} the tiles dried
 */
export function dryPuddles(groundTiles, blockName) {
  if (!Array.isArray(groundTiles) || groundTiles.length !== DIM || _dried.has(groundTiles)) return 0;
  _dried.add(groundTiles);
  const at = (x, y) => (x >= 0 && y >= 0 && x < DIM && y < DIM ? groundTiles[x]?.[y] : null);
  const wet = (x, y) => groundTileWet(at(x, y));
  const keep = keepsWater(blockName);
  const seen = new Uint8Array(DIM * DIM);
  const plan = [],
    placing = [];
  for (let x = 0; x < DIM; x++) {
    for (let y = 0; y < DIM; y++) {
      if (seen[x * DIM + y] || !wet(x, y)) continue;
      const patch = [];
      const stack = [[x, y]];
      seen[x * DIM + y] = 1;
      while (stack.length) {
        const [tileX, tileY] = /** @type {number[]} */ (stack.pop());
        patch.push([tileX, tileY]);
        for (const [dx, dy] of STEPS) {
          const nextX = tileX + dx,
            nextY = tileY + dy;
          if (wet(nextX, nextY) && !seen[nextX * DIM + nextY]) {
            seen[nextX * DIM + nextY] = 1;
            stack.push([nextX, nextY]);
          }
        }
      }
      const puddle = patch.length === 1 || patch.every(([px, py]) => PUDDLE.has(at(px, py).textureRecord));
      if (puddle)
        for (const [px, py] of patch) {
          const bits = placedByte(at, px, py);
          if (bits !== null) placing.push([px, py, bits]);
        }
      const runsOn = patch.some(
        ([px, py]) => at(px, py).textureRecord === 0 && (px === 0 || py === 0 || px === DIM - 1 || py === DIM - 1),
      );
      if (!puddle && (keep || runsOn)) continue;
      const border = new Set(),
        natural = new Map(),
        paving = new Map(),
        land = new Map(),
        any = new Map();
      for (const [px, py] of patch) {
        const shore = SHORE_LAND.get(at(px, py).textureRecord);
        if (shore !== undefined) land.set(shore, (land.get(shore) ?? 0) + 1);
        for (const [dx, dy] of NEIGHBOURS) {
          const nearX = px + dx,
            nearY = py + dy,
            n = at(nearX, nearY);
          if (!n || border.has(nearX * DIM + nearY) || n.textureRecord >= RECORD_LIMIT || groundTileWet(n)) continue;
          border.add(nearX * DIM + nearY);
          const count = NATURAL.has(n.textureRecord) ? natural : n.textureRecord === ROAD_PAVING ? paving : any;
          count.set(n.tileBitfield, (count.get(n.tileBitfield) ?? 0) + 1);
        }
      }
      let best = -1,
        most = 0;
      for (const [bits, n] of natural.size ? natural : paving.size ? paving : land.size ? land : any)
        if (n > most) {
          most = n;
          best = bits;
        }
      if (best >= 0) for (const [px, py] of patch) plan.push([px, py, best]);
    }
  }
  if (plan.length) {
    const placed = groundTiles.map((column) => column.slice());
    for (const [x, y, bits] of placing) placed[x][y] = tileOf(bits);
    _placed.set(groundTiles, placed);
  }
  for (const [x, y, bits] of plan) groundTiles[x][y] = tileOf(bits); // written after the walk: every choice is the art's own ground
  return plan.length;
}
