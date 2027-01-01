// What a character wears, by the one law its page and its game server read (src/systems/wearLaw.js), the wire that
// carries it (src/net/gsWear.js), the home's side of it (src/net/realm/sheetSlice.js wornApplied, ownedFields.js's
// `wear` event, game-server/src/homeFeed.js) and the server's seat (game-server/src/seatWear.js). Pure, on real pieces.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { equipItem, equipTableOf, EQUIP_SLOTS } from '../../src/systems/equip.js';
import { wearSlots, wearVerdict, layWorn, wornOf, wornPieces, unnamedSlots, wornKey } from '../../src/systems/wearLaw.js';
import { readGsWear, readGsWorn, readGsKit, kitOf, GS_WEAR_WHY, GS_WEAR_N_MAX } from '../../src/net/gsWear.js';
import { wornApplied, wornListOk, wornPairsOk, sheetApplied } from '../../src/net/realm/sheetSlice.js';
import { ownEventValid, OWN_EVENT_KINDS } from '../../src/net/realm/ownedFields.js';
import { createWeapon, armorOfMaterial, ARMOR_MATERIAL } from '../../src/combat/enemyEquipment.js';
import { WEAPONS } from '../../src/characters/weapons.js';
import { mintCondition } from '../../src/systems/item/itemTemplates.js';
import { wearAct, wearWelcomed, wornHands, wearPump, WEAR_WAIT_MS, WEAR_REREAD_MS } from '../../game-server/src/seatWear.js';
import { shotBow } from '../../game-server/src/shots.js';
import { handWeapon } from '../../game-server/src/seatHand.js';

const S = EQUIP_SLOTS;
let ids = 0;
const named = (it) => Object.assign(it, { uid: (++ids).toString(16).padStart(16, '0') });
const weapon = (t, m = 1) => named(createWeapon(t, m, () => 0.5));
const plate = (t, m = 1) => named(armorOfMaterial(t, ARMOR_MATERIAL.PLATE_BASE + m));
const jewel = (t) => named(mintCondition({ group: 'Jewellery', templateIndex: t, name: 'Piece', flags: 0 }));
const SHIELD = 109;
const CUIRASS = 102;
const RING = 135;
const AMULET = 133;
const DAEDRIC = 9;

/** A character holding `items`, the first worn in the right hand. */
function holding(...items) {
  const e = { items: [...items], career: null };
  if (items[0]) equipItem(e, items[0], S.RightHand);
  return e;
}

test('wear law: each piece is worn where its own rule puts it, a weapon by the hand law and a bow in either hand', () => {
  assert.deepEqual(wearSlots(weapon(WEAPONS.Longsword)), [S.RightHand, S.LeftHand]);
  assert.deepEqual(wearSlots(weapon(WEAPONS.Claymore)), [S.RightHand], 'a two-hander in the right alone');
  assert.deepEqual(wearSlots(weapon(WEAPONS.Long_Bow)), [S.RightHand, S.LeftHand]);
  assert.deepEqual(wearSlots(weapon(WEAPONS.Arrow, 0)), [], 'an arrow is worn nowhere');
  assert.deepEqual(wearSlots(plate(SHIELD)), [S.LeftHand]);
  assert.deepEqual(wearSlots(plate(CUIRASS)), [S.ChestArmor]);
  assert.deepEqual(wearSlots(jewel(RING)), [S.Ring0, S.Ring1], 'a pair: both slots');
  assert.deepEqual(wearSlots(jewel(AMULET)), [S.Amulet0, S.Amulet1]);
  assert.deepEqual(wearSlots(null), []);
});

test('wear law: a set is judged on the character’s own pieces, their slots, the hands and the class', () => {
  const sword = weapon(WEAPONS.Longsword);
  const clay = weapon(WEAPONS.Claymore);
  const shield = plate(SHIELD);
  const ring = jewel(RING);
  const e = holding(sword, clay, shield, ring);
  assert.equal(wearVerdict(e, [[sword.uid, S.RightHand], [shield.uid, S.LeftHand], [ring.uid, S.Ring1]]).ok, true);
  assert.deepEqual(wearVerdict(e, [[sword.uid, S.RightHand], ['00000000deadbeef', S.LeftHand]]), { ok: false, why: 'unheld', unheld: ['00000000deadbeef'] });
  assert.deepEqual(wearVerdict(e, [[ring.uid, S.RightHand]]), { ok: false, why: 'slot' }, 'a ring in a hand');
  assert.deepEqual(wearVerdict(e, [[clay.uid, S.LeftHand]]), { ok: false, why: 'slot' }, 'a two-hander in the left');
  assert.deepEqual(wearVerdict(e, [[clay.uid, S.RightHand], [shield.uid, S.LeftHand]]), { ok: false, why: 'hands' });
  // a class that may not hold Daedric: the blade it holds already passes, a new one does not
  const held = weapon(WEAPONS.Longsword, DAEDRIC);
  const fresh = weapon(WEAPONS.Dagger, DAEDRIC);
  const f = Object.assign(holding(held, fresh), { career: { weaponArmorShieldsBitfield: 0, forbiddenMaterialsFlags: 1 << DAEDRIC } });
  assert.equal(wearVerdict(f, [[held.uid, S.RightHand]]).ok, true);
  assert.deepEqual(wearVerdict(f, [[held.uid, S.RightHand], [fresh.uid, S.LeftHand]]), { ok: false, why: 'forbidden' });
});

