// Unknown Gems opened and special gems traded in from the page: the bench's host (src/scenes/refineBenchHost.js) and the
// professions' book against the account service itself, over the realm's record.
import '../chargenDom.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';

import { sessionStorageOf, T0 } from '../accountDb.mjs';
import { carryHandsOn } from '../carryHandsOn.mjs';
import { cleanBlows } from '../chipPlay.mjs';
import { keepGemRows, specialGem, unknownGem } from '../gemRecords.mjs';
import { drawing, standJeweler } from '../jewelStand.mjs';
import { lessonsAsked } from '../lessons.mjs';
import { layRecord, realmAt, recordOf } from '../realmSeat.mjs';
import { accountProf, SESSION_KEY } from '../../src/net/accountClient.js';
import { createProfBook } from '../../src/net/profBook.js';
import { xpForRank } from '../../src/net/professionLaw.js';
import { REFINE_ESSENCE_KEY, REFINE_GOODS, specialGemOf, specialGemsOfType } from '../../src/net/specialGemLaw.js';
import { unknownGemTypeOf } from '../../src/net/unknownGemLaw.js';
import { createRefineBench } from '../../src/scenes/refineBenchHost.js';
import { mintSpecialGem } from '../../src/systems/gems.js';
import { setLocked } from '../../src/systems/item/itemLock.js';
import { heldOf, mintCarried } from '../../src/systems/materialsBag.js';

const [{ key: GOLD_KEY }] = REFINE_GOODS;

const memory = () => {
  const kept = new Map();
  return { getItem: (key) => kept.get(key) ?? null, setItem: (key, value) => kept.set(key, String(value)) };
};

/** A jeweler at the bench with the goods of two openings and `gems` in the pack and in the record. The goods are in the
 *  Stores, but for `carriedGold` of the Gold, which is in the pack. `state.lose` says of each answer of the two works, in
 *  order, whether it is lost on its way. No save goes while the session holds the record. */
async function stand({ rank = 25, gems = [unknownGem('weapon')], carriedGold = 0 } = {}) {
  const s = await standJeweler({ now: () => T0 });
  const mac = await s.seated('Mac');
  s.setXp(mac, xpForRank(rank));
  for (const { key, n } of REFINE_GOODS) s.give(mac, key, 'own', 2 * n - (key === GOLD_KEY ? carriedGold : 0));
  keepGemRows(s.raw, gems);
  const player = { characterId: mac.character, stats: { strength: 100 }, items: gems.map(({ item }) => item) };
  layRecord(s.env, mac.character, { ...recordOf(s.env, mac.character), items: [...player.items] });
  if (carriedGold) mintCarried(player, GOLD_KEY, carriedGold);
  const state = {
    atBench: true,
    isRecordHeld: false,
    canSave: true,
    lose: /** @type {boolean[]} */ ([]),
    asks: /** @type {any[]} */ ([]),
    packs: /** @type {number[]} */ ([]),
    changes: 0,
    held: new Set(),
    answered: (/** @type {number} */ _asks) => {},
  };
  const fetch = async (/** @type {string} */ url, /** @type {any} */ init) => {
    const answer = await s.fetch(url, init);
    if (!/\/v1\/prof\/(refine|gem-swap)$/.test(String(url))) return answer;
    state.asks.push(JSON.parse(init.body));
    state.packs.push(player.items.length);
    state.answered(state.asks.length);
    if (!state.lose.shift()) return answer;
    throw new TypeError('the answer was lost');
  };
  const door = accountProf({ fetch, storage: sessionStorageOf(SESSION_KEY, mac) });
  const book = createProfBook({
    door,
    storage: memory(),
    character: () => mac.character,
    sleep: () => Promise.resolve(),
    carry: carryHandsOn(player, async () => state.canSave && !state.isRecordHeld),
  });
  assert.equal((await book.refresh()).ok, true);
  const session = {
    transact: async (/** @type {any} */ act) => {
      state.isRecordHeld = true;
      try {
        return await act(realmAt(s.env, mac.character));
      } finally {
        state.isRecordHeld = false;
      }
    },
  };
  const bench = createRefineBench({
    book,
    player,
    session,
    atBench: () => state.atBench,
    checkpoint: () => {},
    changed: () => (state.changes += 1),
    isKept: (provenance) => state.held.has(provenance),
  });
  return {
    s,
    mac,
    book,
    bench,
    player,
    state,
    essence: () => s.stores(mac, REFINE_ESSENCE_KEY).reduce((sum, [, qty]) => sum + qty, 0),
    inRecord: () => recordOf(s.env, mac.character).items.length,
  };
}

