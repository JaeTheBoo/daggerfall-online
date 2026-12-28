// A seat's powers that answer a blow the server rolled (game-server/src/seatPowers.js): the loot's follow-ups on a
// blow it landed and the thorns it wears on a foe's blow at it, from the page's own power code, with the room as the
// door. These pins drive the room's real `hit` and a foe's real `blow` on a record that wears the pieces.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import * as LR from '../../src/systems/loot/lootRarity.js';
import { equipItem } from '../../src/systems/equip.js';
import { mintCondition } from '../../src/systems/item/itemTemplates.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { ARMOR_MATERIAL } from '../../src/systems/armorMaterials.js';
import { registerFormulaOverride } from '../../src/combat/formulas.js';
import { noteArmourCut } from '../../src/combat/hitBeforeArmour.js';
import { readGsHit, readGsFollowUp, GS_FOLLOW_UP_WORD_MAX } from '../../src/net/gsWire.js';
import { setPlayerDoor, playerDoor } from '../../src/systems/playerDoor.js';
import { FOLLOW_UP_WORD_MAX } from '../../game-server/src/seatPowers.js';
import { wearRenown } from '../../game-server/src/seatLayer.js';
import { skip, room, caster } from './spellRoom.mjs';

const lcg = (seed) => () => ((seed = (seed * 1103515245 + 12345) & 0x7fffffff), (seed >>> 8) / 0x800000);
const wear = (e, it) => (e.items.push(it), equipItem(e, it), it);
function legendary(id) {
  const rec = LR.legendaryById(id);
  const t = rec.templates[0];
  const base = rec.group === 'Weapons' ? createWeapon(t, 3, () => 0.5) : mintCondition({ group: rec.group, templateIndex: t, name: 'X', flags: 0 });
  return Object.assign(LR.applyRarity(base, 'legendary', lcg(1), [rec]), { isIdentified: true });
}
const plate = (t, affixes) => Object.assign(mintCondition({ group: 'Armor', templateIndex: t, material: ARMOR_MATERIAL.Ebony, flags: 0 }), { rarity: 'rare', affixes, isIdentified: true });
/** A seat at the room's middle whose sheet is its player's own record, as the server restores one, wearing `kit`. */
function wearer(...kit) {
  const seat = caster([0, 0, 0], []);
  Object.assign(seat.sheet, { servedPlayer: true, _online: true, items: [] });
  for (const it of kit) wear(seat.sheet, it);
  return seat;
}
const followUps = (seat) => seat.sent.filter((m) => m.t === 'fu');
/** Every swing the room rolls lands `n`, whoever swings: a seat's blow and a foe's. */
/** Foe `f` close by the seat at the room's middle, sensing it in sight, its blow due to connect. */
function inReach(f) {
  f.ai.feet.splice(0, 3, 0.2, 0, 0);
  f.ai._dist = 0.2;
  f.ai.inSight = true;
  f.ai._blowVerdict = null;
  f.ai._blowMult = undefined;
  return f;
}
function rolls(t, n) {
  registerFormulaOverride('calculateAttackDamage', () => n);
  t.after(() => registerFormulaOverride('calculateAttackDamage', null));
}

test('seat powers: Earthshaker\'s quake on a blow the server rolled lands on the foe beside the struck one, and the seat is told its number by the power\'s name', { skip }, async (t) => {
  const { foes, used: [f, g, h] } = await room([[1.5, 0, 0], [1.5, 0, 2], [1.5, 0, 9]]);
  rolls(t, 20);
  const seat = wearer(legendary('orsiniums-anvil'));
  assert.equal(foes.hit(seat, readGsHit({ t: 'hit', i: 0, kind: 'melee', q: 1 }), 1000), 20);
  assert.equal(f.entity.health, 480, 'the blow');
  assert.equal(g.entity.health, 495, 'a quarter of it on the foe 2 m off');
  assert.equal(h.entity.health, 500, 'none on the foe past its 3 m');
  assert.deepEqual(followUps(seat), [{ t: 'fu', i: 1, d: 5, w: 'Earthshaker' }]);
  assert.deepEqual(readGsFollowUp(followUps(seat)[0]), { i: 1, d: 5, w: 'Earthshaker' }, 'the page reads it');
  assert.equal(playerDoor(), null, 'and the door is put back');
  assert.equal(g.by, seat, 'the quake is the seat\'s blow');
});

