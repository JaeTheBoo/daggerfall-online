// THE FORGE'S BLOCK: a block's layout (forgeGrid.js) and meshes (forgeMesh.js) made into the RDB block every reader
// already knows (world/rdbLayout.js): its storeys' models, Daggerfall's markers (archive 199) on its floors, a torch and
// its light along its walls, and in the way-in block an exit door of its own. Markers stand at a foe marker's height
// over the floor and never on a cell that meets a corridor, so a doorway stays clear. Pure: the same spec, the same
// block, the same model ids, on every client.
import { RDB_RESOURCE_TYPES, BLOCK_TYPES, ROTATION_DIVISOR } from '../../formats/blocksFile.js';
import { trs } from '../mat4.js';
import { GLOBAL_SCALE, DOOR_TYPE } from '../meshReader.js';
import { modelNone, flatOf, lightNone, lightRadiusOf } from '../dungeon/curatedBlocks.js';
import { laneRandom } from '../dungeon/plan/seedLanes.js';
import { FORGE, CELL, SIDES, DEFAULT_STYLE, forgeBlockLayout, forgeLayoutError } from './forgeGrid.js';
import { forgeMeshes, ROLE, TILE_M, DOORWAY_HALF_M, JAMB_DEPTH_M, LINTEL_M } from './forgeMesh.js';

/** A marker's height over its floor (m), a torch's, and its reach. */
export const MARK_M = 0.8;
export const TORCH_M = 2.1;
export const TORCH_REACH_M = 8;
/** The editor's records (archive 199) a Forge block lays, and the torch flat its walls carry (TEXTURE.210). */
export const MARK = Object.freeze({ start: 10, enter: 8, foe: 15, treasure: 19, questSpawn: 11, questItem: 18 });
export const TORCH_FLAT = Object.freeze([210, 16]);
/** Daggerfall's exit-door picture (TEXTURE.095, world/meshReader.js DUNGEON_EXIT_DOORS) and the door's size (m). */
export const EXIT_TEXTURE = Object.freeze([95, 0]);
export const EXIT_W = 1.4;
export const EXIT_H = 2.4;
/** A block's tries at a sound layout before its simplest form stands. */
export const FORGE_TRIES = 16;
/** A doorway's door: as wide as the doorway, under its lintel, its hinge at a jamb (the model's origin, as Daggerfall's
 *  doors swing round theirs); its faces Daggerfall's door picture (TEXTURE.074) and plank edge (TEXTURE.000). */
export const DOOR = Object.freeze({ w: DOORWAY_HALF_M * 2, h: LINTEL_M - 0.05, t: 0.12, face: [74, 2], edge: [0, 45] });
/** The share of a type's doorways a door stands in, and of those the share locked (low locks, picked or bashed). */
export const DOOR_SHARE = 0.5;
export const LOCKED_SHARE = 0.2;

