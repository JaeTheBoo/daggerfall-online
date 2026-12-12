// The game server answers every blow a seat sends with a verdict (game-server/src/foes.js hit): what reached the
// foe's health, whether the blow was refused, whether the blade's dose was spent, and the swing's own number. The
// seat's page plays its hit or its miss from that, so no hit shows that the server did not land.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { readGsHit, readGsBlow, GS_STRIKE_SPELLS_MAX, GS_HIT_DMG_MAX } from '../../src/net/gsWire.js';
import { registerFormulaOverride } from '../../src/combat/formulas.js';
import { stockSheet } from '../../game-server/src/character.js';
import { loadGameFiles, dungeonLevel } from '../../game-server/src/levels.js';
import { RoomFoes, SWING_BANK, SWING_FLOOR_S, weaponOf } from '../../game-server/src/foes.js';
import { colliderOfPlace } from '../../game-server/src/places.js';
import { Room } from '../../game-server/src/rooms.js';
import { seatFrame } from '../../game-server/src/seats.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { equipItem, EQUIP_SLOTS } from '../../src/systems/equip.js';
import { WEAPONS } from '../../src/characters/weapons.js';
import { POISON_START_VALUE } from '../../src/systems/poisons.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const files = skip ? null : loadGameFiles(ARENA2);
const CEMETERY = 'dungeon:m131233';

function seeded(seed = 7) {
  let s = seed >>> 0;
  return () => {
    s = (Math.imul(s, 1664525) + 1013904223) >>> 0;
    return s / 2 ** 32;
  };
}
/** A seat at `pos` that keeps the frames it is sent. */
function seatAt(pos, rid = 'seat0001') {
  const sent = [];
  return { rid, account: rid, name: rid, sheet: null, sent, send: (frame) => sent.push(JSON.parse(JSON.stringify(frame))), shadow: { anchored: true, motor: { pos: [...pos] } } };
}
/** A floor 40 m square at y 0 and a wall across x = 3. */
function walled() {
  const floor = [-20, 0, -20, 20, 0, -20, 20, 0, 20, -20, 0, -20, 20, 0, 20, -20, 0, 20];
  const wall = [3, 0, -20, 3, 4, -20, 3, 4, 20, 3, 0, -20, 3, 4, 20, 3, 0, 20];
  const back = [3, 0, -20, 3, 4, 20, 3, 4, -20, 3, 0, -20, 3, 0, 20, 3, 4, 20];
  return colliderOfPlace({ v: 1, room: CEMETERY, buckets: [{ key: 'floor', tris: floor }, { key: 'wall', tris: [...wall, ...back] }] });
}
/** The cemetery's foes at level 5, its first foe alone at `at` in the walled room. */
async function roomWith(at = [1.5, 0, 0], rolls = seeded()) {
  const foes = new RoomFoes({ level: dungeonLevel(files, CEMETERY), rolls });
  await foes.stand(5);
  foes.level = { ...foes.level, collider: walled() };
  const f = foes.foes[0];
  f.ai.feet.splice(0, 3, ...at);
  f.trailN = 0;
  return { foes, f };
}
const blows = (seat) => seat.sent.filter((m) => m.t === 'blow');

