// A companion's spell on a foe of the game server's: a layout foe, a rest's encounter or a held one. The page's frame
// names the spell (`sp`) and no number. The server lands it from its own stand-in of the companion, a crew hand's or a
// sworn revenant's, and judges its reach by the spell's own range: a touch, a bolt, an area about the caster, or an
// area at range. No companion casts quicker than it swings, and one blast is one cast however many foes it met.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { MONSTER_SPELL_LISTS } from '../../src/systems/enemySpells.js';
import { MELEE_DISTANCE } from '../../src/characters/enemy/enemyMotor.js';
import { EXPLOSION_RADIUS } from '../../src/systems/spellcast.js';
import { ALLY_REACH_SLACK_M, ALLY_SWING_BANK, ALLY_UP_M } from '../../game-server/src/allyBlows.js';
import { HELD_SHAFT_M } from '../../game-server/src/heldBlows.js';
import { REACHED_WIDTH_M } from '../../game-server/src/spells.js';
import { seatFrame } from '../../game-server/src/seats.js';
import { room, seatWith, swornRecord } from './companionRoom.mjs';
import { fx, room as cemeteryRoom, skip } from './spellRoom.mjs';

/** A Mage: a crew hand's kind, and one a sworn revenant can be. At the seat's level it casts a spell of each range. */
const MAGE = 128;
const SHOCK = 8;
const FREE_ACTION = 10;
const FIREBALL = 14;
const TOXIC_CLOUD = 29;
const LIGHTNING = 31;
/** A Frost Daedra's bolt, which no Mage of the seat's level casts. */
const ICE_BOLT = 16;
/** Dice so high that no foe saves against a spell, so each cast that lands is heard. */
const NO_SAVE = () => 0.99;
/** Longer than any companion takes to fill its bank of swings again, in milliseconds. */
const RESTED_MS = 5000;

/** Those spells by index, each a plain harm of its own range, so a landing shows as a blow. */
const BOOK = new Map(
  [
    [FREE_ACTION, 0],
    [SHOCK, 1],
    [LIGHTNING, 2],
    [ICE_BOLT, 2],
    [TOXIC_CLOUD, 3],
    [FIREBALL, 4],
  ].map(([index, rangeType]) => [
    index,
    { index, name: `Spell ${index}`, element: 4, rangeType, effects: [fx(4, 0, { durationBase: 0 })] },
  ]),
);

/** A room as `layout` says, and in it a seat with a Mage ashore and a sworn Mage, who stand at the middle of the floor. */
async function castingRoom(layout) {
  const seat = await seatWith(
    [swornRecord('hexer', { mobileType: MAGE, rank: 3 })],
    [{ boat: 1, name: 'Bo', mobile: MAGE }],
  );
  const { foes, rooms, landed } = room({ book: BOOK, rolls: NO_SAVE, ...layout });
  /** One frame of the Mage's spell, as the socket carries it. Answers what the room's landing heard of it. */
  const cast = async (spell, over = {}) => {
    const before = landed.length;
    await seatFrame(rooms, seat, JSON.stringify({ t: 'ally', i: 0, n: 1, m: MAGE, f: [0, 0, 0], sp: spell, ...over }));
    assert.deepEqual(seat.closed, [], 'a frame the server reads');
    return landed.slice(before);
  };
  const why = () => Object.fromEntries(foes.allies.seats.get(seat)?.why ?? []);
  return { seat, foes, landed, cast, why };
}

