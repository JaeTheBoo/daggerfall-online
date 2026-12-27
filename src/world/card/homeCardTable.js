// @ts-check
// THE CARD TABLE A PLAYER PLACES AT HOME: spoffordj's "Poker Table" (tools/bakePokerTable.mjs), with a stool at each
// of its six seats. It wears the tavern table's own wood and green felt (cardTableProp.js), so the two match. Pure but
// for its registration. scenes/homeCardTables.js deals at the ones standing in a room.
//
// Not a DFU member: Daggerfall Unity has no card games.
import TABLE from '../../assets/cardtable/pokerTable.json' with { type: 'json' };
import { registerCustomModel } from '../customModels.js';
import { addVendorTextures } from '../../systems/textureReplacement.js';
import { t } from '../../systems/textManager.js';
import { trs, transformPoint } from '../mat4.js';
import { KG_ROWS } from '../../net/kingsGambit.js';
import { SEAT_OUT } from '../../player/seatPose.js';
import { woodwork, paintFelt, paintWood, WOOD_TILE_M } from './cardTableProp.js';

/** The model's id: the port's own, past every ARCH3D record, beside its other furniture. */
export const HOME_CARD_TABLE_MODEL = 864330;
/** The pseudo-archive its pictures stand under (world/eliteGates/pseudoArchives.js), and the record of each. */
export const HOME_CARD_TABLE_ARCHIVE = 38381;
export const HOME_CARD_TABLE_RECORDS = Object.freeze({ wood: 0, felt: 1 });

/** Half the table's width, from its middle to its outer edge, in metres. */
export const HOME_TABLE_HALF = 0.8;
/** How far in from the outer edge the cloth starts: the wooden rim's breadth, in metres. */
export const HOME_TABLE_RAIL = HOME_TABLE_HALF - TABLE.feltHalf;
/** The cloth's height over the floor, in metres: where cards lie. */
export const HOME_TABLE_TOP = TABLE.feltY;
/** How deep a King's Gambit board this cloth holds, in metres, its cells as large as keep its corners off the
 *  eight-sided rim. */
const GAMBIT_BOARD_DEPTH = 0.056 * KG_ROWS;

/**
 * Where its six players sit, as the way from its middle to each, in degrees from +z. Three stand either side and the
 * two ends are left empty: an eighth of a turn between neighbours is an elbow's room, and the games lay their row of
 * cards along the empty ends. Listed in the order one goes round the table, which is the order they are dealt in.
 */
export const HOME_TABLE_SEATS_DEG = Object.freeze([45, 0, -45, -135, 180, 135]);

/** How far from its own size a table may be set and still be played at: the seated body does not grow with it. */
export const HOME_TABLE_SCALE = Object.freeze({ least: 0.9, most: 1.1 });
/** The most a table may lean, in degrees, before its cards would lie askew. */
export const HOME_TABLE_LEAN_DEG = 1;

const RADIANS = Math.PI / 180;
/** The felt's picture repeats every this many metres: the nap of the tavern table's. */
const FELT_TILE_M = 1.2;
/** A face is level when its normal rises this much. */
const LEVEL = 0.7;
/** The height the table's top starts at, in metres: under it stand the pedestal and the legs. */
const APRON_Y = 0.7;
/** The angle between two of its eight sides. */
const SIDE_RAD = Math.PI / 4;

/** @typedef {[number, number, number]} Vec3 */

/** The way out of the table through the side a level face lies on, on the ground.
 *  @param {number[]} middle the face's middle @returns {[number, number]} */
function sideFacing(middle) {
  const angle = Math.round(Math.atan2(middle[0], middle[2]) / SIDE_RAD) * SIDE_RAD;
  return [Math.sin(angle), Math.cos(angle)];
}

/**
 * Where a corner of a wooden face lies on the wood's picture, whose grain runs along u: along each of the rim's eight
 * sides, and up the pedestal and the legs.
 * @param {number[]} corner @param {number[]} normal the face's @param {number[]} middle the face's
 * @returns {[number, number]}
 */
