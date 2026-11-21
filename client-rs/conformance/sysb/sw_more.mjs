// More s..w rules' cases (crates/dfo-sysb/src/sw): sheetPace and sheetWatch, skillSwapKept, sailingCabin and
// boatIdentity, specReset's refusal and gold.
import { paceOfSheet } from '../../../src/systems/sheetPace.js';
import { setSheetHome, sheetRead } from '../../../src/systems/sheetWatch.js';
import { keptListsOf, keptAfterSwap } from '../../../src/systems/skillSwapKept.js';
import * as cabin from '../../../src/systems/sailingCabin.js';
import { specResetRefusal, resetGold, resetHeld } from '../../../src/systems/specReset.js';
import { totalGoldAmount } from '../../../src/systems/court.js';
import { accountOfSave, REALM_EMPIRE_ACCOUNT } from '../../../src/net/realm/realmGoldLaw.js';
import { sysbCases } from './cases.mjs';

const c = sysbCases();

// paceOfSheet over sheets dfo-sheet's Character reads.
const sheets = [
  {}, { stats: { speed: 50 } }, { stats: { speed: 100 }, skills: { 21: 100, 3: 50 } }, { stats: { speed: 0 } },
  { stats: { speed: 73, strength: 40 }, skills: { 21: 37 } }, { stats: { strength: 40 } }, { stats: { speed: null } },
  { stats: { speed: 85 }, skills: { 21: 150, 3: 120 }, masteredSkills: [21, 3], _online: true, isPlayer: true },
  { stats: { speed: 60 }, activeEffects: [{ key: 'x', stat: 'speed', amount: 20 }] },
];
for (const s of sheets) c.add('paceOfSheet', [s], paceOfSheet(structuredClone(s)));

// sheetWatch: a session whose answers come from a script; `later` never fires (reads are driven here).
{
  const answers = [{ ok: true }, { ok: false, why: 'busy' }, { ok: false, why: 'off' }, { ok: true }, null];
  const entity = { stats: { speed: 50 } };
  let n = 0;
  const told = [];
  const session = { sheet: async () => { const a = answers[n++ % answers.length]; told.push(a); return a; } };
  setSheetHome(session, entity, { later: () => 0 });
  const out = [];
  const speeds = [50, 50, 60, 60, 60, 70, 70, 80, 80];
  for (const sp of speeds) {
    entity.stats.speed = sp;
    out.push(await sheetRead());
  }
  c.add('sheetWatch', [speeds, answers], [out, told.length]);
}

const e = (a, b, cc) => [a, b, cc];
const good = e([0, 1, 2], [3, 4, 5], [6, 7, 8, 9, 10, 11]);
const kepts = [
  null, [], [good], [good, 'x', e([1], [2], [3])], [e([0, 1, 2.5], [3, 4, 5], [6, 7, 8, 9, 10, 11])],
  [e([0, 1, 35], [3, 4, 5], [6, 7, 8, 9, 10, 11])], [e([0, 1, -1], [3, 4, 5], [6, 7, 8, 9, 10, 11])],
  Array.from({ length: 40 }, (_, i) => e([i % 35, 1, 2], [3, 4, 5], [6, 7, 8, 9, 10, 11])),
  [e(['0', 1, 2], [3, 4, 5], [6, 7, 8, 9, 10, 11])], [[...good, []]],
];
const careers = [
  null, {}, { primarySkills: [0, 1, 2], majorSkills: [3, 4, 5], minorSkills: [6, 7, 8, 9, 10, 11] },
  { primarySkills: [9, 1, 2], majorSkills: [3, 4, 5], minorSkills: [6, 7, 8, 0, 10, 11] },
  { primarySkills: [0, 1], majorSkills: [3, 4, 5], minorSkills: [6, 7, 8, 9, 10, 11] },
];
for (const k of kepts) {
  c.add('keptListsOf', [k], keptListsOf(k));
  for (const cr of careers) c.add('keptAfterSwap', [k, cr], keptAfterSwap(k, cr));
}

