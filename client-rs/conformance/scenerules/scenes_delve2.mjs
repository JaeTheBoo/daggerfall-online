// The delve host's rules: which dungeons stand no site, the kinds, the press keys and the lines (delve_host.rs).
import { delveStandsNone, delveKindsFor, delveKeySite, delveKeyWeight } from '../../../src/scenes/delve/delveHost.js';
import { DELVE_NEAR_TEXT, DELVE_VAULT_TEXT, DELVE_HOLD_TEXT, DELVE_LITANY_TEXT, DELVE_SPRINGS_TEXT, DELVE_VIGIL_TEXT, DELVE_BRAZIER_TEXT, DELVE_WEIGHING_TEXT, DELVE_SEALS_TEXT } from '../../../src/systems/delve/delveWords.js';
import { madeLevelOf } from '../../../src/systems/madeLevel.js';
import { resolveEncounterTableIndex } from '../../../src/systems/encounters.js';
import { encounterTableChoices } from '../../../src/characters/encounterTableDoor.js';
import { setPref, getPref } from '../../../src/systems/uiPrefs.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();
const locs = [
  null,
  { hasDungeon: false },
  { hasDungeon: true, mapTableData: { mapId: 1234, dungeonType: 3 } },
  { hasDungeon: true, superTier: true, mapTableData: { mapId: 1234 } },
  { hasDungeon: true, superTier: 1, mapTableData: { mapId: 1234 } },
  { hasDungeon: true, arenaFloor: 'f', dungeon: { recordElement: { header: { locationId: 0x7ffff100 } } } },
  { hasDungeon: true, mapTableData: { mapId: 0 } },
  { hasDungeon: true, mapTableData: { mapId: 187853213 } },
  { hasDungeon: true, mapTableData: { mapId: '187853213' } },
];
const pref = getPref('dungeonEncounters');
for (const off of [false, true]) {
  try { setPref('dungeonEncounters', !off); } catch { /* the store may be absent */ }
  for (const l of locs) c.add('delveStandsNone', [l, getPref('dungeonEncounters') === false, madeLevelOf(l) != null], delveStandsNone(l));
}
try { setPref('dungeonEncounters', pref); } catch { /* restore */ }
for (let t = -1; t <= 20; t++) {
  const loc = { mapTableData: { dungeonType: t } };
  const idx = resolveEncounterTableIndex({ dungeonType: t });
  const has = idx != null && encounterTableChoices(idx).some((x) => x?.length);
  c.add('delveKindsFor', [has], delveKindsFor(loc));
}
for (const k of ['delve:vault:3', 'delve:vault:007', 'delve:vault:', 'delve:vault:3x', 'delve:vault:-1', 'xdelve:vault:3', null, 12, 'delve:vault:１'])
  c.add('delveKeySite', [k], delveKeySite(k));
for (const k of ['delve:weight:3:1', 'delve:weight:3:12', 'delve:weight::1', 'delve:weight:10:0', 'delve:weight:1:2:3', null, 'delve:weight:4:x'])
  c.add('delveKeyWeight', [k], delveKeyWeight(k));
// the hosts' switches over the words, as delveHost.js writes them
const kinds = ['hold', 'litany', 'wellsprings', 'vigil', 'brazier', 'weighing', 'seals', 'odd'];
for (const kind of kinds)
  for (const [k, look] of [[3, 'tomb'], [5, 'pool'], [4, 'altar']]) {
    const near = { hold: () => DELVE_NEAR_TEXT.hold(), litany: () => DELVE_NEAR_TEXT.litany(k), wellsprings: () => DELVE_NEAR_TEXT.springs(look, k), vigil: () => DELVE_NEAR_TEXT.vigil(), brazier: () => DELVE_NEAR_TEXT.brazier(), weighing: () => DELVE_NEAR_TEXT.weighing() }[kind] ?? (() => DELVE_NEAR_TEXT.seals());
    c.add('nearLine', [kind, k, look], near());
  }
for (const kind of kinds) {
  const sealed = { hold: 'sealedHold', litany: 'sealedLitany', wellsprings: 'sealedSprings', vigil: 'sealedVigil', brazier: 'sealedBrazier', weighing: 'sealedWeighing' }[kind] ?? 'sealedSeals';
  c.add('sealedLine', [kind], DELVE_VAULT_TEXT[sealed]());
  const won = { hold: DELVE_HOLD_TEXT, litany: DELVE_LITANY_TEXT, wellsprings: DELVE_SPRINGS_TEXT, vigil: DELVE_VIGIL_TEXT, brazier: DELVE_BRAZIER_TEXT, weighing: DELVE_WEIGHING_TEXT }[kind] ?? DELVE_SEALS_TEXT;
  c.add('wonLine', [kind], won.won());
  for (const ev of [{}, { dark: 1 }, { springs: true }, { outlasted: true }, { dark: 0, outlasted: 1 }]) {
    const f = ev.dark ? DELVE_VIGIL_TEXT.dark() : ev.springs ? DELVE_SPRINGS_TEXT.outlasted() : ev.outlasted ? DELVE_HOLD_TEXT.outlasted() : kind === 'vigil' ? DELVE_VIGIL_TEXT.failed() : DELVE_HOLD_TEXT.failed();
    c.add('failedLine', [kind, ev], f);
  }
}
console.log('scenes_delve2', c.write('scenes_delve2.json'));
