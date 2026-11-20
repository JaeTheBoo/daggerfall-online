// Who owns each field of a realm save (net/realm/saveOwners.js) against crates/dfo-rulesc/src/net/realm/save_owners.rs:
// fixtures/rulesc/net_save_owners.json. The live switches (skills held, page fields held, standing held) are set per
// case and passed as the case's first argument.
import * as SO from '../../../src/net/realm/saveOwners.js';
import { holdStanding } from '../../../src/net/realm/standingReps.js';
import { rulescCases } from './cases.mjs';
import { mutants, netCases } from './net_kit.mjs';

const { add, write } = netCases(rulescCases);
const sw = [
  { all: false, page: [], st: false },
  { all: true, page: ['factionRep', 'guildMemberships', 'skills'], st: false },
  { all: false, page: ['factionRep'], st: true },
];
const set = (s) => {
  SO.holdAllSkills(s.all);
  SO.holdPageFields(s.page);
  holdStanding(s.st);
};

add('tables', [], [Object.entries(SO.SERVER_FIELDS), SO.CLIENT_FIELDS, SO.PAGE_FIELDS, SO.BASE_SKILL_SLOTS, SO.FIELD_RULES]);
const keys = [...Object.keys(SO.SERVER_FIELDS), ...SO.CLIENT_FIELDS, ...SO.PAGE_FIELDS, 'unknownField', 'constructor', ''];
for (const s of sw) {
  set(s);
  add('ownerOf', [s, keys], keys.map((k) => SO.ownerOf(k)));
  add('ruleOf', [s, keys], keys.map((k) => SO.ruleOf(k)));
  add('skillsAllHeld', [s], SO.skillsAllHeld());
  add('heldPageField', [s, keys], keys.map((k) => SO.heldPageField(k)));
}

const samples = {
  level: 12, stats: { strength: 50, intelligence: 40, willpower: 30, agility: 20, endurance: 60, personality: 70, speed: 80, luck: 100 },
  maxHealth: 30, startingLevelUpSkillSum: 0, currentLevelUpSkillSum: 1.5, oghmaRead: 2, lastSkillCheckTime: 7.5, timeOfLastSkillTraining: 0,
  skills: [5, null, 200, 0], skillUses: [1, 2, null], skillProgress: [0.5, 1], bankAccounts: [{ accountGold: -5, loanTotal: 3, loanDueDate: 4.5 }, null, {}],
  houses: [null, { a: 1 }], ownedShip: -1, shipCrossed: true, loanAmnesty: 0, loanHeldDue: 9, sceneDecorPaid: { a: 120000, b: 0 },
  daedraSummonDay: 360, daedraSummonIndex: 15, rewardBook: { n: { a: 1 } }, rentedRooms: [{ mapId: 1, buildingKey: 2, expiryMinutes: 3.5, allocatedBedIndex: 0, nights: 2, heldEnd: 7 }],
  yardShips: [{ u: 1, h: 4, v: 10000000, c: 1000, r: { hull: 16 } }, { u: 2, h: 0, v: 0 }], yardCargo: { wine: 1000000, ale: 1 },
  yardCharts: [[0, 0], [4294967295, 1]], yardJobs: [['12,-34:1234567:12', '12,-34', 1000000, 2], ['-1,2:1:1', '-1,2', 0, 0]],
  seaFights: { f: [[1, 63, 1, 2, 3, 3, -100000, 100000, 255, 15, 1000000, 4294967295]], g: [[3, 9007199254740991, 4294967295, 64]], l: [[15, 100000000]], c: [['1,2:3:4', 3, 5, 5, 5, 2, 7, 8, -9, 9, 2, 63, [1, 2]]], n: 5 },
  other: 'anything',
};
for (const [k, v] of Object.entries(samples))
  for (const m of mutants(v, undefined, 3).slice(0, 150)) add('lawfulSet', [{ [k]: m }], SO.lawfulSet({ [k]: m }));
for (const m of mutants(samples.seaFights, undefined, 3)) add('seaFightsCopy', [m], SO.seaFightsCopy(m));
for (const v of [null, undefined, 5, { f: 'x' }, { c: [[1, 2]], n: 0 }]) add('seaFightsCopy', [v], SO.seaFightsCopy(v));

const canon = [null, 0, -0, 1.5, 1e21, 'a"b', [1, { b: 2, a: [3, null] }], { z: 1, a: { y: 2, b: 3 } }, { a: [] }, true, 'é ', { 'é': 1, b: 2, B: 3 }];
for (const v of canon) add('canonical', [v], SO.canonical(v));
for (const a of canon) for (const b of [null, undefined, 0, { a: [], z: 1 }, 'x']) add('sameValue', [a, b], SO.sameValue(a, b));

const book = [{ id: 1, n: 'a' }, { id: 2, n: 'b' }, { n: 'b', id: 2 }];
for (const page of [book, [], [book[1]], [book[2], book[0]], [book[0], book[0]], [{ id: 3 }], null, 'x', [...book, book[0]]])
  for (const have of [book, [], null]) add('bookWithin', [have, page], SO.bookWithin(have, page));
const room = { mapId: 1, buildingKey: 2, expiryMinutes: 100, nights: 3 };
const old = { mapId: 5, buildingKey: 6, expiryMinutes: 50 };
for (const page of [[room], [], [{ ...room, expiryMinutes: 90, nights: 2 }], [{ ...room, expiryMinutes: 101 }], [{ ...room, nights: 4 }], [{ ...room, nights: undefined }], [old], [{ ...old, nights: 350 }], [{ ...old, nights: 351 }], [{ ...room, mapId: 2 }], [room, room], [null], 'x', [{ ...room, nights: 1.5 }]])
  for (const have of [[room, old], [old], null]) add('fallsWithin', [have, page], SO.fallsWithin(have, page));

