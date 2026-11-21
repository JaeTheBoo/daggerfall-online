// chargenSession.js applyHeadlessChargen (the ?class= skip) against crates/dfo-ruless headless, on the real CLASS*.CFG,
// SPELLS.STD and FACTION.TXT. ARENA2-derived: the output goes to .arena2.json files, which git ignores and this run
// regenerates. Math.random is a recorded die whose seed the case carries; the starting kit is a stand-in that rolls
// once and pays the purse, so the rolls' order is checked.
import { readFileSync, existsSync } from 'node:fs';
import { join } from 'node:path';
import { applyHeadlessChargen, loadSpellIndex } from '../../../src/systems/chargenSession.js';
import { setStartingEquipmentAssigner } from '../../../src/systems/startingGear.js';
import { ClassFile } from '../../../src/formats/classFile.js';
import { FactionFile, customFactions } from '../../../src/formats/factionFile.js';
import { provinceFactionRecords } from '../../../src/systems/faction/provinceFactions.js';
import { snapshotRegionConditions } from '../../../src/systems/region/regionConditions.js';
import { getSeed, setSeed } from '../../../src/formats/dfRandom.js';
import * as books from '../../../src/systems/books.js';
import { rriModule } from '../../../src/systems/roleplayRealismItems/rriItems.js';
import { rulessCases, mulberry32 } from './cases.mjs';
await import('../items/boot.mjs');

const ARENA2 = process.env.ARENA2_PATH || '/home/claude/dfdata/arena2';
if (!existsSync(join(ARENA2, 'FACTION.TXT'))) {
  console.log('dfo-ruless b_headless: no ARENA2, skipped (sh tools/fetch-data.sh)');
  process.exit(0);
}
const fetchBytes = async (name) => new Uint8Array(readFileSync(join(ARENA2, name)));
const noFactionFile = async (name) => { if (name === 'FACTION.TXT') throw new Error('refused'); return fetchBytes(name); };
const clone = (v) => JSON.parse(JSON.stringify(v ?? null));

const spells = await loadSpellIndex(fetchBytes);
const ff = new FactionFile();
ff.load(await fetchBytes('FACTION.TXT'));
const factionDict = ff.factionDict;
const careers = [];
for (let i = 0; i < 18; i++) {
  const cf = new ClassFile();
  cf.load(await fetchBytes(`CLASS${String(i).padStart(2, '0')}.CFG`));
  careers.push(clone(cf.career));
}
const host = rulessCases();
host.add('host', [], {
  province: clone(provinceFactionRecords()), custom: clone([...customFactions().values()]), base: clone([...factionDict.values()]),
  bookIds: books.SHELF_BOOK_IDS.slice(0, books.CLASSIC_BOOK_COUNT), spells: clone([...spells.entries()]),
  rriSkillSpells: rriModule('skillBasedStartingSpells'), careers,
});
host.write('b_host.arena2.json');

setStartingEquipmentAssigner((entity, { classIndex, isCustom, rolls = Math.random }) => {
  entity.items.push({ group: 'MiscItems', templateIndex: 132, kit: [classIndex, !!isCustom, rolls()] });
  entity.goldPieces = (entity.goldPieces ?? 0) + 100;
  return [];
});

const cols = (f) => [f.id, f.rep, f.power, f.flags, f.ally1, f.ally2, f.ally3, f.enemy1, f.enemy2, f.enemy3, f.rulerPowerBonus, f.rulerNameSeed, f.children ?? null];
const { createFactionRep } = await import('../../../src/systems/faction/factionRep.js');
const baseRows = new Map([...createFactionRep(factionDict).dict.values()].map((f) => [f.id, JSON.stringify(clone(cols(f)))]));

const parts = [rulessCases(), rulessCases()];
let die = 100;
const silent = console.log;
for (let ci = 0; ci < 18; ci++) for (const how of ['spells', 'noSpells', 'noFactions']) {
  if (how !== 'spells' && ci % 3) continue;
  const seed = die++;
  Math.random = mulberry32(seed);
  const entity = { goldPieces: 0, gender: 'female', items: [{ stale: true }] };
  const before = clone(entity);
  // FACTION.TXT's load inside the call moves DFRandom: the case carries the seed the power walk starts from
  const seedIn = getSeed();
  let dfSeed = seedIn;
  if (how !== 'noFactions') { new FactionFile().load(await fetchBytes('FACTION.TXT')); dfSeed = getSeed(); setSeed(seedIn); }
  let threw = null;
  console.log = () => {};
  try {
    await applyHeadlessChargen(entity, ci, { fetchBytes: how === 'noFactions' ? noFactionFile : fetchBytes, spellsByIndex: how === 'noSpells' ? null : spells });
  } catch (e) { threw = e.message; if (process.env.WHY) console.error(e); }
  console.log = silent;
  const factions = entity.factionRep?.dict
    ? clone([...entity.factionRep.dict.values()].map(cols).filter((row) => JSON.stringify(row) !== baseRows.get(row[0])))
    : null;
  const regions = entity.regionConditions ? snapshotRegionConditions(entity.regionConditions) : null;
  const out = clone({ ...entity, factionRep: undefined, regionConditions: undefined });
  parts[ci < 9 ? 0 : 1].add('applyHeadlessChargen', [before, ci, how, seed, entity.characterId ?? null, dfSeed], [out, factions, regions, threw != null]);
}
console.log(`dfo-ruless b_headless: ${parts[0].write('b_headless0.arena2.json') + parts[1].write('b_headless1.arena2.json')} cases`);
process.exit(0);