test('an Unknown Gem opened from the page: the special gem is in the pack at once, and a clean opening brings the Essence back', async () => {
  const c = await stand();
  const answer = await drawing([0, 0, 77], () => c.bench.open('weapon'));
  assert.equal(answer.ok, true, answer.text);
  assert.match(answer.text, /\+100 Jewelcrafting experience/);
  const { stone, made } = /** @type {any} */ (answer);
  const [first] = specialGemsOfType('weapon');
  assert.deepEqual([stone.gemId, stone.seed, stone.rank, stone.type], [first.id, 77, 25, 'weapon']);
  assert.deepEqual(
    c.player.items.map((item) => specialGemOf(item)?.id),
    [first.id],
  );
  assert.deepEqual([made.items[0], made.xp], [c.player.items[0], 100]);
  assert.deepEqual([c.inRecord(), c.essence(), c.state.changes], [0, 50, 1]);

  const wrong = await c.bench.claim(stone.rid, [[60, 51, 0]]);
  assert.deepEqual([wrong.ok, c.essence()], [false, 50]);
  const clean = await c.bench.claim(stone.rid, cleanBlows(stone.gemId, stone.seed, stone.rank));
  assert.equal(clean.ok, true, clean.text);
  assert.match(clean.text, /50 Arcane Essence came back/);
  assert.equal(c.essence(), 100);
  assert.equal(c.book.state.stores.get(REFINE_ESSENCE_KEY).own, 100, 'the page knows at once');
});

test('Gold still in the pack goes into the Stores before the record is held, and the opening uses it', async () => {
  const c = await stand({ carriedGold: 3 });
  const answer = await drawing([0, 0, 77], () => c.bench.open('weapon'));
  assert.equal(answer.ok, true, answer.text);
  assert.equal(heldOf(c.player, GOLD_KEY), 2, 'the Stores had one, and no more than they lacked went in');
  assert.equal(c.book.storesWorkable(GOLD_KEY), 0);
  assert.equal(c.player.items.filter((item) => specialGemOf(item)).length, 1);
  assert.equal(c.bench.unknownHeld('weapon'), 0);
});

test('Gold that no save can hold stays in the pack with the gem, and the service is not asked', async () => {
  const c = await stand({ carriedGold: 4 });
  c.state.canSave = false;
  const answer = await c.bench.open('weapon');
  assert.equal(answer.ok, false);
  assert.match(answer.text, /could not be saved just now/);
  assert.deepEqual([heldOf(c.player, GOLD_KEY), c.bench.unknownHeld('weapon'), c.state.asks.length], [4, 1, 0]);
});

test('a gem or a character gone while the Gold goes in is not opened', async () => {
  for (const [words, change] of /** @type {[RegExp, (c: any) => void][]} */ ([
    [/not all in your pack any more\. 2 of the materials went into your Stores/, (c) => c.state.held.add(c.player.items[0].provenance)],
    [/Your character changed/, (c) => (c.player.items = [])],
  ])) {
    const c = await stand({ carriedGold: 4 });
    const opening = c.bench.open('weapon');
    change(c);
    const answer = await opening;
    assert.equal(answer.ok, false);
    assert.match(answer.text, words);
    assert.equal(c.state.asks.length, 0);
  }
});

test('three special gems for one Unknown Gem of the type picked, and the three are gone', async () => {
  const gems = specialGemsOfType('armour').slice(0, 4).map(specialGem);
  const c = await stand({ gems });
  const answer = await c.bench.trade(c.bench.specialGems().slice(0, 3), 'accessory');
  assert.equal(answer.ok, true, answer.text);
  assert.match(answer.text, /Three gems became one/);
  assert.deepEqual(
    c.player.items.map((item) => unknownGemTypeOf(item)),
    [null, 'accessory'],
  );
  assert.deepEqual(c.state.packs, [1], 'the three are out of the pack while the service answers');
  assert.equal(c.inRecord(), 1);
  assert.equal(c.bench.unknownHeld('accessory'), 1);
});

test('a gem from the bench asks for its own tutorial page', async () => {
  const c = await stand({ gems: [unknownGem('weapon'), ...specialGemsOfType('armour').slice(0, 3).map(specialGem)] });
  assert.deepEqual(await lessonsAsked(() => drawing([0, 0, 77], () => c.bench.open('weapon'))), ['special-gems']);
  const three = c.bench.specialGems().filter((gem) => specialGemOf(gem)?.type === 'armour');
  assert.deepEqual(await lessonsAsked(() => c.bench.trade(three, 'accessory')), ['unknown-gems']);
});

test('an answer lost on its way is asked for again, and the gem comes once', async () => {
  const c = await stand();
  c.state.lose = [true];
  const answer = await drawing([0, 0, 77], () => c.bench.open('weapon'));
  assert.equal(answer.ok, true, answer.text);
  assert.equal(new Set(c.state.asks.map(({ rid }) => rid)).size, 1);
  assert.deepEqual([c.player.items.length, c.essence()], [1, 50]);
  assert.equal(await c.bench.settle(), false, 'an answered opening is not kept');
});

test('an opening whose answers are all lost is kept, and its gem comes when the bench is next opened', async () => {
  const c = await stand();
  c.state.lose = [true, false, true]; // the second says the record moved on, and the third what the opening came to
  const answer = await drawing([0, 0, 77], () => c.bench.open('weapon'));
  assert.equal(answer.ok, false);
  assert.match(answer.text, /its answer was lost on the way/);
  assert.deepEqual([c.player.items.length, c.inRecord()], [0, 0]);
  assert.equal(await c.bench.settle(), true);
  assert.equal(specialGemOf(c.player.items[0])?.type, 'weapon');
  assert.equal(await c.bench.settle(), false);
  assert.equal(c.player.items.length, 1);
});