/** The door's model, in its own frame: x across from the hinge, y up, its thickness about z = 0. */
export function doorModel() {
  const pos = [],
    nrm = [],
    texCoords = [],
    idx = [];
  const subMeshes = [];
  const { w, h: high, t: thick } = DOOR;
  const half = thick / 2;
  const groups = [
    [
      DOOR.face,
      [
        [
          [0, 0, half],
          [w, 0, half],
          [w, high, half],
          [0, high, half],
          [0, 0, 1],
        ],
        [
          [w, 0, -half],
          [0, 0, -half],
          [0, high, -half],
          [w, high, -half],
          [0, 0, -1],
        ],
      ],
    ],
    [
      DOOR.edge,
      [
        [
          [0, 0, -half],
          [0, 0, half],
          [0, high, half],
          [0, high, -half],
          [-1, 0, 0],
        ],
        [
          [w, 0, half],
          [w, 0, -half],
          [w, high, -half],
          [w, high, half],
          [1, 0, 0],
        ],
        [
          [0, high, half],
          [w, high, half],
          [w, high, -half],
          [0, high, -half],
          [0, 1, 0],
        ],
      ],
    ],
  ];
  for (const [[archive, record], faces] of groups) {
    const startIndex = idx.length;
    for (const [cornerA, cornerB, cornerC, cornerD, normal] of faces) {
      const base = pos.length / 3;
      for (const [k, corner] of [cornerA, cornerB, cornerC, cornerD].entries()) {
        pos.push(...corner);
        nrm.push(...normal);
        texCoords.push(k === 1 || k === 2 ? 1 : 0, k < 2 ? -1 : 0);
      }
      idx.push(base, base + 1, base + 2, base, base + 2, base + 3);
    }
    subMeshes.push({
      textureArchive: archive,
      textureRecord: record,
      startIndex,
      primitiveCount: (idx.length - startIndex) / 3,
    });
  }
  return {
    positions: new Float32Array(pos),
    normals: new Float32Array(nrm),
    uvs: new Float32Array(texCoords),
    indices: new Uint32Array(idx),
    subMeshes,
    doors: [],
  };
}

/** The model rotation (the layout's units: world/rdbLayout.js getModelMatrix) that turns a model's +x onto a bearing:
 *  the quarter turn whose matrix maps it there, asked of the matrix law itself. */
export function yRotationFor(wantX, wantZ) {
  for (const deg of [0, 90, 180, 270]) {
    const turned = trs(0, 0, 0, 0, deg, 0);
    if (Math.abs(turned[0] - wantX) < 1e-6 && Math.abs(turned[2] - wantZ) < 1e-6)
      return Math.round(-deg * ROTATION_DIVISOR);
  }
  return 0;
}

const CELLS = FORGE.grid;
const CELL_M = FORGE.cellM;
const at = (x, z) => z * CELLS + x;
const units = (spot) => [
  Math.round(spot[0] / GLOBAL_SCALE),
  Math.round(-spot[1] / GLOBAL_SCALE),
  Math.round(spot[2] / GLOBAL_SCALE),
];
const floorY = (level) => -level * FORGE.storeyM;

/** The layout for a spec: its own seed, then sub-seeds, then the simplest form - one small room a storey. */
export function soundLayout(spec) {
  for (let k = 0; k < FORGE_TRIES; k++) {
    const block = forgeBlockLayout({ ...spec, seed: (spec.seed + k * 0x9e3779b1) >>> 0 });
    if (!forgeLayoutError(block)) return block;
  }
  return forgeBlockLayout({ ...spec, style: { ...DEFAULT_STYLE, rooms: [1, 1], roomCells: [3, 3] } });
}

/** Room cells of a storey a marker may take: inside a room, no side meeting a corridor or a stair. */
function quietCells(block, level, roomId) {
  const out = [];
  const area = block.rooms[roomId];
  for (let z = area.z; z < area.z + area.d; z++)
    for (let x = area.x; x < area.x + area.w; x++) {
      if (block.room[level][at(x, z)] !== roomId) continue;
      const busy = SIDES.some(([dx, dz]) => {
        const k = block.kind[level][at(x + dx, z + dz)];
        return k === CELL.CORRIDOR || k === CELL.STAIR;
      });
      if (!busy) out.push([x, z]);
    }
  return out;
}

