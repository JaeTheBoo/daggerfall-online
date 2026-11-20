// Daggerfall Enemy Expansion's client rules (src/systems/enemyExpansion/): its CSV helpers, its tables read as the mod
// reads them (the shipped ones and seeded mutants), its encounter picks, spellbooks, combat doors, kit reads, troll
// corpse, bodies and pictures. crates/dfo-realm/tests/dex.rs replays every case.
import { rng } from './common.mjs';
import * as csv from '../../../src/systems/enemyExpansion/dexCsv.js';
import * as T from '../../../src/systems/enemyExpansion/dexTables.js';
import { DEX_TABLE_TEXT } from '../../../src/systems/enemyExpansion/dexTableText.js';
import { MUDEX_TABLE_TEXT } from '../../../src/systems/enemyExpansion/mudexTableText.js';
import { DEX_ENEMY_IDS } from '../../../src/systems/enemyExpansion/dexIds.js';
import { dexEnemyNameText } from '../../../src/systems/enemyExpansion/dexNames.js';
import { dexLoaded, mudexLoaded, meanerMonstersAlone, DEX_VENDOR, MUDEX_VENDOR } from '../../../src/systems/enemyExpansion/dexSwitches.js';
import { createDexEncounterSelector } from '../../../src/systems/enemyExpansion/dexEncounters.js';
import { dexClassTable, dexArmorTemplateIndex } from '../../../src/systems/enemyExpansion/dexEquipment.js';
import { createDexSpellbooks, DEX_SPELLBOOK_TABLES } from '../../../src/systems/enemyExpansion/dexSpells.js';
import { createDexMonsterHit, createDexCombatDoors } from '../../../src/systems/enemyExpansion/dexCombat.js';
import { DEX_CREATURE_MATCH, DEX_PERSON_FOES } from '../../../src/systems/enemyExpansion/dexBodies.js';
import { dexSpriteEntries, dexXmlScales } from '../../../src/systems/enemyExpansion/dexSprites.js';
import { TROLL_CORPSE, TROLL_TRIGGER_RADIUS, trollCorpseEntity } from '../../../src/systems/enemyExpansion/dexTroll.js';
import { dexRead, dexClassicRow } from '../../../src/systems/enemyExpansion/dexInstall.js';
import { ENEMY_BASICS, isClassicEnemyId, enemyDisplayName, MOBILE_BEHAVIOUR } from '../../../src/characters/enemy/enemyBasics.js';
import { ENCOUNTER_TABLES } from '../../../src/characters/encounterTables.js';
import { MOBILE_TYPES } from '../../../src/characters/mobile/mobileTypes.js';
import { MOBILE_TEAMS } from '../../../src/characters/enemy/enemyTargets.js';
import { WEAPON_MATERIALS } from '../../../src/characters/weapons.js';
import { ENEMY_GROUPS, GROUP_BITS } from '../../../src/combat/formulas.js';
import { EFFECT_FLAGS } from '../../../src/systems/spellcast.js';
import { SKILLS } from '../../../src/systems/skills.js';
import { DUNGEON_TYPES } from '../../../src/formats/mapsFile.js';
import { CLIMATE_TABLE } from '../../../src/systems/encounters.js';
import { MONSTER_SPELL_LISTS } from '../../../src/systems/enemySpells.js';
import { CLASSIC_HIT_ARM } from '../../../src/systems/diseases.js';
import { setModSetting, latchModLoaded, _resetModSettings } from '../../../src/systems/modSettings.js';

const TEXT = { ...DEX_TABLE_TEXT, ...MUDEX_TABLE_TEXT };
const JUNK = ['', ' ', 'abc', '1.5', '{1,2', '[1;2]', '{ 0, 1, -1 }', 'true', 'FALSE', 'Skeletal', '-0', '+7', ' 12 ',
  '999999999999999999999', '"q"', '\\"', ',', ';', 'Undead', 'Human', 'Bonus', 'Resistant', '3', 'Male', '{}', '[]',
  '1e3', '.5', '5.', '0.25,0.5', '{0.1;0.2;0.3;0.4}', 'Iron', 'daedric', 'Guard', 'Knight', 'Warrior', 'Imp', 'Class'];

