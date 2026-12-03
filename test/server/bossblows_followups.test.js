// A blow the game server rolls on a big boss (game-server/src/bossBlows.js rollBossBlow) carries the loot's follow-ups
// its page's claim carried (game-server/src/seatPowers.js bodyFollowUps): Open Hand's second blow on a fist, and nothing
// from pieces the record does not wear, whatever the page claims.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import * as LR from '../../src/systems/loot/lootRarity.js';
import { equipItem, unequipSlot, EQUIP_SLOTS } from '../../src/systems/equip.js';
import { mintCondition } from '../../src/systems/item/itemTemplates.js';
import { registerFormulaOverride } from '../../src/combat/formulas.js';
import { BOSS_KINDS } from '../../src/net/bossBlowLaw.js';
import { createBossBlows } from '../../game-server/src/bossBlows.js';
import { bodyFollowUps } from '../../game-server/src/seatPowers.js';
import { characterSave } from '../../tools/lib/playStage.mjs';

const ARENA2 = process.env.ARENA2_PATH;
const NO_DATA = ARENA2 && existsSync(ARENA2) ? false : 'ARENA2_PATH is not set: the records fold on the game\'s files';
const REV = (n) => n.toString(16).padStart(32, '0');
const CI = (n) => `r${n.toString(16).padStart(20, '0')}`;
const lcg = (seed) => () => ((seed = (seed * 1103515245 + 12345) & 0x7fffffff), (seed >>> 8) / 0x800000);
const quiet = async (fn) => {
  const keep = { info: console.info, warn: console.warn, log: console.log };
  console.info = console.warn = console.log = () => {};
  try {
    return await fn();
  } finally {
    Object.assign(console, keep);
  }
};
/** Gauntlets of the Rose: Open Hand, a fist's second blow for half. */
function rose() {
  const rec = LR.legendaryById('gauntlets-of-the-rose');
  const base = mintCondition({ group: rec.group, templateIndex: rec.templates[0], name: 'X', flags: 0 });
  return Object.assign(LR.applyRarity(base, 'legendary', lcg(1), [rec]), { isIdentified: true });
}

/** A fighter's record folded in a fresh bridge, bare-handed, wearing `kit`: each of `n` swings' rolls on the Warden. */
async function swings(n, kit, ci) {
  const boss = createBossBlows({ arena2: ARENA2, rolls: () => 0.5 });
  const save = await characterSave(ARENA2, { name: 'Rose', level: 10, kind: 'fighter' });
  await boss.answer({ f: 't', saves: [{ ci, rev: REV(1), save, firm: null }], blows: [], hurts: [] });
  const sheet = boss.sheets.get(ci).sheet;
  unequipSlot(sheet, EQUIP_SLOTS.RightHand);
  unequipSlot(sheet, EQUIP_SLOTS.LeftHand);
  for (const it of kit) {
    sheet.items.push(it);
    equipItem(sheet, it);
  }
  const out = [];
  for (let i = 0; i < n; i++) out.push((await boss.answer({ f: 't', saves: [], blows: [{ q: i, s: 'a', ci, r: BOSS_KINDS.Melee, t: { k: 'b', b: 'ruhn' }, at: 10_000 + i * 3000, d: 50_000 }], hurts: [] })).d[0][1]);
  return out;
}

test('Open Hand rides a fist the game server rolled on the Warden, as the page\'s claim carried it; bare hands with no gauntlets get the blow alone (mutants: the follow-ups on the bridge)', { skip: NO_DATA }, async (t) => {
  registerFormulaOverride('calculateAttackDamage', () => 20);
  t.after(() => registerFormulaOverride('calculateAttackDamage', null));
  await quiet(async () => {
    const plain = await swings(4, [], CI(1));
    const open = await swings(4, [rose()], CI(2));
    t.diagnostic(`bare ${plain.join(',')}; Gauntlets of the Rose ${open.join(',')}`);
    assert.ok(plain.every((d) => d > 0), 'the fist lands');
    for (let i = 0; i < 4; i++) assert.ok(open[i] > plain[i], `blow ${i}: Open Hand's half rides it (${open[i]} against ${plain[i]})`);
  });
});

test('a follow-up is the record\'s alone: none on a miss, none on a sheet that wears nothing, and what a path owed a body on a miss is let go (mutants: the miss)', () => {
  const e = { name: 'stand-in', health: 1000, maxHealth: 1000 };
  assert.equal(bodyFollowUps({ items: [], isPlayer: true, servedPlayer: true }, e, 0, null, 'melee'), 0);
  assert.equal(bodyFollowUps(null, e, 20, null, 'melee'), 0);
});
