// @ts-check
// The open world's packs (src/scenes/wildPacks.js): how many of a group stand at each level and party size, each foe's
// place in its pack, what it pays, the marks a pack rolls with no grant, and the grants its stands ask for.
import '../modsOff.js';
import test, { afterEach } from 'node:test';
import assert from 'node:assert/strict';
import {
  createWildPacks,
  grownPoolCap,
  joinPack,
  ownPackMarks,
  packGrew,
  savedPackPay,
  wearPackPay,
  wildPackLevel,
} from '../../src/scenes/wildPacks.js';
import { createGrantHost, grantSpecies } from '../../src/scenes/grantHost.js';
import { GRANT_CHAMPION_TRAITS, grantMarks } from '../../src/net/grantLaw.js';
import { SOLITARY_TYPES } from '../../src/characters/mobile/mobileFactions.js';
import { ENCOUNTER_PUPPETS_MAX, MAX_ACTIVE_ENCOUNTER_FOES } from '../../src/scenes/exteriorFoes.js';
import { setHarderEnemiesBook } from '../../src/net/harderEnemiesSwitch.js';
import { TIER_GROUND, setTierHere } from '../../src/systems/wild/wildZone.js';
import { onlinePage } from '../onlinePage.mjs';

afterEach(() => {
  setTierHere(0);
  setHarderEnemiesBook(null);
});

const ORC = 7,
  WOLF = 5;
/** The packs of a host whose party and level the test sets. */
const packsAt = (level, { players = 1, cap = 64, roll = 0 } = {}) =>
  createWildPacks({ players: () => players, level: () => level, cap: () => cap, rolls: () => roll });
/** Every member of a group as it stands, joined to its pack in order. */
function stood(packs, group) {
  const { members, spacing } = packs.standing(group);
  for (const { place } of members) joinPack(place);
  return { members, spacing, pack: members[0]?.place?.pack };
}

test('a group keeps its size to level 10, is half as large again at 20 and twice as large from 30, the party’s extra foes added after', () => {
  const camp = () => [ORC, ORC, WOLF, ORC];
  for (const [level, size] of [
    [1, 4],
    [10, 4],
    [20, 6],
    [30, 8],
    [60, 8],
  ]) {
    assert.equal(packsAt(level).sizeOf(camp()), size, `level ${level}`);
    const { members } = stood(packsAt(level), { mobileTypes: camp(), spacing: 6 });
    assert.deepEqual(
      members.map((member) => member.mobileType),
      [...camp(), ...camp()].slice(0, size),
      'its own kinds, in order',
    );
    assert.equal(members.filter((member) => member.place?.added).length, size - 4);
  }
  const party = stood(packsAt(30, { players: 5 }), { mobileTypes: camp(), spacing: 6 });
  assert.equal(party.members.length, 10, 'two for the party, then the group’s own four again');
  assert.deepEqual([party.pack?.own, party.pack?.size], [6, 10], 'the party’s extra foes are the pack’s own');
  assert.equal(
    stood(packsAt(30, { players: 5, cap: 9 }), { mobileTypes: camp(), spacing: 6 }).members.length,
    9,
    'never past the pool',
  );
});

test('a group is asked for its size before it stands, and stands as many: one roll a group', () => {
  let roll = 0;
  const packs = createWildPacks({ players: () => 1, level: () => 15, cap: () => 64, rolls: () => (roll += 0.3) % 1 });
  for (let i = 0; i < 12; i++) {
    const mobileTypes = [ORC, ORC, ORC];
    const size = packs.sizeOf(mobileTypes);
    assert.equal(packs.sizeOf(mobileTypes), size);
    assert.equal(packs.standing({ mobileTypes, spacing: 6 }).members.length, size, `group ${i}`);
  }
});

