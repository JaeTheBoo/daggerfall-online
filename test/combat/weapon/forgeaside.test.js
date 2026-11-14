// Where the forge's first-person art steps aside on the real rig. The forge draws no enchanted sheet (WEAPO1xx), so with
// its art on an enchanted weapon swings its plain sheet under the arcane outline (weaponRig.js forgeEnchanted); with the
// player's copy of that sheet, their pictures of it, an attached mod's frames of it or their copy of Diverse Weapons, the
// sheet is theirs, as with the forge's art off (combat/ownWeaponArt.js). A gathering tool with the art off is held as the
// game draws it: a tool Daggerfall drew as a weapon is that weapon at rest or in its swing, any other none at all.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { SICKLE_HAND } from '../../../src/scenes/herbHost.js';
import { pistolRig } from './pistolRigHarness.js';
import { createWeapon } from '../../../src/combat/enemyEquipment.js';
import { applyRarity } from '../../../src/systems/loot/lootRarity.js';
import { setPlayerFiles, setPlayerPictures } from '../../../src/systems/replacements/playerPictures.js';
import { WEAPON_FILE, weaponTypeForItem, plainWeaponType } from '../../../src/combat/fpsWeapon.js';
import { ownWeaponArt } from '../../../src/combat/ownWeaponArt.js';
import { setPref } from '../../../src/systems/uiPrefs.js';

const lcg = (seed) => () => { seed = (seed * 1103515245 + 12345) & 0x7fffffff; return (seed >>> 8) / 0x800000; };
/** A Rare longsword: enchanted, so Daggerfall swings it on the enchanted sheet. */
const enchanted = () => {
  const it = createWeapon(120, 0, () => 0.5);
  applyRarity(it, 'rare', lcg(11));
  it.isIdentified = true;
  return it;
};
/** The classic files the rig asks for as it draws `item`. */
async function sheetsAsked(item) {
  const asked = [];
  const { frame } = await pistolRig({ right: item, warm: 2, cif: (name) => { asked.push(name); return null; } });
  await frame();
  return asked;
}

test('FORGE-ENCHANTED the rig: the forge\'s plain sheet with its art on; the enchanted sheet with it off, or with the player\'s copy or pictures of that sheet (mutants: the forge over the player\'s copy; over their pictures; the switch unread)', async () => {
  const it = enchanted();
  const type = weaponTypeForItem(it), magic = WEAPON_FILE[type], plain = WEAPON_FILE[plainWeaponType(type)];
  assert.notEqual(magic, plain, `an enchanted sheet of its own (${magic})`);
  const forged = await sheetsAsked(it);
  assert.ok(forged.includes(plain) && !forged.includes(magic), `the forge's plain sheet (${forged})`);
  setPref('forgeArt', false);
  try {
    assert.ok((await sheetsAsked(it)).includes(magic), 'the forge\'s art off: the enchanted sheet');
  } finally {
    setPref('forgeArt', true);
  }
  try {
    setPlayerFiles([{ file: magic, load: async () => new Uint8Array() }]);
    assert.ok((await sheetsAsked(it)).includes(magic), 'the player\'s copy of the sheet');
    setPlayerFiles([]);
    setPlayerPictures([{ name: `${magic}_0-0`, load: async () => new Uint8Array() }]);
    assert.ok((await sheetsAsked(it)).includes(magic), 'the player\'s picture of a frame of it');
  } finally {
    setPlayerFiles([]);
    setPlayerPictures([]);
  }
});

test('FORGE-ENCHANTED ownWeaponArt: the player\'s copy of the file, their picture of it, an attached mod\'s frames of it, or their copy of Diverse Weapons; nothing else (mutants: a door unread; another file\'s pictures taken)', () => {
  const none = { ownFile: () => false, pictures: () => new Set(), modFile: () => false, modWeapons: () => false };
  assert.equal(ownWeaponArt('WEAPO104.CIF', null, none), false);
  assert.equal(ownWeaponArt('WEAPO104.CIF', null, { ...none, ownFile: (f) => f === 'WEAPO104.CIF' }), true, 'their copy');
  assert.equal(ownWeaponArt('weapo104.cif', null, { ...none, pictures: () => new Set(['WEAPO104.CIF']) }), true, 'their picture, any spelling');
  assert.equal(ownWeaponArt('WEAPO104.CIF', null, { ...none, pictures: () => new Set(['WEAPON04.CIF']) }), false, 'another file\'s picture');
  assert.equal(ownWeaponArt('WEAPO104.CIF', null, { ...none, modFile: (f) => f === 'WEAPO104.CIF' }), true, 'a mod\'s frames');
  assert.equal(ownWeaponArt('WEAPO104.CIF', null, { ...none, modWeapons: () => true }), true, 'their Diverse Weapons');
  assert.equal(ownWeaponArt(null, null, { ...none, modWeapons: () => true }), false, 'no file, nothing to own');
});

const ARENA2 = process.env.ARENA2_PATH;
test('FORGE-ASIDE (ARENA2) the forge\'s art off, a tool is held as the game draws it: the Sickle as the tanto at rest, its reap never asked of it; the Basket, which Daggerfall never drew, not held at all - the fists draw as they do (mutant: the Basket taking the hands)', { skip: !ARENA2 && 'ARENA2_PATH is not set' }, async () => {
  setPref('forgeArt', false);
  try {
    let tool = null;
    const { frame } = await pistolRig({ actTool: () => tool, cif: (name) => new Uint8Array(readFileSync(join(ARENA2, name))) });
    const bare = (await frame()).map((q) => q.tex);
    tool = { ...SICKLE_HAND, state: 'Reap', frame: 3 };
    await frame();
    await new Promise((r) => setTimeout(r, 50));
    const held = (await frame()).map((q) => String(q.tex));
    assert.equal(held.length, 1, `the tool alone (${held})`);
    assert.match(held[0], /_0-0(_|$)|:0:0$/, `the stand-in's rest frame, record 0 frame 0 (${held[0]})`);
    tool = { tool: 'basket', state: 'Idle', frame: 0 };
    assert.deepEqual((await frame()).map((q) => q.tex), bare, 'the Basket: the view as it was');
  } finally {
    setPref('forgeArt', true);
  }
});
