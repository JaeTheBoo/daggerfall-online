// The nr group's rules, part one (crates/dfo-sysb/src/nr): the port's places, the player menu's bind, the raise's
// told pass, quick loot's take-all, the rite chest, the realm act's lines and queue.
import * as port from '../../../src/systems/portPlaces.js';
import { townSeed } from '../../../src/systems/merchantYards.js';
import * as peer from '../../../src/systems/peerMenuBind.js';
import { getPref, setPref } from '../../../src/systems/uiPrefs.js';
import { toldPass, raiseWaitLine } from '../../../src/systems/raiseAct.js';
import * as ql from '../../../src/systems/quickLoot.js';
import * as rite from '../../../src/systems/riteChest.js';
import { modSaveRecords as getModSaveData, restoreModSaveRecords as restoreModSaveData } from '../../../src/systems/modSaveData.js';
import * as acts from '../../../src/systems/realmActs.js';
import { sysbCases } from './cases.mjs';

const c = sysbCases();
const mulberry32 = (a) => () => {
  a = (a + 0x6d2b79f5) | 0;
  let t = Math.imul(a ^ (a >>> 15), 1 | a);
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
};
const clone = (v) => JSON.parse(JSON.stringify(v ?? null));
const junkStr = ['shipyard', 'crewhall', 'lighthouse', 'docks', 'stable', 'wagon', 'joinery', 'Docks', '', null, 3];

// the port's places
for (const k of junkStr) {
  c.add('validPortPlace', [k], port.validPortPlace(k));
  c.add('validPortSite', [k], port.validPortSite(k));
  c.add('foundBuildingKey', [k], port.foundBuildingKey(k));
  c.add('foundTalkGroup', [k], port.FOUND_TALK_GROUPS[k] ?? null);
}
c.add('foundKindOrder', [], [...port.FOUND_KIND_ORDER]);
for (const t of [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, -1, 2.5, NaN, null])
  for (const p of [true, false]) c.add('isPortTown', [t, p], port.isPortTown({ mapTableData: { locationType: t } }, p));
for (const h of [true, false]) for (const b of [0, 16, 1, null, -3])
  c.add('portTownByData', [h, b], port.portTownByData({ mapTableData: { mapId: 5 }, exterior: { exteriorData: { portTownAndUnknown: b ?? undefined } } }, () => h));
for (const k of [...port.FOUND_KIND_ORDER.map((x) => port.foundBuildingKey(x)), -1, 0, 99999])
  c.add('lettersOnMap', [k], port.lettersOnMap(k));
for (const m of [0, 1, 1234, 4000000, -7, 2 ** 31, 65535.5]) for (const k of ['shipyard', 'crewhall', 'lighthouse', 'docks', 'nowhere'])
  c.add('portKeeperSeed', [m, k], townSeed(m, port.PORT_PLACES[port.validPortPlace(k) ?? 'shipyard'].seed));
for (const k of ['shipyard', 'crewhall', 'lighthouse', 'docks', 'nowhere', null])
  for (const kn of ['Halbrecht', '', null, '  Voss ', 7]) for (const tn of ['Sentinel', '', '  Vivec  ', null, 12])
    c.add('portPlaceName', [k, kn, tn], port.portPlaceName(k, { keeperName: kn, townName: tn }));
c.add('portPlaceName', ['docks', undefined, undefined], port.portPlaceName('docks'));
const rows = [
  { kind: 'shipyard', x: 10, z: -20, name: 'Halbrecht Yard' },
  { kind: 'docks', x: 1.5, z: 3 },
  { kind: 'lighthouse', x: 0, z: 0, name: '' },
  { kind: 'crewhall', x: NaN, z: 1 },
  { kind: 'stable', x: 1, z: 1 },
  { kind: 'crewhall', x: 4, z: '5' },
  { kind: 'crewhall', x: 4, z: 5 },
  null,
];
c.add('portDirectoryRows', [rows], port.portDirectoryRows(rows));
c.add('portDirectoryRows', [[]], port.portDirectoryRows([]));