/** Rows of a career as the specs make it, over a base and none. */
const BASE = { ...T.newCareer('Base'), strength: 41, resistanceFlags: 12, attackModifierFlags: 255, luck: 3 };
function careersOut(careers) {
  return [...careers.values()].map((s) =>
    s.edits.length ? { name: s.name, base: s.base, over: T.careerFromSpec(s, BASE), fresh: T.careerFromSpec(s, null) } : { name: s.name, base: s.base },
  );
}
const propsOut = (p) => ({ ...p });
function enemiesOut(r) {
  return {
    enemies: [...r.enemies].map(([id, e]) => [id, { row: e.row, props: propsOut(e.props), careerName: e.careerName }]),
    classic: [...r.classic].map(([id, c]) => [id, { row: c.row, props: propsOut(c.props), lines: c.lines.length }]),
    spellbooks: [...r.spellbooks],
    questFoes: r.questFoes,
  };
}
function encountersOut(r) {
  return {
    tables: [...r.tables].map(([k, t]) => [k, { name: t.name, tableIndices: t.tableIndices, enemyIds: t.enemyIds }]),
    byIndex: [...r.byIndex].map(([i, l]) => [i, l.map((t) => t.name)]),
  };
}
function mutate(text, rand, n) {
  const lines = csv.csvLines(text);
  for (let k = 0; k < n; k++) {
    const i = 1 + Math.floor(rand() * (lines.length - 1));
    const cells = lines[i].split(',');
    const c = Math.floor(rand() * cells.length);
    const r = rand();
    if (r < 0.7) cells[c] = JUNK[Math.floor(rand() * JUNK.length)];
    else if (r < 0.85) cells.length = Math.max(1, c);
    else cells.splice(c, 1);
    lines[i] = cells.join(',');
  }
  return lines.join(rand() < 0.5 ? '\r\n' : '\n');
}

