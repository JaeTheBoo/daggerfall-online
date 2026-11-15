// The player's tables in the forge's dress (eotbDressed.js personRecord, eotbDressState.js): the weapon worn while it
// is put away, the cast with the hands free, the death, a flinch when struck (a block behind a shield), a gun's reload
// while it runs, and the mounted tables on a look of their own. Who is dressed: the body chosen, the hand in use, a pair.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { personRecord } from '../../../src/player/eyeOfTheBeholder/eotbDressed.js';
import { playerDressPerson, createDressState, lookShown, flinches, FLINCH_S } from '../../../src/player/eyeOfTheBeholder/eotbDressState.js';
import { readFileSync } from 'node:fs';
import { setPref } from '../../../src/systems/uiPrefs.js';
import { personDressLook, personMove } from '../../../src/systems/studioArt/forgePersonLook.js';
import { gunLook } from '../../../src/systems/studioArt/forgeGuns.js';
import { EQUIP_SLOTS } from '../../../src/systems/equip.js';
import { THUNDERLOCK_TEMPLATE } from '../../../src/characters/thunderlockIds.js';

const slotsOf = (/** @type {Record<number, any>} */ pieces) => Object.assign([], pieces);
const longsword = { templateIndex: 120, material: 0 }, dagger = { templateIndex: 113, material: 0 };
const kite = { templateIndex: 111, material: 0x0200 };
const sworder = personDressLook(488, slotsOf({ [EQUIP_SLOTS.RightHand]: longsword }));
const shielded = personDressLook(488, slotsOf({ [EQUIP_SLOTS.RightHand]: longsword, [EQUIP_SLOTS.LeftHand]: kite }));

test('EDM1: the idle and the walk sheathed, a spell readied too, wear the weapon; the cast is the hands-free spell', () => {
  for (const [table, anim] of [['Idle', 'idle'], ['Move', 'walk'], ['IdleSpell', 'idle'], ['MoveSpell', 'walk'], ['AttackSpell', 'spell']]) {
    const got = personRecord(sworder, table, 3, { sheathed: true });
    assert.equal(got?.record, personMove(sworder, anim, 3, true), table);
    assert.equal(sworder.own[got.record].worn, 'sheath', table);
  }
  for (const table of ['IdleMelee', 'MoveMelee', 'AttackMelee']) assert.equal(personRecord(sworder, table, 0), null, `${table}: the class record, drawn`);
  for (const table of ['Idle', 'Move']) assert.equal(personRecord(sworder, table, 0, { sheathed: false }), null, `${table} with the weapon drawn (a low ready stance): the class record`);
  assert.equal(sworder.own[personRecord(sworder, 'IdleSpell', 0, { sheathed: false })?.record]?.worn, 'sheath', 'a spell readied frees the hands, drawn or not');
});

test('EDM2: the Death table is the death when dead, its weapon worn or let fall; alive, a flinch: the hurt worn, the class hurt drawn, a block behind a shield', () => {
  assert.equal(personRecord(sworder, 'Death', 1, { dead: true, sheathed: true })?.record, personMove(sworder, 'death', 1, true));
  assert.equal(personRecord(sworder, 'Death', 1, { dead: true, sheathed: false })?.record, personMove(sworder, 'death', 1, false));
  assert.equal(personRecord(sworder, 'Death', 1, { dead: true, deadFor: 0 })?.at, 0, 'struck: the death\'s first frame');
  assert.equal(personRecord(sworder, 'Death', 1, { dead: true, deadFor: 10 })?.at, 1, 'long dead: lying still, its last');
  assert.equal(personRecord(sworder, 'Death', 1, { dead: true })?.at, 1, 'dead with no clock: lying');
  assert.equal(personRecord(sworder, 'Death', 1, { sheathed: true })?.record, personMove(sworder, 'hurt', 1, true));
  assert.equal(personRecord(sworder, 'Death', 1, { sheathed: false }), null, 'the class hurt');
  assert.equal(personRecord(shielded, 'Death', 4, { sheathed: false })?.record, personMove(shielded, 'block', 4, false));
});

