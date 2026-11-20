// A save's JSON rules (systems/save/save.js), the slots over a storage (saveSlots.js), the zip transfer
// (saveTransfer.js) and base64 (base64Bytes.js) as the JS answers them. The storage is a fake with localStorage's surface
// and an optional quota (tests/save.rs `MemStorage` matches it); each scenario is a list of ops run on both sides.
import * as SV from '../../../src/systems/save/save.js';
import * as SL from '../../../src/systems/save/saveSlots.js';
import * as TR from '../../../src/systems/save/saveTransfer.js';
import { base64ToBytes, bytesToBase64 } from '../../../src/systems/save/base64Bytes.js';
import { stashedItemLists } from '../../../src/net/realm/realmGoldLaw.js';
import { BUILD_TAG } from '../../../src/buildTag.js';
import { rng } from './common.mjs';

class Fake {
  constructor(quota = null) { this.m = new Map(); this.quota = quota; }
  get length() { return this.m.size; }
  key(i) { return [...this.m.keys()][i] ?? null; }
  getItem(k) { return this.m.has(k) ? this.m.get(k) : null; }
  used() { let n = 0; for (const [k, v] of this.m) n += k.length + v.length; return n; }
  setItem(k, v) {
    v = String(v);
    const old = this.m.has(k) ? k.length + this.m.get(k).length : 0;
    if (this.quota != null && this.used() - old + k.length + v.length > this.quota) throw Object.assign(new Error('quota'), { name: 'QuotaExceededError' });
    this.m.set(k, v);
  }
  removeItem(k) { this.m.delete(k); }
  dump() { return [...this.m]; }
}

const ops = {
  set: (s, k, v) => { s.m.set(k, v); return null; },
  enumerate: (s) => { const e = SL.enumerateSaves(s); return { info: [...e.info], characterSaves: [...e.characterSaves] }; },
  migrate: (s) => SL.migrateLegacyQuicksave(s),
  firstFree: (s) => SL.firstFreeKey(s),
  infoOf: (s, k) => SL.saveInfoOf(k, s),
  keysOf: (s, n) => SL.saveKeysOfCharacter(n, s),
  names: (s) => SL.characterNames(s),
  find: (s, n, sn, id) => SL.findSave(n, sn, s, id),
  recent: (s) => SL.findMostRecentSave(s),
  save: (s, n, sn, snap, shot, now) => SL.saveSlot(n, sn, snap, { screenshot: shot, storage: s, now }),
  load: (s, k) => SL.loadSlot(k, s),
  restorable: (s, k) => SL.restorableSlot(k, s),
  restorables: (s) => SL.restorableSaves(s),
  firstNamed: (s, n) => SL.firstRestorable((e) => e.info?.characterName === n, s),
  mostRecent: (s) => SL.mostRecentRestorable(s),
  shot: (s, k) => SL.screenshotOf(k, s),
  del: (s, k) => SL.deleteSave(k, s),
  rename: (s, k, n) => SL.renameSave(k, n, s),
  hasQuick: (s, n, id) => SL.hasQuickSave(n, s, id),
  quickLoad: (s, n, id) => SL.quickLoadSlot(n, s, id),
  exitNames: (s, e, dead) => SL.exitAutosaveNames(e, { deathUp: dead, storage: s }),
  slotsOf: (s) => TR.slotsOf(s),
  exportEntries: (s) => TR.exportEntries(s).map((e) => ({ name: e.name, data: Array.from(e.data) })),
  exportZip: (s) => { const z = TR.exportSavesZip(s); return z ? Array.from(z) : null; },
  importFrom: (s, entries) => TR.importSlots(TR.collectSlots(entries.map((e) => ({ name: e.name, data: Uint8Array.from(e.data) }))), s),
  quota: (s, q) => { s.quota = q; return null; },
};

function scenario(rec, name, list) {
  const s = new Fake();
  const out = [];
  for (const [op, ...args] of list) {
    let r;
    try { r = { ok: ops[op](s, ...args) }; } catch (e) { r = { throws: String(e?.message ?? e) }; }
    out.push({ r, store: s.dump() });
  }
  rec.note('scenario', [name, list], out);
}