export default async (rec) => {
  // the private copies of the game's tables
  for (const [name, t] of Object.entries({ MOBILE_TYPES, MOBILE_TEAMS, MOBILE_BEHAVIOUR, WEAPON_MATERIALS, ENEMY_GROUPS,
    GROUP_BITS, EFFECT_FLAGS, SKILLS, DUNGEON_TYPES, CLIMATE: [...CLIMATE_TABLE], MONSTER_SPELL_LISTS, CLASSIC_HIT_ARM,
    MOBILE_AFFINITY: T.MOBILE_AFFINITY, DEX_DEFAULT_TABLES: T.DEX_DEFAULT_TABLES, CAREER_SKILLS: T.CAREER_SKILLS }))
    rec.note('table', [name], t);
  rec.note('tableText', [], TEXT);

  // ---- the CSV helpers
  const rand = rng(41);
  const all = Object.values(TEXT).flatMap((t) => csv.csvLines(t));
  for (const line of all) rec.call('splitCsvLine', csv.splitCsvLine, line);
  const alphabet = ['a', 'b', ',', '"', '\\', ';', ' ', '1', 'é', '\u{1F600}'];
  for (let i = 0; i < 1500; i++) {
    let s = '';
    const n = Math.floor(rand() * 12);
    for (let k = 0; k < n; k++) s += alphabet[Math.floor(rand() * alphabet.length)];
    rec.call('splitCsvLine', csv.splitCsvLine, s);
    rec.call('splitCsvHeader', csv.splitCsvHeader, s);
    rec.call('csvLines', csv.csvLines, s.replaceAll(';', '\n').replaceAll('a', '\r'));
  }
  for (const t of ['', '﻿a\r\nb\n', 'a\rb\r\n\r\n', '\n', 'x']) rec.call('csvLines', csv.csvLines, t);
  for (const j of [...JUNK, null, '0', '-5', ' 12 ', '١٢', '12a', '+', '-', '[1,,2]', '{,}', '[', '{1]', '1e', '+.5e-2', '.e1', '﻿3']) {
    rec.call('parseCsInt', csv.parseCsInt, j, 'ctx');
    rec.call('parseArrayArg', csv.parseArrayArg, j, 'ctx');
    rec.call('parseFloatArrayArg', csv.parseFloatArrayArg, j, 'ctx');
    rec.call('parseBool', csv.parseBool, j, 'ctx');
    for (const [n, names] of Object.entries({ TOLERANCE: T.TOLERANCE, MOBILE_BEHAVIOUR, ENEMY_GROUPS, WEAPON_MATERIALS }))
      for (const ignoreCase of [false, true])
        rec.call('parseEnum', (tok) => T.parseEnum(names, tok, { ignoreCase, what: n }), j, n, ignoreCase);
  }

  // ---- careers
  const careerCase = (texts) => {
    const logs = [];
    const careers = T.classicCareers();
    texts.forEach((t, i) => T.readCareerTable(t, careers, `c${i}`, (l, m) => logs.push([l, m])));
    return { careers: careersOut(careers), logs };
  };
  const cdb = DEX_TABLE_TEXT['CareerBase.cdb.csv'];
  rec.call('readCareerTables', careerCase, [cdb]);
  rec.call('readCareerTables', careerCase, ['Nope,Strength\r\nx,1']);
  for (let i = 0; i < 10; i++) rec.call('readCareerTables', careerCase, [mutate(cdb, rand, 1 + (i % 6)), mutate(cdb, rand, 3)]);
  rec.call('readCareerTables', careerCase, ['Name,Strength,Fire,UndeadAttackModifier\r\nGoblin,5,Immune,Phobia\r\nimp,,7,2\r\nNew,3']);

  // ---- enemies
  const careers = T.classicCareers();
  T.readCareerTable(cdb, careers, 'CareerBase.cdb');
  const classicIds = Object.values(MOBILE_TYPES).filter((id) => isClassicEnemyId(id));
  const rows = Object.fromEntries(classicIds.map((id) => [id, ENEMY_BASICS[id]]).filter(([, r]) => r));
  rec.note('basics', [rows], true);
  const liveRows = rows;
  const enemyCase = (files, foes) => {
    const logs = [];
    const r = T.readEnemyTables(files, careers, {
      liveRow: (id) => liveRows[id], isClassic: isClassicEnemyId, hasFoe: (n) => foes.includes(n),
      classicName: (id) => `Classic${id}`, log: (l, m) => logs.push([l, m]),
    });
    return { ...enemiesOut(r), logs };
  };
  const mdb = Object.entries(TEXT).filter(([n]) => n.endsWith('.mdb.csv'));
  rec.call('readEnemyTables', enemyCase, mdb, ['Goblin', 'Troll']);
  for (let i = 0; i < 6; i++) {
    const files = mdb.map(([n, t]) => [n, mutate(t, rand, 2 + (i % 8))]);
    rec.call('readEnemyTables', enemyCase, files, []);
  }
  rec.call('readEnemyTables', enemyCase, [['x', ''], ['y', 'Name\r\nfoo'], ['z', 'ID,Name,Career,Team,MaleTexture,FemaleTexture,CorpseTextureArchive,CorpseTextureRecord,GlowColor,Spellbook\r\n300,Foo Bar,Goblin,Orcs,1,2,3,4,"0.5,0.25",{1;2}\r\n300,,,,,,,,1;2,Lich\r\n1000,X,Warrior,Orcs,1,2,3,4,,\r\n7,,,,,,,,,7']], []);

  // ---- encounter tables
  const tdb = Object.entries(TEXT).filter(([n]) => n.endsWith('.tdb.csv'));
  const encCase = (files) => {
    const logs = [];
    const r = T.addDefaultEncounterTables(T.readEncounterTables(files, (l, m) => logs.push([l, m])), (i) => ENCOUNTER_TABLES[i] ?? [], (l, m) => logs.push([l, m]));
    return { ...encountersOut(r), logs };
  };
  rec.note('vanilla', [ENCOUNTER_TABLES], true);
  rec.call('encounterTables', encCase, tdb);
  for (let i = 0; i < 8; i++) rec.call('encounterTables', encCase, tdb.map(([n, t]) => [n, mutate(t, rand, 3 + (i % 10))]));
  rec.call('encounterTables', encCase, [['a', 'Name,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20\r\nDefaultCrypt,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20']]);
  rec.call('encounterTables', encCase, [['a', 'Name,Table Indices,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20\r\nfoo,{0;-0;3},1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20\r\nFOO,{3;4},1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,x\r\nfoo,{5},1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20\r\nDefaultMine,{},1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20']]);

  // ---- the selector: a seeded script of picks
  const encRead = T.addDefaultEncounterTables(T.readEncounterTables(tdb), (i) => ENCOUNTER_TABLES[i] ?? []);
  for (const seed of [1, 2, 3]) {
    const r = rng(seed * 97);
    const sel = createDexEncounterSelector(encRead, { random: r });
    const out = [];
    for (let k = 0; k < 120; k++) {
      const what = Math.floor(r() * 5);
      const index = Math.floor(r() * 40);
      const climate = 222 + Math.floor(r() * 13);
      if (what === 0) out.push(['dungeon', index, sel.table(index, { dungeon: { unknown2: Math.floor(r() * 200000) - 50000, region: Math.floor(r() * 300) - 20 } })]);
      else if (what === 1) out.push(['table', index, sel.table(index, null)]);
      else if (what === 2) { sel.gps.climateIndexChanged(climate); out.push(['climate', climate]); }
      else if (what === 3) { sel.gps.enterLocationRect(climate); out.push(['enter', climate]); }
      else out.push(['choices', index, sel.choices(index)]);
    }
    rec.note('selector', [seed * 97], out);
  }

  // ---- the read, as the game makes it
  for (const mudex of [false, true]) {
    const read = dexRead({ mudex, log: () => {} });
    rec.note('dexRead', [mudex], {
      careers: careersOut(read.careers), ...enemiesOut(read), encounters: encountersOut(read.encounters),
    });
    for (const id of classicIds) if (ENEMY_BASICS[id]) rec.call('dexClassicRow', (i, row, m) => dexClassicRow(i, row, { mudex: m }), id, ENEMY_BASICS[id], mudex);
  }
  const read = dexRead({ mudex: false, log: () => {} });
  const ids = [...read.enemies.keys(), ...read.classic.keys(), 0, 15, 146, 9999];
  const propsOf = (id) => read.enemies.get(id)?.props ?? read.classic.get(id)?.props ?? null;

  // ---- the doors
  for (const id of ids) {
    rec.call('dexClassTable', (i) => dexClassTable(i, propsOf), id);
    rec.call('dexEnemyNameText', dexEnemyNameText, id);
  }
  for (const t of ['guard', 'KNIGHT', 'Knight_CityWatch', 'mage', 'nobody', '', null]) rec.call('dexClassTableOf', (tb) => dexClassTable(5, () => ({ equipmentTable: tb })), t);
  _resetModSettings();
  for (const newArmor of [false, true]) {
    setModSetting('roleplay-realism-items', 'Enabled', true);
    setModSetting('roleplay-realism-items', 'newArmor', newArmor);
    for (const slot of ['ChestArmor', 'LegsArmor', 'LeftArm', 'RightArm', 'Feet', 'Gloves', 'Head', 'Nope'])
      for (const bits of [0, 64, 128, 192, 256, 320, 384, 448, 511, -1, 1e10])
        for (const roll of [0.1, 0.7]) rec.call('dexArmorTemplateIndex', (s, b, rl, na) => dexArmorTemplateIndex(s, { weaponArmorShieldsBitfield: b }, () => rl), slot, bits, roll, newArmor);
  }
  _resetModSettings();
  {
    const logs = [];
    const books = createDexSpellbooks(read.spellbooks, propsOf, { ids, log: (l, m) => logs.push([l, m]) });
    rec.note('spellbookLogs', [], logs);
    for (const id of ids) for (const level of [0, 1, 3, 5, 9, 12, 17, 18, 30]) rec.call('spellbook', (i, l) => books.spellbook({ mobileType: i }, l), id, level);
    rec.note('spellbookTables', [], [...DEX_SPELLBOOK_TABLES].map(([n, t]) => [n, t]));
  }
  const hit = createDexMonsterHit(propsOf);
  for (const mt of [...ids, 3, 6, 20, 28]) {
    for (const onHit of [null, 0, 3, 9, 10, 11, 12, 13, 14]) {
      const spells = [];
      const p = onHit == null ? propsOf : (id) => ({ ...(propsOf(id) ?? {}), onHitEffect: onHit });
      const h = onHit == null ? hit : createDexMonsterHit(p);
      h({ mobileType: mt }, { activeEffects: [], isPlayer: false }, 3, { readySpell: (s) => spells.push(s), rolls: () => 0.99 });
      rec.note('monsterHitSpells', [mt, onHit], spells);
    }
  }
  const doors = createDexCombatDoors(read.enemies, propsOf);
  for (const id of ids) {
    rec.call('skeletal', (i) => doors.skeletal({ mobileType: i }), id);
    rec.call('group', (i) => doors.group(i), id);
    rec.call('language', (i) => doors.language({ mobileType: i }), id);
    rec.call('gender', (i) => doors.gender(i), id);
  }

  // ---- ids, switches, bodies, pictures, troll
  rec.note('DEX_ENEMY_IDS', [], DEX_ENEMY_IDS);
  for (const [latch, on, mlatch, meaner] of [[undefined, false, undefined, true], [undefined, true, undefined, false], [true, false, true, true], [false, true, false, true]]) {
    _resetModSettings();
    setModSetting(DEX_VENDOR, 'Enabled', on);
    if (latch !== undefined) latchModLoaded(DEX_VENDOR, latch);
    if (mlatch !== undefined) latchModLoaded(MUDEX_VENDOR, mlatch);
    rec.note('switches', [latch ?? null, on, mlatch ?? null, meaner], [dexLoaded(), mudexLoaded(), meanerMonstersAlone(meaner)]);
  }
  _resetModSettings();
  rec.note('DEX_CREATURE_MATCH', [], DEX_CREATURE_MATCH);
  rec.note('DEX_PERSON_FOES', [], DEX_PERSON_FOES);
  const entries = dexSpriteEntries({ fetchBytes: () => null });
  rec.note('spriteFlags', [], entries.every((e) => e.standIn === true && e.readOnly === true));
  rec.note('dexSpriteEntries', [], entries.map((e) => [e.archive, e.record, e.frame, e.map, e.fileName, typeof e.build === 'function' ? 1 : 0]));
  rec.note('dexXmlScales', [], dexXmlScales());
  rec.note('TROLL_CORPSE', [], { ...TROLL_CORPSE, radius: TROLL_TRIGGER_RADIUS });
  rec.call('trollCorpseEntity', trollCorpseEntity, { name: 'Troll', strength: 9 });
  rec.call('trollCorpseEntity', trollCorpseEntity, undefined);
};