test('seat powers: Open Hand\'s second blow lands for half on a fist the server rolled, and on no blade\'s', { skip }, async (t) => {
  const { foes, used: [f] } = await room([[1.5, 0, 0]]);
  rolls(t, 20);
  const seat = wearer(legendary('gauntlets-of-the-rose'));
  foes.hit(seat, readGsHit({ t: 'hit', i: 0, kind: 'melee', q: 1 }), 1000);
  assert.equal(f.entity.health, 470, 'the fist and its half');
  assert.deepEqual(followUps(seat), [{ t: 'fu', i: 0, d: 10, w: 'Open Hand' }]);
  const armed = wearer(legendary('gauntlets-of-the-rose'), createWeapon(120, 3, () => 0.5));
  foes.hit(armed, readGsHit({ t: 'hit', i: 0, kind: 'melee', q: 2 }), 1000);
  assert.equal(f.entity.health, 450, 'a sword\'s blow alone');
  assert.deepEqual(followUps(armed), []);
});

test('seat powers: a short blade\'s blow the server rolled lands its follow-up hits, a Dagger\'s two and a Wakizashi\'s one, each told by its word', { skip }, async (t) => {
  const { foes, used: [f] } = await room([[1.5, 0, 0]]);
  rolls(t, 20);
  const dagger = wearer(createWeapon(113, 3, () => 0.5));
  foes.hit(dagger, readGsHit({ t: 'hit', i: 0, kind: 'melee', q: 1 }), 1000);
  assert.equal(f.entity.health, 474, 'the blow and two hits of 15%');
  assert.deepEqual(followUps(dagger), [{ t: 'fu', i: 0, d: 3, w: 'Quick Cut' }, { t: 'fu', i: 0, d: 3, w: 'Quick Cut' }]);
  const wakizashi = wearer(createWeapon(117, 3, () => 0.5));
  foes.hit(wakizashi, readGsHit({ t: 'hit', i: 0, kind: 'melee', q: 2 }), 1000);
  assert.equal(f.entity.health, 449, 'the blow and one hit of 25%');
  assert.deepEqual(followUps(wakizashi), [{ t: 'fu', i: 0, d: 5, w: 'Quick Cut' }]);
  assert.equal(playerDoor(), null, 'and the door is put back');
});

test('seat powers: a follow-up reaches no foe behind a wall, no ally of another seat and no foe at peace', { skip }, async (t) => {
  const { foes, used: [f, g, h, k] } = await room([[1.5, 0, 0], [3.5, 0, 0], [0, 0, 2], [1.5, 0, -2]]);
  rolls(t, 20);
  h.entity.team = 'PlayerAlly';
  h.asker = 'someone-else';
  k.ai.isHostile = false;
  const seat = wearer(legendary('orsiniums-anvil'));
  foes.hit(seat, readGsHit({ t: 'hit', i: 0, kind: 'melee', q: 1 }), 1000);
  assert.equal(f.entity.health, 480);
  assert.deepEqual([g.entity.health, h.entity.health, k.entity.health], [500, 500, 500], 'the wall at x 3, the ally, the calm one');
  assert.deepEqual(followUps(seat), []);
});

test('seat powers: the thorns a seat wears go back to the foe whose blow the server rolled at it, never its last point', { skip }, async (t) => {
  const { foes, used: [f] } = await room([[1.5, 0, 0]]);
  inReach(f);
  rolls(t, 8);
  const seat = wearer(plate(102, [{ id: 'thorns', value: 6 }]), plate(107, [{ id: 'thorns', value: 6 }]));
  const harm = foes.blow(f, seat, 1000);
  assert.ok(harm.dmg > 0 && harm.w > 0, 'a blow the count took');
  assert.equal(f.entity.health, 494, 'two lines of 35%: 70% of the 8 it struck for, rounded');
  assert.equal(f.by, seat);
  f.entity.health = 4;
  foes.blow(f, seat, 2000);
  assert.equal(f.entity.health, 1, 'what is left over its last point');
  foes.blow(f, seat, 3000);
  assert.equal(f.entity.health, 1, 'and never the kill');
  const bare = wearer();
  f.entity.health = 300;
  foes.blow(f, bare, 4000);
  assert.equal(f.entity.health, 300, 'a seat that wears none pays none back');
});