test('EDM3: a gun\'s reload stands in for its ready and its walk while it runs, at its share', () => {
  const right = { templateIndex: THUNDERLOCK_TEMPLATE, material: 0 };
  const look = { ...personDressLook(488, slotsOf({ [EQUIP_SLOTS.RightHand]: right })) };
  const gun = look.gun ? look : gunLook(look, 'rifle', right, null, { bodies: {}, grow: {} }, () => ({ cell: [1, 1], root: [0, 0] }));
  const got = personRecord(gun, 'IdleMelee', 2, { reload: 0.5 });
  assert.equal(gun.own[got.record].anim, 'gunreload');
  assert.equal(got.at, 0.5);
  assert.equal(personRecord(gun, 'IdleMelee', 2, { reload: null }), null, 'none runs: the gun ready');
  assert.equal(personRecord(gun, 'AttackMelee', 2, { reload: 0.5 }), null, 'never over the shot');
});

test('EDM4: a foe\'s look plays only its class records here; a rider\'s plays the mounted tables', () => {
  assert.equal(personRecord({ own: [], records: [] }, 'Idle', 0), null);
  const rider = personDressLook(488, slotsOf({ [EQUIP_SLOTS.RightHand]: longsword }), { mounted: true, coat: 3 });
  for (const [table, anim] of [['IdleHorse', 'horseidle'], ['MoveHorse', 'horsewalk'], ['GallopHorse', 'horsegallop']]) {
    assert.equal(rider.own[personRecord(rider, table, 2)?.record]?.anim, anim, table);
  }
});

test('EDM5: the person dressed: the Layered Gearing Skin\'s body, the hand in use, a pair, the saddle and its coat', () => {
  const slots = slotsOf({ [EQUIP_SLOTS.RightHand]: longsword, [EQUIP_SLOTS.LeftHand]: dagger });
  const entity = { gender: 'male', race: 'Breton', faceIndex: 2 };
  assert.equal(playerDressPerson(entity, slots, {}, 0).gender, 'male', 'no choice: their own');
  assert.equal(playerDressPerson(entity, slots, {}, 1).gender, 'female', 'the woman chosen');
  assert.equal(playerDressPerson(entity, slots, { handItem: dagger, leadHand: 'L' }, 0).lead, 'L');
  assert.equal(playerDressPerson(entity, slots, { handItem: longsword, leadHand: 'R' }, 0).lead, 'R');
  assert.equal(playerDressPerson(entity, slots, { handItem: null, leadHand: 'L' }, 0).lead, 'L', 'the left leading with Hand Wraps: the fist the others see');
  assert.equal(playerDressPerson(entity, slots, { pairRight: longsword, pairLeft: dagger }, 0).paired, true);
  assert.equal(playerDressPerson(entity, slots, { pairRight: longsword, pairLeft: dagger, pairStrike: 'L' }, 0).lead, 'L', 'a pair: the hand that struck');
  assert.equal(playerDressPerson(entity, slots, { pairRight: longsword, pairLeft: dagger, pairStrike: null, pairLast: 'L' }, 0).lead, 'L', 'between blows: the hand that struck last, as the wire keeps it');
  assert.equal(playerDressPerson(entity, slots, { pairRight: longsword, pairLeft: dagger, pairStrike: 'R', pairLast: 'L' }, 0).lead, 'R', 'a blow in flight is its own hand');
  assert.equal(playerDressPerson(entity, slots, { pairRight: longsword, pairLeft: dagger, leadHand: 'L' }, 0).lead, 'R', 'a pair before its first blow: the right, as the others see it');
  assert.deepEqual([playerDressPerson(entity, slots, { riding: true, horseLook: 9 }, 0).mounted, playerDressPerson(entity, slots, { riding: true, horseLook: 9 }, 0).coat], [true, 9]);
  const rider = playerDressPerson(entity, slots, { riding: true, horseLook: 9, pairRight: longsword, pairLeft: dagger, pairLast: 'L', leadHand: 'L' }, 0);
  assert.deepEqual([rider.lead, rider.paired], ['R', false], 'in the saddle: worn as the others\' riders wear it, whatever the hands last did');
  assert.equal(playerDressPerson(null, slots, {}, 0), null);
  // the looks drawn: none of mine in a beast's form, and no saddle look of a horse ridden before on a dragon
  const look = { archive: 1 };
  assert.equal(lookShown(look, {}), look);
  assert.equal(lookShown(look, { dragon: true }), look, 'on foot under a dragon\'s state: my own');
  assert.equal(lookShown(look, { dragon: true }, true), null, 'the saddle on a dragon: the dragon\'s art');
  assert.equal(lookShown(look, { transformed: true }), null, 'a beast');
  assert.equal(lookShown(undefined, {}), null);
});

