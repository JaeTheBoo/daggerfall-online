// A card pack bought and opened as realm acts (src/systems/card/cardPackActs.js), played under `claims on` over the real
// vault, account service, judge and stock (tools/lib/redHome.mjs openRealm). An honest player buys a pack at a Bay
// tavern, opens it into five cards drawn on the home's seed, lays the home's answers on its pack as the page does
// (net/realm/craftBook.js craftLaid) and keeps the pack, then the cards, through a checkpoint. A cheating page buys from
// a dungeon or a general store, buys with no gold, opens a pack it does not hold, or mints a pack or a card itself: it
// is refused, and keeps nothing.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { openRealm } from '../../tools/lib/redHome.mjs';
import { craftLaid } from '../../src/net/realm/craftBook.js';
import { isCardPack, mintCardPack, mintIliacCard } from '../../src/systems/iliac/iliacItems.js';
import { CARD_PACK_SIZE, cardPackPrice, rollPackCards } from '../../src/systems/card/cardSources.js';
import { buyPackAsked, packsServed, whenPackBought } from '../../src/systems/card/cardPackAsk.js';
import { useItem } from '../../src/systems/useItem.js';
import { seededRolls } from '../../src/systems/seededRolls.js';
import { setActHome } from '../../src/systems/realmActs.js';
import { setDeathHome } from '../../src/systems/deathPenalty.js';
import { setHomeClaims } from '../../src/systems/homeClaims.js';
import { CARD_PACK_RULES } from '../../src/systems/card/cardPackActs.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
/** A Bay town's tavern, its general store, and the starting dungeon, as the game's files type them. */
const TAVERN = 'interior:m233992630.267';
const STORE = 'interior:m233992630.268';
const DUNGEON = 'dungeon:m187853213';
const cards = (/** @type {any[]} */ items) => items.filter((it) => typeof it?.card === 'string').reduce((n, it) => n + (it.stackCount ?? 1), 0);
const packs = (/** @type {any[]} */ items) => items.filter(isCardPack).reduce((n, it) => n + (it.stackCount ?? 1), 0);

test('card packs off the realm: the page buys and opens its own as before, a pack bought answers at once and its words wait for nothing (mutants: none)', () => {
  assert.equal(packsServed(), false, 'no home holds this page');
  const e = { items: [], goldPieces: 500 };
  const r = buyPackAsked(e, { quality: 10 });
  assert.deepEqual([r.ok, typeof (/** @type {any} */ (r).then)], [true, 'undefined']);
  let said = null;
  whenPackBought(r, (x) => (said = x));
  assert.equal(said, r, 'the words at once');
  assert.equal(e.goldPieces, 500 - cardPackPrice(10, {}));
  const out = useItem(e.items.find(isCardPack), e.items, { entity: e, rolls: seededRolls('pack') });
  assert.equal(out?.kind, 'cardpack');
  assert.deepEqual([packs(e.items), cards(e.items)], [0, CARD_PACK_SIZE]);
});

test('card packs under a home\'s claims log: the page buys as before, its answer at once and no act asked; under claims on the buy is the realm\'s act, a promise (mutants: the packs served under log)', (t) => {
  /** @type {string[]} */
  const asked = [];
  const session = { act: (/** @type {string} */ k) => { asked.push(k); return new Promise(() => {}); } };
  t.after(() => { setActHome(null); setDeathHome(null); setHomeClaims(null, 'off'); });
  setActHome(session, null);
  setDeathHome(session);
  setHomeClaims(session, 'log');
  assert.equal(packsServed(), false, 'a log home serves no packs');
  const e = { items: [], goldPieces: 500 };
  const r = buyPackAsked(e, { quality: 10 });
  assert.deepEqual([r.ok, typeof (/** @type {any} */ (r).then)], [true, 'undefined'], 'the buy answers at once');
  assert.deepEqual([packs(e.items), e.goldPieces, asked], [1, 500 - cardPackPrice(10, {}), []], 'the page\'s own buy, no act asked');
  const out = useItem(e.items.find(isCardPack), e.items, { entity: e, rolls: seededRolls('pack') });
  assert.deepEqual([out?.kind, packs(e.items), cards(e.items), asked], ['cardpack', 0, CARD_PACK_SIZE, []], 'and its own opening');
  setHomeClaims(session, 'on');
  assert.equal(packsServed(), true, 'an on home serves them');
  const p = buyPackAsked({ items: [], goldPieces: 500 }, { quality: 10 });
  assert.equal(typeof (/** @type {any} */ (p).then), 'function', 'a promise of the realm\'s answer');
  assert.deepEqual(asked, ['cardPackBuy']);
});