test('seat powers: a seat\'s thorns answer the foe\'s hit as it was before the seat\'s armour cut it', { skip }, async (t) => {
  const { foes, used: [f] } = await room([[1.5, 0, 0]]);
  inReach(f);
  registerFormulaOverride('calculateAttackDamage', (_attacker, _target, { notes }) => {
    noteArmourCut(notes, 40, 10);
    return 10;
  });
  t.after(() => registerFormulaOverride('calculateAttackDamage', null));
  const seat = wearer(plate(102, [{ id: 'thorns', value: 10 }]));
  assert.equal(foes.blow(f, seat, 1000).dmg, 10, 'a hit of 40 that the armour cut to 10');
  assert.equal(f.entity.health, 480, 'half of the 40');
});

test('seat powers: a blow the count did not take pays no thorns back - a staff member under /god, a seat out of the fight', { skip }, async (t) => {
  const { foes, used: [f] } = await room([[1.5, 0, 0]]);
  inReach(f);
  rolls(t, 8);
  const seat = wearer(plate(102, [{ id: 'thorns', value: 6 }]));
  seat.unserved = true;
  foes.blow(f, seat, 1000);
  assert.equal(f.entity.health, 500);
});

const setPiece = (t, set) => Object.assign(mintCondition({ group: 'Armor', templateIndex: t, material: ARMOR_MATERIAL.Ebony, flags: 0 }), { sigil: { set, party: 1, xp: 0 }, isIdentified: true });
const fourOf = (set) => [107, 106, 105, 102].map((t) => setPiece(t, set));
/** The seat at Renown 1, laid on its sheet as the room lays it: its sets are awake. */
const awake = (seat) => (wearRenown(seat.sheet, 1), seat);

test('seat powers: Ruhn\'s Cleave shares a sword\'s blow the server rolled with the nearest other foe, at the seat\'s own Renown, and sleeps with none', { skip }, async (t) => {
  const { foes, used: [f, g, h] } = await room([[1.5, 0, 0], [1.5, 0, 1.5], [1.5, 0, -2.5]]);
  rolls(t, 20);
  const seat = awake(wearer(...fourOf('ruhn'), createWeapon(120, 3, () => 0.5)));
  foes.hit(seat, readGsHit({ t: 'hit', i: 0, kind: 'melee', q: 1 }), 1000);
  assert.equal(f.entity.health, 480);
  assert.ok(g.entity.health < 500, `the nearest other took its share: ${g.entity.health}`);
  assert.equal(h.entity.health, 500, 'and only the nearest');
  assert.equal(g.by, seat);
  const asleep = wearer(...fourOf('ruhn'), createWeapon(120, 3, () => 0.5));
  const before = g.entity.health;
  foes.hit(asleep, readGsHit({ t: 'hit', i: 0, kind: 'melee', q: 2 }), 1000);
  assert.equal(g.entity.health, before, 'a seat with no Renown wears no awake set');
});

test('seat powers: Spite of the Spurned pays back its share of a foe\'s blow the server counted, never the kill', { skip }, async (t) => {
  const { foes, used: [f] } = await room([[1.5, 0, 0]]);
  inReach(f);
  rolls(t, 80);
  const seat = awake(wearer(...fourOf('malacath')));
  foes.blow(f, seat, 1000);
  assert.ok(f.entity.health < 500, `Spite's share went back: ${f.entity.health}`);
  f.entity.health = 3;
  foes.blow(f, seat, 2000);
  assert.equal(f.entity.health, 1, 'never its last point');
});

test('seat powers: a power\'s name rides the frame no longer than the page reads, and the page refuses a malformed one', () => {
  assert.equal(FOLLOW_UP_WORD_MAX, GS_FOLLOW_UP_WORD_MAX);
  assert.equal(readGsFollowUp({ t: 'fu', i: 2, xs: 1, d: 4, w: 'Many Endings' }).xs, true);
  for (const bad of [{ i: 0, d: 0, w: 'x' }, { i: 0, d: 3, w: '' }, { i: 0, d: 3 }, { i: 0, d: 3, w: 'x'.repeat(GS_FOLLOW_UP_WORD_MAX + 1) }, { i: -1, d: 3, w: 'x' }]) {
    assert.equal(readGsFollowUp({ t: 'fu', ...bad }), null, JSON.stringify(bad));
  }
  setPlayerDoor(null);
});
