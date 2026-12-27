// THE HOME'S CARD TABLE, BAKED OUT OF spoffordj's "Poker Table".
//
//     node tools/bakePokerTable.mjs                     bakes the committed mesh
//     node tools/bakePokerTable.mjs --fbx=<download>    takes the mesh out of the author's FBX first
//
// The FBX is five megabytes, nearly all of it pictures the game does not wear, so the repository keeps its mesh
// alone: every corner and polygon as the author made them, with the credit the license asks for (SOURCE_MESH).
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { basename, dirname, resolve } from 'node:path';
import { readFbx, nodeAt, childNamed, property70 } from './fbxRead.mjs';
import { polygonsOf, blenderTessellate, layerReader } from './fbxMesh.mjs';
import { ROOT } from './shipBake.mjs';
import { isMain } from './lib/isMain.mjs';

export const SOURCE_MESH = 'src/assets/cardtable/source/pokerTable.mesh.json';
export const OUT_JSON = 'src/assets/cardtable/pokerTable.json';

/** Whose work the table is, and the terms it is carried under. */
export const CREDIT = Object.freeze({
  title: 'Poker Table',
  author: 'spoffordj',
  license: 'CC BY 4.0',
  licenseLink: 'https://creativecommons.org/licenses/by/4.0/',
  link: 'https://sketchfab.com/3d-models/poker-table-1a3b5e5169d4477ea5a057189d300bbf',
});

/** Where the author's picture is green cloth: right of this, and above this. Everything else on it is wood. */
const FELT_UV = Object.freeze({ u: 0.475, v: 0.5 });

/**
 * THE FIT, in metres. The table is as wide as six stools round it need, and its legs keep the author's proportions.
 * Its top does not: at this width it would be 21 cm deep, and a seated player's thighs would pass through it. So the
 * top is flattened, with the cloth at the height a seated player's hands rest and the rim a little over it.
 */
export const FIT = Object.freeze({ width: 1.6, felt: 0.785, rim: 0.82 });
/** The heights the fit is made between, in the author's units: the top's underside, the cloth, the rim. */
export const SOURCE_LEVELS = Object.freeze({ under: -0.125, felt: 0.125, rim: 0.4443 });

/** A triangle smaller than this (square metres) is a sliver of a polygon folded flat, and draws nothing. */
const SLIVER_M2 = 1e-7;

const round4 = (value) => Math.round(value * 1e4) / 1e4 + 0;
const subtract = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const lerp = (from, to, share) => from + (to - from) * share;

/** Twice a polygon's area along its normal, by Newell's sum: it holds for one that is not quite flat. */
function polygonNormal(corners) {
  const normal = [0, 0, 0];
  corners.forEach((a, i) => {
    const b = corners[(i + 1) % corners.length];
    normal[0] += (a[1] - b[1]) * (a[2] + b[2]);
    normal[1] += (a[2] - b[2]) * (a[0] + b[0]);
    normal[2] += (a[0] - b[0]) * (a[1] + b[1]);
  });
  return normal;
}

/**
 * The author's mesh out of the FBX, as SOURCE_MESH keeps it: every corner in the scene's units (right-handed, +y up),
 * the polygons as lists of corners, and which of them are cloth.
 * @param {Buffer} fbxBytes
 * @param {string} file the FBX's name
 */
export function pokerTableMesh(fbxBytes, file) {
  const objects = nodeAt(readFbx(fbxBytes).nodes, 'Objects').children;
  const models = objects.filter((o) => o.name === 'Model');
  const geometry = objects.find((o) => o.name === 'Geometry');
  if (models.length !== 1 || !geometry) throw new Error('the scene is not one mesh');
  for (const turned of ['Lcl Translation', 'Lcl Rotation', 'PreRotation'])
    if ((property70(models[0], turned) ?? []).some((v) => Number(v) !== 0)) throw new Error(`the mesh has a ${turned}`);
  const scale = (property70(models[0], 'Lcl Scaling') ?? [1, 1, 1]).map(Number);
  const polygons = polygonsOf(childNamed(geometry, 'PolygonVertexIndex').props[0]);
  const readUv = layerReader(childNamed(geometry, 'LayerElementUV'), 2, 'UV', 'UVIndex');
  const felt = [];
  let corner = 0;
  polygons.forEach((polygon, index) => {
    const uvs = polygon.map((vertex) => readUv(corner++, vertex, index));
    const middle = [0, 1].map((k) => uvs.reduce((sum, uv) => sum + uv[k], 0) / uvs.length);
    if (middle[0] > FELT_UV.u && middle[1] > FELT_UV.v) felt.push(index);
  });
  return {
    ...CREDIT,
    file,
    sha256: createHash('sha256').update(fbxBytes).digest('hex'),
    frame: "the author's scene: right-handed, +y up, the object's own scale applied",
    vertices: Array.from(childNamed(geometry, 'Vertices').props[0], (v, i) => round4(v * scale[i % 3])),
    polygons,
    felt,
  };
}