const snap = (name, extra = {}) => ({ v: 1, name, characterId: `id-${name}`, classicMinutes: 1000.7, items: [{ t: 1 }], ...extra });
const enc = new TextEncoder();
const fileOf = (name, text) => ({ name, data: Array.from(enc.encode(text)) });

export default async function (rec) {
  rec.note('BUILD_TAG', [], BUILD_TAG);
  rec.note('consts', [], [SV.SAVE_VERSION, SV.QUICKSAVE_KEY, SL.QUICK_SAVE_NAME, SL.SCREENSHOT_W, SL.SCREENSHOT_H, SV.FACTION_RELATION_COLUMNS]);
  // slots
  scenario(rec, 'basic', [
    ['save', 'Ann', 'QuickSave', snap('Ann'), null, 100],
    ['save', 'Ann', 'Slot A', snap('Ann', { classicMinutes: 5 }), 'data:image/jpeg;base64,AAEC', 300],
    ['save', 'Bob', 'QuickSave', snap('Bob', { characterId: '' }), null, 200],
    ['save', 'Ann', 'QuickSave', snap('Ann', { classicMinutes: 2000 }), null, 400],
    ['enumerate'], ['names'], ['keysOf', 'Ann'], ['keysOf', 'Nobody'], ['find', 'Ann', 'Slot A', null], ['find', 'Ann', 'Slot A', 'id-Ann'],
    ['find', 'Ann', 'Slot A', 'id-other'], ['recent'], ['restorables'], ['mostRecent'], ['firstNamed', 'Bob'], ['firstNamed', 'Zed'],
    ['hasQuick', 'Bob', null], ['hasQuick', 'Bob', 'id-Bob'], ['quickLoad', 'Ann', 'id-Ann'], ['shot', 1], ['shot', 0],
    ['rename', 1, 'Slot A'], ['rename', 1, 'Slot B'], ['rename', 9, 'x'], ['exitNames', { name: 'Ann', health: 5, characterId: 'id-Ann' }, false],
    ['exitNames', { name: 'Ann', health: 0 }, false], ['exitNames', { name: 'Ann', health: 5 }, true], ['exitNames', { name: 'Bob', health: 1 }, false],
    ['del', 0], ['del', 0], ['firstFree'], ['save', 'Cy', 'QuickSave', snap('Cy'), null, 50], ['enumerate'],
    ['save', 'Cy', 'QuickSave', null, null, 1], ['save', 'Cy', 'Old', { v: 0, name: 'Cy' }, null, 999], ['restorable', 3], ['restorables'],
  ]);
  scenario(rec, 'legacy', [
    ['set', 'dagger.quicksave', JSON.stringify({ v: 1, name: 'Old', classicMinutes: 77 })],
    ['set', 'dagger.saveinfo.0', 'not json'], ['set', 'dagger.save.1', '{}'], ['set', 'dagger.saveinfo.x', '{}'], ['set', 'dagger.saveinfo.-1', '{}'],
    ['set', 'dagger.saveinfo.03', JSON.stringify({ saveName: 'Q', characterName: 'Z', dateAndTime: { realTime: 'NaN' } })],
    ['set', 'dagger.saveinfo.5', 'null'], ['set', 'dagger.saveinfo.6', '7'], ['set', 'dagger.save.', '{}'],
    ['firstFree'], ['enumerate'], ['firstFree'], ['recent'], ['slotsOf'],
    ['set', 'dagger.quicksave', '{bad'], ['migrate'], ['enumerate'],
  ]);
  scenario(rec, 'quota', [
    ['save', 'Ann', 'QuickSave', snap('Ann'), 'data:image/png;base64,AAAA', 10],
    ['quota', 260], ['save', 'Ann', 'QuickSave', snap('Ann', { big: 'x'.repeat(40) }), 'data:image/png;base64,' + 'A'.repeat(60), 20],
    ['save', 'Ann', 'QuickSave', snap('Ann', { big: 'y'.repeat(5) }), null, 30],
    ['save', 'Dee', 'QuickSave', snap('Dee'), null, 40],
    ['quota', null], ['enumerate'],
    ['set', 'dagger.quicksave', JSON.stringify({ name: 'L' })], ['quota', 10], ['migrate'], ['quota', null], ['migrate'],
  ]);
  // transfer: export one store, import into another holding a clash
  const src = [
    ['save', 'Ann', 'QuickSave', snap('Ann'), 'data:image/jpeg;base64,/9j/4AAQ', 100],
    ['save', 'Ann', 'B', snap('Ann', { classicMinutes: 9 }), 'data:text/plain,hello', 200],
    ['save', 'Bob', 'QuickSave', snap('Bob'), 'data:image/png;base64,iVBO R w==', 300],
    ['slotsOf'], ['exportEntries'], ['exportZip'],
  ];
  scenario(rec, 'export', src);
  const s0 = new Fake();
  for (const [op, ...a] of src.slice(0, 3)) ops[op](s0, ...a);
  const entries = TR.exportEntries(s0).map((e) => ({ name: e.name, data: Array.from(e.data) }));
  entries.push(fileOf('junk/SAVE9/SaveData.txt', '{"v":1}'), fileOf('junk/SAVE9/SaveInfo.txt', '{"saveName":"Nine"}'));
  entries.push(fileOf('SAVE9/Screenshot.dataurl', 'data:x'), fileOf('SAVE9/Screenshot.png', 'png!'));
  entries.push(fileOf('SAVE07/SaveData.txt', '{}'), fileOf('Saves/SAVE8/SaveData.txt', '{bad'), fileOf('Saves/SAVE8/SaveInfo.txt', '{}'));
  entries.push(fileOf('Saves/SAVE11/SaveData.txt', '﻿{"a":1}'), fileOf('Saves/SAVE11/SaveInfo.txt', '{"saveName":"Eleven"}'), fileOf('SAVE12/x.txt', '1'));
  scenario(rec, 'import', [
    ['save', 'Bob', 'QuickSave', snap('Bob'), null, 5], ['save', 'Zed', 'Z', snap('Zed'), null, 6],
    ['importFrom', entries], ['importFrom', entries], ['enumerate'],
  ]);
  scenario(rec, 'importQuota', [['quota', 400], ['importFrom', entries]]);
  for (const n of ['Saves/SAVE3/SaveData.txt', 'SAVE3/SaveInfo.txt', 'x/y/SAVE12/Screenshot.jpg', 'SAVE03/a', 'SAVE/a', 'xSAVE3/a', 'SAVE3/', 'SAVE3/a/b', 'SAVE99999999999999999999999/a'])
    rec.call('slotPathOf', TR.slotPathOf, n);
  const r = rng(11);
  for (let len = 0; len < 40; len++) {
    const b = Array.from({ length: len }, () => Math.floor(r() * 256));
    rec.call('base64', (b) => { const s = bytesToBase64(b); return [s, Array.from(base64ToBytes(s))]; }, b);
    rec.call('crc32', (b) => TR.crc32(Uint8Array.from(b)), b);
  }
  for (const s of ['', 'QQ', 'QQ==', 'Q Q=\n=', '***', 'AAEC!!', 'SGVsbG8gd29ybGQ']) rec.call('base64ToBytes', (s) => Array.from(base64ToBytes(s)), s);
  for (const s of ['data:image/jpeg;base64,AAEC', 'data:image/png;base64,AA EC\n', 'data:image/gif;base64,AA', 'data:image/jpeg;base64,', 'plain', '', null])
    rec.call('shotToFile', (s) => { const f = TR.shotToFile(s); return f && { name: f.name, data: Array.from(f.data) }; }, s);
  for (const [n, t] of [['Screenshot.jpg', 'abc'], ['Screenshot.dataurl', '﻿data:x'], ['Other.jpg', 'a']])
    rec.call('fileToShot', (n, t) => TR.fileToShot(n, enc.encode(t)), n, t);
  // save.js JSON rules
  rec.call('newSkillsRecentlyRaised', SV.newSkillsRecentlyRaised);
  for (const a of [{ kind: 'x', caster: { big: 1 }, effect: { a: 1 }, statMods: { s: 2 } }, {}, { caster: null }])
    rec.call('copyEffectEntry', SV.copyEffectEntry, a);
  const bag = { a: { material: 'iron', qty: 5 }, b: { material: 'iron', qty: 0 }, c: { material: 3, qty: 1 }, d: { material: 'x', qty: 200, order: 'spend' },
    e: { material: 'x', qty: 201 }, f: { material: 'x', qty: 2.5 }, g: { material: 'x', qty: 1, order: 'nope' }, h: null, ['k'.repeat(65)]: { material: 'x', qty: 1 },
    ['é'.repeat(64)]: { material: 'x', qty: 1, order: 'work', more: 1 } };
  for (const b of [bag, null, [], 'x', {}]) rec.call('bagTakesSaved', SV.bagTakesSaved, b);
  // factions: [dict entries, snapshot to restore]
  const dict = () => new Map([[5, { rep: 1, flags: 0, power: 3, ally1: 2, ruler: 9 }], [2, { rep: -4, flags: 1, power: 0 }], [40, { rep: 0, flags: 2, power: 7, enemy2: 5 }]]);
  const asSaved = (v) => JSON.parse(JSON.stringify(v));
  rec.note('snapshotFactionRep', [[...dict()]], asSaved(SV.snapshotFactionRep({ dict: dict() })));
  for (const sn of [{ ids: [2, 5, 99], rep: [10, 20, 30], flags: [1, 1, 1], power: [4, 5, 6], ally1: [7, 8, 9] }, { ids: [40], rep: [], flags: [9], power: [8] }, null, {}]) {
    const d = dict();
    const ok = SV.restoreFactionRep({ dict: d }, sn);
    rec.note('restoreFactionRep', [[...dict()], sn], asSaved({ ok, dict: [...d].sort((a, b) => a[0] - b[0]) }));
  }
  // pending spells: the index's spells are {index, name}
  const book = new Map([[3, { index: 3, name: 'Fire' }], [7, { index: 7, name: 'Ice' }]]);
  for (const e of [{ spellsPending: [3, 4, 7] }, { spellsPending: [4], spells: [{ index: 1 }] }, { spellsPending: [] }, {}, { spellsPending: [7], spells: null }]) {
    const before = structuredClone(e);
    const n = SV.resolvePendingSpells(e, book);
    rec.note('resolvePendingSpells', [before], { n, e });
  }
  for (const [e, own] of [[{ activeEffects: [{ kind: 'disease', lastDay: 9, startingDay: 1, lastMinute: 99999 }, { lastTimeFed: 5000, lastUrgeNotify: 'x' }, null, 5] }, 2880],
    [{ activeEffects: [{ kind: 'disease', lastDay: 3 }] }, 2880.5], [{}, 10], [null, 10], [{ activeEffects: [{ lastMinute: 50 }] }, NaN]]) {
    const copy = structuredClone(e);
    const n = SV.clampMarkersAheadOf(copy, own);
    rec.note('clampMarkersAheadOf', [e, own], { n, e: copy });
  }
  const door = (id, group) => ({ door: { doorType: 1 }, group, dfLocation: id == null ? undefined : { dungeon: { recordElement: { header: { locationId: id } } } } });
  const doors = [door(10, 'g1'), door(20, 'g2'), door(null, 'g3')];
  for (const [site, key] of [[null, 'dungeon:20'], [{ group: 'g3' }, 'dungeon:99'], [{ group: 'g9' }, 'dungeon:10x'], [null, null], [{ group: null }, 'x'], [{ group: 'g1' }, 'dungeon:']])
    rec.note('dungeonStartDoorFor', [doors, site, key], (() => { const d = SV.dungeonStartDoorFor(doors, site, key); return d == null ? null : d === site ? 'site' : doors.indexOf(d); })());
  const locs = [{ hasDungeon: true, dungeon: { recordElement: { header: { locationId: 7 } } }, mapTableData: { x: 3, y: 4 } },
    { hasDungeon: false, dungeon: { recordElement: { header: { locationId: 8 } } }, mapTableData: { x: 1, y: 1 } },
    { hasDungeon: true, dungeon: { recordElement: { header: { locationId: 9 } } }, mapTableData: { x: -1, y: 2 } },
    { hasDungeon: true, dungeon: { recordElement: { header: { locationId: 12 } } }, mapTableData: { x: 1400, y: 900 } }];
  const toPixel = (t) => (t.x < 0 ? null : { x: t.x * 2, y: t.y * 2 + 0.5 });
  for (const k of ['dungeon:7', 'dungeon:8', 'dungeon:9', 'dungeon:12', 'dungeon:1', 'x', null]) rec.call('dungeonPixelFor', (k) => SV.dungeonPixelFor(k, locs, toPixel), k);
  // every list of items: a save touching each place
  const it = (n) => ({ n });
  const fullSnap = {
    items: [it(1)], wagonItems: [it(2)], bagItems: 'no', furnishings: [], otherItems: [it(3)],
    sceneCache: { scenes: [{ lootContainers: [{ items: [it(4)] }, { items: 5 }], droppedPiles: [{ items: [it(5)] }], decorItems: { a: [it(6)], 'b/c~': [it(7)] }, decorOwn: { p: [it(8)] }, guildShelves: { s: { items: [it(9)] } } }, null] },
    world: { piles: [{ items: [it(10)] }], droppedLoot: [{ items: [it(11)] }], foes: [{ dead: true, items: [it(12)] }, { dead: false, items: [it(13)] }], guards: [{ items: [it(14)] }] },
    interior: { foes: [{ items: [it(15)] }], guards: [{}] },
    modData: { 'come-sail-away': { placedBoats: [{ Items: [it(16)] }], packedCargoes: { x: [it(17)], y: 3 } }, NavalCombat: { party: { party: [{ items: [it(18)] }] } },
      Revenant: { list: [{ sworn: true, companion: { items: [it(19)], gear: { a: it(20), b: null, c: 4 } }, took: [it(21)] }, { sworn: true, defeated: true, companion: { items: [it(22)] } }] },
      ProjectLegacy: { people: [{ bequest: [it(23)] }], pending: { bequest: [it(24)] }, remains: [{ items: [it(25)], first: [it(26)] }] } },
    quest: { machine: { quests: [{ resources: [{ resourceSpecific: { item: it(27), itemQueue: [it(28)] } }, { resourceSpecific: {} }] }] } },
    dragonKeep: { bags: [it(29)] },
  };
  rec.call('savedItemLists', SV.savedItemLists, fullSnap);
  rec.call('savedItemListsOwn', (s) => SV.savedItemLists(s, { items: [it(100)], otherItems: [it(101)] }), fullSnap);
  rec.call('stashedItemLists', stashedItemLists, fullSnap);
  rec.call('savedItemLists', SV.savedItemLists, {});
  // orphans: quests 1 (live) and 2 (tombstoned); templates 0 (named) and 999 (none)
  const quests = { 1: { questTombstoned: false }, 2: { questTombstoned: true } };
  const ent = {
    items: [{ questItem: true, questUID: 1, equipSlot: 'Head' }, { questItem: true, questUID: 2, equipSlot: 'Head' }, { questItem: true, questUID: 3 }, { templateIndex: 0 }, { templateIndex: 99999, name: 'Named' }, { templateIndex: 99999, equipSlot: 'RightHand' }, null],
    wagonItems: [{ templateIndex: 99999, shortName: 'S' }, { templateIndex: 99999 }], otherItems: [{ questItem: true }], dragonKeep: { bags: [{ templateIndex: 99999 }] },
  };
  // removeOrphanedItems with no entity (equip.js's unequip is the item crate's); the Rust test checks its own unequip calls
  const e = structuredClone(ent);
  let n = 0;
  for (const list of [e.items, e.wagonItems, e.bagItems ?? [], e.dragonKeep?.bags ?? [], e.otherItems]) n += SV.removeOrphanedItems(null, list, (u) => quests[u] ?? null);
  rec.note('removeAllOrphanedItems', [ent], { n, e });
}
