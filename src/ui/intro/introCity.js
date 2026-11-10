// @ts-check
// THE IMPERIAL CITY, AS THE FILM DRAWS IT: the game's own city at its own scale. Its landmarks are the game's meshes, built
// by the game's builders (world/capitalImperial.js); Daggerfall's arena is its vendored model (the half that needs no
// ARENA2) where the game stands it; the streets are the far view's blocks as masses and, where the camera flies low,
// their buildings one by one, read off the baked set (introSet.js); the ground's tiles and the trees are the set's too.
// The front door runs before the data picker, so nothing here reads the player's ARENA2. Pure: built in the intro's
// worker (introBuildWorker.js), or on the page without one.
import {
  buildImperialTower,
  buildImperialPalace,
  buildPalaceWall,
  buildPalaceGardens,
  buildEmperorsTombs,
  buildCityWall,
  buildDistrictWalls,
  buildTempleOfTheOne,
  buildTalosStatue,
  buildNineDivines,
  buildImperialPrison,
  buildArcaneUniversity,
  buildWaterfront,
  buildTalosBridge,
} from '../../world/capitalImperial.js';
import { CAPITAL_ART } from '../../world/capitalShapes.js';
import { IMPERIAL } from '../../world/imperialCity.js';
import { IMPOSTOR_COLOURS } from '../../world/imperialImpostor.js';
import { decodeArenaModel } from '../../world/arena/arenaModel.js';
import { hash32 } from '../../world/blockHash.js';
import ARENA_INDEX from '../../../vendor/daggerfall-arena/Models/864102.json' with { type: 'json' };
import {
  unpackSet,
  setTreeAt,
  SET_WALLS,
  SET_ROOFS,
  BLOCK_COURT,
  BLOCK_GABLE,
  BLOCK_NEAR,
  ROOF_RIDGE_T,
  ROOF_FLAT,
  GROUND_WATER,
  GROUND_SAND,
  GROUND_GRASS,
  GROUND_STONE,
  GROUND_STREET,
} from './introSet.js';

export const SET_URL = new URL('../../assets/intro/imperialSet.bin', import.meta.url).href;
export const ARENA_BIN_URL = new URL('../../../vendor/daggerfall-arena/Models/864102.bin', import.meta.url).href;

/** The landmarks, in the order the film's mesh carries them (the arena follows them). */
export const INTRO_LANDMARKS = Object.freeze([
  buildImperialTower,
  buildImperialPalace,
  buildPalaceWall,
  buildPalaceGardens,
  buildEmperorsTombs,
  buildCityWall,
  buildDistrictWalls,
  buildTempleOfTheOne,
  buildTalosStatue,
  buildNineDivines,
  buildImperialPrison,
  buildArcaneUniversity,
  buildWaterfront,
  buildTalosBridge,
]);

/** The arena's pictures (Daggerfall's archives) as the film's materials: its castle stone the city's sandstone, its sand
 *  the ochre floor, its roofs terracotta, its wood timber, its doors dark. */
export const ARENA_MATERIAL = Object.freeze({
  109: CAPITAL_ART.sandstone,
  69: CAPITAL_ART.terracotta,
  171: CAPITAL_ART.timber,
  174: CAPITAL_ART.dark,
  350: CAPITAL_ART.timber,
});
/** The arena's floor (archive 109's record 4) is its sand. */
export const ARENA_SAND = CAPITAL_ART.ochre;
const arenaMaterial = (s) =>
  s.textureArchive === 109 && s.textureRecord === 4
    ? ARENA_SAND
    : (ARENA_MATERIAL[s.textureArchive] ?? CAPITAL_ART.wallStone);

/** Daggerfall's arena in the city's frame: its model space is DFU's (x east, y up, z north), stood at `at`. Each of its
 *  pictures gets vertices of its own, since the film paints a material a vertex and the model shares vertices between
 *  its sand and its walls. Null without its binary. @param {Uint8Array | null} bin @param {number[]} at */
export function introArena(bin, at) {
  if (!bin) return null;
  const m = decodeArenaModel(ARENA_INDEX, bin);
  const n = m.subMeshes.reduce((k, s) => k + s.primitiveCount * 3, 0);
  const positions = new Float32Array(n * 3),
    normals = new Float32Array(n * 3),
    uvs = new Float32Array(n * 2),
    indices = new Uint32Array(n),
    subMeshes = [];
  let o = 0;
  for (const s of m.subMeshes) {
    subMeshes.push({
      textureArchive: s.textureArchive,
      textureRecord: arenaMaterial(s),
      startIndex: o,
      primitiveCount: s.primitiveCount,
    });
    for (let k = 0; k < s.primitiveCount * 3; k++, o++) {
      const v = m.indices[s.startIndex + k];
      positions[o * 3] = m.positions[v * 3] + at[0];
      positions[o * 3 + 1] = m.positions[v * 3 + 1] + at[1];
      positions[o * 3 + 2] = at[2] - m.positions[v * 3 + 2];
      normals[o * 3] = m.normals[v * 3];
      normals[o * 3 + 1] = m.normals[v * 3 + 1];
      normals[o * 3 + 2] = -m.normals[v * 3 + 2];
      indices[o] = o;
    }
  }
  return { positions, normals, uvs, indices, subMeshes, doors: [] };
}