/** A height in the author's units, in metres over the floor. */
function fittedHeight(y, floor, unit) {
  const under = (SOURCE_LEVELS.under - floor) * unit;
  if (y <= SOURCE_LEVELS.under) return (y - floor) * unit;
  if (y <= SOURCE_LEVELS.felt)
    return lerp(under, FIT.felt, (y - SOURCE_LEVELS.under) / (SOURCE_LEVELS.felt - SOURCE_LEVELS.under));
  return lerp(FIT.felt, FIT.rim, (y - SOURCE_LEVELS.felt) / (SOURCE_LEVELS.rim - SOURCE_LEVELS.felt));
}

/** How far a set of corners reaches along `axis`: `[least, most]`. */
const reach = (corners, axis) => [
  Math.min(...corners.map((c) => c[axis])),
  Math.max(...corners.map((c) => c[axis])),
];

/**
 * THE BAKE: the author's mesh in, the game's out - metres, +y up, its middle over the origin and its feet on y = 0,
 * turned left-handed as the world is (x mirrored). The cloth is laid flat: a few of its corners stood proud of the
 * rest, and a card lies on one plane. `wood` and `felt` are triangles, three corners each into `vertices`, wound so
 * cross(b - a, c - a) points out of the table.
 * @param {ReturnType<typeof pokerTableMesh>} mesh
 */
export function bakePokerTable(mesh) {
  const source = Array.from({ length: mesh.vertices.length / 3 }, (_, i) => mesh.vertices.slice(i * 3, i * 3 + 3));
  const [spanX, spanY, spanZ] = [0, 1, 2].map((axis) => reach(source, axis));
  const unit = FIT.width / (spanX[1] - spanX[0]);
  const middle = [(spanX[0] + spanX[1]) / 2, (spanZ[0] + spanZ[1]) / 2];
  const cloth = new Set(mesh.felt.flatMap((index) => mesh.polygons[index]));
  const vertices = source.map(([x, y, z], i) =>
    [
      -(x - middle[0]) * unit,
      cloth.has(i) ? FIT.felt : fittedHeight(y, spanY[0], unit),
      (z - middle[1]) * unit,
    ].map(round4),
  );
  const isFelt = new Set(mesh.felt);
  const triangles = { wood: [], felt: [] };
  mesh.polygons.forEach((polygon, index) => {
    const outward = polygonNormal(polygon.map((v) => source[v]));
    const out = [-outward[0], outward[1], outward[2]];
    const corners = polygon.map((v) => vertices[v]);
    for (const [i, j, k] of blenderTessellate(corners)) {
      const normal = cross(subtract(corners[j], corners[i]), subtract(corners[k], corners[i]));
      if (Math.hypot(...normal) / 2 < SLIVER_M2) continue;
      const wound = dot(normal, out) < 0 ? [i, k, j] : [i, j, k];
      triangles[isFelt.has(index) ? 'felt' : 'wood'].push(...wound.map((c) => polygon[c]));
    }
  });
  const clothCorners = [...cloth].map((v) => vertices[v]);
  const [clothX, clothZ] = [0, 2].map((axis) => reach(clothCorners, axis));
  return {
    ...CREDIT,
    changes: 'scaled to 1.6 m, its top flattened, its cloth laid flat, its pictures replaced',
    bake: 'tools/bakePokerTable.mjs',
    source: SOURCE_MESH,
    frame: "metres, left-handed: +y up, the feet on y = 0, the table's middle over the origin",
    feltY: FIT.felt,
    feltHalf: round4(Math.min(-clothX[0], clothX[1], -clothZ[0], clothZ[1])),
    vertices: vertices.flat(),
    wood: triangles.wood,
    felt: triangles.felt,
  };
}

/** A JSON file as both are written: a key a line, each list on its key's own line. */
export const listJson = (record) =>
  `{\n${Object.entries(record)
    .map(([key, value]) => `  ${JSON.stringify(key)}: ${JSON.stringify(value)}`)
    .join(',\n')}\n}\n`;

if (isMain(import.meta.url)) {
  const fbx = process.argv.find((a) => a.startsWith('--fbx='))?.slice('--fbx='.length);
  const meshFile = resolve(ROOT, SOURCE_MESH);
  if (fbx) {
    mkdirSync(dirname(meshFile), { recursive: true });
    writeFileSync(meshFile, listJson(pokerTableMesh(readFileSync(resolve(fbx)), basename(fbx))));
  }
  const baked = bakePokerTable(JSON.parse(readFileSync(meshFile, 'utf8')));
  writeFileSync(resolve(ROOT, OUT_JSON), listJson(baked));
  console.log(
    `${OUT_JSON}: ${baked.wood.length / 3} triangles of wood, ${baked.felt.length / 3} of felt; ` +
      `the felt reaches ${baked.feltHalf} m from the middle, ${baked.feltY} m up`,
  );
}
