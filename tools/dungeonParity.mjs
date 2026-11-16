#!/usr/bin/env node
// THE DUNGEON PARITY CENSUS: the dungeons the world lays - the Bay's at three sizes, spawned dungeons and lairs past the
// Bay - each forged as the world lays it and in Daggerfall's blocks as `forge: false` does, built in Node by the game's
// own laws, one SHA-256 digest a stage of what it laid. A change that says it moves no dungeon proves it here; one that
// means to move a stage names the digest that moved. The digests say whether two runs laid the same thing, no more.
//   ARENA2_PATH=… node tools/dungeonParity.mjs [--every N]       the census (every Nth dungeon of each corpus), printed
//   ARENA2_PATH=… node tools/dungeonParity.mjs --check | --write against, or into, tools/dungeonParity.json
//   ARENA2_PATH=… node tools/dungeonParity.mjs --one "Daggerfall" "Privateer's Hold"   one dungeon's digests, both ways
import { readFileSync, writeFileSync } from 'node:fs';
import { isMain } from './lib/isMain.mjs';
import { loadData } from './climbDungeonProbe.mjs';
import { hostModelReader, hostFireCollider, layoutHearths, hostFlatSize } from './dungeonFireProbe.mjs';
import { everyDungeon } from './delveSiteProbe.mjs';
import { layoutDungeon } from '../src/world/dungeon/dungeonLayout.js';
import { collectDungeonEnemies, dungeonPlace } from '../src/characters/dungeonEnemies.js';
import { collectDungeonLights } from '../src/world/dungeon/dungeonLights.js';
import { colliderFireProbe, dungeonFirePlan, fireLayoutInputs } from '../src/world/dungeon/dungeonFires.js';
import { colliderSiteProbe, delveSitePlan } from '../src/world/dungeon/delveSites.js';
import { delvePlanHash } from '../src/net/delve/delveLaw.js';
import { colliderFloraProbe, dungeonFloraPlan, floraDoors } from '../src/world/dungeon/dungeonFlora.js';
import { generateSmallerDungeon, generateMediumDungeon } from '../src/world/smallerDungeons.js';
import { isMainStoryDungeon } from '../src/world/dungeon/dungeonTextures.js';
import { lairTemplates, lairPools, lairLayout, lairBlockCount, synthesizeLairLocation, lairPlaceId } from '../src/world/tamrielDungeons.js';
import { spawnTemplates, pickTemplate, synthesizeDungeonLocation } from '../src/world/spawnedDungeons.js';
import { dungeonPlanOf, planHash, layoutDigest, dungeonPrint, planJson } from '../src/world/dungeon/plan/dungeonPlan.js';
import { sha256Hex } from '../src/world/dungeon/plan/sha256.js';
import { withDfSeed } from '../src/world/dungeon/plan/seedLanes.js';
import { Place } from '../src/systems/quest/place.js';
import { RDB_SIDE } from '../src/world/rdbLayout.js';
import { forgeLocation, forgeTakes, isForgeModel } from '../src/world/forge/forgeDungeon.js';
import { customModelFor } from '../src/world/customModels.js';
import { installWorldDataReplacement, bindWorldDataBlocks } from '../src/formats/worldData/worldDataReplacement.js';

/** The committed digests. */
export const PARITY_FILE = 'tools/dungeonParity.json';
/** The player levels the random foes are drawn at: the bottom of the table, its middle and its top band. */
export const FOE_LEVELS = Object.freeze([1, 10, 20]);
/** The stages, in the order the build runs them. */
export const STAGES = Object.freeze(['plan', 'layout', 'print', 'markers', 'quest', 'foes', 'lights', 'water', 'fires', 'flora', 'delve']);

const r3 = (v) => Math.round((Number(v) || 0) * 1000);
const seedOf = (loc) => (loc?.dungeon?.recordElement?.header?.locationId ?? 0) >>> 0;

