// A sworn revenant's blow on a foe the game server holds. The server rolls it from a stand-in wearing the revenant's
// own strength: its rank, its Blade's stars, a Devoted one's loyalty and the kit its player gave it, all read from the
// seat's saved record. The page's frame names which revenant swings and carries none of its numbers. A crew hand of the
// same kind is rolled as a plain foe of its species.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { REVENANT_VENDOR } from '../../src/net/realm/realmGoldLaw.js';
import { weaponOfMaterial } from '../../src/combat/enemyEquipment.js';
import { WEAPONS, WEAPON_MATERIALS } from '../../src/characters/weapons.js';
import { RVN_XP_MOST } from '../../src/systems/revenant/revenantStars.js';
import { DEVOTED } from '../../src/systems/revenant/revenantFeud.js';
import { SWORN_DAMAGE_PER_RANK } from '../../src/systems/revenant/swornStrength.js';
import { GS_REV_ID_MAX, readGsAllyBlow } from '../../src/net/gsWire.js';
import { seatFrame } from '../../game-server/src/seats.js';
import { gsAllyOf } from '../../src/scenes/gsFoesHost.js';
import { ALLY_SWING_BANK } from '../../game-server/src/allyBlows.js';
import { recordSworn, takeCompanions } from '../../game-server/src/swornRecords.js';
import { WARRIOR, room, seatWith, swornRecord } from './companionRoom.mjs';

/** A Knight: another kind either can be. */
const KNIGHT = 145;
/** A Rat: a kind with no bow. */
const RAT = 0;
/** The stars of the Blade's fury, from the Oath out: +40% blows together. */
const FURY = ['oath', 'b_bl1', 'b_bl2', 'b_relent', 'b_bl3', 'b_rage'];
/** Swings enough for every one of a stand-in's rolls to be tried. */
const SWINGS = 60;

/** What a companion's swings land for in a fresh room, each roll the same from one call to the next. */
async function blowsOf(seat, companion, swings = SWINGS) {
  const { foes, rooms, landed } = room();
  for (let swing = 0; swing < swings; swing++) {
    foes.nowMs += 1000;
    await seatFrame(rooms, seat, JSON.stringify({ t: 'ally', i: 0, n: 1, m: WARRIOR, f: [0, 0, 0], ...companion }));
  }
  assert.deepEqual(seat.closed, [], 'every frame is one the server reads');
  return landed;
}
const total = (landed) => landed.reduce((sum, { dmg }) => sum + dmg, 0);

/** Each landed blow at `scale` times its size, as the roll's own tail scales a foe's blow (formulas.js foeDamageScaled). */
const scaled = (landed, scale) => landed.map(({ dmg }) => (dmg > 0 ? Math.max(1, Math.round(dmg * scale)) : dmg));
const sizes = (landed) => landed.map(({ dmg }) => dmg);
const claymore = () => weaponOfMaterial(WEAPONS.Claymore, WEAPON_MATERIALS.Daedric);

test('sworn blows: of two sworn ones of one species, the one with a rank, stars, devotion and a given weapon hits harder', async () => {
  const seat = await seatWith([
    swornRecord('plain'),
    swornRecord('strong', { rank: 5 }, { loyalty: 100, xp: RVN_XP_MOST, stars: FURY, gear: { weapon: claymore() } }),
  ]);
  const plain = await blowsOf(seat, { rv: 'plain' });
  const strong = await blowsOf(seat, { rv: 'strong' });
  assert.equal(plain.length, SWINGS, 'each swing lands');
  assert.ok(total(plain) > 0, 'and some hurt');
  assert.ok(
    total(strong) > total(plain) * 1.5,
    `the strong one hits harder (${total(strong)} against ${total(plain)})`,
  );
  assert.deepEqual(
    [strong[0].how.weapon.templateIndex, strong[0].how.weapon.material],
    [WEAPONS.Claymore, WEAPON_MATERIALS.Daedric],
    'with the weapon its player gave it',
  );
});

