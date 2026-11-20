// The port's OWN blocks on the places past the Bay: what BLOCKS.BSA does not hold and the world-data door serves - the
// capitals' landmark blocks (world/tamrielCapitals.js, capitalModels.js installCapitals), the Imperial City's cells
// (world/imperialBlocks.js imperialBlockJson, imperialFabricBuildings.js), a walled town's wall carrier (TESW*,
// world/townWalls.js registerTownWall) and the open cell (TESAOPEN, world/townOutline.js).
//
// Their models are the port's procedural meshes (MeshBuilder: capitalImperial.js, capitalSolitude.js, capitalMournhold.js,
// imperialFabric*.js, townWalls.js townWallModel) and their pictures are painted (capitalModels.js capitalArt,
// urban/urbanArt.js). The Rust crate does NOT port those makers; so the JS's answer is BAKED to a cache OUTSIDE the repo
// (ownPath(): own.json + own.bin beside places.json), for the place pixels named below: each own block's RMB record as
// the door serves it, each custom model's arrays, each painted picture's texels. The Rust crate ports what comes after
// (dfo_scene::own): the block read back into an RmbBlock, laid by layout_rmb_block, its models placed, its pictures used.
//
// Recorded (fixture, hashes only): for each own block, layoutRmbBlock's models (id + f32 matrix), flats and ground tiles
// (as scene.mjs digests them); for each baked model, its arrays' hashes.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { MapsFile, getWorldClimateSettings } from '../../../src/formats/mapsFile.js';
import { BlocksFile } from '../../../src/formats/blocksFile.js';
import { Arch3dFile } from '../../../src/formats/arch3dFile.js';
import { TextureFile } from '../../../src/formats/textureFile.js';
import { DFPalette } from '../../../src/formats/dfPalette.js';
import { WoodsFile } from '../../../src/formats/woodsFile.js';
import { toColor32 } from '../../../src/formats/color32Order.js';
import { preloadTamrielTrace } from '../../../src/ui/tamrielTrace.js';
import { fitBayToPicture, setTamrielTrace } from '../../../src/world/tamriel/tamrielLand.js';
import { setTamrielFit } from '../../../src/world/tamriel/tamrielFrame.js';
import { isWaterPixel } from '../../../src/ui/overworldModel.js';
import { groundClimateIndex } from '../../../src/world/tamriel/tamrielGround.js';
import { isMainStoryDungeon } from '../../../src/world/dungeon/dungeonTextures.js';
import { arenaPixels } from '../../../src/world/arenaPlaces.js';
import { arenaTemplates, arenaTemplateOf, synthesizeArenaLocation } from '../../../src/world/arenaLocations.js';
import { capitalOnPixel, capitalBase, cityBlockNames, synthesizeCapitalLocation, imperialOutskirts } from '../../../src/world/tamrielCapitals.js';
import { outlineTownLocation, installTownOutline, townOutlineBlockJson } from '../../../src/world/townOutline.js';
import { standTownWall } from '../../../src/world/townWalls.js';
import { townClimateAt } from '../../../src/world/urban/townLook.js';
import { installWorldDataReplacement } from '../../../src/formats/worldData/worldDataReplacement.js';
import { installCapitals } from '../../../src/world/capitalModels.js';
import { installUrbanArt } from '../../../src/world/urban/urbanArt.js';
import { customModelFor, isClimateFreeModel } from '../../../src/world/customModels.js';
import { layoutRmbBlock } from '../../../src/world/rmbLayout.js';
import { collectBlockFlats } from '../../../src/world/rmbFlats.js';
import { dfMeshToModel } from '../../../src/world/meshReader.js';
import { placesPath } from './places.mjs';
import { fnv, readArena2 } from './_util.mjs';

/** The bake's two files: the Rust crate reads the same paths (dfo_scene::own::default_path). */
export const ownPath = () => join(dirname(placesPath()), 'own.json');
/** Moves when what the bake holds changes shape. */
const VERSION = 1;
/** The place pixels baked: the Imperial City (its centre and a slice of its fabric), Mournhold, Solitude and a walled Arena city-state. */
export const OWN_PIXELS = Object.freeze([[2069, 658], [2066, 660], [3293, 550], [1569, -430], [407, -259]]);

const f32 = (a) => fnv(new Float32Array(a));
/** A record as JSON, typed arrays as plain arrays. */
const plain = (v) => JSON.parse(JSON.stringify(v, (_, x) => (ArrayBuffer.isView(x) ? Array.from(x) : x)));