test('blow verdict: every hit is answered to its seat alone - the damage that landed, a miss as nought, a refusal said, and the swing\'s number', { skip }, async (t) => {
  const { foes, f } = await roomWith();
  let roll = 4;
  registerFormulaOverride('calculateAttackDamage', () => roll);
  t.after(() => registerFormulaOverride('calculateAttackDamage', null));
  const near = seatAt([0, 0, 0]);
  const far = seatAt([0, 0, 12], 'seat0002');
  const health = f.entity.health;
  assert.equal(foes.hit(near, readGsHit({ t: 'hit', i: 0, kind: 'melee', q: 7 }), 1000), 4);
  assert.deepEqual(blows(near), [{ t: 'blow', i: 0, d: 4, q: 7 }], 'a hit: what reached its health, by the swing\'s number');
  assert.equal(f.entity.health, health - 4);
  roll = 0;
  foes.hit(near, readGsHit({ t: 'hit', i: 0, kind: 'melee', q: 8 }), 1000);
  assert.deepEqual(blows(near).at(-1), { t: 'blow', i: 0, d: 0, q: 8 }, 'a miss: nought, and not refused');
  for (let k = 2; k < SWING_BANK; k++) foes.hit(near, readGsHit({ t: 'hit', i: 0, kind: 'melee' }), 1000);
  roll = 9;
  assert.equal(foes.hit(near, readGsHit({ t: 'hit', i: 0, kind: 'melee', q: 9 }), 1000), null);
  assert.deepEqual(blows(near).at(-1), { t: 'blow', i: 0, d: 0, no: 1, q: 9 }, 'a swing quicker than any: refused, and said so');
  foes.hit(far, readGsHit({ t: 'hit', i: 0, kind: 'melee', q: 1 }), 1000);
  assert.deepEqual(blows(far), [{ t: 'blow', i: 0, d: 0, no: 1, q: 1 }], 'out of reach: refused');
  assert.equal(blows(near).length, SWING_BANK + 1, 'another seat\'s verdict is its own');
  foes.hit(near, readGsHit({ t: 'hit', i: 0, kind: 'melee' }), 1000 + SWING_FLOOR_S * 1000 + 1);
  assert.deepEqual(blows(near).at(-1), { t: 'blow', i: 0, d: 9 }, 'a blow with no number is answered with none');
  foes.hit(near, readGsHit({ t: 'hit', i: 0, kind: 'arrow', dmg: 5, q: 3 }), 9000);
  assert.deepEqual(blows(near).at(-1), { t: 'blow', i: 0, d: 0, no: 1, q: 3 }, 'a kind the server takes no number of');
  for (const m of [...blows(near), ...blows(far)]) assert.ok(readGsBlow(m), `the page reads ${JSON.stringify(m)}`);
  // a seat with nothing to send by (a test's bare seat) is judged as before
  assert.equal(foes.hit({ rid: 'seat0009', sheet: null, shadow: { anchored: true, motor: { pos: [0, 0, 12] } } }, { i: 0, kind: 'melee', dmg: 0 }, 1000), null);
});

test('blow verdict: the verdict comes ahead of the struck foe\'s record, both as the seat\'s frame is read', { skip }, async (t) => {
  const { foes, f } = await roomWith();
  registerFormulaOverride('calculateAttackDamage', () => 3);
  t.after(() => registerFormulaOverride('calculateAttackDamage', null));
  const seat = Object.assign(seatAt([0, 0, 0]), { roomKey: CEMETERY });
  const room = new Room(CEMETERY, null);
  room.foes = foes;
  room.players = new Map([[seat.account, seat]]);
  room.stepFoes(1000);
  seat.sent.length = 0;
  const before = f.entity.health;
  seatFrame({ get: () => room }, seat, JSON.stringify({ t: 'hit', i: 0, kind: 'melee', q: 12 }));
  assert.deepEqual(seat.sent.map((m) => m.t), ['blow', 'foes'], 'the verdict, then the health it left');
  assert.deepEqual([seat.sent[0].d, seat.sent[0].q, seat.sent[1].data.f[0].h], [3, 12, before - 3]);
});