export function tableWoodUv(corner, normal, middle) {
  const level = Math.abs(normal[1]) > LEVEL;
  const flat = Math.hypot(normal[0], normal[2]) || 1;
  const [outX, outZ] = level ? sideFacing(middle) : [normal[0] / flat, normal[2] / flat];
  const along = corner[0] * outZ - corner[2] * outX;
  const across = level ? corner[0] * outX + corner[2] * outZ : corner[1];
  const [u, v] = middle[1] > APRON_Y ? [along, across] : [across, along];
  return [u / WOOD_TILE_M, v / WOOD_TILE_M];
}

/** The bake's triangles in the order `corners` lists them, each flat: three corners of its own, one normal.
 *  @param {number[]} corners @param {(corner: number[], normal: number[], middle: number[]) => number[]} uvOf */
function flatTriangles(corners, uvOf) {
  /** @type {{ positions: number[], normals: number[], uvs: number[] }} */
  const out = { positions: [], normals: [], uvs: [] };
  for (let i = 0; i < corners.length; i += 3) {
    const [a, b, c] = [0, 1, 2].map((k) => TABLE.vertices.slice(corners[i + k] * 3, corners[i + k] * 3 + 3));
    const u = b.map((value, k) => value - a[k]);
    const w = c.map((value, k) => value - a[k]);
    const normal = [u[1] * w[2] - u[2] * w[1], u[2] * w[0] - u[0] * w[2], u[0] * w[1] - u[1] * w[0]];
    const length = Math.hypot(...normal);
    const unit = normal.map((value) => value / length);
    const middle = [0, 1, 2].map((k) => (a[k] + b[k] + c[k]) / 3);
    for (const corner of [a, b, c]) {
      out.positions.push(...corner);
      out.normals.push(...unit);
      out.uvs.push(...uvOf(corner, unit, middle));
    }
  }
  return out;
}

/** The six stools' triangles: the tavern table's own stool, stood under each seat and turned to face the table. */
function stools() {
  const bench = woodwork();
  bench.stool(0, 0);
  /** @type {{ positions: number[], normals: number[], uvs: number[] }} */
  const out = { positions: [], normals: [], uvs: [] };
  for (const spot of homeTableSpots()) {
    const facing = trs(spot.lx, 0, spot.lz, 0, Math.atan2(spot.nx, spot.nz) / RADIANS, 0);
    const turned = trs(0, 0, 0, 0, Math.atan2(spot.nx, spot.nz) / RADIANS, 0);
    for (const i of bench.wood) {
      const [px, py, pz] = bench.positions.slice(i * 3, i * 3 + 3);
      const [nx, ny, nz] = bench.normals.slice(i * 3, i * 3 + 3);
      out.positions.push(...transformPoint(facing, px, py, pz));
      out.normals.push(...transformPoint(turned, nx, ny, nz));
      out.uvs.push(...bench.uvs.slice(i * 2, i * 2 + 2));
    }
  }
  return out;
}

/**
 * The table's model and its six stools, its feet on y = 0 and its middle over the origin: the shape every model on the
 * custom-model door has. The wood's triangles come first, then the felt's.
 */
export function homeCardTableModel() {
  const wood = [flatTriangles(TABLE.wood, tableWoodUv), stools()];
  const felt = flatTriangles(TABLE.felt, (corner) => [corner[0] / FELT_TILE_M, corner[2] / FELT_TILE_M]);
  const parts = [...wood, felt];
  const positions = new Float32Array(parts.flatMap((part) => part.positions));
  const feltCorners = felt.positions.length / 3;
  const woodCorners = positions.length / 3 - feltCorners;
  return {
    positions,
    normals: new Float32Array(parts.flatMap((part) => part.normals)),
    uvs: new Float32Array(parts.flatMap((part) => part.uvs)),
    indices: Uint32Array.from({ length: positions.length / 3 }, (_, i) => i),
    subMeshes: [
      {
        textureArchive: HOME_CARD_TABLE_ARCHIVE,
        textureRecord: HOME_CARD_TABLE_RECORDS.wood,
        startIndex: 0,
        primitiveCount: woodCorners / 3,
      },
      {
        textureArchive: HOME_CARD_TABLE_ARCHIVE,
        textureRecord: HOME_CARD_TABLE_RECORDS.felt,
        startIndex: woodCorners,
        primitiveCount: feltCorners / 3,
      },
    ],
    doors: [],
  };
}

