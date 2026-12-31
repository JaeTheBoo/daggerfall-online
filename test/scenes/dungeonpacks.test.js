// A page's dungeon packs (scenes/dungeonPacks.js) and how they follow the room (scenes/hostLayout.js): the companions
// stand at the end of the layout, and a page whose player is of another level builds the ones the room has, or takes its
// own last ones down, so the foe at one place is the same on every machine.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { MOBILE_TYPES } from '../../src/characters/mobile/mobileTypes.js';
import { standDungeonPacks } from '../../src/scenes/dungeonPacks.js';
import { createHostLayout } from '../../src/scenes/hostLayout.js';
import { PAIR_PAY } from '../../src/systems/packGrowth.js';

const LOCATION = { regionIndex: 17, mapTableData: { mapId: 5000, dungeonType: 0 } };
const FLOOR = { raycastDown: () => 0, raycast: () => Infinity };
const OWN = 12;
const settle = async () => {
  for (let turn = 0; turn < 40; turn++)
    await new Promise((done) => {
      setTimeout(done, 0);
    });
};

/** The layout's own foes, far enough apart that no two are one pack. */
const layout = () =>
  Array.from({ length: OWN }, (_, i) => ({
    x: i * 50,
    y: 0,
    z: 0,
    mobileType: MOBILE_TYPES.Orc,
    gender: 'male',
    fixed: false,
    reaction: 'hostile',
  }));

/** The records a page of `packLevel` builds, and its packs. */
function packed(packLevel, location = LOCATION) {
  const enemies = layout();
  const packs = standDungeonPacks(enemies, { location, seed: 9, level: 12, packLevel, collider: FLOOR });
  return { enemies, packs };
}

/** A page's dungeon at `packLevel`, its foes built off its records, and what it said and took down. */
function page(packLevel, { builds = () => true, location } = {}) {
  const { enemies, packs } = packed(packLevel, location);
  const foeOf = (record) => ({
    src: record,
    mobileType: record.mobileType,
    dead: false,
    batch: {},
    entity: { health: 20 },
  });
  const said = [];
  const host = {
    foes: enemies.map(foeOf),
    layoutRun: enemies.length,
    authority: false,
    packs,
    buildFoeAt: async (record) => {
      if (!builds(record)) return null;
      const foe = foeOf(record);
      host.foes.push(foe);
      return foe;
    },
    applyFoeRecord: (foe, record) => {
      foe.entity.health = record.h;
    },
    canStandFoe: () => true,
    freeCorpse() {},
    dropCandidate() {},
    destroyBatch() {},
    dead: () => false,
    sayMismatch: () => said.push('mismatch'),
  };
  return {
    host,
    said,
    room: createHostLayout(host),
    kinds: () => host.foes.slice(0, host.layoutRun).map((foe) => foe.mobileType),
  };
}

test("a page stands its layout's foes first and the companions its level brings after them", () => {
  assert.deepEqual(
    [10, 15, 20, 30, 45].map((level) => packed(level).enemies.length),
    [12, 15, 18, 24, 24],
  );
  const { enemies, packs } = packed(20);
  assert.equal(packs.standing, 6);
  const companions = enemies.slice(OWN);
  assert.ok(
    enemies.slice(0, OWN).every((record) => !record.companion) && companions.every((record) => record.companion),
  );
  assert.equal(
    enemies.filter((record) => record.packPay === PAIR_PAY).length,
    12,
    'each pair pays its share, and the rest in full',
  );
  assert.deepEqual(
    packed(30)
      .enemies.slice(OWN, OWN + 6)
      .map((record) => record.pack),
    companions.map((record) => record.pack),
    'the first ones are the same at a higher level',
  );
  assert.equal(
    packed(30, { ...LOCATION, elite: true }).enemies.length,
    OWN,
    'an Elite Dungeon stands three at every marker already',
  );
});

test('a page of a low level builds the companions the room has, at the places the room numbers them', async () => {
  const low = page(10);
  low.room.followHostLayout(20);
  assert.equal(low.room.surplusPending.size, 0);
  low.room.surplusRecord(15, { i: 15, t: MOBILE_TYPES.Orc, f: [1, 0, 1], h: 4, d: 0 });
  assert.equal(low.room.surplusPending.size, 0, 'a companion on its way is no puppet of another layout');
  await settle();
  assert.equal(low.host.layoutRun, 20);
  assert.deepEqual(low.kinds(), page(30).kinds().slice(0, 20), 'the same foe at each place as a page of a high level');
  assert.equal(low.host.foes[low.host.foes[12].src.pack].src.packPay, PAIR_PAY, 'its lead shares its pay');
  assert.deepEqual(low.said, [], 'and the player is told of no other layout');
});

test("a page of a high level takes its last companions down to the room's count, and builds them again when it grows", async () => {
  const high = page(30);
  const kinds = high.kinds();
  const gone = high.host.foes[23];
  high.room.followHostLayout(OWN);
  assert.equal(high.host.layoutRun, OWN);
  assert.equal(high.host.foes.length, OWN);
  assert.ok(gone.dead && gone._gone, 'dead to all that still holds it');
  assert.ok(
    high.host.foes.every((foe) => foe.src.packPay === undefined),
    'each lead stands alone again, and pays in full',
  );
  high.room.followHostLayout(24);
  await settle();
  assert.deepEqual(high.kinds(), kinds);
});

test('a room that shrinks while its companions still build ends at its last count', async () => {
  const low = page(10);
  low.room.followHostLayout(24);
  low.room.followHostLayout(14);
  await settle();
  assert.equal(low.host.layoutRun, 14);
  assert.equal(low.host.foes.length, 14);
});

test('a count no number of companions makes is another layout: the player is told, and the foes past it are hidden', () => {
  const low = page(10);
  low.room.followHostLayout(9);
  assert.deepEqual(low.said, ['mismatch']);
  assert.deepEqual(
    low.host.foes.map((foe) => foe.dead),
    Array.from({ length: OWN }, (_, i) => i >= 9),
  );
  const longer = page(10);
  longer.room.followHostLayout(60);
  assert.equal(longer.host.layoutRun, OWN, 'a longer one stands its foes past mine as its puppets');
});

test("a page that cannot build a companion keeps what it has, and the room's own foe stands there as a puppet", async () => {
  const low = page(10, { builds: (record) => !record.companion });
  low.room.followHostLayout(20);
  await settle();
  assert.equal(low.host.layoutRun, OWN);
  low.room.followHostLayout(20);
  low.room.surplusRecord(15, { i: 15, t: MOBILE_TYPES.Orc, f: [1, 0, 1], h: 4, d: 0 });
  await settle();
  assert.equal(low.room.surplus.get(15)?.entity.health, 4);
});

test('a save from before its packs grew stands none, and one that names its count stands as it was', async () => {
  const old = page(30);
  old.room.followSave(undefined);
  assert.equal(old.host.layoutRun, OWN);
  const saved = page(10);
  saved.room.followSave(18);
  await settle();
  assert.equal(saved.host.layoutRun, 18);
});