export default async function (arena2) {
  const bytes = (n) => readArena2(arena2, n);
  const pal = new DFPalette();
  pal.load(bytes('ART_PAL.COL'), 'ART_PAL.COL');
  const bay = new WoodsFile();
  if (!bay.load(bytes('WOODS.WLD'))) throw new Error('WOODS.WLD did not load');
  const maps = new MapsFile();
  maps.load(bytes('MAPS.BSA'), bytes('CLIMATE.PAK'), bytes('POLITIC.PAK'));
  const blocks = new BlocksFile();
  if (!blocks.load(bytes('BLOCKS.BSA'))) throw new Error('BLOCKS.BSA did not load');
  const arch = new Arch3dFile();
  if (!arch.load(bytes('ARCH3D.BSA'))) throw new Error('ARCH3D.BSA did not load');
  const texFiles = new Map();
  const texture = (archive) => {
    if (!texFiles.has(archive)) {
      const name = `TEXTURE.${String(archive).padStart(3, '0')}`;
      const t = new TextureFile();
      let ok = false;
      try {
        ok = t.load(bytes(name), name, pal);
      } catch {
        ok = false;
      }
      texFiles.set(archive, ok ? t : null);
    }
    return texFiles.get(archive);
  };
  const sizeOf = (a, r) => {
    const t = texture(a);
    return t && r < t.recordCount ? { width: t.getWidth(r), height: t.getHeight(r) } : { width: 1, height: 1 };
  };
  // the wall's model door reads Daggerfall's own wall pieces (ctx.classicModel, world/customModels.js's context)
  const ctx = { classicModel: (id) => { const i = arch.getRecordIndex(id); return i === -1 ? null : dfMeshToModel(arch.getMesh(i), sizeOf); } };

  // the world's frame, as places.mjs sets it
  const trace = await preloadTamrielTrace({ fetchBytes: async (n) => bytes(n), palette: pal, indexedDBRef: null });
  const fitAt = fitBayToPicture({ bayLand: (x, y) => !isWaterPixel(maps.getClimateIndex(x, y), bay.getHeightMapValue(x, y)), trace });
  setTamrielTrace(trace);
  setTamrielFit({ ox: fitAt.ox * fitAt.ppu, oy: fitAt.oy * fitAt.ppu, ppu: fitAt.ppu });

  // the door, as scenes/modWorldData.js opens it; the pictures caught as they register
  const pictures = new Map();
  const addTextures = (entries) => {
    for (const e of entries) if ((e.frame ?? 0) === 0 && (e.map ?? 'Albedo') === 'Albedo' && e.build) pictures.set(`${e.archive}_${e.record}`, e);
    return entries.length;
  };
  installWorldDataReplacement();
  installCapitals({ addTextures });
  installTownOutline();
  installUrbanArt({ addTextures });

  try {
    const rows = [];
    for (let r = 0; r < maps.regionCount; r++) {
      const reg = maps.getRegion(r);
      for (let i = 0; i < (reg?.locationCount ?? 0); i++) {
        const loc = maps.getLocation(r, i);
        if (loc) rows.push(loc);
      }
    }
    const climateAt = groundClimateIndex(maps.getClimateIndex.bind(maps));
    const look = (px, py) => townClimateAt(px, py, getWorldClimateSettings(climateAt(px, py))).climateType;
    const where = (px, py, climate, lookType) => {
      const regionIndex = maps.getRegionIndexAt(px, py);
      const settings = getWorldClimateSettings(climate);
      return { regionIndex, politic: 128 + regionIndex, climate: lookType == null ? settings : { ...settings, climateType: lookType } };
    };
    const blockOf = { classicOf: (name) => blocks.readClassicBlock(blocks.getBlockIndex(blocks.checkName(name))), servedOf: (name) => blocks.getBlockByName(name) };
    const capBase = capitalBase(rows, isMainStoryDungeon), capNames = cityBlockNames(rows);
    const arenaT = arenaTemplates(rows, isMainStoryDungeon);
    const locationAt = (px, py) => {
      const at = capitalOnPixel(px, py);
      if (at) return synthesizeCapitalLocation(at, { base: capBase, names: capNames, blockOf: (n) => blocks.getBlockByName(n), px, py, where: where(px, py, climateAt(px, py), at.k === 0 ? null : look(px, py)) });
      const p = arenaPixels().byPixel.get(`${px},${py}`);
      const template = p && arenaTemplateOf(arenaT, p);
      if (!template) return null;
      const loc = outlineTownLocation(synthesizeArenaLocation(template, p, where(px, py, climateAt(px, py), look(px, py))), blockOf, { round: imperialOutskirts(px, py) });
      // scenes/tamrielPlacesHost.js: a walled place's wall stood off its template's grid (no road reader: its template's gates)
      if (loc.outline?.walled) standTownWall(loc, template.exterior.exteriorData.blockNames, blockOf, townOutlineBlockJson);
      return loc;
    };

    const own = {}, models = {}, textures = {}, places = [], fixture = { places: [], blocks: {}, models: {} };
    const bin = [];
    let binLen = 0;
    const put = (typed) => {
      const b = new Uint8Array(typed.buffer, typed.byteOffset, typed.byteLength);
      const at = binLen;
      bin.push(b);
      binLen += b.byteLength;
      return [at, b.byteLength];
    };
    const wantPicture = (a, r) => {
      const key = `${a}_${r}`;
      if (textures[key] !== undefined) return;
      const e = pictures.get(key);
      textures[key] = null;
      return e ? key : undefined;
    };
    const pending = [];
    const classic = new Set(Array.from({ length: blocks.count }, (_, i) => blocks.getBlockName(i)));
    for (const [px, py] of OWN_PIXELS) {
      const loc = locationAt(px, py);
      if (!loc) throw new Error(`no place at ${px},${py}`);
      const ed = loc.exterior.exteriorData;
      places.push({ px, py, width: ed.width, height: ed.height, blockNames: ed.blockNames });
      fixture.places.push({ px, py, width: ed.width, height: ed.height, names: fnv(new TextEncoder().encode(JSON.stringify(ed.blockNames))) });
      for (const name of new Set(ed.blockNames)) {
        if (!name || own[name] || classic.has(name)) continue;
        const b = blocks.getBlockByName(name);
        if (!b?.rmbBlock) continue;
        own[name] = plain(b.rmbBlock);
        const l = layoutRmbBlock(b);
        const flats = collectBlockFlats(b, loc.climate.natureArchive).filter((f) => !f.editor);
        fixture.blocks[name] = {
          nature: loc.climate.natureArchive,
          models: l.models.length,
          hash: fnv(new TextEncoder().encode(JSON.stringify([
            l.models.map((p) => ({ id: p.modelIdNum, m: f32(p.matrix) })),
            flats.map((f) => ({ key: `${f.archive}_${f.record}`, p: f32([f.x, f.y, f.z]) })),
            l.groundTiles.flat().map((t) => [t.record, t.rotated ? 1 : 0, t.flipped ? 1 : 0]),
          ]))),
        };
        for (const f of flats) { const k = wantPicture(f.archive, f.record); if (k) pending.push(k); }
        for (const p of l.models) {
          const id = p.modelIdNum;
          if (models[id] !== undefined) continue;
          const m = customModelFor(id, ctx);
          models[id] = null;
          if (!m || !m.positions?.length) continue;
          const subMeshes = m.subMeshes.map((s) => [s.textureArchive, s.textureRecord, s.startIndex, s.primitiveCount]);
          models[id] = { positions: put(Float32Array.from(m.positions)), normals: put(Float32Array.from(m.normals)), uvs: put(Float32Array.from(m.uvs)), indices: put(Uint32Array.from(m.indices)), subMeshes, climateFree: isClimateFreeModel(id) };
          fixture.models[id] = { positions: fnv(Float32Array.from(m.positions)), normals: fnv(Float32Array.from(m.normals)), uvs: fnv(Float32Array.from(m.uvs)), indices: fnv(Uint32Array.from(m.indices)), subMeshes };
          for (const [a, r] of subMeshes) { const k = wantPicture(a, r); if (k) pending.push(k); }
          fixture.models[id].climateFree = isClimateFreeModel(id);
        }
      }
    }
    for (const key of pending) {
      const pic = await pictures.get(key).build();
      if (!pic) continue;
      const c = toColor32(pic);
      textures[key] = { width: c.width, height: c.height, cutout: pictures.get(key).cutout === true, rgba: put(Uint8Array.from(c.colors)) };
    }
    for (const k of Object.keys(textures)) if (!textures[k]) delete textures[k];
    for (const k of Object.keys(models)) if (!models[k]) delete models[k];

    const path = ownPath();
    mkdirSync(dirname(path), { recursive: true });
    const blob = new Uint8Array(binLen);
    let at = 0;
    for (const b of bin) { blob.set(b, at); at += b.byteLength; }
    writeFileSync(path.replace(/\.json$/, '.bin'), blob);
    writeFileSync(path, JSON.stringify({ version: VERSION, places, blocks: own, models, textures }));
    fixture.counts = { blocks: Object.keys(own).length, models: Object.keys(models).length, textures: Object.keys(textures).length, bytes: binLen };
    return fixture;
  } finally {
    setTamrielTrace(null);
  }
}