test('a grown group stands wider, and a bounty’s pack is its posting’s own count', () => {
  const mobileTypes = [ORC, ORC, ORC, ORC];
  assert.equal(stood(packsAt(10), { mobileTypes, spacing: 6 }).spacing, 6);
  assert.equal(stood(packsAt(30), { mobileTypes, spacing: 6 }).spacing, 6 * Math.SQRT2, 'the same ground for each foe');
  const bounty = packsAt(30, { players: 5 }).standing({ mobileTypes, spacing: 6, fixed: true });
  assert.deepEqual([bounty.members.length, bounty.spacing, bounty.members[0].place], [4, 6, null]);
});

test('a wanderer brings its own kind with it, what a party adds does not grow, and a solitary kind stays alone', () => {
  const [solitary] = SOLITARY_TYPES;
  const count = (level, type, asked, extra) => packsAt(level).wanderers(type, asked, extra).length;
  assert.deepEqual(
    [count(10, ORC, 1, 0), count(30, ORC, 1, 0), count(30, ORC, 3, 0), count(30, ORC, 3, 2)],
    [1, 2, 6, 4],
  );
  assert.deepEqual([count(30, solitary, 1, 0), count(30, solitary, 1, 2)], [1, 1]);
  const places = packsAt(30).wanderers(ORC, 3, 2);
  for (const place of places) joinPack(place);
  assert.deepEqual([places[0].pack.own, places[0].pack.size, places[3].added], [3, 4, true]);
});

test('each foe of a grown pack pays the pack’s share, by its grant where one says it, and a save keeps it', () => {
  const pays = (level) =>
    stood(packsAt(level), { mobileTypes: [ORC, ORC, ORC, ORC], spacing: 6 }).members.map(({ place }) => {
      const entity = /** @type {{ packPay?: number }} */ ({});
      wearPackPay(entity, null, place);
      return entity.packPay;
    });
  assert.deepEqual(pays(10), Array(4).fill(undefined), 'an ungrown pack pays in full');
  assert.deepEqual(pays(20), Array(6).fill(5 / 6));
  assert.deepEqual(pays(30), Array(8).fill(0.75));
  const granted = /** @type {{ packPay?: number }} */ ({});
  wearPackPay(granted, { n: 6, b: 4 }, null);
  assert.equal(granted.packPay, 5 / 6);
  assert.deepEqual(savedPackPay(granted), { packPay: 5 / 6 });
  assert.deepEqual([savedPackPay({}), savedPackPay({ packPay: 1 })], [{}, {}]);
  wearPackPay(granted, { n: 6 }, null);
  assert.equal(granted.packPay, 5 / 6, 'a grant of no grown pack leaves the share it has');
});

test('with no grant a grown pack rolls its marks once by the grant’s own rule: one of its first a champion where none is marked, the added ones never', () => {
  let next = 0;
  const rolls = () => next;
  for (const seed of [1, 7, 99, 4096, 123456]) {
    next = seed / 2 ** 32;
    const { members, pack } = stood(packsAt(30), { mobileTypes: [ORC, ORC, ORC, ORC], spacing: 6 });
    const marks = members.map(({ place }) => ownPackMarks(place, rolls));
    next = 0.5; // a later roll changes nothing: the pack rolled its own
    assert.deepEqual(
      members.map(({ place }) => ownPackMarks(place, rolls)),
      marks,
    );
    const law = [0, 7].map((renown) => grantMarks(seed, 8, renown, 4).c);
    const champions = marks.map((mark) => mark?.champion ?? -1);
    assert.ok(
      law.some((traits) => JSON.stringify(traits) === JSON.stringify(champions)),
      `seed ${seed}: ${champions}`,
    );
    assert.ok(
      marks.slice(4).every((mark) => mark && !mark.elite && mark.champion === null),
      'an added foe is an ordinary one',
    );
    assert.ok(champions.every((trait) => trait < GRANT_CHAMPION_TRAITS) && packGrew(pack));
  }
  const small = stood(packsAt(10), { mobileTypes: [ORC, ORC, ORC, ORC], spacing: 6 });
  assert.equal(ownPackMarks(small.members[0].place, rolls), null, 'a pack that did not grow: each foe rolls its own');
  assert.equal(ownPackMarks(null, rolls), null);
});