test('blow verdict: a hit says the critical strike and the backstab its roll told, so the page shows them; a miss says neither', { skip }, async (t) => {
  const { foes, f } = await roomWith();
  f.entity.health = f.entity.maxHealth = 10_000;
  let rolled = { d: 4, critical: true, backstab: false };
  registerFormulaOverride('calculateAttackDamage', (_attacker, _target, { notes }) => {
    Object.assign(notes, { critical: rolled.critical, backstab: rolled.backstab });
    return rolled.d;
  });
  t.after(() => registerFormulaOverride('calculateAttackDamage', null));
  const seat = seatAt([0, 0, 0]);
  let at = 1000;
  const swingWith = (q) => {
    foes.hit(seat, readGsHit({ t: 'hit', i: 0, kind: 'melee', q }), at);
    at += SWING_FLOOR_S * 1000 + 1;
    return blows(seat).at(-1);
  };
  assert.deepEqual(swingWith(1), { t: 'blow', i: 0, d: 4, q: 1, cr: 1 }, 'a critical strike');
  rolled = { d: 12, critical: false, backstab: true };
  assert.deepEqual(swingWith(2), { t: 'blow', i: 0, d: 12, q: 2, bs: 1 }, 'a backstab');
  rolled = { d: 12, critical: true, backstab: true };
  assert.deepEqual(swingWith(3), { t: 'blow', i: 0, d: 12, q: 3, cr: 1, bs: 1 }, 'both');
  rolled = { d: 5, critical: false, backstab: false };
  assert.deepEqual(swingWith(4), { t: 'blow', i: 0, d: 5, q: 4 }, 'a plain hit says neither');
  rolled = { d: 0, critical: true, backstab: false };
  assert.deepEqual(swingWith(5), { t: 'blow', i: 0, d: 0, q: 5 }, 'a miss says neither: its number shows none');
  assert.deepEqual(readGsBlow(blows(seat)[2]), { i: 0, d: 12, no: false, pz: false, q: 3, sh: null, sp: null, cr: true, bs: true }, 'as the page reads it');
});

test('blow verdict: a poisoned blade\'s dose is the server\'s to spend - once, on a blow that took health, from its own record of the weapon - and the foe it took on runs its rounds', { skip }, async (t) => {
  const took = [];
  for (const seed of [3, 11, 29, 41, 57, 71]) {
    const { foes, f } = await roomWith([1.5, 0, 0], seeded(seed));
    const seat = seatAt([0, 0, 0]);
    seat.sheet = stockSheet();
    const blade = createWeapon(WEAPONS.Dagger, 0, () => 0.5);
    blade.poisonType = POISON_START_VALUE;
    equipItem(seat.sheet, blade, EQUIP_SLOTS.RightHand);
    f.entity.health = f.entity.maxHealth = 10_000;
    // a living foe past its first level: neither immune to poison nor too slight for it
    Object.assign(f.entity, { level: 5, career: { ...f.entity.career, immunityFlags: 0, resistanceFlags: 0 } });
    let at = 1000;
    for (let k = 0; k < 200 && !blows(seat).some((m) => m.pz); k++, at += SWING_FLOOR_S * 1000 + 1) foes.hit(seat, readGsHit({ t: 'hit', i: 0, kind: 'melee', q: 1 + (k % 9) }), at);
    const dosed = blows(seat).filter((m) => m.pz);
    if (!dosed.length) continue;   // dice that never land a blow spend no dose
    assert.ok(dosed[0].d > 0, 'spent on a blow that took health');
    assert.equal(weaponOf(seat.sheet).poisonType, -1, 'gone from the server\'s blade');
    for (let k = 0; k < 20; k++, at += SWING_FLOOR_S * 1000 + 1) foes.hit(seat, readGsHit({ t: 'hit', i: 0, kind: 'melee' }), at);
    assert.equal(blows(seat).filter((m) => m.pz).length, 1, 'and spent once');
    const poisoned = (f.entity.activeEffects ?? []).some((e) => e.kind === 'poison');
    assert.equal(foes.spells.held.has(f), poisoned, 'a foe the dose took on is held for its rounds, and one that threw it off is not');
    took.push(poisoned);
  }
  assert.ok(took.length > 0, 'a blow landed under one of the dice (guard)');
  assert.ok(took.some(Boolean), 'and under one the foe did not throw the dose off (guard)');
  t.diagnostic(`doses spent: ${took.length}, took on the foe: ${took.filter(Boolean).length}`);
});