test('EDM6: a blow is the health falling while alive; the flinch shows the Death table\'s first frame for its moment, where it can', () => {
  let now = 10;
  const s = createDressState(() => now);
  s.step({ health: 50 });
  const shown = { table: 'MoveMelee', frame: 2, orientation: 3 };
  assert.equal(s.shown(shown, true), shown, 'nothing struck');
  s.step({ health: 40 });
  assert.deepEqual(s.shown(shown, true), { ...shown, table: 'Death', frame: 0 });
  assert.equal(s.shown(shown, false), shown, 'no hurt to show');
  now += FLINCH_S + 0.01;
  assert.equal(s.shown(shown, true), shown, 'its moment past');
  s.step({ health: 30, died: true });
  assert.equal(s.shown(shown, true), shown, 'a death is no flinch');
  now += 0.5;
  assert.equal(s.state({ died: true }).deadFor, 0.5, 'the death\'s own clock');
  s.step({ health: 30 });
  s.step({ health: 35 });
  assert.equal(s.shown(shown, true), shown, 'healed: no blow');
});

test('EDM6b: the flinch is the forge\'s: a dressed look flinches, a class skin only while the forge\'s art is on - off, the body draws as it always did (mutant: the class skin ungated)', () => {
  assert.equal(flinches(true, false, false), true, 'the dress');
  assert.equal(flinches(false, true, true), true, 'a class skin, the art on');
  assert.equal(flinches(false, true, false), false, 'a class skin, the art off');
  assert.equal(flinches(false, false, true), false, 'Daggerfall\'s own sprite');
  try {
    setPref('forgeArt', false);
    assert.equal(flinches(false, true), false, 'the switch read');
    setPref('forgeArt', true);
    assert.equal(flinches(false, true), true);
  } finally { setPref('forgeArt', true); }
  const body = readFileSync(new URL('../../../src/player/eyeOfTheBeholder/eotbBody.js', import.meta.url), 'utf8');
  assert.match(body, /const drawnShown = \(\) => dressState\.shown\(shown, [^\n]*flinches\(inDress\(\), classSkinOf\(cfg\.onFoot\) != null\)\);/, 'the body asks it');
});

test('EDM7: another player is dressed as they hold their hands, walking or fallen: a pair as the hand that struck last, else the hand in use', async () => {
  const { peerDressHow } = await import('../../../src/net/peer/peerBodies.js');
  const { dressedCorpseOf } = await import('../../../src/net/remotePlayers.js');
  const sword = { templateIndex: 120, group: 'Weapons', material: 0, equipSlot: EQUIP_SLOTS.RightHand };
  const knife = { templateIndex: 113, group: 'Weapons', material: 0, equipSlot: EQUIP_SLOTS.LeftHand };
  const look = { race: 'Breton', gender: 'male', faceIndex: 0, items: [sword, knife] };
  assert.deepEqual(peerDressHow(look, { ah: 1 }), { lead: 'L', paired: true });
  assert.deepEqual(peerDressHow(look, {}), { lead: 'R', paired: true });
  assert.deepEqual(peerDressHow({ ...look, items: [sword] }, { lh: 1 }), { lead: 'L', paired: false });
  // one rule on both sides: what I draw of myself is what the wire tells the others to draw
  const { poseHandsOf } = await import('../../../src/net/wire.js');
  const me = { gender: 'male', race: 'Breton', faceIndex: 0 };
  for (const [kit, slots] of [[look, slotsOf({ [EQUIP_SLOTS.RightHand]: sword, [EQUIP_SLOTS.LeftHand]: knife })], [{ ...look, items: [sword] }, slotsOf({ [EQUIP_SLOTS.RightHand]: sword })]]) {
    const pair = kit.items.length === 2;
    for (const [usingRight, swingHand] of [[true, null], [false, null], [true, 'L'], [false, 'L'], [false, 'R']]) {
      const mine = playerDressPerson(me, slots, { ...(pair ? { pairRight: sword, pairLeft: knife, pairLast: swingHand } : {}), leadHand: usingRight ? 'R' : 'L' }, 0);
      assert.deepEqual({ lead: mine.lead, paired: mine.paired }, peerDressHow(kit, poseHandsOf(usingRight, swingHand)), `${pair ? 'a pair' : 'one blade'}, ${usingRight ? 'right' : 'left'} leading, ${swingHand ?? 'no'} blow`);
    }
  }
  const asked = [];
  dressedCorpseOf(look, true, { lead: 'L', paired: true }, (/** @type {any} */ person) => { asked.push(person); return null; });
  assert.equal(asked[0].lead, 'L');
  assert.equal(asked[0].paired, true, 'the fallen body is the look they walked in');
});