test('card packs, the opening\'s rule: no seed of the home\'s, no opening; one seed draws one five, another seed others (mutants: the opening the page\'s draw)', () => {
  const held = () => ({ items: [mintCardPack()] });
  const e = held();
  assert.equal(CARD_PACK_RULES.cardPackOpen(e, { w: 'i' }).ok, false, 'a page with no seed draws nothing');
  assert.deepEqual([packs(e.items), cards(e.items)], [1, 0]);
  const drawn = (/** @type {string} */ r) => {
    const x = held();
    assert.equal(CARD_PACK_RULES.cardPackOpen(x, { w: 'i', r }).ok, true);
    return x.items.map((it) => it.card).sort().join();
  };
  assert.equal(drawn('a'.repeat(64)), drawn('a'.repeat(64)), 'the seed decides the cards');
  assert.notEqual(drawn('a'.repeat(64)), drawn('b'.repeat(64)));
});

test('card packs played under claims on: a pack bought at a tavern and opened on the home\'s seed are the home\'s, and kept with their five cards (mutants: the packs no realm act; the opening the page\'s draw)', { skip }, async (t) => {
  const realm = await openRealm({ arena2: /** @type {string} */ (ARENA2) });
  t.after(() => realm.release());
  const x = await realm.character({ gold: 500 });
  await x.seat(TAVERN);
  const before = x.gold();
  const bought = await x.act('cardPackBuy', { q: 10 });
  assert.equal(bought?.ok, true, JSON.stringify(bought));
  assert.equal(packs(x.items()), 1, 'the home laid the pack on its save');
  assert.ok(before - x.gold() >= 1, 'and took its price');
  // the page lays the home's answer on what it carries, and checkpoints it
  const page = { items: structuredClone(x.items().filter((it) => !isCardPack(it))) };
  assert.ok(craftLaid(page, bought.pc), JSON.stringify(bought.pc));
  await x.checkpoint({ items: page.items });
  assert.equal(packs(x.items()), 1, 'the pack is kept');
  // opened anywhere, its cards drawn by the judge on the home's seed
  await x.seat(TAVERN, false);
  const opened = await x.act('cardPackOpen', { w: 'i' });
  assert.equal(opened?.ok, true, JSON.stringify(opened));
  assert.deepEqual([packs(x.items()), cards(x.items())], [0, CARD_PACK_SIZE]);
  assert.ok(craftLaid(page, opened.pc), JSON.stringify(opened.pc));
  await x.checkpoint({ items: page.items });
  assert.deepEqual([packs(x.items()), cards(x.items())], [0, CARD_PACK_SIZE], 'the cards are kept');
});

test('card packs, a cheating page under claims on: a pack bought from a dungeon or a general store or with no gold, a pack opened that is not held, and a pack or a card the page minted are refused, and nothing is kept (mutants: the seat unread; any building a tavern; the pack not held)', { skip }, async (t) => {
  const realm = await openRealm({ arena2: /** @type {string} */ (ARENA2) });
  t.after(() => realm.release());
  const x = await realm.character({ gold: 500 });
  const before = x.gold();
  await x.seat(DUNGEON);
  assert.deepEqual([(await x.act('cardPackBuy', { q: 10 }))?.why], ['seat'], 'no tavern in a dungeon');
  await x.seat(DUNGEON, false);
  await x.seat(STORE);
  assert.equal((await x.act('cardPackBuy', { q: 10 }))?.ok, false, 'a general store sells no packs');
  await x.seat(STORE, false);
  assert.equal((await x.act('cardPackOpen', { w: 'i' }))?.ok, false, 'no pack to open');
  assert.deepEqual([x.gold(), packs(x.items()), cards(x.items())], [before, 0, 0]);
  // a pack and its cards the page mints itself: refused as from no source
  const drawn = rollPackCards(seededRolls('cheat')).map((id) => mintIliacCard(id));
  const r = await x.pack({ as: [{ i: x.nextId(), k: 'find', it: mintCardPack(), n: 1 }, ...drawn.map((it) => ({ i: x.nextId(), k: 'find', it, n: 1 }))] });
  assert.ok(r?.rs?.length && r.rs.every((/** @type {any} */ v) => v.no === 'source'), JSON.stringify(r?.rs));
  assert.deepEqual([packs(x.items()), cards(x.items())], [0, 0]);
  // a poor buyer at the tavern: refused, nothing taken
  const p = await realm.character({ gold: 0 });
  await p.seat(TAVERN);
  assert.equal((await p.act('cardPackBuy', { q: 10 }))?.ok, false);
  assert.equal(packs(p.items()), 0);
});
