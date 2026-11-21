// Whole dungeons, dungeons past the Bay and building interiors as the JS client lays them out: src/world/smallerDungeons.js
// (dungeonLocationFor, generateSmallerDungeon, generateMediumDungeon), dungeon/curatedSplice.js (the curated slot),
// dungeon/dungeonLayout.js (layoutDungeon), tamrielDungeons.js (lairTemplates, lairPools, lairPick, lairLayout,
// synthesizeLairLocation), rdbLayout.js (doors, actions, markers), staticDoors.js, interior/interiorLayout.js
// (layoutInterior) and interior/interiorLights.js (collectInteriorLights). Every module here imports in Node.
//
// Recorded (hashes are FNV-1a; a matrix is hashed as its Float32Array, every other number as a Float64Array):
// - `plans`: for EVERY MAPS.BSA dungeon, its block list at each size (online, small, medium) - names and cells.
// - `dungeons`: a few dungeons laid whole by layoutDungeon at their online size: per block its models, action doors
//   (lock, loadID, overlap verdict), actions, static doors, flats, lights, markers and water; the texture table.
// - `lairs`: lairs past the Bay (west and east of it) laid out from their templates' pools, the same records.
// - `interiors`: for EVERY RMB subrecord with an interior, a hash of layoutInterior's output; for the gate's tavern
//   block each record in detail with its lights (point and range hashed, intensity and colour plain), and the block's building doors.
// A curated block is laid as curatedBlockOf makes it of its base, under its own index (as dungeon/curatedInstall.js
// installs it on the world-data door, which this reader has not).
import { BlocksFile } from '../../../src/formats/blocksFile.js';
import { Arch3dFile } from '../../../src/formats/arch3dFile.js';
import { TextureFile } from '../../../src/formats/textureFile.js';
import { DFPalette } from '../../../src/formats/dfPalette.js';
import { MapsFile, getWorldClimateSettings } from '../../../src/formats/mapsFile.js';
import { dfMeshToModel } from '../../../src/world/meshReader.js';
import { layoutDungeon } from '../../../src/world/dungeon/dungeonLayout.js';
import { isMainStoryDungeon } from '../../../src/world/dungeon/dungeonTextures.js';
import { CURATED_RECORDS } from '../../../src/world/dungeon/curatedRecords.js';
import { curatedBlockOf, curatedBlockName, CURATED_BLOCK_INDEX } from '../../../src/world/dungeon/curatedBlocks.js';
import {
  dungeonLocationFor,
  generateSmallerDungeon,
  generateMediumDungeon,
} from '../../../src/world/smallerDungeons.js';
import {
  lairTemplates,
  lairPools,
  lairPick,
  lairLayout,
  lairBlockCount,
  lairCellOf,
  lairPlaceId,
  synthesizeLairLocation,
  LAIR_TYPES,
} from '../../../src/world/tamrielDungeons.js';
import { getStaticDoors } from '../../../src/world/staticDoors.js';
import { layoutInterior } from '../../../src/world/interior/interiorLayout.js';
import { collectInteriorLights } from '../../../src/world/interior/interiorLights.js';
import { scaledBillboardSize } from '../../../src/world/rmbFlats.js';
import { layoutRmbBlock } from '../../../src/world/rmbLayout.js';
import { fnv, readArena2 } from './_util.mjs';

const f32 = (a) => fnv(new Float32Array(a));
const f64 = (a) => fnv(new Float64Array(a));
const text = (v) => fnv(new TextEncoder().encode(JSON.stringify(v)));
// Dungeons laid in detail: the main story's first (whole), and dungeons of each online size.
const DETAIL = [
  ['Daggerfall', "Privateer's Hold"],
  ['Wayrest', 'Woodborne Hall'],
];
const DETAIL_PER_SIZE = 2;
// Lairs: a world pixel west of the Bay (Hammerfell's coast) and one east of it (Morrowind), each a kind.
const LAIRS = [
  { px: -120, py: 300, kind: 4, worldClimate: 226 },
  { px: 1400, py: 250, kind: 10, worldClimate: 231 },
];
const INTERIOR_BLOCK = 'TVRNAS03.RMB';