test('blow wire: a hit may carry its swing\'s number, and a verdict is a foe, a damage and its small words', () => {
  assert.deepEqual(readGsHit({ t: 'hit', i: 3, q: 65535 }), { i: 3, kind: 'melee', dmg: 0, q: 65535 });
  assert.deepEqual(readGsHit({ t: 'hit', i: 3 }), { i: 3, kind: 'melee', dmg: 0 });
  for (const q of [0, -1, 65536, 1.5, '1', true]) assert.equal(readGsHit({ t: 'hit', i: 3, q }), null, JSON.stringify(q));
  assert.deepEqual(readGsBlow({ t: 'blow', i: 2, d: 5.5, q: 9 }), { i: 2, d: 5.5, no: false, pz: false, q: 9, sh: null, sp: null });
  assert.deepEqual(readGsBlow({ t: 'blow', i: 2, xs: 1, d: 0, no: 1, pz: 1 }), { i: 2, d: 0, no: true, pz: true, q: null, sh: null, sp: null, xs: true });
  assert.deepEqual(readGsBlow({ t: 'blow', i: 2, d: 7, sp: 0 }), { i: 2, d: 7, no: false, pz: false, q: null, sh: null, sp: 0 }, 'a spell\'s landing names its cast');
  assert.equal(readGsBlow({ t: 'blow', i: 2, d: 7, sp: -1 }), null);
  assert.deepEqual(readGsBlow({ t: 'blow', i: 2, d: 9, q: 4, cr: 1, bs: 1 }), { i: 2, d: 9, no: false, pz: false, q: 4, sh: null, sp: null, cr: true, bs: true }, 'a roll\'s critical strike and backstab');
  assert.deepEqual(readGsBlow({ t: 'blow', i: 2, d: 9, cr: 2, bs: true }), { i: 2, d: 9, no: false, pz: false, q: null, sh: null, sp: null }, 'a word that is not 1 says nothing');
  for (const bad of [null, {}, { i: -1, d: 1 }, { i: 0 }, { i: 0, d: -1 }, { i: 0, d: Infinity }, { i: 0, d: '3' }, { i: 0, d: 1, q: 0 }, { i: 0, d: 1, q: 70000 }, { i: 0, xs: 2, d: 1 }]) {
    assert.equal(readGsBlow(bad), null, JSON.stringify(bad));
  }
});

test('blow wire: a verdict may carry what each of its weapon\'s strike spells took, and a malformed list is no verdict', () => {
  assert.deepEqual(readGsBlow({ t: 'blow', i: 2, d: 4, q: 7, ss: [1, 12.5] }), { i: 2, d: 4, no: false, pz: false, q: 7, sh: null, sp: null, ss: [1, 12.5] }, 'each spell\'s damage, in order');
  assert.deepEqual(readGsBlow({ t: 'blow', i: 2, d: 0, sh: 5, ss: [3] }), { i: 2, d: 0, no: false, pz: false, q: null, sh: 5, sp: null, ss: [3] }, 'on a shaft\'s verdict too');
  const frame = { t: 'blow', i: 2, d: 4, ss: [2] };
  const read = readGsBlow(frame);
  assert.notEqual(read?.ss, frame.ss, 'a copy of the frame\'s list, not the list itself');
  const longest = Array.from({ length: GS_STRIKE_SPELLS_MAX }, () => 1);
  assert.deepEqual(readGsBlow({ t: 'blow', i: 2, d: 4, ss: longest })?.ss, longest, 'as many as the bound');
  for (const ss of [[], [0], [-1], [Infinity], ['3'], [GS_HIT_DMG_MAX + 1], [...longest, 1], 3, '3', { 0: 1 }]) {
    assert.equal(readGsBlow({ t: 'blow', i: 2, d: 4, ss }), null, JSON.stringify(ss));
  }
});