test('wear law: a set is laid exactly as told, a piece with no id stays, and a kept slot is left as it is', () => {
  const sword = weapon(WEAPONS.Longsword);
  const dagger = weapon(WEAPONS.Dagger);
  const ring = jewel(RING);
  const shirt = { group: 'MensClothing', templateIndex: 143, name: 'Shirt', flags: 0 };
  const e = holding(sword, dagger, ring, shirt);
  equipItem(e, shirt);
  const shirtAt = shirt.equipSlot;
  assert.equal(layWorn(e, new Map([[S.RightHand, dagger], [S.LeftHand, sword], [S.Ring1, ring]])), true);
  const table = equipTableOf(e);
  assert.deepEqual([table[S.RightHand], table[S.LeftHand], table[S.Ring1], table[S.Ring0] ?? null], [dagger, sword, ring, null], 'the hands swapped, the ring in its second slot');
  assert.equal(table[shirtAt], shirt, 'a piece with no id stays');
  assert.deepEqual(unnamedSlots(e), [shirtAt]);
  assert.deepEqual(wornOf(e), [[ring.uid, S.Ring1], [dagger.uid, S.RightHand], [sword.uid, S.LeftHand]], 'in slot order');
  assert.equal(layWorn(e, wornPieces(e, wornOf(e))), false, 'the same set again moves nothing');
  // the right hand kept: the set's empty right leaves the dagger where it is
  assert.equal(layWorn(e, new Map([[S.LeftHand, sword]]), [S.RightHand]), true);
  assert.deepEqual([table[S.RightHand], table[S.LeftHand], table[S.Ring1] ?? null], [dagger, sword, null]);
  // a bow told into the left is worn
  const bow = weapon(WEAPONS.Long_Bow);
  e.items.push(bow);
  layWorn(e, new Map([[S.LeftHand, bow]]));
  assert.ok([table[S.LeftHand], table[S.RightHand]].includes(bow), 'the bow is worn');
  assert.equal(wornKey([[ring.uid, 4]], [17]), `${ring.uid}@4|17`);
});

test('wear wire: a worn set, its answer and what others wear are read to their bounds', () => {
  const a = '00000000000000a1';
  const b = '00000000000000b2';
  assert.deepEqual(readGsWear({ t: 'wear', q: 1, worn: [[a, 19]], x: [21] }), { q: 1, worn: [[a, 19]], keep: [21], picks: [], gemPicks: [] });
  assert.deepEqual(readGsWear({ t: 'wear', q: GS_WEAR_N_MAX, worn: [] }), { q: GS_WEAR_N_MAX, worn: [], keep: [], picks: [], gemPicks: [] });
  assert.deepEqual(readGsWear({ q: 1, worn: [], tp: ['longFuse', 'gambler'] })?.picks, ['longFuse', 'gambler'], 'the trade-offs its player picked');
  for (const bad of [
    { q: 0, worn: [] },
    { q: GS_WEAR_N_MAX + 1, worn: [] },
    { q: 1, worn: [[a, 19], [b, 19]] },
    { q: 1, worn: [[a, 19], [a, 21]] },
    { q: 1, worn: [['nope', 19]] },
    { q: 1, worn: [[a, 64]] },
    { q: 1, worn: [[a, 19]], x: [19] },
    { q: 1, worn: [], x: [3, 3] },
    { q: 1, worn: [], x: [64] },
    { q: 1, worn: [], tp: ['nope'] },
    { q: 1, worn: [], tp: ['gambler', 'gambler'] },
    { q: 1, worn: [], tp: ['gambler', 'longFuse', 'heavySet'] },
    { q: 1, worn: [], tp: 'gambler' },
    { q: 1 },
  ])
    assert.equal(readGsWear(bad), null, JSON.stringify(bad));
  assert.deepEqual(readGsWorn({ q: 3, ok: 1 }), { q: 3, ok: true });
  assert.deepEqual(readGsWorn({ q: 3, ok: 0, why: 2, worn: [[a, 19]] }), { q: 3, ok: false, why: 'hands', worn: [[a, 19]] });
  assert.equal(readGsWorn({ q: 3, ok: 0, why: GS_WEAR_WHY.length, worn: [] }), null);
  assert.equal(readGsWorn({ q: 3, ok: 0, why: 0 }), null);
  const sword = weapon(WEAPONS.Longsword, 4);
  const rows = kitOf(holding(sword));
  assert.deepEqual(rows.map((r) => [r.templateIndex, r.material, r.equipSlot]), [[WEAPONS.Longsword, 4, S.RightHand]]);
  assert.deepEqual(readGsKit({ t: 'kit', k: [['play0001', rows], ['play0002', null]] }), [{ id: 'play0001', items: rows }, { id: 'play0002', items: null }]);
  assert.equal(readGsKit({ t: 'kit', k: [] }), null);
  assert.equal(readGsKit({ t: 'kit', k: [['play0001']] }), null);
});

