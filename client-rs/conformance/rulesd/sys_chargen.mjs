// chargenSession.js finishChargen and applyCreationExtras against crates/dfo-rulesd systems::chargen_apply, on the
// real CLASS*.CFG careers, SPELLS.STD and FACTION.TXT. The output is ARENA2-derived: it goes to an .arena2.json file,
// which git ignores and this run regenerates. Math.random is replaced by a recorded die whose draws the case carries.
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { finishChargen, loadSpellIndex, loadCareers } from '../../../src/systems/chargenSession.js';
import { setStartingEquipmentAssigner } from '../../../src/systems/startingGear.js';
import { FactionFile, customFactions } from '../../../src/formats/factionFile.js';
import { provinceFactionRecords } from '../../../src/systems/faction/provinceFactions.js';
import { snapshotRegionConditions } from '../../../src/systems/region/regionConditions.js';
import { customSpellSetIndex } from '../../../src/systems/customClass.js';
import { startingSpells } from '../../../src/systems/chargen.js';
import { rulesdCases, mulberry32 } from './cases.mjs';
import { getSeed } from '../../../src/formats/dfRandom.js';
import * as books from '../../../src/systems/books.js';
import { rriModule } from '../../../src/systems/roleplayRealismItems/rriItems.js';
await import('../items/boot.mjs');

const ARENA2 = process.env.ARENA2_PATH || '/home/claude/dfdata/arena2';
const fetchBytes = async (name) => new Uint8Array(readFileSync(join(ARENA2, name)));
const parts = [rulesdCases(), rulesdCases()];
const { add } = parts[0];
const clone = (v) => JSON.parse(JSON.stringify(v ?? null));

const spells = await loadSpellIndex(fetchBytes);
const careers = await loadCareers(fetchBytes);
const ff = new FactionFile();
ff.load(await fetchBytes('FACTION.TXT'));
const factionDict = ff.factionDict;
const province = clone(provinceFactionRecords());
const custom = clone([...customFactions().values()]);
const host = rulesdCases();
host.add('host', [], { province, custom, base: clone([...factionDict.values()]), bookIds: books.SHELF_BOOK_IDS.slice(0, books.CLASSIC_BOOK_COUNT), spells: clone([...spells.entries()]), rriSkillSpells: rriModule('skillBasedStartingSpells') });
host.write('sys_chargen_host.arena2.json');

// the starting kit is the host's: a stand-in that rolls once and pays the purse, so the rolls' order is checked
setStartingEquipmentAssigner((entity, { classIndex, isCustom, rolls }) => {
  entity.items.push({ group: 'MiscItems', templateIndex: 132, kit: [classIndex, isCustom, rolls()] });
  entity.goldPieces = (entity.goldPieces ?? 0) + 100;
  return [];
});

for (const i of [0, 1, 4, 6, 9]) for (const c of [{ career: { primarySkills: [22], majorSkills: [] } }, { career: { primarySkills: [1], majorSkills: [27] } }, { career: { primarySkills: [1], majorSkills: [2] } }])
  add('spellSet', [i, c.career], [customSpellSetIndex(c.career), startingSpells(i, spells).map((s) => s.index)]);

const STAT_KEYS = ['strength', 'intelligence', 'willpower', 'agility', 'endurance', 'personality', 'speed', 'luck'];
const BIO = [
  [],
  ['5 3', '20 -2', 'GP +200', 'r1 10', 'rf40 15', 'Q1 You grew up poor. 0', 'AE 3'],
  ['GP -50', 'IT 2 5 3', 'IT 3 2 1', 'rf201 -20', 'r3 5', 'TS 2', 'xx', '99 1'],
  ['IT 7 0 0', 'IT 0 3 0', 'rf1 5', 'rf999999 5'],
];
const cols = (f) => [f.id, f.rep, f.power, f.flags, f.ally1, f.ally2, f.ally3, f.enemy1, f.enemy2, f.enemy3, f.rulerPowerBonus, f.rulerNameSeed, f.children ?? null];
let seed = 1;
const baseRows = new Map();
for (const ci of [0, 4, 7, 17]) for (const bio of BIO) for (const opts of [{}, { custom: true }, { noFactions: true, levelingSystem: 'virtue', legacyModel: 'none' }, { reps: [3, -2, 0, 7, 1] },
  // a falsy parked save is no save (kept, not replayed), and a pending change's id is a Map key ("40" misses 40)
  { entity: { savedFactionRep: 0, pendingFactionRep: [{ id: '40', amount: 7 }, { id: 201, amount: -3 }] } }]) {
  if (opts.entity && (bio.length || ci !== 0)) continue;
  const die = seed++;
  const rng = mulberry32(die);
  Math.random = rng;
  const career = clone(careers[ci].career);
  if (opts.custom) career.primarySkills = [ci % 2 ? 22 : 1, ...career.primarySkills.slice(1)];
  const stats = Object.fromEntries(STAT_KEYS.map((k, j) => [k, 30 + ((seed * 7 + j * 13) % 50)]));
  const skills = Array.from({ length: 35 }, (_, j) => 3 + ((seed + j * 5) % 30));
  const result = {
    career, careerIndex: ci, isCustom: !!opts.custom, stats, skills, name: `Hero${seed}`, gender: seed % 2 ? 'female' : 'male',
    race: 'Redguard', raceId: 3, faceIndex: seed % 10, reflexes: seed % 5, backStory: ['a', 'b'],
    biographyEffects: bio, ...(opts.reps ? { customReps: opts.reps } : {}),
    ...(opts.levelingSystem ? { levelingSystem: opts.levelingSystem } : {}),
    ...(opts.legacyModel ? { legacyModel: opts.legacyModel } : {}),
    ...(opts.noFactions ? {} : { factionDict }),
  };
  const entity = { goldPieces: 0, gender: 'male', ...clone(opts.entity ?? {}) };
  const before = clone(entity);
  const asked = clone(result);
  const dfSeed = getSeed();   // the DFRandom stream the loaders left, which a new ruler's data draws on
  finishChargen(entity, result, ci === 7 ? null : spells, {});
  if (!baseRows.size) {
    const { createFactionRep } = await import('../../../src/systems/faction/factionRep.js');
    for (const f of createFactionRep(factionDict).dict.values()) baseRows.set(f.id, JSON.stringify(clone(cols(f))));
  }
  // the store compact: what the build moves (the reputations, the powers, the flags, the relations, the children)
  const factions = entity.factionRep?.dict
    ? clone([...entity.factionRep.dict.values()].map(cols).filter((row) => JSON.stringify(row) !== baseRows.get(row[0])))
    : null;
  const regions = snapshotRegionConditions(entity.regionConditions);
  const out = clone({ ...entity, factionRep: undefined, regionConditions: undefined });
  const args = [before, { ...asked, factionDict: opts.noFactions ? undefined : 'host' }, ci !== 7, die, entity.characterId, dfSeed];
  parts[ci < 7 ? 0 : 1].add('finishChargen', args, [out, factions, regions]);
}
console.log(`rulesd sys_chargen: ${parts[0].write('sys_chargen0.arena2.json') + parts[1].write('sys_chargen1.arena2.json')} cases`);