/** An exit door: a quad on a cell's rock side, facing into the cell, with its door record. Answers the model. */
function exitDoorModel(x, z, side, level) {
  const [dx, dz] = SIDES[side];
  const y = floorY(level);
  const centreX = x * CELL_M + CELL_M / 2 + dx * (CELL_M / 2 - 0.02),
    centreZ = z * CELL_M + CELL_M / 2 + dz * (CELL_M / 2 - 0.02);
  const half = EXIT_W / 2;
  const a = [centreX - dz * half, y, centreZ + dx * half],
    b = [centreX + dz * half, y, centreZ - dx * half];
  const spot = [a, b, [b[0], y + EXIT_H, b[2]], [a[0], y + EXIT_H, a[2]]];
  const n = [-dx, 0, -dz];
  const positions = new Float32Array(spot.flat());
  const normals = new Float32Array([...n, ...n, ...n, ...n]);
  const uvs = new Float32Array([0, -1, 1, -1, 1, 0, 0, 0]);
  // (b - a) x (c - a) for the quad's first triangle is EXIT_H (b - a) x up: (-(b - a).z, 0, (b - a).x) times the height
  const edgeX = spot[1][0] - spot[0][0],
    edgeZ = spot[1][2] - spot[0][2];
  const front = -edgeZ * n[0] + edgeX * n[2] >= 0;
  const indices = new Uint32Array(front ? [0, 1, 2, 0, 2, 3] : [0, 2, 1, 0, 3, 2]);
  const toXyz = (point) => ({ x: point[0], y: point[1], z: point[2] });
  return {
    positions,
    normals,
    uvs,
    indices,
    subMeshes: [{ textureArchive: EXIT_TEXTURE[0], textureRecord: EXIT_TEXTURE[1], startIndex: 0, primitiveCount: 2 }],
    doors: [
      {
        index: 0,
        type: DOOR_TYPE.DUNGEON_EXIT,
        vert0: toXyz(spot[0]),
        vert1: toXyz(spot[1]),
        vert2: toXyz(spot[2]),
        normal: { x: n[0], y: 0, z: n[2] },
      },
    ],
  };
}

/** The way-in room's cell and side for the exit door: its quietest cell with rock behind it, nearest the room's middle. */
function exitSpot(block) {
  for (const area of block.rooms) {
    if (area.storey !== 0) continue;
    const cells = quietCells(block, 0, area.id);
    for (const [x, z] of cells)
      for (let side = 0; side < 4; side++) {
        const nextX = x + SIDES[side][0],
          nextZ = z + SIDES[side][1];
        if (nextX < 0 || nextZ < 0 || nextX >= CELLS || nextZ >= CELLS || block.kind[0][at(nextX, nextZ)] === CELL.ROCK)
          return { x, z, side, room: area.id };
      }
  }
  return null;
}

/**
 * THE BLOCK. `spec`: the layout's (`seed`, `storeys`, `openings`, `style`) and `start` (the way-in block), `sets` and
 * `alt` (forgeMesh.js), `models(storey)` the model id each storey's mesh takes and `exitModel` the exit door's. Answers
 * `{ layout, models: [[id, model], ...], rdbBlock }` - the block's RDB record, its objects positioned from 1.
 */