test('wear at the home: a judged set is laid on the save, a piece with no id left, and the feed’s event is held to its shape', () => {
  const save = { items: [{ uid: '00000000000000a1', equipSlot: 19 }, { uid: '00000000000000b2', equipSlot: null }, { templateIndex: 1, equipSlot: 14 }] };
  assert.equal(wornApplied(save, [['00000000000000b2', 19]]), true);
  assert.deepEqual(save.items.map((it) => it.equipSlot), [null, 19, 14]);
  assert.equal(wornApplied(save, [['00000000000000b2', 19]]), false, 'the same set moves nothing');
  assert.equal(sheetApplied(save, { worn: [['00000000000000a1', 21]], fx: [] }), true, 'a slice lays its worn pieces as before');
  assert.deepEqual(save.items.map((it) => it.equipSlot), [21, null, 14]);
  assert.equal(wornPairsOk([['00000000000000a1', 19], ['00000000000000b2', 19]]), true, 'a page’s slice may say two in one slot');
  assert.equal(wornListOk([['00000000000000a1', 19], ['00000000000000b2', 19]]), false, 'a judged set may not');
  assert.ok(OWN_EVENT_KINDS.includes('wear'));
  assert.equal(ownEventValid({ k: 'wear', worn: [['00000000000000a1', 19]], n: '0011223344556677' }), true);
  assert.equal(ownEventValid({ k: 'wear', worn: [['00000000000000a1', 19]] }), false, 'the seat that wore it is named');
  assert.equal(ownEventValid({ k: 'wear', worn: [['x', 19]], n: '0011223344556677' }), false);
});

/** A seat on its record in a room of two, its frames and its home's events kept. */
function seatOn(sheet, { clock = () => 0, reread = null } = {}) {
  const sent = [];
  const events = [];
  const seat = { ci: 'r1', rid: 'play0001', name: 'Ada', roomKey: 'dungeon:m1', nonce: '0011223344556677', sheet, sheetFrom: 'record', sent, send: (f) => sent.push(f), events: { onEvent: (e) => events.push(e) }, log: () => {} };
  const other = { rid: 'play0002', sheet: holding(weapon(WEAPONS.Dagger)), sheetFrom: 'record', sent: [], send: (f) => other.sent.push(f) };
  const room = { players: new Map([['a', seat], ['b', other]]) };
  wearWelcomed(seat, { clock, reread, room });
  return { seat, other, events, sent };
}

test('wear at the seat: a lawful set is laid on the sheet and told to the home and the room; a hand the page cannot name is the pack’s', () => {
  const sword = weapon(WEAPONS.Longsword);
  const axe = weapon(WEAPONS.War_Axe, DAEDRIC);
  const sheet = holding(sword, axe);
  const { seat, other, events, sent } = seatOn(sheet);
  assert.deepEqual(other.sent.at(-1).k[0][1].map((r) => r.templateIndex), [WEAPONS.Longsword], 'the room is told what it wears at its welcome');
  assert.equal(wornHands(seat), null, 'until its page tells a set, the record’s pack stands');
  wearAct(seat, { q: 1, worn: [[axe.uid, S.RightHand]], keep: [] });
  assert.equal(equipTableOf(sheet)[S.RightHand], axe);
  assert.deepEqual(sent.at(-1), { t: 'worn', q: 1, ok: 1 });
  assert.deepEqual(events.at(-1), { ci: 'r1', k: 'wear', worn: [[axe.uid, S.RightHand]], n: seat.nonce });
  assert.deepEqual(other.sent.at(-1).k[0][1].map((r) => r.templateIndex), [WEAPONS.War_Axe]);
  assert.deepEqual(wornHands(seat), [axe]);
  wearAct(seat, { q: 2, worn: [], keep: [S.RightHand] });
  assert.equal(equipTableOf(sheet)[S.RightHand], axe, 'a kept hand stays as the server holds it');
  assert.equal(wornHands(seat), null, 'and its swings and shots are the pack’s');
  wearAct(seat, { q: 3, worn: [[sword.uid, S.Amulet0]], keep: [] });
  assert.deepEqual(sent.at(-1), { t: 'worn', q: 3, ok: 0, why: GS_WEAR_WHY.indexOf('slot'), worn: [[axe.uid, S.RightHand]] }, 'refused, with the set the server holds');
  assert.equal(equipTableOf(sheet)[S.RightHand], axe);
});

