// Block layout as the JS client builds a scene from it: src/world/rdbLayout.js (layoutRdbBlock), rmbLayout.js
// (layoutRmbBlock, buildGroundTilemap), rmbFlats.js (collectBlockFlats, scaledBillboardSize), locationLayout.js
// (layoutLocation), meshReader.js (dfMeshToModel), climateSwaps.js (applyClimate) and dungeon/dungeonTextures.js
// (applyTextureTable). Every module here imports in Node: none of them needs a browser or WebGL; only the scene hosts
// that upload the result do (scenes/dungeonContext.js, scenes/exterior.js), and their few lines of placement maths
// (the RDB flats' centred base, the block origins) are repeated here and named.
//
// Recorded:
// - `blocks`: for EVERY RDB and RMB block in BLOCKS.BSA, an FNV-1a over its placed models (id + f32 matrix), its
//   flats (archive, record, f32 position) and, for an RMB, its ground tiles - so the Rust layout matches on all of them.
// - `detail`: for the gate's blocks, each placed model's id, its matrix hash and its textures after the scene's remap,
//   each flat's key, position and drawn size, the ground tiles, the start marker, the lights; and each used model's
//   dfMeshToModel arrays (hashes of positions, normals, UVs over the real texture sizes, indices).
// - `town`: Arkbridge (Daggerfall, 2x2 blocks) laid out by layoutLocation, the same records per block.
import { BlocksFile } from '../../../src/formats/blocksFile.js';
import { Arch3dFile } from '../../../src/formats/arch3dFile.js';
import { TextureFile } from '../../../src/formats/textureFile.js';
import { DFPalette } from '../../../src/formats/dfPalette.js';
import { MapsFile } from '../../../src/formats/mapsFile.js';
import { layoutRdbBlock } from '../../../src/world/rdbLayout.js';
import { layoutRmbBlock } from '../../../src/world/rmbLayout.js';
import { collectBlockFlats, scaledBillboardSize } from '../../../src/world/rmbFlats.js';
import { layoutLocation } from '../../../src/world/locationLayout.js';
import { dfMeshToModel } from '../../../src/world/meshReader.js';
import { applyClimate, getNatureArchive, getTerrainGroundArchive, SEASON } from '../../../src/world/climateSwaps.js';
import { applyTextureTable, DEFAULT_TEXTURE_TABLE } from '../../../src/world/dungeon/dungeonTextures.js';
import { collectDungeonLights } from '../../../src/world/dungeon/dungeonLights.js';
import { fnv, readArena2 } from './_util.mjs';

// Privateer's Hold's starting block (the JS ?dungeon scene's default dungeon) and one of its plain blocks; a tavern
// block of Arkbridge.
const GATE_RDB = ['S0000999.RDB', 'B0000009.RDB'];
const GATE_RMB = ['TVRNAS03.RMB'];
// A lone block has no location: the climate is temperate summer (Daggerfall's), the dungeon table DFU's default.
const TEMPERATE = { climateType: 300, groundArchive: 302, natureArchive: 504 };

const f32 = (a) => fnv(new Float32Array(a));