export function forgeBlockRecord(spec, { models, exitModel, doorModelId = null, sets, alt } = {}) {
  const layout = soundLayout(spec);
  const meshes = forgeMeshes(layout, { sets, alt });
  const rng = laneRandom((spec.seed ^ 0x51ed270b) >>> 0);
  const refs = [],
    objects = [],
    out = [];
  let pos = 1;
  const object = (type, xyz, resources) =>
    objects.push({
      position: pos,
      next: 0,
      previous: 0,
      index: pos++,
      xPos: xyz[0],
      yPos: xyz[1],
      zPos: xyz[2],
      type,
      resourceOffset: 0,
      resources,
    });
  const model = (id, mesh) => {
    out.push([id, mesh]);
    refs.push({ modelId: String(id), modelIdNum: id, description: '' });
    object(RDB_RESOURCE_TYPES.Model, [0, 0, 0], {
      modelResource: { ...modelNone(), modelIndex: refs.length - 1 },
      flatResource: flatOf(0, 0),
      lightResource: lightNone(),
    });
  };
  const flat = (archive, record, spot, extra = {}) =>
    object(RDB_RESOURCE_TYPES.Flat, units(spot), {
      modelResource: modelNone(),
      flatResource: { ...flatOf(archive, record), ...extra },
      lightResource: lightNone(),
    });
  const light = (spot, reach) =>
    object(RDB_RESOURCE_TYPES.Light, units(spot), {
      modelResource: modelNone(),
      flatResource: flatOf(0, 0),
      lightResource: { ...lightNone(), radius: lightRadiusOf(reach) },
    });
  meshes.forEach((mesh, level) => model(models(level), mesh));
  const centre = (x, z, level, lift) => [
    x * CELL_M + CELL_M / 2 + (rng.next() - 0.5) * 1.2,
    floorY(level) + lift,
    z * CELL_M + CELL_M / 2 + (rng.next() - 0.5) * 1.2,
  ];

  // the way in, or this block's own start marker (its water level rides the first one, rdbLayout.js)
  const exit = spec.start ? exitSpot(layout) : null;
  if (exit) {
    model(exitModel, exitDoorModel(exit.x, exit.z, exit.side, 0));
    const [dx, dz] = SIDES[exit.side];
    const inFront = [exit.x * CELL_M + CELL_M / 2 - dx * 0.4, MARK_M, exit.z * CELL_M + CELL_M / 2 - dz * 0.4];
    flat(199, MARK.start, inFront);
    flat(199, MARK.enter, inFront);
  } else {
    const area = layout.rooms[0];
    flat(
      199,
      MARK.start,
      centre(area.x + Math.floor(area.w / 2), area.z + Math.floor(area.d / 2), area.storey, MARK_M),
    );
  }

  // the rooms' foes, treasure and quest places
  const taken = new Set(exit ? [`0:${exit.x}:${exit.z}`] : []);
  const pick = (level, roomId) => {
    const free = quietCells(layout, level, roomId).filter(([x, z]) => !taken.has(`${level}:${x}:${z}`));
    if (!free.length) return null;
    const [x, z] = free[Math.floor(rng.next() * free.length)];
    taken.add(`${level}:${x}:${z}`);
    return [x, z];
  };
  const quest = [MARK.questSpawn, MARK.questSpawn, MARK.questItem, MARK.questItem];
  layout.rooms.forEach((area, k) => {
    const level = area.storey;
    const foes = area.id === exit?.room ? 0 : Math.max(1, Math.round((area.w * area.d) / 10));
    for (let i = 0; i < foes; i++) {
      const cell = pick(level, area.id);
      if (cell) flat(199, MARK.foe, centre(cell[0], cell[1], level, MARK_M));
    }
    if (k % 2 === 1) {
      const cell = pick(level, area.id);
      if (cell) flat(199, MARK.treasure, centre(cell[0], cell[1], level, MARK_M));
    }
  });
  quest.forEach((record, k) => {
    const area = layout.rooms[k % layout.rooms.length];
    const cell = pick(area.storey, area.id);
    if (cell) flat(199, record, centre(cell[0], cell[1], area.storey, MARK_M));
  });

  // doors in a share of the doorways: one to a corridor cell, so two never sweep the same floor; some locked, never
  // the way in's
  if (doorModelId != null) {
    const share = spec.style?.doors ?? DOOR_SHARE;
    const ways = [];
    for (const area of layout.rooms)
      for (let z = area.z; z < area.z + area.d; z++)
        for (let x = area.x; x < area.x + area.w; x++) {
          if (layout.room[area.storey][at(x, z)] !== area.id) continue;
          for (let side = 0; side < 4; side++) {
            const [dx, dz] = SIDES[side];
            if (layout.kind[area.storey][at(x + dx, z + dz)] === CELL.CORRIDOR) ways.push({ x, z, side, area });
          }
        }
    const perCell = new Map();
    for (const way of ways) {
      const [dx, dz] = SIDES[way.side];
      const key = `${way.area.storey}:${way.x + dx}:${way.z + dz}`;
      perCell.set(key, (perCell.get(key) ?? 0) + 1);
    }
    let ref = -1;
    for (const way of ways) {
      const [dx, dz] = SIDES[way.side];
      if (perCell.get(`${way.area.storey}:${way.x + dx}:${way.z + dz}`) !== 1 || rng.next() >= share) continue;
      if (ref < 0) {
        out.push([doorModelId, doorModel()]);
        refs.push({ modelId: String(doorModelId), modelIdNum: doorModelId, description: 'DOR' });
        ref = refs.length - 1;
      }
      const lock = way.area.id !== exit?.room && rng.next() < LOCKED_SHARE ? rng.int(1, 3) : 0;
      const acrossX = -dz,
        acrossZ = dx;
      const edgeX = way.x * CELL_M + CELL_M / 2 + (dx * CELL_M) / 2,
        edgeZ = way.z * CELL_M + CELL_M / 2 + (dz * CELL_M) / 2;
      const hinge = [
        edgeX - acrossX * DOORWAY_HALF_M + (dx * JAMB_DEPTH_M) / 2,
        floorY(way.area.storey),
        edgeZ - acrossZ * DOORWAY_HALF_M + (dz * JAMB_DEPTH_M) / 2,
      ];
      object(RDB_RESOURCE_TYPES.Model, units(hinge), {
        modelResource: {
          ...modelNone(),
          modelIndex: ref,
          yRotation: yRotationFor(acrossX, acrossZ),
          triggerFlagStartingLock: lock << 4,
        },
        flatResource: flatOf(0, 0),
        lightResource: lightNone(),
      });
    }
  }

  // a torch and its light on a wall of each room, and every fourth corridor cell
  const torchOn = (x, z, level) => {
    for (let side = 0; side < 4; side++) {
      const nextX = x + SIDES[side][0],
        nextZ = z + SIDES[side][1];
      if (
        nextX >= 0 &&
        nextZ >= 0 &&
        nextX < CELLS &&
        nextZ < CELLS &&
        layout.kind[level][at(nextX, nextZ)] !== CELL.ROCK
      )
        continue;
      const [dx, dz] = SIDES[side];
      const spot = [
        x * CELL_M + CELL_M / 2 + dx * (CELL_M / 2 - 0.35),
        floorY(level) + TORCH_M,
        z * CELL_M + CELL_M / 2 + dz * (CELL_M / 2 - 0.35),
      ];
      flat(TORCH_FLAT[0], TORCH_FLAT[1], spot);
      light(spot, TORCH_REACH_M);
      return true;
    }
    return false;
  };
  for (const area of layout.rooms) {
    const lit = Math.max(1, Math.round((area.w * area.d) / 16));
    let done = 0;
    for (const [x, z] of quietCells(layout, area.storey, area.id))
      if (done < lit && (x + z) % 3 === 0 && torchOn(x, z, area.storey)) done++;
  }
  for (let level = 0; level < layout.storeys; level++) {
    let k = 0;
    for (let z = 0; z < CELLS; z++)
      for (let x = 0; x < CELLS; x++)
        if (layout.kind[level][at(x, z)] === CELL.CORRIDOR && k++ % 4 === 0) torchOn(x, z, level);
  }

  return {
    layout,
    models: out,
    rdbBlock: {
      position: 0,
      header: null,
      modelDataList: null,
      objectHeader: null,
      unknownObjectList: null,
      modelReferenceList: refs,
      objectRootList: [{ rootOffset: 0, rdbObjects: objects }],
    },
  };
}

/** The DFBlock a block family answers (formats/worldData/worldDataReplacement.js blockFromJson's RDB shape). */
export const forgeDfBlock = (name, index, position, rdbBlock) => ({
  position,
  index,
  name,
  servedName: name,
  type: BLOCK_TYPES.Rdb,
  fromWorldData: true,
  rmbBlock: null,
  rdbBlock,
  rdiBlock: null,
});

/** What a face's texture is, by its role, in a set (for a test and the lab). */
export const roleTexture = (set, role) => [set, ROLE[role]];
export { TILE_M };
