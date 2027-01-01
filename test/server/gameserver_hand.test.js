// The piece a seat's melee blow rolls with (game-server/src/seatHand.js): the record's hand is the one it held when it
// was read, so a melee `hit` names the piece its swing struck with (gsHand.js hitHand), and the server rolls with that
// piece where the record's pack holds it. A blade drawn since the read rolls; a piece the pack does not hold does not.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { readGsHit } from '../../src/net/gsWire.js';
import { hitHand } from '../../src/net/gsHand.js';
import { registerFormulaOverride } from '../../src/combat/formulas.js';
import { stockSheet } from '../../game-server/src/character.js';
import { loadGameFiles, dungeonLevel } from '../../game-server/src/levels.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { handWeapon } from '../../game-server/src/seatHand.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { equipItem, EQUIP_SLOTS } from '../../src/systems/equip.js';
import { WEAPONS, WEAPON_MATERIALS } from '../../src/characters/weapons.js';
import { HAND_WRAPS_TEMPLATE } from '../../src/characters/handWrapsIds.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const UID = '0123456789abcdef';

/** A seat on its record holding an iron longsword, with a silver one and a bow in its pack. */
function armed() {
  const sheet = stockSheet();
  const iron = createWeapon(WEAPONS.Longsword, WEAPON_MATERIALS.Iron, () => 0.5);
  const silver = Object.assign(createWeapon(WEAPONS.Longsword, WEAPON_MATERIALS.Silver, () => 0.5), { uid: UID });
  const bow = createWeapon(WEAPONS.Short_Bow, WEAPON_MATERIALS.Silver, () => 0.5);
  sheet.items = [iron, silver, bow];
  equipItem(sheet, iron, EQUIP_SLOTS.RightHand);
  const sent = [];
  const seat = { rid: 'seat0001', account: 'seat0001', name: 'Ann', sheet, sheetFrom: 'record', sent, send: (f) => sent.push(f), shadow: { anchored: true, motor: { pos: [0, 0, 0] } } };
  return { seat, iron, silver, bow };
}

test('hand: a melee hit names the piece its swing struck with, its id where it has one, or the bare hand; a malformed name refuses the frame', () => {
  const blade = Object.assign(createWeapon(WEAPONS.Longsword, WEAPON_MATERIALS.Silver, () => 0.5), { uid: UID });
  assert.deepEqual(hitHand(blade), { w: [WEAPONS.Longsword, WEAPON_MATERIALS.Silver], u: UID });
  assert.deepEqual(hitHand(null), { bh: 1 });
  assert.deepEqual(readGsHit({ t: 'hit', i: 0, kind: 'melee', ...hitHand(blade) }).hand, { w: [WEAPONS.Longsword, WEAPON_MATERIALS.Silver], u: UID });
  assert.deepEqual(readGsHit({ t: 'hit', i: 0, kind: 'melee', bh: 1 }).hand, { bare: true });
  assert.equal(readGsHit({ t: 'hit', i: 0, kind: 'melee' }).hand, undefined, 'an older page names none');
  for (const bad of [{ w: [120] }, { w: [120, 99] }, { w: [120, 2], u: 'x' }, { u: UID }, { bh: 1, w: [120, 2] }, { bh: 2 }]) assert.equal(readGsHit({ t: 'hit', i: 0, kind: 'melee', ...bad }), null, JSON.stringify(bad));
});

test('hand: the blow rolls with the named piece the record\'s pack holds, by id or by kind and metal; anything else rolls the record\'s hand', () => {
  const { seat, iron, silver, bow } = armed();
  const hand = (/** @type {any} */ part) => readGsHit({ t: 'hit', i: 0, kind: 'melee', ...part }).hand;
  assert.equal(handWeapon(seat, hand(hitHand(silver)), iron), silver, 'the silver blade drawn since the read');
  assert.equal(handWeapon(seat, hand({ w: [WEAPONS.Longsword, WEAPON_MATERIALS.Silver] }), iron), silver, 'by its kind and metal where it has no id');
  assert.equal(handWeapon(seat, hand({ w: [WEAPONS.Longsword, WEAPON_MATERIALS.Iron] }), iron), iron);
  assert.equal(handWeapon(seat, hand({ w: [WEAPONS.Longsword, WEAPON_MATERIALS.Daedric] }), iron), iron, 'a piece the pack does not hold rolls nothing new');
  assert.equal(handWeapon(seat, hand({ w: [WEAPONS.Short_Bow, WEAPON_MATERIALS.Silver] }), iron), iron, 'nor does a bow, which strikes no melee blow');
  assert.equal(handWeapon(seat, hand({ w: [WEAPONS.Dagger, 0], u: 'fedcba9876543210' }), iron), iron, 'nor an id the pack does not hold');
  bow.uid = 'aaaabbbbccccdddd';
  assert.equal(handWeapon(seat, hand({ w: [WEAPONS.Short_Bow, WEAPON_MATERIALS.Silver], u: bow.uid }), iron), iron, 'nor a bow the pack holds, named by its id');
  assert.equal(handWeapon(seat, hand({ bh: 1 }), iron), null, 'the bare hand is a fist');
  const wraps = { ...createWeapon(WEAPONS.Dagger, 0, () => 0.5), templateIndex: HAND_WRAPS_TEMPLATE };
  assert.equal(handWeapon(seat, hand({ bh: 1 }), wraps), wraps, 'or the wraps the record\'s hand holds');
  assert.equal(handWeapon(seat, undefined, iron), iron, 'a swing that names nothing rolls the record\'s hand');
  assert.equal(handWeapon({ ...seat, sheetFrom: 'claim' }, hand(hitHand(silver)), iron), iron, 'and so does a seat with no record');
});

test('hand: a seat that drew its silver blade since its record was read strikes a foe with it on the server', { skip }, async (t) => {
  const files = loadGameFiles(ARENA2);
  const foes = new RoomFoes({ level: dungeonLevel(files, 'dungeon:m131233'), rolls: () => 0.5 });
  await foes.stand(5);
  const f = foes.foes[0];
  f.ai.feet.splice(0, 3, 1.2, 0, 0);
  f.trailN = 0;
  /** @type {any[]} */
  const rolled = [];
  registerFormulaOverride('calculateAttackDamage', (_a, _t, opts) => (rolled.push(opts.weapon), 3));
  t.after(() => registerFormulaOverride('calculateAttackDamage', null));
  const { seat, iron, silver } = armed();
  foes.hit(seat, readGsHit({ t: 'hit', i: 0, kind: 'melee', q: 1, ...hitHand(silver) }), 1000);
  foes.hit(seat, readGsHit({ t: 'hit', i: 0, kind: 'melee', q: 2 }), 5000);
  assert.deepEqual(rolled, [silver, iron], 'the named blade, then the record\'s own hand for a hit that names none');
});