/** Every landmark merged into one mesh: positions and normals (metres, x east, y up, z south - the city's own frame,
 *  its middle on its ground), and each vertex's material - its picture's record (world/capitalShapes.js
 *  CAPITAL_ART), which the film's shader paints as that material. */
export function buildIntroLandmarks(builders = INTRO_LANDMARKS, extra = []) {
  const meshes = [...builders.map((b) => b()), ...extra.filter(Boolean)];
  let nv = 0,
    ni = 0;
  for (const m of meshes) {
    nv += m.positions.length / 3;
    ni += m.indices.length;
  }
  const positions = new Float32Array(nv * 3),
    normals = new Float32Array(nv * 3),
    material = new Uint8Array(nv),
    indices = new Uint32Array(ni);
  let v = 0,
    i = 0;
  for (const m of meshes) {
    positions.set(m.positions, v * 3);
    normals.set(m.normals, v * 3);
    for (const s of m.subMeshes) {
      for (let k = 0; k < s.primitiveCount * 3; k++) {
        const vi = m.indices[s.startIndex + k];
        indices[i + s.startIndex + k] = vi + v;
        material[v + vi] = s.textureRecord;
      }
    }
    v += m.positions.length / 3;
    i += m.indices.length;
  }
  return { positions, normals, material, indices };
}

/** The streets' wall and roof colours, by the set's indices - the game's far view's own (world/imperialImpostor.js). */
export const WALL_COLOURS = Object.freeze(SET_WALLS.map((w) => IMPOSTOR_COLOURS[w]));
export const ROOF_COLOURS = Object.freeze(SET_ROOFS.map((r) => IMPOSTOR_COLOURS[r]));

/** Floats a building carries: its four corners (x, z each), its eave, its roof's rise, its ridge's side (0 along its
 *  first edge, 1 along its second) and its look (wall * 8 + roof). */
export const BUILDING_FLOATS = 12;

const ridgeSide = (q) => (Math.hypot(q[2] - q[0], q[3] - q[1]) >= Math.hypot(q[4] - q[2], q[5] - q[3]) ? 0 : 1);

/**
 * THE STREETS' BUILDINGS: a block the camera passes high stands as the far view's masses (world/imperialFabric.js
 * fabricMasses - its ring as four runs round its court, or its row as one, each its buildings' middle height, its roof
 * ridged where most of theirs are, its rise a third of its depth as skylineModel's); one it passes low stands building by
 * building, each its own eave, ridge, wall and roof. Answers { buildings: Float32Array (BUILDING_FLOATS each), count,
 * masses, plots }.
 */
export function buildIntroBuildings(set) {
  const B = set.blocks,
    P = set.plots,
    out = [];
  let masses = 0;
  const push = (q, eave, rise, side, wall, roof) => out.push(...q, eave, rise, side, wall * 8 + roof);
  for (let i = 0; i < B.count; i++) {
    if (B.flags[i] & BLOCK_NEAR) {
      for (let j = B.plotStart[i]; j < B.plotStart[i] + B.plots[i]; j++) {
        const q = Array.from(P.corners.subarray(j * 8, j * 8 + 8));
        push(
          q,
          P.eave[j],
          P.roof[j] === ROOF_FLAT ? 0 : P.rise[j],
          P.roof[j] === ROOF_RIDGE_T ? 1 : 0,
          P.wall[j],
          P.roofTex[j],
        );
      }
      continue;
    }
    if (B.h[i] <= 0) continue;
    const C = B.corners.subarray(i * 8, i * 8 + 8),
      K = B.court.subarray(i * 8, i * 8 + 8);
    const runs =
      B.flags[i] & BLOCK_COURT
        ? [0, 1, 2, 3].map((e) => {
            const f = (e + 1) & 3;
            return [C[e * 2], C[e * 2 + 1], C[f * 2], C[f * 2 + 1], K[f * 2], K[f * 2 + 1], K[e * 2], K[e * 2 + 1]];
          })
        : [Array.from(C)];
    for (const q of runs) {
      const side = ridgeSide(q),
        l0 = Math.hypot(q[2] - q[0], q[3] - q[1]),
        l1 = Math.hypot(q[4] - q[2], q[5] - q[3]);
      push(q, B.h[i], B.flags[i] & BLOCK_GABLE ? Math.min(l0, l1) * 0.3 : 0, side, B.wall[i], B.roof[i]);
      masses++;
    }
  }
  return { buildings: new Float32Array(out), count: out.length / BUILDING_FLOATS, masses, plots: P.count };
}