export default function (arena2) {
  const blocks = new BlocksFile();
  if (!blocks.load(readArena2(arena2, 'BLOCKS.BSA'))) throw new Error('BLOCKS.BSA did not load');
  const arch = new Arch3dFile();
  if (!arch.load(readArena2(arena2, 'ARCH3D.BSA'))) throw new Error('ARCH3D.BSA did not load');
  const palette = new DFPalette();
  palette.load(readArena2(arena2, 'ART_PAL.COL'), 'ART_PAL.COL');
  const textures = new Map();
  const texture = (archive) => {
    if (!textures.has(archive)) {
      const name = `TEXTURE.${String(archive).padStart(3, '0')}`;
      const t = new TextureFile();
      let ok = false;
      try {
        ok = t.load(readArena2(arena2, name), name, palette);
      } catch {
        ok = false;
      }
      textures.set(archive, ok ? t : null);
    }
    return textures.get(archive);
  };
  // The layout's door pass reads a model's door planes only (scenes/dungeonContext.js's unit-size pre-pass).
  const unitModels = new Map();
  const getModel = (id) => {
    if (!unitModels.has(id)) {
      const i = arch.getRecordIndex(id);
      unitModels.set(id, i === -1 ? { doors: [] } : dfMeshToModel(arch.getMesh(i), () => ({ width: 1, height: 1 })));
    }
    return unitModels.get(id);
  };
  const size = (archive, record) => {
    const t = texture(archive);
    if (!t || record >= t.recordCount) return null;
    const s = scaledBillboardSize(t.getSize(record), t.getScale(record));
    return [s.w, s.h];
  };

  const rdb = (dfBlock) => {
    // A lone block is shown as a dungeon's starting block: its exit door stands (dungeonLayout.js passes isStartingBlock).
    const l = layoutRdbBlock(dfBlock, dfBlock.index, true, getModel);
    const models = [...l.placements, ...l.actionDoors].map((p) => ({ id: p.modelIdNum, m: f32(p.matrix) }));
    // dungeonContext.js: an RDB flat pivots at its centre; the batch stands it half its height lower.
    const flats = l.flats.map((f) => {
      const s = size(f.archive, f.record);
      return { key: `${f.archive}_${f.record}`, p: f32([f.x, s ? f.y - s[1] / 2 : f.y, f.z]), size: s && f32(s) };
    });
    const start = l.startMarkers[0] ?? null;
    return { l, models, flats, start: start && [start.x, start.y, start.z] };
  };
  const rmb = (dfBlock, natureArchive, ox = 0, oz = 0) => {
    const l = layoutRmbBlock(dfBlock);
    const models = l.models.map((p) => {
      const m = Float32Array.from(p.matrix);
      m[12] += ox; // exterior.js: a block's models stand at its origin
      m[14] += oz;
      return { id: p.modelIdNum, m: fnv(m) };
    });
    const flats = collectBlockFlats(dfBlock, natureArchive)
      .filter((f) => !f.editor)
      .map((f) => ({ key: `${f.archive}_${f.record}`, p: f32([f.x + ox, f.y, f.z + oz]), size: (() => { const s = size(f.archive, f.record); return s && f32(s); })() }));
    const tiles = l.groundTiles.flat().map((t) => [t.record, t.rotated ? 1 : 0, t.flipped ? 1 : 0]);
    return { l, models, flats, tiles };
  };
  const digest = (r) => fnv(new TextEncoder().encode(JSON.stringify([r.models, r.flats, r.tiles ?? null])));

  const all = [];
  for (let i = 0; i < blocks.count; i++) {
    const name = blocks.getBlockName(i);
    if (!/\.(RDB|RMB)$/.test(name)) continue;
    const b = blocks.getBlock(i);
    if (!b) continue;
    const r = name.endsWith('.RDB') ? rdb(b) : rmb(b, TEMPERATE.natureArchive);
    all.push({ name, models: r.models.length, flats: r.flats.length, hash: digest(r) });
  }

  // A model's arrays as the scene uploads them (texture sizes from the archives it names, before any remap).
  const meshes = {};
  const mesh = (id) => {
    if (meshes[id]) return;
    const i = arch.getRecordIndex(id);
    if (i === -1) return;
    const m = dfMeshToModel(arch.getMesh(i), (a, r) => {
      const t = texture(a);
      return t && r < t.recordCount ? { width: t.getWidth(r), height: t.getHeight(r) } : { width: 1, height: 1 };
    });
    meshes[id] = {
      positions: fnv(m.positions),
      normals: fnv(m.normals),
      uvs: fnv(m.uvs),
      indices: fnv(m.indices),
      draws: m.subMeshes.map((s) => [s.textureArchive, s.textureRecord, s.startIndex, s.primitiveCount]),
    };
  };
  const remapped = (id, remap) => {
    mesh(id);
    return meshes[id] ? meshes[id].draws.map(([a, r]) => [remap(a, r), r]) : [];
  };
  const dungeonRemap = (a) => applyTextureTable(a, DEFAULT_TEXTURE_TABLE, TEMPERATE.climateType);
  const climateRemap = (climateType) => (a, r) => applyClimate(a, r, climateType, SEASON.Summer);

  const detail = {};
  for (const name of GATE_RDB) {
    const b = blocks.getBlockByName(name);
    const r = rdb(b);
    detail[name] = {
      models: r.models.map((m) => ({ ...m, textures: remapped(m.id, dungeonRemap) })),
      flats: r.flats,
      start: r.start && f32(r.start),
      lights: collectDungeonLights(b).map((l) => f32([l.x, l.y, l.z, l.range])),
    };
  }
  const natureArchive = getNatureArchive(TEMPERATE.natureArchive, SEASON.Summer);
  for (const name of GATE_RMB) {
    const r = rmb(blocks.getBlockByName(name), natureArchive);
    const remap = climateRemap(TEMPERATE.climateType);
    detail[name] = { models: r.models.map((m) => ({ ...m, textures: remapped(m.id, remap) })), flats: r.flats, tiles: r.tiles };
  }

  const maps = new MapsFile();
  maps.load(readArena2(arena2, 'MAPS.BSA'), readArena2(arena2, 'CLIMATE.PAK'), readArena2(arena2, 'POLITIC.PAK'));
  const loc = maps.getLocationByName('Daggerfall', 'Arkbridge');
  const laid = layoutLocation(loc, maps, blocks);
  const townNature = getNatureArchive(loc.climate.natureArchive, SEASON.Summer);
  const town = {
    region: 'Daggerfall',
    name: 'Arkbridge',
    width: laid.width,
    height: laid.height,
    groundArchive: getTerrainGroundArchive(loc.climate, SEASON.Summer),
    natureArchive: townNature,
    climateType: loc.climate.climateType,
    blocks: laid.blocks.map((b) => {
      const r = rmb(b.dfBlock, townNature, b.originX, b.originZ);
      const remap = climateRemap(loc.climate.climateType);
      return { name: b.blockName, x: b.x, y: b.y, models: r.models.map((m) => ({ ...m, textures: remapped(m.id, remap) })), flats: r.flats, tiles: r.tiles };
    }),
  };

  // The pictures the gate blocks upload (dataPipeline.js uploadRecord): a model's opaque, a flat's cut at index 0.
  const rgba = {};
  const picture = (a, r, cut) => {
    const k = `${a}_${r}`;
    const t = texture(a);
    if (k in rgba || !t || r >= t.recordCount) return;
    rgba[k] = fnv(t.getColor32(t.getDFBitmap(r, 0), cut ? 0 : -1).colors);
  };
  for (const name of [...GATE_RDB, ...GATE_RMB]) {
    for (const m of detail[name].models) for (const [a, r] of m.textures) picture(a, r, false);
    for (const f of detail[name].flats) picture(...f.key.split('_').map(Number), true);
  }

  return { blocks: all, detail, town, meshes, rgba };
}