/**
 * The seats round a table set at `scale`, as cardTables.js seatSpots lists a square table's: each `{lx, lz, nx, nz,
 * side}`, the sitter's place on the ground and the way they face.
 * @param {number} [scale]
 */
export function homeTableSpots(scale = 1) {
  const out = HOME_TABLE_HALF * scale + SEAT_OUT;
  return HOME_TABLE_SEATS_DEG.map((degrees) => {
    const x = Math.sin(degrees * RADIANS),
      z = Math.cos(degrees * RADIANS);
    return { lx: x * out, lz: z * out, nx: -x, nz: -z, side: `${degrees}` };
  });
}

/** Whether a placed piece is this table, free to be played at: one given another use keeps that use.
 *  @param {any} piece */
export const isHomeCardTable = (piece) =>
  piece?.model === HOME_CARD_TABLE_MODEL && !piece.station && !piece.storage && !piece.item;

/** Why nobody can play at a placed table as it stands: 'size', 'lean', or null when they can.
 *  @param {{ scale: number, rot: number[] }} piece @returns {'size'|'lean'|null} */
export function homeTableFault(piece) {
  if (piece.scale < HOME_TABLE_SCALE.least || piece.scale > HOME_TABLE_SCALE.most) return 'size';
  const leans = [piece.rot[1], piece.rot[2]].some((degrees) => Math.abs(degrees) > HOME_TABLE_LEAN_DEG);
  return leans ? 'lean' : null;
}

/**
 * A placed table as the card games read one (cardTables.js cardTableSeats and tableFrame), or null when it cannot be
 * played at. Its box is the table without its stools, its top the cloth.
 * @param {{ id: string, scale: number, rot: number[], pos: number[] }} piece
 * @param {number[]} origin where the room's own frame stands in the world
 */
export function homeTableOf(piece, origin) {
  if (homeTableFault(piece)) return null;
  const half = HOME_TABLE_HALF * piece.scale;
  const top = HOME_TABLE_TOP * piece.scale;
  const [x, y, z] = piece.pos.map((value, axis) => value + origin[axis]);
  const matrix = trs(x, y, z, 0, piece.rot[0], 0);
  return {
    pieceId: piece.id,
    // the games read this box for the floor's height and the cloth's alone, so a turned table's needs no turning
    aabb: { min: [x - half, y, z - half], max: [x + half, y + top, z + half] },
    box: { min: [-half, 0, -half], max: [half, top, half] },
    matrix,
    rail: HOME_TABLE_RAIL * piece.scale,
    boardDepth: GAMBIT_BOARD_DEPTH * piece.scale,
    spots: homeTableSpots(piece.scale),
  };
}

/** The table in the decorator's catalogue (systems/decor/decorCatalogue.js), for a room alone: a yard deals no cards. */
export const HOME_CARD_TABLE_ENTRY = Object.freeze({
  key: `m${HOME_CARD_TABLE_MODEL}`,
  model: HOME_CARD_TABLE_MODEL,
  flat: null,
  kind: 'furniture',
  get name() {
    return t('decor.cardTable.name', 'Card Table');
  },
  count: 0,
  storage: false,
  light: null,
  indoor: true,
});

/** A picture painted for the tavern's table, as the texture door takes one.
 *  @param {{ width: number, height: number, colors: Uint8ClampedArray }} painted */
const asPicture = ({ width, height, colors }) => ({ width, height, data: colors });

let registered = false;
/** The table on the model door and its two pictures on the texture door, once. */
export function registerHomeCardTable() {
  if (registered) return;
  registered = true;
  registerCustomModel(HOME_CARD_TABLE_MODEL, homeCardTableModel, () => true, { climateFree: true });
  const pictures = [
    { record: HOME_CARD_TABLE_RECORDS.wood, paint: () => paintWood() },
    { record: HOME_CARD_TABLE_RECORDS.felt, paint: () => paintFelt() },
  ];
  addVendorTextures(
    pictures.map(({ record, paint }) => ({
      archive: HOME_CARD_TABLE_ARCHIVE,
      record,
      frame: 0,
      standIn: true,
      fileName: `cardtable-${HOME_CARD_TABLE_ARCHIVE}_${record}`,
      build: async () => asPicture(paint()),
    })),
  );
}