for (const [where, layout, name] of [
  ['a layout foe', (at) => ({ feet: [at] }), { i: 0 }],
  ['a rest encounter', (at) => ({ feet: [], encounters: [at] }), { i: 1, xs: 1 }],
])
  test(`ally spells: on ${where}, each spell a companion casts lands at its own range and is refused past it`, async () => {
    const touch = MELEE_DISTANCE + ALLY_REACH_SLACK_M;
    const sphere = EXPLOSION_RADIUS + ALLY_REACH_SLACK_M;
    for (const [spell, reach] of [
      [SHOCK, touch],
      [LIGHTNING, HELD_SHAFT_M],
      [TOXIC_CLOUD, sphere],
      [FIREBALL, HELD_SHAFT_M],
    ]) {
      const near = await castingRoom(layout([reach - 0.1, 0, 0]));
      const blows = await near.cast(spell, name);
      assert.deepEqual(
        blows.map(({ seat, how, dmg }) => [seat === near.seat, how.kind, dmg > 0]),
        [[true, 'spell', true]],
        `spell ${spell} lands from ${reach} m, as the seat's spell: ${JSON.stringify(near.why())}`,
      );
      const far = await castingRoom(layout([reach + 0.1, 0, 0]));
      assert.deepEqual(
        [await far.cast(spell, name), far.why()],
        [[], { 'out of its spell’s reach': 1 }],
        `spell ${spell} past it`,
      );
    }
    const above = await castingRoom(layout([1, ALLY_UP_M + 0.1, 0]));
    assert.deepEqual(await above.cast(SHOCK, name), [], 'a touch reaches no foe a floor above');
  });

test('ally spells: a wall between the two stops a spell of any range', async () => {
  for (const spell of [SHOCK, LIGHTNING, TOXIC_CLOUD, FIREBALL]) {
    const walled = await castingRoom({ feet: [[2, 0, 0]], sees: () => false });
    assert.deepEqual([await walled.cast(spell), walled.why()], [[], { 'out of its spell’s reach': 1 }], `${spell}`);
  }
});

test('ally spells: a blast reaches a foe out of its caster’s sight beside one in it, and none further off', async () => {
  // a wall along x = 10 hides what stands past it from the caster, and nothing beside it from a foe at its end
  const behind = (point) => point[0] > 10 && point[2] > 0;
  const sees = (from, to) => behind(from) === behind(to) || (from[0] > 8 && to[0] > 8);
  const corner = await castingRoom({ feet: [[9, 0, 0], [11, 0, 2], [30, 0, 2]], sees });
  assert.equal((await corner.cast(FIREBALL, { i: 1 })).length, 1, 'round the corner from the foe it was cast at');
  assert.deepEqual(await corner.cast(FIREBALL, { i: 2 }), [], 'far past the blast');
  assert.deepEqual(await corner.cast(LIGHTNING, { i: 1 }), [], 'a bolt has no blast to reach round it with');
  corner.foes.foes[0].dead = true;
  corner.foes.nowMs += RESTED_MS;
  assert.deepEqual(await corner.cast(FIREBALL, { i: 1 }), [], 'and with no foe in sight to cast at, none');
});

test('ally spells: a companion casts no spell its kind does not, nor one of its own on itself at a foe, and no number of the page’s is read', async () => {
  const { cast, why, landed } = await castingRoom({});
  await cast(ICE_BOLT);
  await cast(FREE_ACTION);
  assert.deepEqual([landed, why()], [[], { 'a spell its kind does not cast': 2 }]);
  const [plain] = await (await castingRoom({})).cast(LIGHTNING);
  const [forged] = await (await castingRoom({})).cast(LIGHTNING, { dmg: 9999, lv: 99, spell: { effects: [] } });
  assert.ok(plain.dmg > 0);
  assert.equal(forged.dmg, plain.dmg);
});

test('ally spells: touches, bolts and swings share one bank, whichever foe each meets', async () => {
  const { foes, cast, why } = await castingRoom({ feet: [[1, 0, 0], [0, 0, 1], [0, 0, 2]] });
  await cast(LIGHTNING, { i: 0 });
  const rounds = [[LIGHTNING, LIGHTNING, LIGHTNING], [SHOCK, SHOCK, SHOCK], [SHOCK, LIGHTNING, SHOCK]];
  for (const [round, spells] of rounds.entries()) {
    foes.nowMs += RESTED_MS;
    const landed = [];
    for (const [i, spell] of spells.entries()) landed.push((await cast(spell, { i })).length);
    assert.deepEqual(landed, [1, 1, 0], `${spells}: a foe apiece, and no more casts than the bank’s ${ALLY_SWING_BANK}`);
    assert.deepEqual(why(), { 'quicker than its cast': round + 1 });
  }
  await cast(LIGHTNING, { sp: undefined });
  assert.deepEqual(why(), { 'quicker than its cast': rounds.length, 'quicker than its swing': 1 }, 'nor a swing past them');
});