test('sworn blows: the rank, the stars and the devotion each scale the same roll as they do on the page, and a crew hand of the kind takes none of them', async () => {
  const points = { xp: RVN_XP_MOST };
  const seat = await seatWith(
    [
      swornRecord('first'),
      swornRecord('fifth', { rank: 5 }),
      swornRecord('starred', {}, { ...points, stars: FURY }),
      swornRecord('devoted', {}, { loyalty: DEVOTED.AT }),
      swornRecord('fond', {}, { loyalty: DEVOTED.AT - 1 }),
    ],
    [{ boat: 1, name: 'Bo', mobile: WARRIOR }],
  );
  const hand = await blowsOf(seat, {});
  assert.ok(total(hand) > 0, 'the hand hurts');
  assert.deepEqual(
    sizes(await blowsOf(await seatWith([], [{ boat: 1, name: 'Bo', mobile: WARRIOR }]), {})),
    sizes(hand),
    'the hand swings as it does beside no revenant',
  );
  const firstRank = 1 + SWORN_DAMAGE_PER_RANK;
  assert.deepEqual(sizes(await blowsOf(seat, { rv: 'first' })), scaled(hand, firstRank), 'rank I');
  assert.deepEqual(sizes(await blowsOf(seat, { rv: 'fifth' })), scaled(hand, 1 + 5 * SWORN_DAMAGE_PER_RANK), 'rank V');
  assert.deepEqual(sizes(await blowsOf(seat, { rv: 'starred' })), scaled(hand, firstRank * 1.4), "the Blade's fury");
  assert.deepEqual(
    sizes(await blowsOf(seat, { rv: 'devoted' })),
    scaled(hand, firstRank * DEVOTED.BLOWS),
    'a Devoted one',
  );
  assert.deepEqual(sizes(await blowsOf(seat, { rv: 'fond' })), scaled(hand, firstRank), 'a point short of Devoted');
});

test("sworn blows: no number on the page's frame moves the roll, and a revenant the record does not hold is a plain one of its species", async () => {
  const seat = await seatWith([swornRecord('plain')], [{ boat: 1, name: 'Bo', mobile: WARRIOR }]);
  const hand = sizes(await blowsOf(seat, {}));
  const plain = sizes(await blowsOf(seat, { rv: 'plain' }));
  const forged = { rank: 5, rk: 5, loyalty: 100, stars: FURY, damageScale: 9, dmg: 9999, gear: { weapon: claymore() } };
  assert.deepEqual(sizes(await blowsOf(seat, { rv: 'plain', ...forged })), plain);
  assert.deepEqual(sizes(await blowsOf(seat, { rv: 'stranger', ...forged })), hand);
});

test("sworn blows: a hand of another species that names a revenant's record takes none of its strength", async () => {
  const strong = swornRecord('strong', { rank: 5 }, { gear: { weapon: claymore() } });
  const seat = await seatWith([strong], [{ boat: 1, name: 'Bo', mobile: KNIGHT }]);
  const hand = sizes(await blowsOf(seat, { m: KNIGHT }));
  assert.ok(
    hand.some((dmg) => dmg > 0),
    'the hand hurts',
  );
  assert.deepEqual(sizes(await blowsOf(seat, { m: KNIGHT, rv: 'strong' })), hand);
});

test("sworn blows: a dungeon's arrow from across the room lands as a shaft, where a swing from there is out of reach and a kind with no bow shoots none", async () => {
  const seat = await seatWith([swornRecord('archer'), swornRecord('rat', { mobileType: RAT })]);
  const { foes, rooms, landed } = room();
  const why = () => Object.fromEntries(foes.allies.seats.get(seat).why);
  /** The dungeon's own word of a blow by the companion that stands twelve metres from the foe, sent as its page sends it. */
  const strike = (kind, mobileType, name, number) => {
    const companion = { mobileType, revenantCompanion: name, ai: { feet: [-11, 0, 0] } };
    foes.nowMs += 5000;
    return seatFrame(rooms, seat, JSON.stringify(gsAllyOf({ i: 0, dmg: 6, kind, al: 1, ac: number }, companion)));
  };
  await strike('arrow', WARRIOR, 'archer', 1);
  assert.deepEqual(
    landed.map(({ how }) => how.kind),
    ['arrow'],
  );
  await strike('melee', WARRIOR, 'archer', 1);
  assert.deepEqual([landed.length, why()], [1, { 'out of reach': 1 }]);
  await strike('arrow', RAT, 'rat', 2);
  assert.deepEqual([landed.length, why()], [1, { 'out of reach': 1, 'a shaft from a kind with no bow': 1 }]);
});

test("sworn blows: one revenant swings under one number, with one swing bank, and a number is one companion's", async () => {
  const seat = await seatWith([swornRecord('one'), swornRecord('two')]);
  const { foes, rooms, landed } = room();
  const swing = (n, rv) => seatFrame(rooms, seat, JSON.stringify({ t: 'ally', i: 0, n, m: WARRIOR, f: [0, 0, 0], rv }));
  const why = () => Object.fromEntries(foes.allies.seats.get(seat).why);
  for (let k = 0; k < ALLY_SWING_BANK; k++) await swing(1, 'one');
  assert.equal(landed.length, ALLY_SWING_BANK);
  await swing(2, 'one');
  assert.deepEqual(
    [landed.length, why()],
    [ALLY_SWING_BANK, { 'quicker than its swing': 1 }],
    'a new number brings no new swings',
  );
  foes.nowMs += 5000;
  await swing(2, 'one');
  assert.equal(landed.length, ALLY_SWING_BANK + 1, 'stood again by its page, it fights on under the new number');
  assert.deepEqual([...foes.allies.seats.get(seat).companions.keys()], [2], 'and holds one place');
  await swing(2, 'two');
  assert.deepEqual(why(), { 'quicker than its swing': 1, 'a number another companion holds': 1 });
  await swing(3, 'two');
  assert.equal(landed.length, ALLY_SWING_BANK + 2, 'the other one under its own');
});