const career = { name: 'Spellsword', martialMirror: { x: 1 }, arcaneMirror: 2, hp: 3 };
for (const c of [career, null, 5, {}, []]) {
  add('bareCareer', [c], SO.bareCareer(c));
  for (const save of [{ martialPath: 'blade', arcanePath: 'fire', pathPrompted: true, characterId: 'c1' }, { arcanePath: null }, {}])
    add('careerWithMirrors', [c, save], SO.careerWithMirrors(c, save));
}
for (const key of SO.SLOT_FIELDS) for (const list of [[5, 1.5, -1, 201, null, 'x', 7], null, 'abc']) for (const i of [0, 1, 2, 3, 4, 5, 6, 9])
  add('slotValue', [key, list, i], SO.slotValue(key, list, i));

const fieldsA = { level: 3, career: { name: 'A' }, skills: [1, 2, 3, 40, 5], held: { minutes: 0, seconds: 0, raise: null, train: null, night: null } };
for (const s of sw) {
  set(s);
  for (const save of [{ ...fieldsA, name: 'x', items: [1], factionRep: {}, unknown: 4 }, null, { skillUses: [1] }])
    for (const slots of [true, false]) add('serverFieldsOf', [s, save, slots], SO.serverFieldsOf(save, { slots }));
  for (const key of SO.SLOT_FIELDS)
    for (const [have, page] of [[[1, 2, 3, 40, 5], [1, 2, 3, 40, 5]], [[1, 2, 3, 40, 5], [9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9]], [null, [1, 2]], [[0, 0, 0, 7], null], [[0, 0, 0, 0], [0, 0, 0, null, 'x']], [[0, 0, 0, 1.5], [0, 0, 0, 1.5]]])
      add('slotsTaken', [s, key, have, page], SO.slotsTaken(key, have, page));
  for (const st of [{ level: 2 }, { level: 2, skills: [] }, { factionRep: {} }, { level: 1, items: [] }, { nope: 1 }, null, [], { guildMemberships: {} }])
    add('serverSetOf', [s, st], SO.serverSetOf(st));
}
for (const sum of [{ face: 1, level: 99 }, null, 7])
  for (const save of [{ level: 5, career: { name: 'Mage' }, race: 'Breton' }, { level: 1.5, career: { name: 3 }, race: 5 }, null])
    add('summaryOwned', [sum, save], SO.summaryOwned(sum, save));
const judged = { skills: [1, 2, 3], skillUses: [5, 5, 5], skillProgress: [0, 0] };
for (const st of [{ skills: [1, 9, 3, 4], skillUses: [6, 5, 4, 2], skillProgress: [0, 1], level: 3 }, { skills: 'x', level: null }, { skillUses: [5, 5, 5] }, {}])
  for (const save of [{ skills: [0, 0], name: 'n' }, {}])
    for (const j of [judged, null]) add('withActSlots', [save, j, st], SO.withActSlots(save, j, st));
for (const st of [{ level: 4, martialPath: 'axe' }, {}, { career: { name: 'X', martialMirror: 1 } }])
  for (const save of [{ career: { name: 'A' }, arcanePath: 'p', characterId: 'id' }, { level: 1 }])
    add('withServerSet', [save, st], SO.withServerSet(save, st));

// The merge: server fields against page saves over each rule.
const NOW = 1_800_000_000_000;
const heldA = { minutes: 100, seconds: 2000, raise: null, train: null, night: null };
const heldB = { minutes: 100, seconds: 2000, raise: null, train: null, night: 1800, lo: 5 };
const fields = {
  level: 5, race: 'Breton', characterId: 'id1', legacyChoice: null, binderGift: 2, classicMinutes: 1000, worldMinutes: 500000, restNightAt: 900,
  spells: [{ n: 1 }, { n: 2 }], rentedRooms: [room], career: { name: 'Mage', arcaneMirror: { path: 'x' } }, arcanePath: 'x', held: heldA,
  skills: [10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10], factionRep: { ids: [41, 5], rep: [10, 3] },
};
const pages = [
  {},
  { ...fields },
  { level: 6, race: 'Nord', characterId: 'id2', legacyChoice: 'x', binderGift: 3, classicMinutes: 1200.7, worldMinutes: 600000.5, restNightAt: 1100, spells: [{ n: 2 }], rentedRooms: [], name: 'P', items: [1] },
  { binderGift: 1, classicMinutes: 900, worldMinutes: -5, restNightAt: 'x', spells: [{ n: 3 }], rentedRooms: [{ ...room, nights: 9 }], held: { minutes: 9 } },
  { classicMinutes: 2 ** 31, worldMinutes: 1e9, restNightAt: 950, newField: 1, factionRep: { ids: [41, 5], rep: [0, 0] }, guildMemberships: { mortal: {}, vampire: {} } },
  { career: { name: 'Mage' }, arcanePath: 'x', skills: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22], skillUses: [1, 2], restNightAt: 1000, classicMinutes: 1000 },
];
for (const s of sw) {
  set(s);
  for (const page of pages)
    for (const held of [null, heldA, heldB, { bad: 1 }])
      for (const f of [fields, {}]) {
        const r = SO.mergeServerFields(f, page, { now: NOW, held });
        add('mergeServerFields', [s, f, page, NOW, held], r);
      }
}
console.log(`net_save_owners: ${write('net_save_owners.json')} cases`);