test('a kept opening is given once and only to its own character: not to a pack that has its gem, nor to one played since', async () => {
  for (const [name, change] of /** @type {[string, (player: any, gem: any) => void][]} */ ([
    ['its gem is in the pack', (player, gem) => player.items.push(gem)],
    ['another character is played', (player) => (player.items = [])],
  ])) {
    const c = await stand();
    c.state.lose = [true, false, true];
    await drawing([0, 0, 77], () => c.bench.open('weapon'));
    const [made] = c.s.raw.prepare("SELECT id, gem FROM gem_records WHERE kind = 'special'").all();
    const given = c.bench.settle();
    change(c.player, mintSpecialGem(made.gem, made.id));
    const before = [...c.player.items];
    await given;
    assert.deepEqual(c.player.items, before, name);
  }
});

test('an opening settled while it waits to ask again gives one gem', async () => {
  const c = await stand();
  let settling = null;
  c.state.lose = [true];
  c.state.answered = (asks) => {
    if (asks === 1) settling = Promise.resolve().then(() => c.bench.settle());
  };
  const answer = await drawing([0, 0, 77], () => c.bench.open('weapon'));
  await settling;
  assert.equal(answer.ok, true, answer.text);
  assert.equal(c.player.items.length, 1);
  assert.equal(/** @type {any} */ (answer).made.items[0], c.player.items[0]);
  c.state.lose = [true];
  c.state.answered = () => {};
});

test('an opening that the door refuses to speak of is kept until it does: while it is asked, and when it is settled', async () => {
  const c = await stand();
  const hold = (/** @type {string | null} */ by) =>
    c.s.raw.prepare('UPDATE realm_characters SET held = ? WHERE id = ?').run(by, c.mac.character);
  c.state.lose = [true]; // it landed, and staff hold the character before it is asked again
  c.state.answered = (asks) => {
    if (asks === 1) hold('staff');
  };
  const answer = await drawing([0, 0, 77], () => c.bench.open('weapon'));
  assert.deepEqual([answer.ok, c.inRecord()], [false, 0]);
  c.player.items.length = 0; // the record is read again
  assert.equal(await c.bench.settle(), false);
  hold(null);
  assert.equal(await c.bench.settle(), true);
  assert.equal(specialGemOf(c.player.items[0])?.type, 'weapon');
});

test('a refused opening puts the gem back in its place, and says why', async () => {
  const gems = [unknownGem('weapon'), unknownGem('armour')];
  const c = await stand({ gems, rank: 24 });
  const before = [...c.player.items];
  const answer = await c.bench.open('weapon');
  assert.equal(answer.ok, false);
  assert.deepEqual(c.player.items, before);
  assert.equal(c.essence(), 100);
  assert.equal(await c.bench.settle(), false, 'a refusal is an answer');
});

test('a gem the service has used up already leaves the pack', async () => {
  const c = await stand();
  c.s.raw.prepare('UPDATE gem_records SET spent_at = 1').run();
  const answer = await c.bench.open('weapon');
  assert.equal(answer.ok, false);
  assert.match(answer.text, /not loose in your pack/);
  assert.deepEqual([c.player.items, c.state.changes], [[], 1]);
});

test('of three gems offered, one used up already leaves the pack and the other two stay', async () => {
  const gems = specialGemsOfType('armour').slice(0, 3).map(specialGem);
  const c = await stand({ gems });
  const [first, second, third] = c.player.items;
  c.s.raw.prepare('UPDATE gem_records SET spent_at = 1 WHERE id = ?').run(second.provenance);
  const answer = await c.bench.trade([first, second, third], 'weapon');
  assert.equal(answer.ok, false);
  assert.deepEqual(c.player.items, [first, third]);
});

test('a locked gem and one a market act holds are not offered, and nothing is asked away from the bench', async () => {
  const gems = [unknownGem('weapon'), unknownGem('weapon'), ...specialGemsOfType('weapon').slice(0, 3).map(specialGem)];
  const c = await stand({ gems });
  setLocked(c.player.items[0], true);
  assert.equal(c.bench.unknownHeld('weapon'), 1);
  c.state.held.add(c.player.items[1].provenance);
  assert.equal(c.bench.unknownHeld('weapon'), 0);
  assert.match((await c.bench.open('weapon')).text, /not all in your pack/);
  const three = c.bench.specialGems();
  assert.equal(three.length, 3);
  setLocked(three[0], true);
  assert.equal(c.bench.specialGems().length, 2);
  assert.match((await c.bench.trade(three, 'weapon')).text, /not all in your pack/);
  setLocked(three[0], false);
  c.state.atBench = false;
  assert.match((await c.bench.trade(three, 'weapon')).text, /not at a jeweler/);
  assert.match((await c.bench.open('weapon')).text, /not at a jeweler/);
  assert.equal(c.state.asks.length, 0);
});
