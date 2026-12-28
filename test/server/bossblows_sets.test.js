// A blow the game server rolls on a big boss (game-server/src/bossBlows.js) carries the character's sets and sigils at
// the Renown its room names with the blow (src/net/bossBlowLaw.js strikerRenown), and First Blood once a fight: a boss's
// stand-in is kept from one fight to the next.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { registerFormulaOverride } from '../../src/combat/formulas.js';
import { weaponBlowMods } from '../../src/systems/entityMods.js';
import { equipItem } from '../../src/systems/equip.js';
import { mintCondition } from '../../src/systems/item/itemTemplates.js';
import { ARMOR_MATERIAL } from '../../src/systems/armorMaterials.js';
import { RENOWN_MAX } from '../../src/net/identityToken.js';
import { BOSS_KINDS, BOSS_RENOWN_MAX, readBossAsk, strikerRenown } from '../../src/net/bossBlowLaw.js';
import { BODY_FORGOT_MS, createBossBlows } from '../../game-server/src/bossBlows.js';
import { characterSave } from '../../tools/lib/playStage.mjs';
import { legendary } from './servedRecord.mjs';

const ARENA2 = process.env.ARENA2_PATH;
const NO_DATA = ARENA2 && existsSync(ARENA2) ? false : 'ARENA2_PATH is not set: the records fold on the game\'s files';
const REV = (n) => n.toString(16).padStart(32, '0');
const CI = 'r0000000000000000000a';
const ROLL = 100;
/** Between two swings, slower than any weapon's own floor. */
const SWING_MS = 3000;
const quiet = async (fn) => {
  const keep = { info: console.info, warn: console.warn, log: console.log };
  console.info = console.warn = console.log = () => {};
  try {
    return await fn();
  } finally {
    Object.assign(console, keep);
  }
};
const setPieces = (set, count) =>
  [107, 106, 105, 102, 103, 104].slice(0, count).map((templateIndex) =>
    Object.assign(mintCondition({ group: 'Armor', templateIndex, material: ARMOR_MATERIAL.Ebony, flags: 0 }), { sigil: { set, party: 1, xp: 0 }, isIdentified: true }));

/** A fighter's record folded in a fresh bridge, wearing `kit`, and its swing at the Warden at `at`, Renown `lv`. Each
 *  swing rolls `ROLL` through the record's own blow powers. */
async function striker(t, kit) {
  registerFormulaOverride('calculateAttackDamage', (attacker, target, { weapon }) => weaponBlowMods(weapon, ROLL, attacker, target, {}));
  t.after(() => registerFormulaOverride('calculateAttackDamage', null));
  const boss = createBossBlows({ arena2: ARENA2, rolls: () => 0.5 });
  const fold = async (rev) => {
    const save = await characterSave(ARENA2, { name: 'Sets', level: 10, kind: 'fighter' });
    await boss.answer({ f: 't', saves: [{ ci: CI, rev: REV(rev), save, firm: null }], blows: [], hurts: [] });
    const { sheet } = boss.sheets.get(CI);
    for (const it of kit()) {
      sheet.items.push(it);
      equipItem(sheet, it);
    }
  };
  await fold(1);
  let q = 0;
  const swing = async (at, lv) =>
    (await boss.answer({ f: 't', saves: [], blows: [{ q: q++, s: 'a', ci: CI, ...strikerRenown(lv), r: BOSS_KINDS.Melee, t: { k: 'b', b: 'ruhn' }, at, d: 50_000 }], hurts: [] })).d[0][1];
  return { fold, swing };
}

test('the law: a blow names the striker\'s Renown as its token signed it, or names none, and one out of bounds is no blow', () => {
  assert.equal(BOSS_RENOWN_MAX, RENOWN_MAX, 'the most a token signs');
  assert.deepEqual([1, RENOWN_MAX, 0, RENOWN_MAX + 1, null, undefined, 2.5, '3'].map(strikerRenown), [{ lv: 1 }, { lv: RENOWN_MAX }, {}, {}, {}, {}, {}, {}]);
  const blow = { q: 1, s: 'acct-a', ci: CI, r: BOSS_KINDS.Melee, t: { k: 'b', b: 'ruhn' }, at: 5 };
  assert.deepEqual(readBossAsk({ f: 'g', blows: [{ ...blow, lv: 30 }] })?.blows, [{ ...blow, lv: 30 }]);
  for (const lv of [0, RENOWN_MAX + 1, 1.5, '3']) assert.equal(readBossAsk({ f: 'g', blows: [{ ...blow, lv }] }), null, `lv ${lv}`);
});

test('every room of a big boss names the striker\'s Renown with the blow it asks the roll of', () => {
  const RELAY = new URL('../../server/src/', import.meta.url);
  // a siege's blow lands on a common soldier's stand-in that no set or sigil weighs
  const rooms = readdirSync(RELAY).filter((name) => name.endsWith('Blows.js') && name !== 'siegeBlows.js');
  const asks = rooms.flatMap((name) => (readFileSync(new URL(name, RELAY), 'utf8').match(/\{ s: [\w.]+, ci: a\.ci,[^;]*/g) ?? []).map((ask) => [name, ask]));
  assert.ok(asks.length >= 7, `the gate, the breach, the Remnant, the ketch, the dragon, a delve and the serpent: ${asks.length}`);
  for (const [name, ask] of asks) assert.ok(ask.includes('...strikerRenown(a.lv)'), `${name}: ${ask}`);
});

test('a set wakes on the bridge at the Renown the room names, and stays awake over a save read again', { skip: NO_DATA }, async (t) => {
  await quiet(async () => {
    const { fold, swing } = await striker(t, () => setPieces('dagon', 4));
    const asleep = await swing(10_000);
    const awake = await swing(10_000 + SWING_MS, 1);
    assert.ok(asleep > 0 && awake > asleep, `Bloodfury at Renown 1: ${awake} against ${asleep}`);
    await fold(2);
    assert.equal(await swing(10_000 + 2 * SWING_MS), awake, 'the new record wears the Renown the old one did');
  });
});

test('First Blood is the first blow of a fight with a boss, and again once the character has left it for five minutes', { skip: NO_DATA }, async (t) => {
  await quiet(async () => {
    const { swing } = await striker(t, () => [legendary('duelists-vambrace')]);
    const first = await swing(10_000);
    const second = await swing(10_000 + SWING_MS);
    assert.ok(first > second, `the first ${first}, the next ${second}`);
    const last = 10_000 + SWING_MS + BODY_FORGOT_MS;
    assert.equal(await swing(last), second, 'the same fight still');
    assert.equal(await swing(last + BODY_FORGOT_MS + 1), first, 'a new one');
  });
});