/** The quest machine's own marker enumeration (place.js), run on its real body with a bare marker for its one helper. */
const QUEST_MARKER_OF = { _createQuestMarker: (markerType, flatPosition, dungeonX, dungeonZ, markerID) => ({ markerType, flatPosition, dungeonX, dungeonZ, markerID }) };
const byRow = (a, b) => (a.join(',') < b.join(',') ? -1 : a.join(',') > b.join(',') ? 1 : 0);

/**
 * The quest markers two ways: as the quest machine enumerates them off the raw blocks, and as the layout laid them
 * (199.11 and 199.18, their LoadID, their block's address). Answers the machine's rows and whether the two agree.
 */
export function questMarkersBothWays(loc, blocksFile, laid) {
  const qm = Place.prototype._enumerateDungeonQuestMarkersOf.call(QUEST_MARKER_OF, { getBlock: (n) => blocksFile.getBlockByName(n) }, loc, false);
  const machine = [...(qm.questSpawnMarkers ?? []), ...(qm.questItemMarkers ?? [])]
    .map((m) => [m.markerType, m.markerID, m.dungeonX, m.dungeonZ, r3(m.flatPosition.x), r3(m.flatPosition.y), r3(m.flatPosition.z)]);
  const layout = laid.flatMap((b) => (b.layout.markers ?? [])
    .filter((m) => (m.archive ?? 199) === 199 && (m.record === 11 || m.record === 18))
    .map((m) => [m.record, m.loadID, Math.round(b.originX / RDB_SIDE), Math.round(b.originZ / RDB_SIDE), r3(m.x), r3(m.y), r3(m.z)]));
  return { machine, agree: JSON.stringify([...machine].sort(byRow)) === JSON.stringify([...layout].sort(byRow)) };
}

/** One dungeon's records, stage by stage, as the host lays it. `data` is loadData's; `fast` skips the collider stages. */
export function compileForParity(loc, data, { getModel, sizeOf, fast = false } = {}) {
  const dungeon = withDfSeed(() => layoutDungeon(loc, data.blocks, getModel));
  const blocks = dungeon.blocks;
  const plan = dungeonPlanOf(loc);
  const out = {
    plan: planHash(plan),
    layout: layoutDigest(blocks),
    print: dungeonPrint(plan, blocks),
    markers: blocks.map((b, bi) => (b.layout.markers ?? []).map((m) => [bi, m.archive ?? 199, m.record, m.position ?? -1, m.loadID ?? -1, r3(m.x + b.originX), r3(m.y), r3(m.z + b.originZ)])),
    quest: questMarkersBothWays(loc, data.blocks, blocks),
    foes: FOE_LEVELS.map((playerLevel) =>
      withDfSeed(() =>
        collectDungeonEnemies(
          blocks.map((b) => ({ markers: b.layout.markers, waterLevel: b.layout.waterLevel, originX: b.originX, originZ: b.originZ })),
          { ...dungeonPlace(loc), dungeonType: loc.mapTableData.dungeonType, playerLevel, alternate: false },
        ).map((e) => [e.mobileType, e.fixed ? 1 : 0, e.gender, e.reaction, e.spawnDistanceType, r3(e.x), r3(e.y), r3(e.z), e.loadID, e.blockIndex]),
      ),
    ),
    lights: blocks.map((b) => collectDungeonLights(b.dfBlock).map((l) => [r3(l.x + b.originX), r3(l.y), r3(l.z + b.originZ), r3(l.range)])),
    water: blocks.map((b) => b.layout.waterLevel ?? 10000),
  };
  if (fast) return out;
  const col = hostFireCollider(blocks, getModel);
  const seed = seedOf(loc);
  const { doors, existing } = fireLayoutInputs(blocks, layoutHearths(blocks, sizeOf));
  const firePlan = dungeonFirePlan({ blocks, probe: colliderFireProbe(col), doors, existing, seed, elite: loc.elite === true });
  out.fires = [firePlan.fires.map((p) => p.map(r3)), firePlan.doorFire ? firePlan.doorFire.map(r3) : null];
  const positionsOf = (id) => getModel(id)?.positions ?? null;
  out.flora = dungeonFloraPlan({ blocks, probe: colliderFloraProbe(col), sizeOf, doors: floraDoors(blocks, positionsOf), seed }).map((f) => [f.archive, f.record, ...f.pos.map(r3)]);
  const fires = [...existing, ...firePlan.fires, ...(firePlan.doorFire ? [firePlan.doorFire] : [])];
  const sites = delveSitePlan({ blocks, probe: colliderSiteProbe(col), doors, fires, seed, tier: loc.elite === true ? 'elite' : 'regular' }).sites;
  out.delve = delvePlanHash(sites);
  return out;
}

