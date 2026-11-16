// THE FORGE'S BLOCK: a block's layout (forgeGrid.js) and meshes (forgeMesh.js) made into the RDB block every reader
// already knows (world/rdbLayout.js): its storeys' models, Daggerfall's markers (archive 199) on its floors, a torch and
// its light along its walls, its type's scenery and traps (forgeScenery.js), and in the way-in block an exit door of
// its own. Markers stand at a foe marker's height over the floor and never on a cell that meets a corridor, so a
// doorway stays clear. The people the source block stood (forgePeople.js) stand in its greatest room, which no foe
// shares. Pure: the same spec, the same block, the same model ids, on every client.
import { RDB_RESOURCE_TYPES, BLOCK_TYPES, ROTATION_DIVISOR } from '../../formats/blocksFile.js';
import { trs } from '../mat4.js';
import { GLOBAL_SCALE, DOOR_TYPE } from '../meshReader.js';
import { modelNone, flatOf, lightNone, lightRadiusOf, actionNone } from '../dungeon/curatedBlocks.js';
import { ACTION_FLAGS, TRIGGER_FLAGS, RDB_ACTION_AXES } from '../rdbLayout.js';
import { laneRandom } from '../dungeon/plan/seedLanes.js';
import {
  FORGE,
  CELL,
  FORGE_SIDES,
  DEFAULT_STYLE,
  forgeBlockLayout,
  forgeLayoutError,
  openingCell,
} from './forgeGrid.js';
import { forgeMeshes, meshBuilder, DOORWAY_HALF_M, JAMB_DEPTH_M, LINTEL_M } from './forgeMesh.js';
import { vaultOf, gateModel, riddleStoneModel, GATE, RIDDLE_ASIDE_M } from './forgeRiddle.js';
import { trapPlateModel } from './forgeScenery.js';

/** A marker's height over its floor (m), a torch's, and its reach. */
export const MARK_M = 0.8;
export const TORCH_M = 2.1;
export const TORCH_REACH_M = 8;
/** The editor's records (archive 199) a Forge block lays, and the torch flat its walls carry (TEXTURE.210). */
export const FORGE_MARK = Object.freeze({
  start: 10,
  enter: 8,
  foe: 15,
  fixed: 16,
  treasure: 19,
  questSpawn: 11,
  questItem: 18,
});
export const TORCH_FLAT = Object.freeze([210, 16]);
/** Daggerfall's exit-door picture (TEXTURE.095, world/meshReader.js DUNGEON_EXIT_DOORS) and the door's size (m). */
export const FORGE_EXIT_TEXTURE = Object.freeze([95, 0]);
export const FORGE_EXIT_W = 1.4;
export const FORGE_EXIT_H = 2.4;
/** How far a scenery flat stands from its cell's middle toward the wall it is against (m). */
export const SCENERY_TO_WALL_M = 0.7;
/** A room's scenery: one flat for this many of its cells, and at least one. */
export const SCENERY_CELLS = 10;
/** A block's tries at a trap, each at its type's share. */
export const TRAP_TRIES = 2;
/** A block's tries at a sound layout before its simplest form stands. */
export const FORGE_TRIES = 16;
/** A doorway's door: under its lintel, its hinge (the model's origin, as Daggerfall's doors swing round theirs) half its
 *  thickness off the jamb so it never turns into it, as wide as the gap left; its faces Daggerfall's door picture
 *  (TEXTURE.074) and plank edge (TEXTURE.000). */
const DOOR_T = 0.1; // its hinge's inset then a whole number of the layout's 2.5 cm units
export const DOOR = Object.freeze({
  w: DOORWAY_HALF_M * 2 - DOOR_T,
  h: LINTEL_M - 0.05,
  t: DOOR_T,
  face: [74, 2],
  edge: [0, 45],
});
/** The share of a type's doorways a door stands in, and of those the share locked (low locks, picked or bashed). */
export const DOOR_SHARE = 0.5;
export const LOCKED_SHARE = 0.2;
/** A picture laid once over a whole face, bottom left first, as Daggerfall's own door faces are. */
const WHOLE = Object.freeze([
  [0, -1],
  [1, -1],
  [1, 0],
  [0, 0],
]);