const hulls = [0, 1, 2, 3, 4, 5, '2', null, 2.5, -0];
for (const h of hulls) c.add('cabinHull', [h], [cabin.cabinShipType(h), cabin.cabinBlockName(h)]);
const uids = [1, 0, -1, 7.5, 2 ** 53 - 1, 2 ** 53, '3', null, 123456];
for (const u of uids) c.add('cabinSceneName', [u], cabin.cabinSceneName(u));
const boats = [
  null, {}, { uid: 5, hull: 2 }, { uid: 5, hull: 1 }, { uid: 5, hull: 3, charter: true }, { uid: 5, hull: 4, inside: 1 },
  { uid: 0, hull: 2 }, { uid: 9, hull: 4, charter: 0, inside: '' },
];
for (const b of boats) {
  c.add('hasSailingCabin', [b], cabin.hasSailingCabin(b));
  for (const listed of [true, false])
    for (const active of [true, false])
      for (const o of [{}, { sailing: true }, { disembarking: true }, { aboard: true }, { aboard: true, hostile: true }, { aboard: true, sailing: true }]) {
        const boatObj = b && { ...b, GameObject: { activeSelf: active } };
        c.add('cabinEntryRefusal', [b, listed, active, o], cabin.cabinEntryRefusal(boatObj, { boats: listed ? [boatObj] : [], ...o }));
      }
}
const cabins = [
  null, { v: 1, uid: 5, hull: 2, origin: [0, 1, 2], deck: [3, 4, 5], yaw: 0.5 }, { v: 1, uid: 5, hull: 5, origin: [0, 1, 2], deck: [3, 4, 5], yaw: 0 },
  { v: 2, uid: 5, hull: 2, origin: [0, 1, 2], deck: [3, 4, 5], yaw: 0 }, { v: 1, uid: 5, hull: 3, origin: [0, 1, 2e9], deck: [3, 4, 5], yaw: 0 },
  { v: 1, uid: 5, hull: 4, origin: [0, 1], deck: [3, 4, 5], yaw: 0 }, { v: 1, uid: 5, hull: 4, origin: [0, 1, 2], deck: [3, 4, 5], yaw: 2e9 },
  { v: 1, uid: 6, hull: 3, origin: [-1e9, 1, 2], deck: [3, '4', 5], yaw: 0 }, { v: 1, uid: 6, hull: 3, origin: [-1e9, 1, 2], deck: [3, 4, 5], yaw: -3 },
];
const records = [
  null, { placedBoats: [{ UID: 5, Hull: 2 }] }, { placedBoats: [{ UID: 5, Hull: 2, inside: true }, { UID: 5, Hull: 2 }] },
  { placedBoats: [{ UID: 6, Hull: 3 }, { UID: 5, Hull: 4 }] }, {},
];
for (const cb of cabins) {
  c.add('readSailingCabin', [cb], cabin.readSailingCabin(cb));
  for (const r of records) {
    const got = cabin.savedCabinBoat(cb, r);
    c.add('savedCabinBoat', [cb, r], got ? r.placedBoats.indexOf(got) : null);
  }
}

// specReset: the refusal off what the JS reads (family, held, gold, online), and the gold itself.
const ents = [
  {}, { arcanePath: 'seer', goldPieces: 5 }, { arcanePath: 'seer', goldPieces: 200000 }, { martialPath: 'brawler', goldPieces: 1234567 },
  { arcanePath: 'nope', goldPieces: 9e5 }, { arcanePath: 'seer', goldPieces: 100, _online: true, bankAccounts: [{ accountGold: 199900 }, ...Array(70).fill({ accountGold: 199900 })] },
  { arcanePath: 'seer', goldPieces: 100, _online: true, bankAccounts: [{ accountGold: 150000 }] },
  { arcanePath: 'seer', goldPieces: 100, _online: true, bankAccounts: [{ accountGold: -5 }] },
  { arcanePath: 'seer', goldPieces: 100, _online: true, bankAccounts: [{ accountGold: 'x' }] },
  { arcanePath: 'seer', goldPieces: 100, _online: false, bankAccounts: [{ accountGold: 1e6 }] },
];
for (const en of ents)
  for (const fam of ['arcane', 'martial', 'other', 'toString']) {
    const held = !!resetHeld(en, fam);
    const have = resetGold(en);
    c.add('specResetRefusal', [fam, held, have, en._online === true], specResetRefusal(en, fam));
  }
for (const en of ents) {
  const acc = en._online === true ? accountOfSave(en, REALM_EMPIRE_ACCOUNT) : null;
  c.add('resetGold', [totalGoldAmount(en), acc ? Number(acc.accountGold) : null], resetGold(en));
}

console.log(`sysb sw_more: ${c.write('sw_more.json')} cases`);