/** The stage digests of one dungeon's records. */
export const stageDigests = (records) => Object.fromEntries(Object.entries(records).map(([k, v]) => [k, typeof v === 'string' ? v : sha256Hex(planJson(k === 'quest' ? v.machine : v))]));

/** The corpora in Daggerfall's blocks, as `[corpus, label, location]` triples, in a fixed order. `every` keeps every
 *  nth. */
function* classicCorpus(data, { every = 1 } = {}) {
  const rows = everyDungeon(data.maps).map(([r, l]) => data.maps.getLocation(r, l));
  const keep = (i) => i % every === 0;
  for (const [i, loc] of rows.entries()) if (keep(i)) yield ['full', loc.name, loc];
  for (const [i, loc] of rows.entries()) {
    if (!keep(i) || isMainStoryDungeon(loc.mapTableData.mapId)) continue;
    const small = withDfSeed(() => generateSmallerDungeon(loc));
    if (small !== loc) yield ['small', loc.name, small];
    const medium = withDfSeed(() => generateMediumDungeon(loc));
    if (medium !== loc) yield ['medium', loc.name, medium];
  }
  const templates = spawnTemplates(rows, isMainStoryDungeon);
  for (let k = 0; k < 400; k++) {
    if (!keep(k)) continue;
    const px = 100 + ((k * 37) % 800), py = 100 + ((k * 53) % 300);
    const t = pickTemplate(templates, 1, px, py);
    if (t) yield ['spawned', `${t.name}@${px},${py}`, synthesizeDungeonLocation(t, { salt: 1, px, py })];
  }
  const lairT = lairTemplates(rows, (id) => isMainStoryDungeon(id));
  const pools = lairPools(lairT);
  for (const [type, list] of lairT) {
    for (let k = 0; k < Math.min(list.length, 40); k++) {
      if (!keep(k)) continue;
      const template = list[k];
      const c = (type * 4099 + k * 131) % 30000;
      const placeBlocks = lairLayout(pools.get(template.mapTableData.dungeonType), lairBlockCount(template), lairPlaceId(c));
      if (!placeBlocks) continue;
      yield ['lair', `${template.name}#${c}`, synthesizeLairLocation(template, { c, px: 0, py: 0, type, name: `Lair ${c}`, blocks: placeBlocks })];
    }
  }
}

/** Every corpus: each in Daggerfall's blocks, then each again forged where the Forge takes it (`forged-<corpus>`), as
 *  the world lays it - the size first, then the Forge (world/smallerDungeons.js dungeonLocationFor). */
export function* parityCorpus(data, { every = 1 } = {}) {
  yield* classicCorpus(data, { every });
  for (const [corpus, label, loc] of classicCorpus(data, { every })) if (forgeTakes(loc)) yield [`forged-${corpus}`, label, forgeLocation(loc)];
}

/** The models a forged dungeon reads: the Forge's from the model registry, the rest from ARCH3D. */
export const forgedModels = (getModel) => (id) => (isForgeModel(id) ? customModelFor(id) : getModel(id));
/** Once, before the first forged dungeon: the world-data door, by which a Forge block's name is read. */
let _doorOpen = false;
export function openForgeDoor(blocksFile) {
  if (_doorOpen) return;
  _doorOpen = true;
  installWorldDataReplacement();
  bindWorldDataBlocks(blocksFile);
}