test('wear at the seat: a set naming a piece the record lacks waits, reads the record again, and is refused past the wait', () => {
  let now = 0;
  let reads = 0;
  const sheet = holding(weapon(WEAPONS.Longsword));
  const { seat, sent } = seatOn(sheet, { clock: () => now, reread: () => reads++ });
  wearAct(seat, { q: 1, worn: [['00000000deadbeef', S.RightHand]], keep: [] });
  assert.equal(sent.filter((f) => f.t === 'worn').length, 0, 'no answer while it waits');
  assert.equal(reads, 1, 'the record is read again');
  now += WEAR_REREAD_MS / 2;
  wearPump(seat);
  assert.equal(reads, 1, 'not more often than WEAR_REREAD_MS');
  now += WEAR_REREAD_MS;
  wearPump(seat);
  assert.equal(reads, 2);
  now = WEAR_WAIT_MS;
  wearPump(seat);
  assert.deepEqual(sent.at(-1), { t: 'worn', q: 1, ok: 0, why: GS_WEAR_WHY.indexOf('unheld'), worn: wornOf(sheet) });
  // a seat with no realm character has no copy: its sets are let go unanswered
  const { seat: guest, sent: told } = seatOn(holding(weapon(WEAPONS.Dagger)));
  guest.ci = null;
  wearAct(guest, { q: 1, worn: [], keep: [] });
  assert.equal(told.filter((f) => f.t === 'worn').length, 0);
});

test('wear at the seat: a shot’s bow is the one in the hands once the server holds the set', () => {
  const sword = weapon(WEAPONS.Longsword);
  const bow = weapon(WEAPONS.Long_Bow);
  const { seat } = seatOn(holding(sword, bow));
  assert.equal(shotBow(seat, [WEAPONS.Long_Bow, 1]), bow, 'before any set the record’s pack stands');
  wearAct(seat, { q: 1, worn: [[sword.uid, S.RightHand]], keep: [] });
  assert.equal(shotBow(seat, [WEAPONS.Long_Bow, 1]), null, 'a bow left in the pack shoots nothing');
  wearAct(seat, { q: 2, worn: [[bow.uid, S.RightHand]], keep: [] });
  assert.equal(shotBow(seat, [WEAPONS.Long_Bow, 1]), bow);
  // a bow in the left beside a blade, as the page's Bow Left Hand With Switching holds them: both are in the hands
  wearAct(seat, { q: 3, worn: [[sword.uid, S.RightHand], [bow.uid, S.LeftHand]], keep: [] });
  assert.equal(shotBow(seat, [WEAPONS.Long_Bow, 1]), bow);
  assert.equal(handWeapon(seat, { w: [WEAPONS.Longsword, 1], u: sword.uid }, null), sword);
});

test('wear at the seat: a seat no relay’s pass opened for waits, and the room is told nothing of it until one opens', () => {
  const sword = weapon(WEAPONS.Longsword);
  const axe = weapon(WEAPONS.War_Axe);
  const sheet = holding(sword, axe);
  const sent = [];
  const other = { rid: 'play0002', sheet: holding(weapon(WEAPONS.Dagger)), sheetFrom: 'record', sent: [], send: (f) => other.sent.push(f) };
  const seat = { ci: 'r1', rid: 'play0001', name: 'Ada', roomKey: 'dungeon:m1', nonce: '0011223344556677', sheet, sheetFrom: 'record', unpassed: { was: false, at: 0 }, send: (f) => sent.push(f), events: { onEvent: () => {} }, log: () => {} };
  wearWelcomed(seat, { clock: () => 0, room: { players: new Map([['a', seat], ['b', other]]) } });
  assert.equal(other.sent.length, 0, 'the room is told nothing of a seat whose id no pass proved');
  wearAct(seat, { q: 1, worn: [[axe.uid, S.RightHand]], keep: [] });
  assert.deepEqual([sent.filter((f) => f.t === 'worn').length, equipTableOf(sheet)[S.RightHand]], [0, sword], 'its set waits');
  seat.unpassed = null;
  wearPump(seat);
  assert.deepEqual(sent.at(-1), { t: 'worn', q: 1, ok: 1 });
  assert.equal(other.sent.at(-1)?.k[0][0], 'play0001', 'and once its pass opens the room is told');
});