export default function (arena2) {
  const blocks = new BlocksFile();
  if (!blocks.load(readArena2(arena2, 'BLOCKS.BSA'))) throw new Error('BLOCKS.BSA did not load');
  const arch = new Arch3dFile();
  if (!arch.load(readArena2(arena2, 'ARCH3D.BSA'))) throw new Error('ARCH3D.BSA did not load');
  const palette = new DFPalette();
  palette.load(readArena2(arena2, 'ART_PAL.COL'), 'ART_PAL.COL');
  const maps = new MapsFile();
  maps.load(readArena2(arena2, 'MAPS.BSA'), readArena2(arena2, 'CLIMATE.PAK'), readArena2(arena2, 'POLITIC.PAK'));
  // The layouts read a model's door planes and positions only (dungeonContext.js's unit-size pre-pass).
  const models = new Map();
  const getModel = (id) => {
    if (!models.has(id)) {
      const i = arch.getRecordIndex(id);
      models.set(id, i === -1 ? null : dfMeshToModel(arch.getMesh(i), () => ({ width: 1, height: 1 })));
    }
    return models.get(id);
  };
  const doorModel = (id) => getModel(id) ?? { doors: [] };

  const doorRow = (d) => [
    f32(d.matrix),
    f64([d.doorType, d.blockIndex, d.recordIndex, d.doorIndex, d.centre.x, d.centre.y, d.centre.z, d.normal.x, d.normal.y, d.normal.z, d.size.x, d.size.y, d.size.z]),
  ];
  const actionRow = (position, a) =>
    a && [
      position,
      a.description,
      f64([a.index, a.duration, a.magnitude, a.axisRaw, a.triggerFlag, a.actionFlag, a.isFlat ? 1 : 0, a.rotation.x, a.rotation.y, a.rotation.z, a.translation.x, a.translation.y, a.translation.z, a.nextObject, a.previousObject]),
    ];
  const point = (m) => (m ? f64([m.x, m.y, m.z]) : null);

  // The curated blocks made of their bases (see the header).
  const made = new Map(CURATED_RECORDS.map((r) => [CURATED_BLOCK_INDEX + r.n, [curatedBlockName(r.n), r]]));
  const curatedFile = Object.create(blocks, {
    getBlockIndex: { value: (name) => [...made].find(([, [n]]) => n === name)?.[0] ?? blocks.getBlockIndex(name) },
    getBlock: {
      value: (i) =>
        made.has(i) ? curatedBlockOf(blocks.readClassicBlock(blocks.getBlockIndex(made.get(i)[1].base)), made.get(i)[1]) : blocks.getBlock(i),
    },
  });
  const planRows = (loc) => loc.dungeon.blocks.map((b) => [b.blockName, b.x, b.z, b.isStartingBlock ? 1 : 0]);
  const laidDungeon = (loc) => {
    const d = layoutDungeon(loc, curatedFile, doorModel);
    return {
      plan: planRows(loc),
      table: d.textureTable,
      start: point(d.startMarker),
      enter: point(d.enterMarker),
      blocks: d.blocks.map((b, i) => {
        const l = b.layout;
        return {
          name: loc.dungeon.blocks[i].blockName, // the plan's name, a curated block's own
          origin: [b.originX, b.originZ],
          models: text([...l.placements, ...l.actionDoors].map((p) => [p.modelIdNum, f32(p.matrix)])),
          doors: text(l.actionDoors.map((d) => [d.position, d.loadID, d.startingLockValue ?? null, d.disabled ? 1 : 0])),
          actions: text([
            ...l.placements.map((p) => actionRow(p.position, p.action)),
            ...l.actionDoors.map((p) => actionRow(p.position, p.action)),
            ...l.flats.map((f) => actionRow(f.position, f.action)),
          ]),
          exitDoors: text(l.exitDoors.map(doorRow)),
          flats: text(l.flats.map((f) => [f.archive, f.record, f64([f.x, f.y, f.z])])),
          water: [l.waterLevel, l.castleBlock ? 1 : 0],
          start: point(l.startMarkers[0]),
          enter: point(l.enterMarkers[0]),
        };
      }),
    };
  };

  // Every dungeon's plans.
  const rows = [];
  for (let r = 0; r < maps.regionCount; r++) {
    const reg = maps.getRegion(r);
    for (let i = 0; i < (reg?.locationCount ?? 0); i++) {
      const loc = maps.getLocation(r, i);
      if (loc) rows.push(loc);
    }
  }
  const plans = [];
  const bySize = { small: [], medium: [], full: [] };
  for (const loc of rows) {
    if (!loc.hasDungeon) continue;
    const online = dungeonLocationFor(loc, { online: true });
    const main = isMainStoryDungeon(loc.mapTableData.mapId);
    plans.push({
      region: loc.regionIndex,
      location: loc.locationIndex,
      online: text(planRows(online)),
      small: main ? null : text(planRows(generateSmallerDungeon(loc))),
      medium: main ? null : text(planRows(generateMediumDungeon(loc))),
    });
    const size = online.dungeon.smaller ? 'small' : online.dungeon.medium ? 'medium' : 'full';
    if (loc.dungeon.blocks.length > 8 && bySize[size].length < DETAIL_PER_SIZE) bySize[size].push(loc);
  }

  const dungeons = [];
  const detail = [...DETAIL.map(([r, n]) => maps.getLocationByName(r, n)), ...bySize.small, ...bySize.medium, ...bySize.full];
  for (const loc of detail) {
    dungeons.push({ region: loc.regionIndex, location: loc.locationIndex, name: loc.name, ...laidDungeon(dungeonLocationFor(loc, { online: true })) });
  }

  // Lairs past the Bay.
  const templates = lairTemplates(rows, isMainStoryDungeon);
  const pools = lairPools(templates);
  const lairs = LAIRS.map(({ px, py, kind, worldClimate }) => {
    const c = lairCellOf(px, py);
    // lairPick's template half: rates that always stand this kind.
    const pick = lairPick(new Map([[worldClimate, [[kind, 1]]]]), templates, worldClimate, c);
    const dungeonType = pick.template.mapTableData.dungeonType;
    const planned = lairLayout(pools.get(dungeonType), lairBlockCount(pick.template), lairPlaceId(c));
    const loc = synthesizeLairLocation(pick.template, { c, px, py, type: kind, name: 'lair', blocks: planned }, { climate: getWorldClimateSettings(worldClimate) });
    const built = dungeonLocationFor(loc, { online: true });
    return { px, py, kind, worldClimate, c, template: pick.template.mapTableData.mapId >>> 0, mapId: lairPlaceId(c), lairPlan: planRows(loc), curated: built.curated ?? null, ...laidDungeon(built) };
  });

  // Interiors.
  const textures = new Map();
  const texture = (archive) => {
    if (!textures.has(archive)) {
      const name = `TEXTURE.${String(archive).padStart(3, '0')}`;
      const t = new TextureFile();
      textures.set(archive, t.load(readArena2(arena2, name), name, palette) ? t : null);
    }
    return textures.get(archive);
  };
  const interiorRows = (l) => ({
    placements: text(l.placements.map((p) => [p.modelIdNum, p.objectType, f32(p.matrix)])),
    actionDoors: text(l.actionDoors.map((d) => [d.modelIdNum, f32(d.matrix), d.openRotation])),
    flats: text(l.flats.map((f) => [f.archive, f.record, f64([f.x, f.y, f.z])])),
    markers: text(l.markers.map((m) => [m.type, f64([m.x, m.y, m.z])])),
    doors: text(l.doors.map(doorRow)),
    spawns: text(l.spawnPoints.map((p) => f64(p))),
  });
  const interiors = [];
  for (let i = 0; i < blocks.count; i++) {
    const name = blocks.getBlockName(i);
    if (!name.endsWith('.RMB')) continue;
    const b = blocks.getBlock(i);
    if (!b?.rmbBlock) continue;
    b.rmbBlock.subRecords.forEach((sub, ri) => {
      if (!sub?.interior?.header?.num3dObjectRecords) return;
      interiors.push({ name, record: ri, hash: text(Object.values(interiorRows(layoutInterior(b, i, ri, getModel)))) });
    });
  }
  const t210 = texture(210);
  const lightSize = (record) => {
    const s = scaledBillboardSize(t210.getSize(record), t210.getScale(record));
    return { w: s.w, h: s.h };
  };
  const tavern = blocks.getBlockByName(INTERIOR_BLOCK);
  const tavernIndex = blocks.getBlockIndex(INTERIOR_BLOCK);
  const interiorDetail = tavern.rmbBlock.subRecords
    .map((sub, ri) => {
      if (!sub?.interior?.header?.num3dObjectRecords) return null;
      const l = layoutInterior(tavern, tavernIndex, ri, getModel);
      const lights = collectInteriorLights(l.flats, lightSize).map((li) => [f64([li.x, li.y, li.z, li.range]), li.intensity, ...li.color]);
      return { record: ri, ...interiorRows(l), lights };
    })
    .filter(Boolean);
  // The tavern block's building doors (exterior.js): each subrecord's exterior models' doors, block-local.
  const laidRmb = layoutRmbBlock(tavern);
  const buildingDoors = laidRmb.models
    .filter((p) => p.recordIndex !== undefined)
    .flatMap((p) => getStaticDoors(doorModel(p.modelIdNum), tavernIndex, p.recordIndex, p.matrix) ?? [])
    .map(doorRow);

  const curated = CURATED_RECORDS.map((r) => ({ n: r.n, base: r.base, types: r.types }));
  return { plans, dungeons, lairs, interiors, interiorDetail: { block: INTERIOR_BLOCK, records: interiorDetail, buildingDoors }, curated };
}