/** The census: each corpus's count and one digest per stage over all its dungeons, in corpus order. */
export function parityCensus(data, { every = 1, fast = false, onDungeon = null } = {}) {
  const getModel = hostModelReader(data.arch),
    forgedModel = forgedModels(getModel);
  const sizeOf = data.sizeOf ?? (() => null);
  const acc = new Map();
  for (const [corpus, label, loc] of parityCorpus(data, { every })) {
    const forged = corpus.startsWith('forged-');
    if (forged) openForgeDoor(data.blocks);
    const records = compileForParity(loc, data, { getModel: forged ? forgedModel : getModel, sizeOf, fast });
    const d = stageDigests(records);
    onDungeon?.(corpus, label, d);
    if (!acc.has(corpus)) acc.set(corpus, { count: 0, disagree: 0, rows: Object.fromEntries(Object.keys(d).map((k) => [k, []])) });
    const a = acc.get(corpus);
    a.count++;
    if (!records.quest.agree) a.disagree++;
    for (const [k, v] of Object.entries(d)) a.rows[k].push(v);
  }
  const out = {};
  for (const [corpus, a] of acc) out[corpus] = { count: a.count, questDisagree: a.disagree, ...Object.fromEntries(Object.entries(a.rows).map(([k, v]) => [k, sha256Hex(v.join('\n'))])) };
  return out;
}

/** The kept censuses, by their sample (`every`): the whole world at 1, the test's sample at SAMPLE_EVERY. */
export const SAMPLE_EVERY = 25;
export const readParity = () => {
  try {
    return JSON.parse(readFileSync(PARITY_FILE, 'utf8'));
  } catch {
    return {};
  }
};
const writeParity = (doc) => writeFileSync(PARITY_FILE, `${JSON.stringify(doc, null, 2)}\n`);

/** The differences between two censuses, as lines: `corpus.stage: was -> now`. */
export function parityDiff(was, now) {
  const lines = [];
  for (const corpus of new Set([...Object.keys(was ?? {}), ...Object.keys(now ?? {})])) {
    const a = was?.[corpus] ?? {}, b = now?.[corpus] ?? {};
    for (const k of new Set([...Object.keys(a), ...Object.keys(b)])) if (a[k] !== b[k]) lines.push(`${corpus}.${k}: ${a[k] ?? '-'} -> ${b[k] ?? '-'}`);
  }
  return lines;
}

if (isMain(import.meta.url)) {
  const argv = process.argv.slice(2);
  const arena2 = process.env.ARENA2_PATH;
  if (!arena2) {
    console.error('ARENA2_PATH is not set');
    process.exit(2);
  }
  const data = { ...loadData(arena2), sizeOf: hostFlatSize(arena2) };
  if (argv.includes('--one')) {
    const [region, name] = argv.slice(argv.indexOf('--one') + 1);
    const loc = data.maps.getLocationByName(region, name);
    if (!loc?.hasDungeon) {
      console.error(`no dungeon at ${region} / ${name}`);
      process.exit(2);
    }
    const getModel = hostModelReader(data.arch);
    const classic = stageDigests(compileForParity(loc, data, { getModel, sizeOf: data.sizeOf }));
    openForgeDoor(data.blocks);
    const forged = forgeTakes(loc) ? stageDigests(compileForParity(forgeLocation(loc), data, { getModel: forgedModels(getModel), sizeOf: data.sizeOf })) : null;
    console.log(JSON.stringify({ classic, forged }, null, 2));
    process.exit(0);
  }
  const every = argv.includes('--every') ? Number(argv[argv.indexOf('--every') + 1]) : 1;
  const t0 = Date.now();
  const census = parityCensus(data, { every });
  console.log(JSON.stringify(census, null, 2));
  console.error(`${Object.values(census).reduce((n, c) => n + c.count, 0)} dungeons in ${((Date.now() - t0) / 1000).toFixed(1)} s`);
  const kept = readParity();
  if (argv.includes('--write')) writeParity({ ...kept, [every]: census });
  if (argv.includes('--check')) {
    const lines = kept[every] ? parityDiff(kept[every], census) : [`no census sampling every ${every} is kept`];
    for (const l of lines) console.error(l);
    process.exit(lines.length ? 1 : 0);
  }
}