test('sworn blows: a record read again stands the revenant again with what it says now, on the same swing bank', async () => {
  const seat = await seatWith([swornRecord('riser')]);
  const { foes, rooms, landed } = room();
  const swing = () =>
    seatFrame(rooms, seat, JSON.stringify({ t: 'ally', i: 0, n: 1, m: WARRIOR, f: [0, 0, 0], rv: 'riser' }));
  await swing();
  const companion = foes.allies.seats.get(seat).companions.get(1);
  const first = companion.entity;
  await swing();
  assert.equal(companion.entity, first, 'one stand-in for one record');
  const risen = await seatWith([swornRecord('riser', { rank: 4 }, { gear: { weapon: claymore() } })]);
  takeCompanions(seat, risen);
  await swing();
  assert.equal(landed.length, ALLY_SWING_BANK, 'its bank is not filled again');
  foes.nowMs += 5000;
  await swing();
  assert.equal(landed.length, ALLY_SWING_BANK + 1);
  assert.deepEqual([companion.entity.revenant.rank, companion.entity.weapon.templateIndex], [4, WEAPONS.Claymore]);
  assert.equal(foes.allies.seats.get(seat).companions.get(1), companion);
});

test("sworn blows: the stand-in's blows wear its own copy of the given weapon, never the record's", async () => {
  const seat = await seatWith([swornRecord('keen', {}, { gear: { weapon: claymore() } })]);
  const { weapon } = seat.sworn[0].companion.gear;
  const whole = weapon.currentCondition;
  const landed = await blowsOf(seat, { rv: 'keen' });
  assert.ok(landed.at(-1).how.weapon.currentCondition < whole, "the stand-in's wore");
  assert.equal(weapon.currentCondition, whole);
});

test("sworn blows: a record's sworn revenants are read by the page's own law - each bound held, the fallen, the gone and the unsworn left out, any odd shape none", () => {
  const list = [
    swornRecord(
      'over',
      { rank: 99 },
      { loyalty: 4000, xp: 0, stars: FURY, gear: { weapon: claymore(), crown: claymore() } },
    ),
    swornRecord('fallen', { defeated: true }),
    swornRecord('gone', { gone: true }),
    swornRecord('foe', { sworn: false }),
  ];
  const [over, ...rest] = recordSworn({ modData: { [REVENANT_VENDOR]: { list } } });
  assert.deepEqual(rest, []);
  assert.deepEqual([over.id, over.mobileType, over.rank, over.companion.loyalty], ['over', WARRIOR, 5, 100]);
  assert.deepEqual(over.companion.stars, FURY.slice(0, 5), "no more stars than rank V's four points");
  assert.deepEqual(Object.keys(over.companion.gear), ['weapon'], 'the known slots alone');
  for (const odd of [
    null,
    {},
    { modData: { [REVENANT_VENDOR]: { list: 'all' } } },
    { modData: { [REVENANT_VENDOR]: { list: 7 } } },
    { modData: { [REVENANT_VENDOR]: { list: { 0: swornRecord('keyed') } } } },
    {
      modData: {
        [REVENANT_VENDOR]: { list: [null, 7, {}, swornRecord('', {}), { ...swornRecord('bare'), given: 3 }] },
      },
    },
  ])
    assert.deepEqual(recordSworn(odd), []);
  const [bare] = recordSworn({
    modData: { [REVENANT_VENDOR]: { list: [{ ...swornRecord('bare'), companion: 'none' }] } },
  });
  assert.deepEqual([bare.companion.stars, bare.companion.gear], [['oath'], {}]);
});

test("sworn wire: the frame names a revenant by its record's id alone, and a malformed id makes a malformed frame", () => {
  const frame = { t: 'ally', i: 4, n: 7, m: WARRIOR, f: [1.5, -2, 3.25] };
  assert.equal('rv' in readGsAllyBlow(frame), false, 'a crew hand names none');
  assert.equal(readGsAllyBlow({ ...frame, rv: 'a'.repeat(GS_REV_ID_MAX) }).rv.length, GS_REV_ID_MAX);
  assert.deepEqual(readGsAllyBlow({ ...frame, rv: 'riser', sh: 1, rank: 5 }), {
    i: 4,
    n: 7,
    m: WARRIOR,
    f: [1.5, -2, 3.25],
    sh: true,
    rv: 'riser',
  });
  for (const rv of ['', 'a'.repeat(GS_REV_ID_MAX + 1), 'a\nb', 7, { id: 'riser', rk: 5 }])
    assert.equal(readGsAllyBlow({ ...frame, rv }), null, JSON.stringify(rv));
});
