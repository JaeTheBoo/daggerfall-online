// Imprints were a count a character kept, and are gems now. The count is still a server field, saved always and read clean:
// only its turning into gems and the boot move it, and a save from before imprints were counted starts with one of each
// Legendary its codex found. Each imprint held turns into a bound gem in the pack, asked for by the page's watch.
import '../modsOff.js';
import { test, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import * as LR from '../../src/systems/loot/lootRarity.js';
import * as CX from '../../src/systems/loot/lootCodex.js';
import {
  CODEX_SAVE_VENDOR,
  IMPRINTS_TURNED_MOST,
  hasOldImprints,
  imprintChargesFromCodex,
  imprintChargesRead,
  turnOldImprints,
} from '../../src/systems/loot/lootImprint.js';
import { setImprintGemSwitch } from '../../src/net/imprintGemSwitch.js';
import { setPref } from '../../src/systems/uiPrefs.js';
import { snapshotPlayer, restorePlayer } from '../../src/systems/save/save.js';
import { SERVER_FIELDS, lawfulSet } from '../../src/net/realm/saveOwners.js';
import { actSetOf, BOOT_KIND } from '../../src/net/realm/actKinds.js';
import { applyServerFields } from '../../src/systems/serverFields.js';
import { createImprintTurn } from '../../src/scenes/imprintTurnHost.js';
import { itemFindings } from '../../src/systems/item/itemLaw.js';
import { freshImprints, legendary } from '../imprintPieces.mjs';

beforeEach(() => {
  freshImprints();
  CX._resetCodexForTests();
});
/** A codex as a save keeps it, with the Legendaries `ids` found. */
const codexOf = (ids) => ({
  [CODEX_SAVE_VENDOR]: { legendary: Object.fromEntries(ids.map((id) => [id, 3])), aetheric: {}, gilded: {} },
});
/** The powers and marks of the imprint gems among `items`. */
const gemsOf = (items) => items.filter((item) => item.imprint).map((item) => [item.imprint, item.bound]);

test('the count read clean: a fresh record, every id a Legendary record, every count a whole number above 0', () => {
  const kept = { nightwhisper: 2 };
  const read = imprintChargesRead(kept);
  assert.deepEqual(read, { nightwhisper: 2 });
  assert.notEqual(read, kept, 'a fresh record');
  const [x, y] = LR.allLegendaries()
    .map((r) => r.id)
    .filter((id) => id !== 'nightwhisper' && id !== 'wyrmbane');
  const bad = {
    nightwhisper: 2,
    wyrmbane: 0,
    [x]: -1,
    [y]: 1.5,
    'no-such-record': 3,
    'Bad Id': 1,
    [`a${'b'.repeat(70)}`]: 1,
  };
  assert.deepEqual(imprintChargesRead(bad), { nightwhisper: 2 });
  for (const v of [null, undefined, 'nightwhisper', 3, ['nightwhisper']]) assert.deepEqual(imprintChargesRead(v), {});
  assert.deepEqual(
    imprintChargesFromCodex(codexOf(['nightwhisper', 'wyrmbane'])[CODEX_SAVE_VENDOR]),
    { nightwhisper: 1, wyrmbane: 1 },
    'one of each found',
  );
  assert.deepEqual(imprintChargesFromCodex(codexOf(['nightwhisper', 'no-such-record'])[CODEX_SAVE_VENDOR]), {
    nightwhisper: 1,
  });
  assert.deepEqual(imprintChargesFromCodex(null), {});
  assert.deepEqual(imprintChargesFromCodex({ legendary: {} }), {}, 'a codex that found none');
});

test('the save: the count is written always and restored clean; a save without one counts its codex once', () => {
  const sheet = (charges) => ({
    isPlayer: true,
    level: 10,
    gender: 'male',
    activeEffects: [],
    health: 60,
    maxHealth: 60,
    items: [],
    wagonItems: [],
    spells: [],
    stats: {},
    skills: {},
    career: { primarySkills: [], majorSkills: [], luck: 50 },
    imprintCharges: charges,
  });
  const snapOf = (charges) =>
    JSON.parse(
      JSON.stringify(
        snapshotPlayer(sheet(charges), { classicMinutes: 100, modData: codexOf(['nightwhisper', 'wyrmbane']) }),
      ),
    );
  const restored = (snap) => {
    const loaded = { isPlayer: true };
    assert.ok(restorePlayer(loaded, snap, new Map()));
    return loaded.imprintCharges;
  };
  const snap = snapOf({ wyrmbane: 3 });
  assert.deepEqual(snap.imprintCharges, { wyrmbane: 3 });
  assert.deepEqual(restored(snap), { wyrmbane: 3 }, 'a save that carries a count: its codex is never counted again');
  const none = snapOf({});
  assert.deepEqual(none.imprintCharges, {}, 'none held is written too');
  assert.deepEqual(restored(none), {}, 'and stays none');
  assert.deepEqual(snapOf(undefined).imprintCharges, {}, 'a sheet with no count writes none');
  const old = snapOf({});
  delete old.imprintCharges;
  assert.deepEqual(restored(old), { nightwhisper: 1, wyrmbane: 1 }, 'a save from before: one of each its codex found');
  old.modData = {};
  assert.deepEqual(restored(old), {}, 'and no codex, none');
  const forged = snapOf({});
  forged.imprintCharges = { nightwhisper: -1, 'no-such-record': 4, wyrmbane: 2 };
  assert.deepEqual(restored(forged), { wyrmbane: 2 }, 'a forged count read clean');
});

test('the server holds the count: only its turning into gems and the boot set it, and only a lawful one', () => {
  assert.equal(SERVER_FIELDS.imprintCharges, 'act');
  const set = { imprintCharges: { nightwhisper: 2 } };
  for (const k of ['imprintTurn', BOOT_KIND]) assert.deepEqual(actSetOf(k, set), set, k);
  for (const k of ['hone', 'imprintMake', 'imprintSet']) assert.equal(actSetOf(k, set), null, `${k} never moves it`);
  assert.equal(lawfulSet(set), true);
  assert.equal(lawfulSet({ imprintCharges: {} }), true, 'none held');
  for (const bad of [{ nightwhisper: 0 }, { nightwhisper: 1.5 }, { 'Bad Id': 1 }, ['nightwhisper'], 'nightwhisper'])
    assert.equal(lawfulSet({ imprintCharges: bad }), false, JSON.stringify(bad));
  const many = Object.fromEntries(Array.from({ length: 257 }, (_, i) => [`r${i}`, 1]));
  assert.equal(lawfulSet({ imprintCharges: many }), false, 'a bounded record');
  delete many.r256;
  assert.equal(lawfulSet({ imprintCharges: many }), true);
});

test("the page lays the server's count, read clean; a home with no count yet tells none, and the page keeps its own", () => {
  const me = { imprintCharges: { nightwhisper: 2 } };
  assert.deepEqual(applyServerFields(me, { imprintCharges: null }), []);
  assert.deepEqual(me.imprintCharges, { nightwhisper: 2 }, 'the count its load made from the codex stays');
  assert.deepEqual(applyServerFields(me, { imprintCharges: { wyrmbane: 1, 'no-such-record': 3 } }), ['imprintCharges']);
  assert.deepEqual(me.imprintCharges, { wyrmbane: 1 });
});

test('each imprint held turns into a bound gem in the pack, and the count is gone', () => {
  const blade = legendary();
  const me = { items: [blade], imprintCharges: { wyrmbane: 1, nightwhisper: 2, 'no-such-record': 4 } };
  assert.equal(hasOldImprints(me), true);
  assert.deepEqual(turnOldImprints(me), { ok: true, count: 3 });
  const inOrder = LR.allLegendaries().flatMap(({ id }) => ({ wyrmbane: [id], nightwhisper: [id, id] })[id] ?? []);
  assert.deepEqual(
    gemsOf(me.items),
    inOrder.map((id) => [id, true]),
    "in the Legendaries' order, each bound",
  );
  assert.equal(me.items[0], blade);
  assert.ok(me.items.slice(1).every((gem) => itemFindings(gem).length === 0));
  assert.deepEqual([me.imprintCharges, hasOldImprints(me)], [{}, false]);
  assert.deepEqual(turnOldImprints(me), { ok: false, reason: 'none' });
});

test('more than one answer may name are turned in parts; a closed switch or tiers off turn none', () => {
  const me = { items: [], imprintCharges: { nightwhisper: IMPRINTS_TURNED_MOST + 5 } };
  setImprintGemSwitch(() => false);
  assert.deepEqual(turnOldImprints(me), { ok: false, reason: 'shut' });
  setImprintGemSwitch(null);
  setPref('lootRarity', false);
  assert.deepEqual(turnOldImprints(me), { ok: false, reason: 'off' });
  setPref('lootRarity', true);
  assert.deepEqual(turnOldImprints({ imprintCharges: { nightwhisper: 1 } }), { ok: false, reason: 'gone' });
  assert.deepEqual([me.items, me.imprintCharges], [[], { nightwhisper: IMPRINTS_TURNED_MOST + 5 }], 'nothing changed');
  assert.deepEqual(turnOldImprints(me), { ok: true, count: IMPRINTS_TURNED_MOST });
  assert.deepEqual(me.imprintCharges, { nightwhisper: 5 });
  assert.deepEqual(turnOldImprints(me), { ok: true, count: 5 });
  assert.equal(me.items.length, IMPRINTS_TURNED_MOST + 5);
});

/** The watch over a character with `charges`, its asks answered by `ask`. */
function stand(charges, ask = async (player) => /** @type {any} */ (turnOldImprints(player)).count) {
  const player = { items: [], imprintCharges: charges, characterId: 'mine' };
  const seen = { said: /** @type {string[]} */ ([]), asked: 0, changes: 0 };
  const watch = createImprintTurn({
    player,
    say: (text) => seen.said.push(text),
    changed: () => (seen.changes += 1),
    ask: (entity) => {
      seen.asked += 1;
      return ask(entity);
    },
  });
  return { player, seen, watch };
}

test('the watch asks until no imprint is left, and tells the player once', async () => {
  const many = stand({ nightwhisper: IMPRINTS_TURNED_MOST + 1 });
  await many.watch.look();
  assert.deepEqual([many.seen.asked, many.seen.changes, many.player.items.length], [2, 1, IMPRINTS_TURNED_MOST + 1]);
  assert.deepEqual(many.seen.said, [
    'Your 33 unused imprints are now Imprint Gems in your pack, bound to you. Set each one in a socket of a Rare piece.',
  ]);
  await many.watch.look();
  assert.deepEqual([many.seen.asked, many.seen.said.length], [2, 1], 'nothing is left to ask for');
  const alone = stand({ wyrmbane: 1 });
  await alone.watch.look();
  assert.match(alone.seen.said[0], /^Your unused imprint is now an Imprint Gem in your pack/);
});

test('refused, the watch waits a while before it asks again', async () => {
  const s = stand({ nightwhisper: 1 }, async () => 0);
  await s.watch.look();
  for (let look = 0; look < 11; look++) await s.watch.look();
  assert.deepEqual([s.seen.asked, s.seen.said.length, s.seen.changes], [1, 0, 0]);
  await s.watch.look();
  assert.equal(s.seen.asked, 2);
});

test('nothing is asked for with none held, a closed switch, an ask out, or for another character', async () => {
  const none = stand({});
  await none.watch.look();
  assert.equal(none.seen.asked, 0);
  setImprintGemSwitch(() => false);
  const shut = stand({ nightwhisper: 1 });
  await shut.watch.look();
  assert.equal(shut.seen.asked, 0);
  setImprintGemSwitch(null);
  let answer = (/** @type {number} */ _count) => {};
  const slow = stand({ nightwhisper: 2 }, () => new Promise((resolve) => (answer = resolve)));
  const first = slow.watch.look();
  await slow.watch.look();
  assert.equal(slow.seen.asked, 1, 'one ask at a time');
  slow.player.characterId = 'another';
  answer(1);
  await first;
  assert.deepEqual(
    [slow.seen.asked, slow.seen.said.length, slow.seen.changes],
    [1, 0, 0],
    'the character changed: no word',
  );
});