test('no pack grows on Cyrodiil’s tiers or the open sea, nor offline or while the realm’s switch is off; the pool’s bound grows with the packs and a peer still reads it all', () => {
  const player = { level: 40 };
  const levelOnline = () => onlinePage(() => wildPackLevel(player));
  assert.deepEqual([levelOnline(), wildPackLevel(player)], [40, 0]);
  setTierHere(2, TIER_GROUND.cyrodiil);
  assert.equal(levelOnline(), 0);
  setTierHere(1, TIER_GROUND.sea);
  assert.equal(levelOnline(), 0);
  setTierHere(0);
  setHarderEnemiesBook({ harderEnemiesOpen: () => false });
  assert.equal(packsAt(levelOnline()).sizeOf([ORC, ORC]), 2, 'today’s size');
  assert.deepEqual(
    [0, 10, 20, 30, 60].map((level) => grownPoolCap(MAX_ACTIVE_ENCOUNTER_FOES, level)),
    [8, 8, 12, 16, 16],
  );
  assert.ok(grownPoolCap(MAX_ACTIVE_ENCOUNTER_FOES, 60) <= ENCOUNTER_PUPPETS_MAX);
});

/** A grants' host over a session that keeps its asks and refuses them all. */
function askingHost(packGrantOk) {
  const asks = [];
  const session = {
    id: 'peer-0001',
    room: 'world:3,12',
    status: 'open',
    grantMode: 'measure',
    packGrantOk,
    sendGrant(ask) {
      asks.push(ask);
      return true;
    },
  };
  const host = createGrantHost({
    session: () => session,
    climateAt: () => 231,
    now: () => 0,
    fetchKey: async () => null,
    wait: 50,
  });
  return { asks, host };
}

test('each grown pack asks for a grant of its own, its own foes first; an older relay is asked for the same foes as a pack that did not grow', async () => {
  const group = { mobileTypes: [ORC, ORC, ORC, ORC, ORC], spacing: 6 };
  const askAll = (host) => {
    for (const { members } of [stood(packsAt(30), group), stood(packsAt(30), group)])
      for (const { place } of members) void host.memberFor('camp', place);
    void host.memberFor('camp', null);
    void host.memberFor('enc', packsAt(10).wanderers(ORC, 1, 0)[0]);
  };
  const current = askingHost(true),
    older = askingHost(false);
  askAll(current.host);
  askAll(older.host);
  await new Promise((resolve) => setTimeout(resolve, 5));
  assert.deepEqual(
    current.asks.map(({ kind, n, b }) => [kind, n, b]),
    [
      ['camp', 10, 5],
      ['camp', 10, 5],
      ['camp', 1, undefined],
      ['enc', 1, undefined],
    ],
  );
  assert.deepEqual(
    older.asks.map(({ kind, n, b }) => [kind, n, b]),
    [
      ['camp', 8, undefined],
      ['camp', 8, undefined],
      ['camp', 5, undefined],
      ['enc', 1, undefined],
    ],
  );
});

test('an encounter whose species the relay’s seed rolls grows by its own kinds; a solitary kind’s place rolls again', () => {
  for (let seed = 1; seed <= 400; seed++) {
    const grant = { s: seed, m: 600, l: 34, b: 2 };
    const [first, second, third, fourth] = [0, 1, 2, 3].map((member) => grantSpecies(grant, member, 231, false));
    assert.deepEqual(
      [first, second],
      [0, 1].map((member) => grantSpecies({ s: seed, m: 600, l: 34 }, member, 231, false)),
      'its own as they were',
    );
    for (const [own, added] of [
      [first, third],
      [second, fourth],
    ])
      if (!SOLITARY_TYPES.has(own)) assert.equal(added, own, `seed ${seed}`);
  }
});