/** Floats a tree carries: x, z, height, seed. */
export const TREE_FLOATS = 4;
/** The film's salt for its own picks (a tree's place on its tile, its height). */
const SALT = 0x1a74;
const rand = (a, b, c) => hash32(SALT, a | 0, b | 0, c | 0) / 4294967296;

/** THE TREES: one on every tile the set's mask holds (the game's own trees - the palace gardens', the isle's, the
 *  parks' and the courts'), set a little off its tile's centre. Float32Array of TREE_FLOATS each. */
export function buildIntroTrees(set) {
  const out = [],
    T = set.treeTile;
  for (let j = -set.treeR; j < set.treeR; j++)
    for (let i = -set.treeR; i < set.treeR; i++) {
      if (!setTreeAt(set, i, j)) continue;
      const s = rand(i, j, 3);
      out.push((i + 0.5) * T + (s - 0.5) * 3, (j + 0.5) * T + (rand(i, j, 4) - 0.5) * 3, 9 + s * 9, s);
    }
  return new Float32Array(out);
}

/** The ground as the renderer samples it: each tile one-hot over water, sand, grass and stone (RGBA; the land past the
 *  lake none), and a mask of the streets' paving. */
export function buildIntroGround(set) {
  const n = set.groundN * set.groundN,
    hot = new Uint8Array(n * 4),
    street = new Uint8Array(n);
  const channel = { [GROUND_WATER]: 0, [GROUND_SAND]: 1, [GROUND_GRASS]: 2, [GROUND_STONE]: 3, [GROUND_STREET]: 3 };
  for (let i = 0; i < n; i++) {
    const c = set.ground[i],
      k = channel[c];
    if (k !== undefined) hot[i * 4 + k] = 255;
    if (c === GROUND_STREET) street[i] = 255;
  }
  return { hot, street };
}

/** The Tower's girth as the lake's mirror reads it: runs of [from, to, radius at from, radius at to] up its rotunda,
 *  its dome, its shaft, its gallery, its crown and its spire (world/imperialCity.js IMPERIAL.tower). */
export function towerProfile(T = IMPERIAL.tower) {
  const dome = T.plinthH + T.domeH;
  return [
    [0, T.plinthH, T.plinthR, T.plinthR],
    [T.plinthH, dome, T.plinthR, T.shaftR0],
    [dome, T.shaftTop, T.shaftR0, T.shaftR1],
    [T.shaftTop, T.galleryTop, T.galleryR, T.galleryR],
    [T.galleryTop, T.crownTop, T.crownR0, T.crownR1],
    [T.crownTop, T.spireTop, T.crownR1, 0],
  ];
}

/** The whole city for the film, every array transferable, with the layout its renderer reads (so the page's own thread
 *  need not load the city's modules to draw what the worker built). @param {{ set: any, arenaBin?: Uint8Array | null }} a */
export function buildIntroCity({ set, arenaBin = null }) {
  const buildings = buildIntroBuildings(set),
    ground = buildIntroGround(set);
  return {
    landmarks: buildIntroLandmarks(INTRO_LANDMARKS, [introArena(arenaBin, set.arena)]),
    buildings: buildings.buildings,
    buildingCount: buildings.count,
    trees: buildIntroTrees(set),
    ground: ground.hot,
    street: ground.street,
    layout: {
      buildingFloats: BUILDING_FLOATS,
      treeFloats: TREE_FLOATS,
      groundSpan: set.groundSpan,
      groundN: set.groundN,
      walls: WALL_COLOURS.map((c) => [...c]),
      roofs: ROOF_COLOURS.map((c) => [...c]),
      tower: towerProfile(),
      wall: [IMPERIAL.cityWall.r, IMPERIAL.cityWall.h],
    },
  };
}

/** Fetch the set and the arena and build the city. A set that will not load fails the build; an arena that will not
 *  is a city without it. */
export async function loadIntroCity(fetcher = globalThis.fetch?.bind(globalThis)) {
  const bytes = async (url) => {
    const r = await fetcher(url);
    if (!r?.ok) throw new Error(`${url}: ${r?.status ?? 'no answer'}`);
    return new Uint8Array(await r.arrayBuffer());
  };
  const [set, arenaBin] = await Promise.all([
    bytes(SET_URL).then(unpackSet),
    bytes(ARENA_BIN_URL).catch((error) => {
      console.warn('[intro] the arena did not load:', error.message);
      return null;
    }),
  ]);
  return buildIntroCity({ set, arenaBin });
}

/** Every buffer of a built city - what the worker transfers instead of copying. */
export function introCityTransfers(city) {
  const L = city.landmarks;
  return [
    L.positions.buffer,
    L.normals.buffer,
    L.material.buffer,
    L.indices.buffer,
    city.buildings.buffer,
    city.trees.buffer,
    city.ground.buffer,
    city.street.buffer,
  ];
}