// the player menu's bind
const PREF = { key: 'peerMenuKey', pad: 'peerMenuPad' };
const stored = [
  null, 5, 'KeyE', {}, { code: 'KeyQ' }, { code: null, hold: false }, { code: 'JoystickButton3', hold: false },
  { code: 'Mouse0', hold: true }, { code: '', hold: 'yes' }, { code: 'x'.repeat(39) }, { code: 'x'.repeat(40) },
  { code: 7, hold: false }, { hold: false },
];
for (const kind of ['key', 'pad', 'mouse']) for (const v of stored) {
  if (PREF[kind]) setPref(PREF[kind], v);
  c.add('peerMenuBind', [kind, v], peer.peerMenuBind(kind));
}
const patches = [{ code: 'KeyF' }, { code: null }, { hold: false }, { hold: 0 }, { hold: 'y' }, { code: 'JoystickButton2', hold: true },
  { code: 'Mouse1' }, { code: '' }, {}];
for (const kind of ['key', 'pad', 'mouse']) for (const v of [null, { code: 'KeyR', hold: false }]) for (const p of patches) {
  if (PREF[kind]) setPref(PREF[kind], v);
  const ok = peer.setPeerMenuBind(kind, p);
  c.add('setPeerMenuBind', [kind, v, p], { refused: ok === false && (!PREF[kind] || getPref(PREF[kind]) === v), now: PREF[kind] ? clone(getPref(PREF[kind])) : null });
}
// the reader: a script of keys and frames
const scripts = [
  { binds: { key: { code: 'KeyE', hold: true }, pad: { code: 'JoystickButton0', hold: false } },
    steps: [['down', 'KeyE', false, 0], ['frame', 0.2], ['frame', 0.45], ['frame', 0.9], ['down', 'JoystickButton0', false, 1],
      ['down', 'JoystickButton0', true, 1.1], ['down', 'KeyE', false, 2], ['up', 'KeyE'], ['frame', 3], ['down', 'KeyQ', false, 3]] },
  { binds: { key: { code: 'KeyE', hold: true }, pad: { code: 'JoystickButton0', hold: true } },
    steps: [['down', 'KeyE', false, 0], ['down', 'JoystickButton0', false, 0.1], ['frame', 0.5], ['frame', 0.56],
      ['down', 'KeyE', false, 1], ['off'], ['frame', 2], ['on'], ['frame', 2], ['down', 'KeyE', false, 3], ['down', 'KeyE', false, 3.3],
      ['frame', 3.5], ['frame', 3.75], ['down', 'KeyE', false, 4], ['reset'], ['frame', 9]] },
  { binds: { key: { code: null, hold: true }, pad: { code: 'KeyE', hold: false } },
    steps: [['down', 'KeyE', false, 0], ['down', 'KeyE', false, 0], ['frame', 1], ['off'], ['down', 'KeyE', false, 2]] },
];
for (const s of scripts) {
  let t = 0;
  let en = true;
  const fired = [];
  const r = peer.createPeerMenuReader({ onFire: (k) => fired.push(k), enabled: () => en, now: () => t, bindOf: (k) => ({ ...s.binds[k] }) });
  const out = [];
  for (const st of s.steps) {
    fired.length = 0;
    if (st[0] === 'down') { t = st[3]; r.down(st[1], st[2]); }
    else if (st[0] === 'frame') { t = st[1]; r.frame(); }
    else if (st[0] === 'up') r.up(st[1]);
    else if (st[0] === 'off') en = false;
    else if (st[0] === 'on') en = true;
    else r.reset();
    out.push([...fired]);
  }
  c.add('peerMenuReader', [s.binds, s.steps], out);
}

// the raise's told pass
const passes = [
  [[10, 20, 30], [10, 21, 30], [1]],
  [[99, 100, 104, 109], [100, 101, 105, 110], [0, 1, 2, 3]],
  [[99, 99], [100, 100], [1]],
  [['5', null], ['6', '7'], []],
  [[], [5, 6], [0]],
  [[100, 119], [100, 120], []],
  [[NaN, 3], [4, NaN], []],
  [[3, 4], [], []],
  [[100, 104], [110, 105], [0, 1]],
  [[100, 124, 149, 200, 10, 99], [125, 150, 175, 201, 100, 125], [4, 5]],
];
for (const [b, n, prim] of passes) {
  const said = [];
  const entity = { skills: n, career: { primarySkills: prim }, level: 1, chargenDone: true };
  toldPass({ skills: b })(entity, 0, null, null, (i) => said.push(['mastery', i]), (i) => said.push(['raise', i]), (i, ms) => said.push(['milestone', i, ms.at]));
  c.add('toldPass', [b, n, prim], said);
}
for (const ms of [0, -5, 1, 59999, 60000, 60001, 120000, 3599999, NaN, -0, 1e12])
  c.add('raiseWaitLine', [ms], raiseWaitLine(ms));

