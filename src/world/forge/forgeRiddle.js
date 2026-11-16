// @ts-check
// THE RIDDLE VAULT: the Forge's set piece for a block whose source stood a riddle - a figure or a stone that asks (DFU's
// ShowTextWithInput: its text TEXT.RSC Index + 5400, its answers the action system's table) and, answered, lifts the
// portcullis in every doorway of a small room. The vault holds treasure and no quest place, so a riddle left unanswered
// never shuts a quest away. The portcullis and the riddle stone are the Forge's own geometry; the stone takes each
// dungeon's own wall picture, as the Forge's walls do.
import { CELL, FORGE, FORGE_SIDES, forgeComponents } from './forgeGrid.js';
import { meshBuilder, DOORWAY_HALF_M, LINTEL_M } from './forgeMesh.js';
import { FORGE_ROLE } from './forgePictures.js';

/** The portcullis: as wide as a doorway and as high as its lintel, its bars and rails iron, lifted its own height in
 *  two seconds (the action system's units: 2.5 cm and twentieths of a second). */
export const GATE = Object.freeze({
  w: DOORWAY_HALF_M * 2,
  h: LINTEL_M,
  bar: 0.07,
  bars: 7,
  rails: [0.35, 1.6],
  iron: Object.freeze([0, 90]),
  rise: Math.round((LINTEL_M + 0.1) / 0.025),
  duration: 40,
});
/** How far across the corridor from a vault's first doorway its riddle stands, clear of the way through (m). */
export const RIDDLE_ASIDE_M = 1.05;
/** The riddle stone: a plinth, a pillar and a cap, in the dungeon's main wall picture. */
export const RIDDLE_STONE = Object.freeze({ plinth: [0.8, 0.25], pillar: [0.5, 1.1], cap: [0.7, 0.2] });

const CELLS = FORGE.grid;
const at = (x, z) => z * CELLS + x;

/** Would the block stay one walk with this room shut: its cells rock, nothing else on any storey cut off? Ways are
 *  routed through rooms, so a room can be the only way between two others.
 *  @param {any} layout @param {any} area */
export function sealsNothing(layout, area) {
  const kind = layout.kind.map((/** @type {Uint8Array} */ cells, /** @type {number} */ level) => {
    if (level !== area.storey) return cells;
    const shut = cells.slice();
    for (let i = 0; i < shut.length; i++) if (layout.room[level][i] === area.id) shut[i] = CELL.ROCK;
    return shut;
  });
  return forgeComponents({ ...layout, kind }).count === 1;
}

/**
 * The vault for a riddle: the smallest room (the first of equals) that is not the way in's nor in `avoid`, whose every
 * way out is a doorway onto a corridor, so a portcullis in each seals it, and whose sealing cuts no other part of the
 * block off - and those doorways, as the door law reads them ({ x, z, side, area }). Null when no room will do.
 * @param {any} layout @param {{ exitRoom?: number, avoid?: Set<number> }} [o]
 */
export function vaultOf(layout, { exitRoom = -1, avoid = new Set() } = {}) {
  let best = null;
  for (const area of layout.rooms) {
    if (area.id === exitRoom || avoid.has(area.id)) continue;
    const ways = [];
    let sealed = true;
    for (let z = area.z; z < area.z + area.d && sealed; z++)
      for (let x = area.x; x < area.x + area.w && sealed; x++) {
        if (layout.room[area.storey][at(x, z)] !== area.id) continue;
        for (let side = 0; side < 4; side++) {
          const nextX = x + FORGE_SIDES[side][0],
            nextZ = z + FORGE_SIDES[side][1];
          if (nextX < 0 || nextZ < 0 || nextX >= CELLS || nextZ >= CELLS) continue;
          const kind = layout.kind[area.storey][at(nextX, nextZ)];
          if (kind === CELL.CORRIDOR) ways.push({ x, z, side, area });
          else if (kind !== CELL.ROCK && layout.room[area.storey][at(nextX, nextZ)] !== area.id) sealed = false;
        }
      }
    if (!sealed || !ways.length) continue;
    if (best && area.w * area.d >= best.area.w * best.area.d) continue;
    if (sealsNothing(layout, area)) best = { area, ways };
  }
  return best;
}

/** A box's four sides and its top, by its corners' extents: x0..x1, y0..y1, z0..z1, in `tex`. */
export function box(mesh, tex, [x0, x1], [y0, y1], [z0, z1], top = true) {
  const uv = (wide, tall) => [
    [0, tall],
    [wide, tall],
    [wide, 0],
    [0, 0],
  ];
  const across = x1 - x0,
    deep = z1 - z0,
    high = y1 - y0;
  mesh.quad(
    tex,
    [
      [x0, y0, z1],
      [x1, y0, z1],
      [x1, y1, z1],
      [x0, y1, z1],
    ],
    [0, 0, 1],
    uv(across, high),
  );
  mesh.quad(
    tex,
    [
      [x1, y0, z0],
      [x0, y0, z0],
      [x0, y1, z0],
      [x1, y1, z0],
    ],
    [0, 0, -1],
    uv(across, high),
  );
  mesh.quad(
    tex,
    [
      [x0, y0, z0],
      [x0, y0, z1],
      [x0, y1, z1],
      [x0, y1, z0],
    ],
    [-1, 0, 0],
    uv(deep, high),
  );
  mesh.quad(
    tex,
    [
      [x1, y0, z1],
      [x1, y0, z0],
      [x1, y1, z0],
      [x1, y1, z1],
    ],
    [1, 0, 0],
    uv(deep, high),
  );
  if (top)
    mesh.quad(
      tex,
      [
        [x0, y1, z1],
        [x1, y1, z1],
        [x1, y1, z0],
        [x0, y1, z0],
      ],
      [0, 1, 0],
      uv(across, deep),
    );
}

/** The portcullis's model, in its own frame: x across from one jamb, y up, its bars about z = 0. */
export function gateModel() {
  const mesh = meshBuilder();
  const half = GATE.bar / 2;
  for (let k = 0; k < GATE.bars; k++) {
    const x = ((k + 0.5) * GATE.w) / GATE.bars;
    box(mesh, GATE.iron, [x - half, x + half], [0, GATE.h], [-half, half], false);
  }
  for (const y of GATE.rails) box(mesh, GATE.iron, [0, GATE.w], [y - half, y + half], [-half * 1.5, half * 1.5]);
  return mesh.model();
}

/** The riddle stone's model, its plinth's middle on the floor at the origin, its face to +z. */
export function riddleStoneModel() {
  const mesh = meshBuilder();
  const stone = [122, FORGE_ROLE.wall];
  const [plinthW, plinthH] = RIDDLE_STONE.plinth,
    [pillarW, pillarH] = RIDDLE_STONE.pillar,
    [capW, capH] = RIDDLE_STONE.cap;
  box(mesh, stone, [-plinthW / 2, plinthW / 2], [0, plinthH], [-plinthW / 2, plinthW / 2]);
  box(mesh, stone, [-pillarW / 2, pillarW / 2], [plinthH, plinthH + pillarH], [-pillarW / 2, pillarW / 2], false);
  box(mesh, stone, [-capW / 2, capW / 2], [plinthH + pillarH, plinthH + pillarH + capH], [-capW / 2, capW / 2]);
  return mesh.model();
}
