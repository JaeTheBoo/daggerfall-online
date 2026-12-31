// THE GEM VEINS' ROCK, BAKED OUT OF Nicholas DaRocha's "Proptober Day 11: Iron Ore Vein".
//
//     node tools/bakeGemRock.mjs --glb=<download>
//
// The download is two and a half megabytes, nearly all of it pictures at a size Daggerfall never draws, so the
// repository keeps the mesh alone, with the credit the licence asks for. The seven gems' pictures of it are files of
// their own (public/art/gem-nodes/, src/systems/gemNodePictures.json).
import { readFileSync, writeFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { resolve } from 'node:path';
import { bakeGltf, readGltf } from '../src/poi/gltfImport.js';
import { listJson } from './bakePokerTable.mjs';
import { ROOT } from './shipBake.mjs';
import { isMain } from './lib/isMain.mjs';

export const OUT_JSON = 'src/assets/gemvein/gemRock.json';

/** Whose work the rock is, and the terms it is carried under. */
export const CREDIT = Object.freeze({
  title: 'Proptober Day 11: Iron Ore Vein',
  author: 'Nicholas DaRocha',
  license: 'CC BY 4.0',
  licenseLink: 'https://creativecommons.org/licenses/by/4.0/',
  link: 'https://sketchfab.com/3d-models/proptober-day-11-iron-ore-vein-3b71de02d90e48e5b11824da99c37ccf',
});

/** The places after the point a list is kept to. */
const PLACES = Object.freeze({ positions: 4, normals: 3, uvs: 5 });
/** @param {number} value @param {number} places */
const rounded = (value, places) => Math.round(value * 10 ** places) / 10 ** places + 0;

/**
 * THE BAKE: the author's scene in the game's frame (src/poi/gltfImport.js), its foot on y = 0. A picture is uploaded
 * bottom row first here and top row first in glTF, so v is turned over.
 * @param {Uint8Array} glb the download's bytes
 */
export function bakeGemRock(glb) {
  const parts = bakeGltf(readGltf(glb));
  const mesh = parts[0]?.mesh;
  if (parts.length !== 1 || !mesh) throw new Error('the scene is not one mesh');
  const heights = [...mesh.positions].filter((_, i) => i % 3 === 1);
  const foot = Math.min(...heights);
  return {
    ...CREDIT,
    changes: 'its foot set on the ground, its pictures scaled down and recoloured for each gem',
    bake: 'tools/bakeGemRock.mjs',
    sha256: createHash('sha256').update(glb).digest('hex'),
    frame: 'metres, left-handed: +y up, the foot on y = 0',
    positions: Array.from(mesh.positions, (v, i) => rounded(i % 3 === 1 ? v - foot : v, PLACES.positions)),
    normals: Array.from(mesh.normals, (v) => rounded(v, PLACES.normals)),
    uvs: Array.from(mesh.uvs, (v, i) => rounded(i % 2 === 1 ? 1 - v : v, PLACES.uvs)),
    indices: Array.from(mesh.indices),
  };
}

if (isMain(import.meta.url)) {
  const glb = process.argv.find((a) => a.startsWith('--glb='))?.slice('--glb='.length);
  if (!glb) throw new Error('node tools/bakeGemRock.mjs --glb=<the download>');
  const baked = bakeGemRock(new Uint8Array(readFileSync(resolve(glb))));
  writeFileSync(resolve(ROOT, OUT_JSON), listJson(baked));
  console.log(`${OUT_JSON}: ${baked.positions.length / 3} corners, ${baked.indices.length / 3} triangles`);
}