// quick loot's take-all
const loot = [
  null,
  { group: 'Weapons', templateIndex: 113, rarity: 'common' },
  { group: 'Weapons', templateIndex: 113, rarity: 'magic' },
  { group: 'Weapons', templateIndex: 113, rarity: 'rare' },
  { group: 'Weapons', templateIndex: 113, rarity: 'legendary' },
  { group: 'Weapons', templateIndex: 113 },
  { group: 'Weapons', templateIndex: 113, legacyMagic: [{ type: 1, param: 3 }] },
  { group: 'Weapons', templateIndex: 131, rarity: 'common' },
  { group: 'Weapons', templateIndex: 561, rarity: 'common' },
  { group: 'Armor', templateIndex: 102, rarity: 'common', questItem: true },
  { group: 'Armor', templateIndex: 102, rarity: 'common', junk: true },
  { group: 'Gems', templateIndex: 0, junk: true, questItem: true },
  { group: 'Gems', templateIndex: 0, junk: 'yes' },
  { group: 'Jewellery', templateIndex: 133, rarity: 'magic' },
  { group: 'MensClothing', templateIndex: 141, rarity: 'common' },
  { group: 'Currency', templateIndex: 0, rarity: 'common' },
  { group: 'Armor', templateIndex: 102, rarity: 'artifact' },
];
for (const tier of ['all', 'magic', 'rare', 'nothing', null]) for (const on of [true, false]) {
  setPref('quickLootTier', tier);
  setPref('lootRarity', on);
  for (const it of loot) c.add('takeAllLeaves', [it, tier, on], ql.takeAllLeaves(clone(it)));
}
for (const n of [0, 1, 12, -3, 1.5, NaN]) c.add('quickLootLeft', [n], ql.QUICK_LOOT_LEFT(n));
for (const items of [[], [null, 0, ''], [null, { a: 1 }], [false, undefined], [0, 1]])
  c.add('containerEmptied', [items.map((x) => x ?? null)], ql.containerEmptied(items));

// the rite chest
for (const lv of [1, 5, 0, -3, 12.7, NaN, '7', 'x', null, 60]) for (const seed of [1, 2, 3, 77, 1234, 99999, 5, 6]) {
  const r = mulberry32(seed);
  const items = rite.riteChestItems(lv, r);
  const reag = items.slice(1).filter((it) => !it.sigil).map((it) => [it.templateIndex, it.group]);
  const brand = items.some((it) => it.sigil);
  c.add('riteChestItems', [lv, seed], { gold: items[0].stackCount, reagents: reag, brand: brand ? Math.max(1, Math.floor(Number(lv) || 1)) : null });
}
// rolls that give the brand and the heart
for (const fixed of [[0.5, 0, 0.01, 0.5, 0.5, 0.01, 0.01], [0.999, 0.999, 0.5, 0.999, 0.5, 0.75, 0.5, 0.25, 0.5, 0.0, 0.02]]) {
  let i = 0;
  const r = () => (i < fixed.length ? fixed[i++] : 0.5);
  const items = rite.riteChestItems(3, r);
  c.add('riteChestFixed', [fixed], { gold: items[0].stackCount, reagents: items.slice(1).filter((it) => !it.sigil).map((it) => [it.templateIndex, it.group]), brand: items.some((it) => it.sigil) ? 3 : null });
}
const days = [0, 5, -1, 2.5, NaN, '3', 2 ** 53, null];
for (const d of days) {
  restoreModSaveData({ [rite.RITE_CHEST_SAVE_VENDOR]: { day: 9 } });
  rite.markRiteChest(d);
  c.add('markRiteChest', [d], { opened9: rite.riteChestOpened(9), openedD: rite.riteChestOpened(d), save: clone(getModSaveData()[rite.RITE_CHEST_SAVE_VENDOR]) });
}
for (const r of [{ day: 4 }, { day: -2 }, { day: 4.5 }, { day: '4' }, {}, null]) {
  restoreModSaveData({ [rite.RITE_CHEST_SAVE_VENDOR]: r });
  c.add('riteChestRestore', [r], getModSaveData()[rite.RITE_CHEST_SAVE_VENDOR].day);
}
const riteRecs = [
  { d: 7, slain: { 12: 3, 4: 20, abc: 1, 12345: 2, 5: 0, 6: 1.5, 7: '2', '0012': 4 }, fell: 1, struck: true, passed: 2, saidBroken: 1 },
  { d: 7.5, slain: { 1: 1 } },
  { d: -1 },
  { d: 3, slain: [1, 2, 3] },
  { d: 3, slain: null, fell: '1' },
  null,
];
for (const rec of riteRecs) {
  restoreModSaveData({ [rite.RITE_DAY_SAVE_VENDOR]: rec });
  c.add('riteDayRestore', [rec], { save: clone(getModSaveData()[rite.RITE_DAY_SAVE_VENDOR]), seen7: clone(rite.riteSeen(7)), seen3: clone(rite.riteSeen(3)) });
}
restoreModSaveData({ [rite.RITE_DAY_SAVE_VENDOR]: { d: 7, slain: { 4: 2 }, fell: 1 } });
const m7 = rite.riteMemory(7);
m7.struck = 1;
c.add('riteMemory', [7, 7], clone(rite.riteMemory(7)));
c.add('riteMemory', [7, 8], clone(rite.riteMemory(8)));