test('ally spells: a blast is one cast on each foe it met, and strikes none twice', async () => {
  const crowd = [[3, 0, 0], [4, 0, 0], [5, 0, 0], [6, 0, 0], [6 + REACHED_WIDTH_M, 0, 0]];
  for (const spell of [FIREBALL, TOXIC_CLOUD]) {
    const feet = spell === FIREBALL ? crowd : crowd.slice(0, 4).map(([x]) => [x / 2, 0, 0]);
    const { foes, cast, landed, why } = await castingRoom({ feet });
    await cast(spell, { i: 3 });
    foes.nowMs += RESTED_MS;
    landed.length = 0;
    for (let blast = 0; blast < ALLY_SWING_BANK; blast++) for (const i of [0, 1, 2, 3]) await cast(spell, { i });
    assert.deepEqual(landed.map(({ foe }) => foe.i), [0, 1, 2, 3, 0, 1, 2, 3], `spell ${spell}: two blasts, each on all four`);
    assert.deepEqual(await cast(spell, { i: 0 }), [], 'a third is quicker than it casts');
    assert.deepEqual(why(), { 'quicker than its cast': 1 });
    if (spell !== FIREBALL) continue;
    foes.nowMs += RESTED_MS;
    await cast(spell, { i: 0 });
    await cast(spell, { i: 4 });
    assert.deepEqual(await cast(spell, { i: 4 }), [], 'a foe past a blast’s width was another cast, which spent the bank');
  }
});

test('ally spells: a sworn revenant casts from the stand-in its record names, on a layout foe and an encounter', async () => {
  const { seat, foes, cast } = await castingRoom({ feet: [[2, 0, 0]], encounters: [[0, 0, 2]] });
  assert.equal((await cast(LIGHTNING, { n: 7, rv: 'hexer' })).length, 1);
  assert.equal((await cast(SHOCK, { n: 7, rv: 'hexer', i: 1, xs: 1 })).length, 1);
  const [revenant] = foes.allies.seats.get(seat).companions.values();
  assert.deepEqual([revenant.revenant, revenant.entity.revenant.rank], ['hexer', 3]);
  assert.match(foes.allies.summary(seat), /2 companion blows landed, 0 refused/);
});

test('ally spells: with the game’s own spells, every spell at a foe that a monster’s kind casts lands on it from a step away', { skip, timeout: 120_000 }, async () => {
  const kinds = Object.keys(MONSTER_SPELL_LISTS).map(Number);
  const { foes, used: [foe] } = await cemeteryRoom([[0, 0, 0]]);
  let companion = 0;
  let cast = 0;
  for (const species of kinds) {
    const seat = { rid: 'seat0001', name: 'Ann', level: 5, companions: [species], shadow: { anchored: true, motor: { pos: [1.2, 0, 0] } } };
    companion++;
    for (const index of MONSTER_SPELL_LISTS[species]) {
      const spell = foes.spells.book.get(index);
      foe.entity.health = foe.entity.maxHealth;
      const landed = await foes.allies.blow(seat, { i: foe.i, n: companion, m: species, f: [1.2, 0, 0], sp: index }, (foes.nowMs += RESTED_MS));
      assert.equal(landed === null, spell.rangeType === 0, `species ${species} spell ${index} (${spell.name}), range type ${spell.rangeType}`);
      if (spell.rangeType !== 0) cast++;
    }
  }
  assert.ok(cast > kinds.length, `${cast} spells of ${kinds.length} kinds`);
});