/** The door's model, in its own frame: x across from the hinge, y up, its thickness about z = 0. */
export function doorModel() {
  const mesh = meshBuilder();
  const { w, h: high, t: thick } = DOOR;
  const half = thick / 2;
  const face = (tex, normal, corners) => mesh.quad(tex, corners, normal, WHOLE);
  face(
    DOOR.face,
    [0, 0, 1],
    [
      [0, 0, half],
      [w, 0, half],
      [w, high, half],
      [0, high, half],
    ],
  );
  face(
    DOOR.face,
    [0, 0, -1],
    [
      [w, 0, -half],
      [0, 0, -half],
      [0, high, -half],
      [w, high, -half],
    ],
  );
  face(
    DOOR.edge,
    [-1, 0, 0],
    [
      [0, 0, -half],
      [0, 0, half],
      [0, high, half],
      [0, high, -half],
    ],
  );
  face(
    DOOR.edge,
    [1, 0, 0],
    [
      [w, 0, half],
      [w, 0, -half],
      [w, high, -half],
      [w, high, half],
    ],
  );
  face(
    DOOR.edge,
    [0, 1, 0],
    [
      [0, high, half],
      [w, high, half],
      [w, high, -half],
      [0, high, -half],
    ],
  );
  return mesh.model();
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

/** The layout for a spec: its own seed, then sub-seeds, then the simplest form - one small room a storey. A sound
 *  layout is one walk, and a way-in block's has a place for its exit door. With `vault`, a spec that asks a riddle
 *  takes the first sound layout with a room to seal, else the first sound one. */
export function soundLayout(spec, { vault = false } = {}) {
  const asks = vault && (spec.riddles ?? []).length > 0;
  let sound = null;
  for (let k = 0; k < FORGE_TRIES; k++) {
    const block = forgeBlockLayout({ ...spec, seed: (spec.seed + k * 0x9e3779b1) >>> 0 });
    if (forgeLayoutError(block) || (spec.start && !exitSpot(block))) continue;
    if (!asks || riddleVault(block, spec.start ? exitSpot(block) : null)) return block;
    sound ??= block;
  }
  return sound ?? forgeBlockLayout({ ...spec, style: { ...DEFAULT_STYLE, rooms: [1, 1], roomCells: [3, 3] } });
}

/** A layout's riddle vault: only where a room besides the way in's is left for the quest places, people and foes. */
const riddleVault = (layout, exit) =>
  layout.rooms.length - (exit ? 1 : 0) >= 2 ? vaultOf(layout, { exitRoom: exit?.room }) : null;

/** A room's own cells on a storey. */
function roomCells(block, level, roomId) {
  const out = [];
  const area = block.rooms[roomId];
  for (let z = area.z; z < area.z + area.d; z++)
    for (let x = area.x; x < area.x + area.w; x++) if (block.room[level][at(x, z)] === roomId) out.push([x, z]);
  return out;
}

/** Room cells of a storey a marker may take: inside a room, no side meeting a corridor or a stair. */
function quietCells(block, level, roomId) {
  const out = [];
  const area = block.rooms[roomId];
  for (let z = area.z; z < area.z + area.d; z++)
    for (let x = area.x; x < area.x + area.w; x++) {
      if (block.room[level][at(x, z)] !== roomId) continue;
      const busy = FORGE_SIDES.some(([dx, dz]) => {
        const k = block.kind[level][at(x + dx, z + dz)];
        return k === CELL.CORRIDOR || k === CELL.STAIR;
      });
      if (!busy) out.push([x, z]);
    }
  return out;
}

/** An exit door: a quad on a cell's rock side, facing into the cell, with its door record. Answers the model. */
function exitDoorModel(x, z, side, level) {
  const [dx, dz] = FORGE_SIDES[side];
  const y = floorY(level);
  const centreX = x * CELL_M + CELL_M / 2 + dx * (CELL_M / 2 - 0.02),
    centreZ = z * CELL_M + CELL_M / 2 + dz * (CELL_M / 2 - 0.02);
  const half = FORGE_EXIT_W / 2;
  const a = [centreX - dz * half, y, centreZ + dx * half],
    b = [centreX + dz * half, y, centreZ - dx * half];
  const corners = [a, b, [b[0], y + FORGE_EXIT_H, b[2]], [a[0], y + FORGE_EXIT_H, a[2]]];
  const normal = [-dx, 0, -dz];
  const mesh = meshBuilder();
  mesh.quad(FORGE_EXIT_TEXTURE, corners, normal, WHOLE);
  const toXyz = (point) => ({ x: point[0], y: point[1], z: point[2] });
  return {
    ...mesh.model(),
    doors: [
      {
        index: 0,
        type: DOOR_TYPE.DUNGEON_EXIT,
        vert0: toXyz(corners[0]),
        vert1: toXyz(corners[1]),
        vert2: toXyz(corners[2]),
        normal: { x: normal[0], y: 0, z: normal[2] },
      },
    ],
  };
}

/** The way-in's exit door: on a storey-0 room's cell with rock behind it, the quiet cells first and the room's own cells
 *  after, each nearest its room's middle; null where no room cell meets rock (soundLayout tries the next seed). */
export function exitSpot(block) {
  for (const quiet of [true, false])
    for (const area of block.rooms) {
      if (area.storey !== 0) continue;
      const midX = area.x + (area.w - 1) / 2,
        midZ = area.z + (area.d - 1) / 2;
      const cells = quiet ? quietCells(block, 0, area.id) : roomCells(block, 0, area.id);
      cells.sort(
        (a, b) => Math.abs(a[0] - midX) + Math.abs(a[1] - midZ) - (Math.abs(b[0] - midX) + Math.abs(b[1] - midZ)),
      );
      for (const [x, z] of cells)
        for (let side = 0; side < 4; side++) {
          const nextX = x + FORGE_SIDES[side][0],
            nextZ = z + FORGE_SIDES[side][1];
          if (
            nextX >= 0 &&
            nextZ >= 0 &&
            nextX < CELLS &&
            nextZ < CELLS &&
            block.kind[0][at(nextX, nextZ)] === CELL.ROCK
          )
            return { x, z, side, room: area.id };
        }
    }
  return null;
}

/** The room a block's people stand in: its greatest by its bounds but the way in's and `avoid` (a riddle's vault), the
 *  first of equals - the first room when no other will do. */
export function courtRoom(layout, exitRoom, avoid = -1) {
  const others = layout.rooms.filter((room) => room.id !== exitRoom && room.id !== avoid);
  if (!others.length) return layout.rooms[0] ?? null;
  return others.reduce((best, room) => (room.w * room.d > best.w * best.d ? room : best));
}

/**
 * THE BLOCK. `spec`: the layout's (`seed`, `storeys`, `openings`, `style`), `start` (the way-in block) and `people`
 * (forgePeople.js); `sets` and `alt` (forgeMesh.js), `models(storey)` the model id each storey's mesh takes and
 * `exitModel` the exit door's. Answers `{ layout, models: [[id, model], ...], rdbBlock }` - the block's RDB record, its
 * objects positioned from 1.
 */
export function forgeBlockRecord(
  spec,
  {
    models,
    exitModel,
    doorModelId = null,
    gateModelId = null,
    stoneModelId = null,
    plateModelId = null,
    sets,
    alt,
  } = {},
) {
  const layout = soundLayout(spec, { vault: gateModelId != null });
  const meshes = forgeMeshes(layout, { sets, alt });
  const rng = laneRandom((spec.seed ^ 0x51ed270b) >>> 0);
  const refs = [],
    objects = [],
    out = [];
  let pos = 1;
  const object = (type, xyz, resources) => {
    const placed = {
      position: pos,
      next: 0,
      previous: 0,
      index: pos,
      xPos: xyz[0],
      yPos: xyz[1],
      zPos: xyz[2],
      type,
      resourceOffset: 0,
      resources,
    };
    pos++;
    objects.push(placed);
    return placed;
  };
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

  // the way in, or this block's own start marker (its water level rides the first one, rdbLayout.js); every marker on
  // quiet floor, the quest places first so the foes never crowd them out
  const exit = spec.start ? exitSpot(layout) : null;
  const taken = new Set(exit ? [`0:${exit.x}:${exit.z}`] : []);
  // the riddle vault (forgeRiddle.js): a room its riddle's portcullises seal, holding no quest place, person or foe
  const riddle = (spec.riddles ?? [])[0] ?? null;
  const vault = riddle && gateModelId != null ? riddleVault(layout, exit) : null;
  const shut = vault ? vault.area.id : -1;
  const pick = (level, roomId, loose = false, shared = false) => {
    const cells = loose ? roomCells(layout, level, roomId) : quietCells(layout, level, roomId);
    const free = shared ? cells : cells.filter(([x, z]) => !taken.has(`${level}:${x}:${z}`));
    if (!free.length) return null;
    const [x, z] = free[Math.floor(rng.next() * free.length)];
    taken.add(`${level}:${x}:${z}`);
    return [x, z];
  };
  /** A free quiet cell of the first room from `from` on that has one, and its room; `loose`, then any free room cell,
   *  and last any room cell at all, shared with another marker (a cramped block keeps its quest places). Never the
   *  vault, nor the room `avoid`. */
  const pickAny = (from, loose = false, avoid = -1) => {
    const passes = loose
      ? [
          [false, false],
          [true, false],
          [true, true],
        ]
      : [[false, false]];
    for (const [anyCell, shared] of passes)
      for (let k = 0; k < layout.rooms.length; k++) {
        const area = layout.rooms[(from + k) % layout.rooms.length];
        if (area.id === shut || area.id === avoid) continue;
        const cell = pick(area.storey, area.id, anyCell, shared);
        if (cell) return { cell, area };
      }
    return null;
  };
  const markAt = (record, found, extra = {}) =>
    found && flat(199, record, centre(found.cell[0], found.cell[1], found.area.storey, MARK_M), extra);
  // a castle's block says so on its start marker, as Daggerfall's palace blocks do (world/rdbLayout.js castleBlock)
  const startMark = spec.castle ? { magnitude: 1 } : {};
  if (exit) {
    model(exitModel, exitDoorModel(exit.x, exit.z, exit.side, 0));
    const [dx, dz] = FORGE_SIDES[exit.side];
    const inFront = [exit.x * CELL_M + CELL_M / 2 - dx * 0.4, MARK_M, exit.z * CELL_M + CELL_M / 2 - dz * 0.4];
    flat(199, FORGE_MARK.start, inFront, startMark);
    flat(199, FORGE_MARK.enter, inFront);
  } else markAt(FORGE_MARK.start, pickAny(0), startMark);
  [FORGE_MARK.questSpawn, FORGE_MARK.questSpawn, FORGE_MARK.questItem, FORGE_MARK.questItem].forEach((record, k) =>
    markAt(record, pickAny(k, true)),
  );
  const people = spec.people ?? [];
  const court = people.length ? courtRoom(layout, exit?.room, shut) : null;
  for (const person of people) {
    const found = pickAny(layout.rooms.indexOf(court), true);
    if (!found) continue;
    flat(person.flat[0], person.flat[1], centre(found.cell[0], found.cell[1], found.area.storey, person.lift), {
      flags: person.flags,
      magnitude: person.magnitude,
      soundIndex: person.sound,
      factionOrMobileId: person.faction,
      action: person.action,
      position: person.seed,
      nextObjectOffset: 0,
    });
  }
  // the foes the source block named by kind, through its rooms from the one after the court's; the way-in room only
  // where no other room has a floor for them
  const first = court ? (layout.rooms.indexOf(court) + 1) % layout.rooms.length : 0;
  const fixedAt = (from) => pickAny(from, true, exit?.room ?? -1) ?? pickAny(from, true);
  (spec.foes ?? []).forEach(([mobile, flags, sound, action], k) =>
    markAt(FORGE_MARK.fixed, fixedAt((first + k) % layout.rooms.length), {
      factionOrMobileId: mobile,
      flags,
      soundIndex: sound,
      action,
    }),
  );
  layout.rooms.forEach((area, k) => {
    const level = area.storey;
    const foes =
      area.id === exit?.room || area === court || area.id === shut
        ? 0
        : Math.max(1, Math.round((area.w * area.d) / 10));
    for (let i = 0; i < foes; i++) {
      const cell = pick(level, area.id);
      if (cell) flat(199, FORGE_MARK.foe, centre(cell[0], cell[1], level, MARK_M));
    }
    if (k % 2 === 1) {
      const cell = pick(level, area.id);
      if (cell) flat(199, FORGE_MARK.treasure, centre(cell[0], cell[1], level, MARK_M));
    }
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
            const [dx, dz] = FORGE_SIDES[side];
            if (area.id !== shut && layout.kind[area.storey][at(x + dx, z + dz)] === CELL.CORRIDOR)
              ways.push({ x, z, side, area });
          }
        }
    const perCell = new Map();
    for (const way of ways) {
      const [dx, dz] = FORGE_SIDES[way.side];
      const key = `${way.area.storey}:${way.x + dx}:${way.z + dz}`;
      perCell.set(key, (perCell.get(key) ?? 0) + 1);
    }
    let ref = -1;
    for (const way of ways) {
      const [dx, dz] = FORGE_SIDES[way.side];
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
      const inset = DOORWAY_HALF_M - DOOR.t / 2;
      const hinge = [
        edgeX - acrossX * inset + (dx * JAMB_DEPTH_M) / 2,
        floorY(way.area.storey),
        edgeZ - acrossZ * inset + (dz * JAMB_DEPTH_M) / 2,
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

  // the vault's treasure, its portcullises - one a doorway, chained - and its riddle beside the first, in the corridor
  if (vault) {
    for (let k = 0; k < 2; k++) {
      const cell = pick(vault.area.storey, shut) ?? pick(vault.area.storey, shut, true);
      if (cell) flat(199, FORGE_MARK.treasure, centre(cell[0], cell[1], vault.area.storey, MARK_M));
    }
    out.push([gateModelId, gateModel()]);
    refs.push({ modelId: String(gateModelId), modelIdNum: gateModelId, description: 'GAT' });
    const gateRef = refs.length - 1;
    const gates = vault.ways.map((way) => {
      const [dx, dz] = FORGE_SIDES[way.side];
      const acrossX = -dz,
        acrossZ = dx;
      const edgeX = way.x * CELL_M + CELL_M / 2 + (dx * CELL_M) / 2,
        edgeZ = way.z * CELL_M + CELL_M / 2 + (dz * CELL_M) / 2;
      const corner = [
        edgeX - acrossX * DOORWAY_HALF_M + (dx * JAMB_DEPTH_M) / 2,
        floorY(way.area.storey),
        edgeZ - acrossZ * DOORWAY_HALF_M + (dz * JAMB_DEPTH_M) / 2,
      ];
      return object(RDB_RESOURCE_TYPES.Model, units(corner), {
        modelResource: {
          ...modelNone(),
          modelIndex: gateRef,
          yRotation: yRotationFor(acrossX, acrossZ),
          actionResource: {
            ...actionNone(),
            flags: ACTION_FLAGS.Translation,
            axis: RDB_ACTION_AXES.PositiveY,
            magnitude: GATE.rise,
            duration: GATE.duration,
          },
        },
        flatResource: flatOf(0, 0),
        lightResource: lightNone(),
      });
    });
    gates.forEach((gate, k) => {
      gate.resources.modelResource.actionResource.nextObjectOffset = gates[k + 1]?.position ?? -1;
    });
    const [first] = vault.ways;
    const [dx, dz] = FORGE_SIDES[first.side];
    const corridorX = first.x + dx,
      corridorZ = first.z + dz,
      level = first.area.storey;
    const spot = [
      corridorX * CELL_M + CELL_M / 2 - dz * RIDDLE_ASIDE_M,
      floorY(level),
      corridorZ * CELL_M + CELL_M / 2 + dx * RIDDLE_ASIDE_M,
    ];
    if (riddle.figure)
      flat(riddle.figure[0], riddle.figure[1], [spot[0], spot[1] + riddle.lift, spot[2]], {
        flags: riddle.flags,
        factionOrMobileId: riddle.faction,
        magnitude: riddle.magnitude,
        soundIndex: riddle.index,
        action: ACTION_FLAGS.ShowTextWithInput,
        nextObjectOffset: gates[0].position,
      });
    else if (stoneModelId != null) {
      out.push([stoneModelId, riddleStoneModel()]);
      refs.push({ modelId: String(stoneModelId), modelIdNum: stoneModelId, description: 'RDL' });
      object(RDB_RESOURCE_TYPES.Model, units(spot), {
        modelResource: {
          ...modelNone(),
          modelIndex: refs.length - 1,
          yRotation: yRotationFor(-dz, dx),
          soundIndex: riddle.index,
          triggerFlagStartingLock: TRIGGER_FLAGS.Direct,
          actionResource: {
            ...actionNone(),
            flags: ACTION_FLAGS.ShowTextWithInput,
            nextObjectOffset: gates[0].position,
          },
        },
        flatResource: flatOf(0, 0),
        lightResource: lightNone(),
      });
    }
  }

  // a torch and its light on a wall of each room - its quiet cells first, any of its cells if none will do - and of every
  // fourth corridor cell; never on a block's open edge (an opening's way through) or over the exit door
  const isWall = (x, z, level, side) => {
    const nextX = x + FORGE_SIDES[side][0],
      nextZ = z + FORGE_SIDES[side][1];
    if (exit && level === 0 && x === exit.x && z === exit.z && side === exit.side) return false;
    if (nextX >= 0 && nextZ >= 0 && nextX < CELLS && nextZ < CELLS)
      return layout.kind[level][at(nextX, nextZ)] === CELL.ROCK;
    return !layout.openings.some(
      (gap) => gap.storey === level && gap.side === side && openingCell(gap.side, gap.cell).join() === `${x},${z}`,
    );
  };
  const torchOn = (x, z, level) => {
    for (let side = 0; side < 4; side++) {
      if (!isWall(x, z, level, side)) continue;
      const [dx, dz] = FORGE_SIDES[side];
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
    for (const [x, z] of roomCells(layout, area.storey, area.id)) if (done === 0 && torchOn(x, z, area.storey)) done++;
  }
  for (let level = 0; level < layout.storeys; level++) {
    let k = 0;
    for (let z = 0; z < CELLS; z++)
      for (let x = 0; x < CELLS; x++)
        if (layout.kind[level][at(x, z)] === CELL.CORRIDOR && k++ % 4 === 0) torchOn(x, z, level);
  }

  // the type's scenery (forgeScenery.js), on a lane of its own: in each room but the court, a flat for every
  // SCENERY_CELLS of its cells, each on a free quiet cell against a wall and moved toward it
  const scenery = spec.scenery ?? [];
  const sceneRng = laneRandom((spec.seed ^ 0x5ce7e2a1) >>> 0);
  for (const area of scenery.length ? layout.rooms : []) {
    if (people.length && area === court) continue;
    const level = area.storey;
    const against = quietCells(layout, level, area.id).flatMap(([x, z]) => {
      const side = [0, 1, 2, 3].find((wall) => isWall(x, z, level, wall));
      return side === undefined || taken.has(`${level}:${x}:${z}`) ? [] : [[x, z, side]];
    });
    const want = Math.max(1, Math.round(roomCells(layout, level, area.id).length / SCENERY_CELLS));
    for (let n = 0; n < want && against.length; n++) {
      const [x, z, side] = against.splice(Math.floor(sceneRng.next() * against.length), 1)[0];
      taken.add(`${level}:${x}:${z}`);
      const [archive, record, lift] = scenery[Math.floor(sceneRng.next() * scenery.length)];
      const [dx, dz] = FORGE_SIDES[side];
      const spot = [x * CELL_M + CELL_M / 2, floorY(level) + lift, z * CELL_M + CELL_M / 2];
      flat(archive, record, [spot[0] + dx * SCENERY_TO_WALL_M, spot[1], spot[2] + dz * SCENERY_TO_WALL_M]);
    }
  }

  // the type's traps: TRAP_TRIES times, each by its share, a pressure plate in a passage - a corridor cell between two
  // others in a line, no side meeting a room, a stair or the block's edge, and none beside another; never in the way-in
  // block or a castle's
  const trap = spec.trap;
  if (trap && plateModelId != null && !spec.start && !spec.castle) {
    const passage = (level, x, z) => {
      if (x < 1 || z < 1 || x >= CELLS - 1 || z >= CELLS - 1 || layout.kind[level][at(x, z)] !== CELL.CORRIDOR)
        return false;
      const kinds = FORGE_SIDES.map(([dx, dz]) => layout.kind[level][at(x + dx, z + dz)]);
      const run = (a, b) => kinds[a] === CELL.CORRIDOR && kinds[b] === CELL.CORRIDOR;
      const rock = (a, b) => kinds[a] === CELL.ROCK && kinds[b] === CELL.ROCK;
      return (run(0, 2) && rock(1, 3)) || (run(1, 3) && rock(0, 2));
    };
    const cells = [];
    for (let level = 0; level < layout.storeys; level++)
      for (let z = 1; z < CELLS - 1; z++)
        for (let x = 1; x < CELLS - 1; x++) if (passage(level, x, z)) cells.push([x, z, level]);
    let ref = -1;
    for (let n = 0; n < TRAP_TRIES && cells.length; n++) {
      if (sceneRng.next() >= trap.share) continue;
      const [x, z, level] = cells[Math.floor(sceneRng.next() * cells.length)];
      for (let i = cells.length - 1; i >= 0; i--)
        if (cells[i][2] === level && Math.abs(cells[i][0] - x) + Math.abs(cells[i][1] - z) <= 1) cells.splice(i, 1);
      if (ref < 0) {
        out.push([plateModelId, trapPlateModel()]);
        refs.push({ modelId: String(plateModelId), modelIdNum: plateModelId, description: 'TRP' });
        ref = refs.length - 1;
      }
      object(RDB_RESOURCE_TYPES.Model, units([x * CELL_M + CELL_M / 2, floorY(level), z * CELL_M + CELL_M / 2]), {
        modelResource: {
          ...modelNone(),
          modelIndex: ref,
          triggerFlagStartingLock: TRIGGER_FLAGS.Collision01,
          actionResource: { ...actionNone(), flags: trap.flag, axis: sceneRng.int(trap.bite[0], trap.bite[1]) },
        },
        flatResource: flatOf(0, 0),
        lightResource: lightNone(),
      });
    }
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