// the realm act's lines: a home that answers each refusal at once, on acts whose page rule refuses nothing
const whys = ['timeout', 'unanswered', 'seat', 'sheet', 'offline', 'busy', 'nope', 'away', '', null, 7,
  'You cannot afford it.', 'one', 'two  words', ' lead', 'trail ', 'a b', 'x'.repeat(201), `${'x'.repeat(195)} done`, 'tab\there', 'line\nbreak'];
const entity = { chargenDone: true, skills: [], gold: 0 };
for (const k of ['curseSpells', 'deposit', 'journey']) for (const why of whys) {
  acts.setActHome({ act: (kk, a, tracked) => tracked({ ok: false, why }, false) }, entity);
  const out = await acts.doAct(entity, k, {});
  c.add('actRefusal', [k, why], out.text);
}
acts.setActHome(null);
c.add('actAskingText', [], acts.actAskingText());

// the queue: one act at a time, a timeout holds the next one until its late answer
{
  const pend = [];
  acts.setActHome({ act: (k, a, tracked) => new Promise((res) => pend.push({ k, a, res, tracked })) }, entity);
  const log = [];
  const p1 = acts.doAct(entity, 'curseSpells', { x: 1 });
  log.push(['waiting', acts.actWaiting()]);
  const p2 = acts.doAct(entity, 'curseSpells', { x: 1 });
  log.push(['same', p1 === p2]);
  log.push(['other', (await acts.doAct(entity, 'curseSpells', { x: 2 })).text]);
  pend[0].res(pend[0].tracked({ ok: false, why: 'timeout' }, false));
  log.push(['first', (await p1).text]);
  log.push(['waiting', acts.actWaiting()]);
  log.push(['held', (await acts.doAct(entity, 'curseSpells', { x: 3 })).text]);
  pend[0].tracked({ ok: false, why: 'nope' }, true);
  log.push(['waiting', acts.actWaiting()]);
  const p4 = acts.doAct(entity, 'curseSpells', { x: 4 });
  log.push(['sent', pend.length]);
  pend[1].res(pend[1].tracked({ ok: false, why: 'nope' }, false));
  log.push(['fourth', (await p4).text]);
  log.push(['waiting', acts.actWaiting()]);
  acts.doAct(entity, 'curseSpells', { x: 5 });
  log.push(['waiting', acts.actWaiting()]);
  acts.setActHome({ act: () => new Promise(() => {}) }, entity);
  log.push(['cleared', acts.actWaiting()]);
  acts.setActHome(null);
  c.add('actQueue', [], log);
}

c.write('nr_rules.json');
