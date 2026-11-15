#!/usr/bin/env node
// THE DRESSING CENSUS: what the dressing law stands in each dungeon, on the real game files - the host's models, the
// host's collider and fire plan, as tools/delveSiteProbe.mjs reads them. Gated on the game data:
//
//   ARENA2_PATH=/path/to/arena2 node tools/dungeonDressingProbe.mjs "Daggerfall" "Castle Kingwing"   one dungeon
//   ARENA2_PATH=/path/to/arena2 node tools/dungeonDressingProbe.mjs --all [--every N]               every Nth dungeon
// The census: dungeons read, how many stood dressing, flats stood, the dressing set's size, and the time the law took.
import { isMain } from './lib/isMain.mjs';
import { loadData } from './climbDungeonProbe.mjs';
import { hostModelReader, hostFireCollider, layoutHearths, hostFlatSize } from './dungeonFireProbe.mjs';
import { everyDungeon } from './delveSiteProbe.mjs';
import { layoutDungeon } from '../src/world/dungeon/dungeonLayout.js';
import { colliderFireProbe, dungeonFirePlan, fireLayoutInputs } from '../src/world/dungeon/dungeonFires.js';
import { dressPalette, dressingPlan, colliderDressProbe } from '../src/world/dungeon/dungeonDressing.js';
import { dungeonPlanOf } from '../src/world/dungeon/plan/dungeonPlan.js';

/** One dungeon's dressing, as the engine's part plans it at the build: its set and its plan, and the law's time (ms). */
export function probeDressing(loc, blocks, getModel, sizeOf = () => null) {
  const col = hostFireCollider(blocks, getModel);
  const { doors, existing } = fireLayoutInputs(blocks, layoutHearths(blocks, sizeOf));
  const seed = loc.dungeon.recordElement.header.locationId;
  const firePlan = dungeonFirePlan({ blocks, probe: colliderFireProbe(col), doors, existing, seed });
  const fires = [...existing, ...firePlan.fires, ...(firePlan.doorFire ? [firePlan.doorFire] : [])];
  const t0 = performance.now();
  const probe = colliderDressProbe(col, colliderFireProbe(col).floor);
  const palette = dressPalette(blocks, probe.gap);
  const plan = dressingPlan({ plan: dungeonPlanOf(loc), blocks, palette, probe, doors, fires });
  return { palette, plan, ms: performance.now() - t0 };
}

if (isMain(import.meta.url)) {
  const argv = process.argv.slice(2);
  const arena2 = process.env.ARENA2_PATH;
  if (!arena2) {
    console.error('ARENA2_PATH is not set');
    process.exit(2);
  }
  const data = loadData(arena2);
  const getModel = hostModelReader(data.arch);
  const sizeOf = hostFlatSize(arena2);
  const every = argv.includes('--every') ? Number(argv[argv.indexOf('--every') + 1]) : 1;
  const list = argv.includes('--all')
    ? everyDungeon(data.maps).filter((_, k) => k % every === 0)
    : [[data.maps.getRegionIndex(argv[0]), null, argv[1]]];
  let read = 0,
    dressed = 0,
    stood = 0,
    setSize = 0,
    msMax = 0,
    msSum = 0;
  for (const [r, l, name] of list) {
    const loc = l == null ? data.maps.getLocationByName(argv[0], name) : data.maps.getLocation(r, l);
    if (!loc?.hasDungeon) continue;
    const { blocks } = layoutDungeon(loc, data.blocks, getModel);
    const out = probeDressing(loc, blocks, getModel, sizeOf);
    read++;
    if (out.plan.length) dressed++;
    stood += out.plan.length;
    setSize += out.palette.length;
    msMax = Math.max(msMax, out.ms);
    msSum += out.ms;
    if (list.length === 1) {
      console.log(`${loc.name}: ${blocks.length} blocks, set ${out.palette.map((p) => `${p.archive}_${p.record}x${p.n}`).join(' ')}`);
      for (const d of out.plan) console.log(`  block ${d.block} ${d.archive}_${d.record} [${d.at.map((v) => v.toFixed(2)).join(', ')}]`);
    }
  }
  console.log(
    `${read} dungeons, ${dressed} dressed, ${stood} flats stood (${(stood / Math.max(1, read)).toFixed(1)} each), set ${(setSize / Math.max(1, read)).toFixed(1)} records each, law ${(msSum / Math.max(1, read)).toFixed(0)} ms mean, ${msMax.toFixed(0)} ms worst`,
  );
}
