// A mixed potion drunk (src/net/mixLaw.js): the game server judges the bottle by its key against the record's sheet and
// lands the bottle's own record, never a record no mix could make or one whose key is not its own, and it remembers a
// bottle the next sheet shows gone; the page's readers (systems/potions.js itemPotionBundle) take the same bundle, so a
// fight's kind and a place's flight rule read a mixed potion as they read DFU's.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { characterSave } from '../../tools/lib/playStage.mjs';
import { recordStats } from '../../game-server/src/character.js';
import { SeatMagic, mixedBundlesOf } from '../../game-server/src/seatMagic.js';
import { RoomVitals } from '../../game-server/src/seatVitals.js';
import { ROUND_MS } from '../../game-server/src/spells.js';
import { magicFiles } from '../../game-server/src/magicFiles.js';
import { mixGoodOf, mixKeyOf, mixBundle, mixMostOf, mixPictureOf } from '../../src/net/mixLaw.js';
import { validItemField } from '../../src/systems/item/itemFields.js';
import { mixedPotionOf } from '../../src/systems/alchemyItems.js';
import { itemPotionBundle, bottleBundle, potionBundle } from '../../src/systems/potions.js';
import { pvpPotionKind, potionKindsOf } from '../../src/combat/pvpPotions.js';
import { CLASSIC_RECIPE_KEYS } from '../../src/systems/loot/loot.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;

/** A mixed bottle of `record`, as the judge mints a made word's good. */
const bottle = (record, count = 1) => ({ ...mixedPotionOf(mixGoodOf(record, count, 40)), stackCount: count });
const STRENGTH = { e: [['fortifyStrength', 6, 9]], n: 'Ox Draught' };

/** A level-10 fighter's record seated in a room, with the room's magic beside it. */
async function seated() {
  const { spellsByIndex } = await magicFiles({ arena2: ARENA2 });
  const read = await recordStats(await characterSave(ARENA2, { name: 'Ann', kind: 'fighter', level: 10 }), {
    arena2: ARENA2,
  });
  const room = { log: () => {}, key: 'dungeon:test', nowMs: 0, foes: [], rest: new Map(), bodies: [] };
  room.vitals = new RoomVitals(room, { mode: 'enforce' });
  const magic = new SeatMagic({
    rolls: () => 0,
    std: () => spellsByIndex,
    openedOf: () => 0,
    vitals: room.vitals,
    roundMs: ROUND_MS,
  });
  room.spells = { magic };
  const seat = {
    account: 'acct',
    ci: 'r1',
    name: 'Ann',
    rid: 'relay0001',
    sheet: read.sheet,
    sheetFrom: 'record',
    level: 10,
    events: { carry: {} },
    sent: [],
    send: () => {},
    shadow: { anchored: true, motor: { pos: [0, 0, 0] } },
  };
  room.vitals.join(seat, { vt: true, signed: 10 }, 0);
  return { magic, seat, sheet: read.sheet };
}
const holding = (sheet, ...items) => ({ ...sheet, items: [...(sheet.items ?? []), ...items] });
const strengthOn = (magic, seat) =>
  magic
    .of(seat, 0)
    .target.activeEffects.find((a) => a.kind === 'fortifyAttribute' && a.stat === 'strength' && !a.ended);

test(
  "THE JUDGE: a mixed bottle the record holds lands its own record's magnitude; a forged record or a key not its own is no bottle (mutants: the record unchecked; the key unchecked)",
  { skip },
  async () => {
    const { magic, seat, sheet } = await seated();
    const good = bottle(STRENGTH);
    seat.sheet = holding(sheet, good);
    assert.equal(magic.drank(seat, good.potionRecipeKey, 0), true, 'the bottle is judged');
    assert.equal(strengthOn(magic, seat)?.magnitude, 6);

    const most = mixMostOf('fortifyStrength');
    const forged = { ...good, mix: { e: [['fortifyStrength', most.magnitude + 1, 9]] } };
    forged.potionRecipeKey = mixKeyOf(forged.mix);
    const borrowed = { ...bottle({ e: [['fortifyStrength', 9, 9]] }), potionRecipeKey: good.potionRecipeKey + 1 };
    const other = await seated();
    other.seat.sheet = holding(other.sheet, forged, borrowed);
    assert.deepEqual([...mixedBundlesOf(other.seat.sheet).keys()], [], 'neither bottle counts');
    assert.equal(other.magic.drank(other.seat, forged.potionRecipeKey, 0), false);
    assert.equal(other.magic.drank(other.seat, borrowed.potionRecipeKey, 0), false);
    assert.equal(strengthOn(other.magic, other.seat), undefined);
  },
);

test(
  'THE LAST BOTTLE: a mixed bottle the next sheet shows gone is still judged by the record the judge saw (mutant: the record forgotten)',
  { skip },
  async () => {
    const { magic, seat, sheet } = await seated();
    const one = bottle(STRENGTH);
    seat.sheet = holding(sheet, one);
    magic.of(seat, 0);
    seat.sheet = holding(sheet);
    magic.of(seat, 1000);
    assert.equal(magic.drank(seat, one.potionRecipeKey, 1000), true, 'the bottle left the pack: drunk');
    assert.equal(strengthOn(magic, seat)?.magnitude, 6);
  },
);

test("THE PAGE'S READERS: a mixed potion's bundle is its record's, a DFU potion's its recipe's; a fight reads its first effect's kind; the bottle's picture, worth and item field (mutants: the record unread; the picture; the field)", () => {
  const heal = bottle({
    e: [
      ['restoreHealth', 81, 0],
      ['fortifyStrength', 6, 9],
    ],
  });
  assert.deepEqual(itemPotionBundle(heal), mixBundle(heal.mix));
  assert.deepEqual(bottleBundle(heal.potionRecipeKey, heal.mix), mixBundle(heal.mix));
  assert.equal(potionBundle(heal.potionRecipeKey), null, 'no recipe of DFU answers a mixed key');
  const dfu = { group: 'UselessItems1', templateIndex: 83, potionRecipeKey: CLASSIC_RECIPE_KEYS[0] };
  assert.deepEqual(itemPotionBundle(dfu), potionBundle(CLASSIC_RECIPE_KEYS[0]));
  assert.equal(pvpPotionKind(heal), 'health');
  assert.deepEqual(potionKindsOf(heal, true), ['health', 'other']);
  assert.equal(pvpPotionKind(bottle({ e: [['restoreMagicka', 50, 0]] })), 'magicka');
  assert.deepEqual(
    [heal.worldTextureRecord, heal.value],
    [mixPictureOf(heal.mix), 40],
    "the bottle's picture and worth",
  );
  assert.deepEqual(validItemField('mix', heal.mix), heal.mix, 'an item carries its record');
  assert.equal(
    validItemField('mix', { e: [['fortifyStrength', 999, 9]] }),
    undefined,
    'one no mix could make it drops',
  );
});
