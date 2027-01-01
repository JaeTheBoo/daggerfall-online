// Put everything in, over a station's page: a crafter with goods in the bag stores them where they craft, reads the answer
// there and on the Stores page, and has the doors to the Stores and to the Professions page beside it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import '../../../src/systems/professions/profTemplates.js';
import { createProfBook } from '../../../src/net/profBook.js';
import { withDom } from '../../invdrag.mjs';
import { BAG_PAGE_WORDS, setProfessionsPages, drawStoresBar, drawStoresPage, forgetStationWords, resetProfPages, professionsKeyAt } from '../../../src/ui/professions/profPages.js';
import { setItemFields } from '../../../src/systems/item/itemTemplates.js';
import { BAG_TEMPLATE } from '../../../src/net/bagLaw.js';
import { heldOf, roomFor, mintCarried, takeCarried, giveCarried, bagTakesOf } from '../../../src/systems/materialsBag.js';

const OAK = 'log:oak';
const memStorage = () => { const m = new Map(); return { getItem: (k) => m.get(k) ?? null, setItem: (k, v) => m.set(k, String(v)) }; };
const body = () => ({ stats: { strength: 50 }, items: [setItemFields({ group: 'UselessItems2', templateIndex: BAG_TEMPLATE })], bagItems: [], goldPieces: 0 });
const hands = (e) => ({
  held: (k) => heldOf(e, k), room: (k) => roomFor(e, k), mint: (k, n) => mintCarried(e, k, n),
  take: (k, n, id, order) => takeCarried(e, k, n, id, order), give: (k, n) => giveCarried(e, k, n),
  stamped: (id) => Object.hasOwn(bagTakesOf(e), id), unstamp: (id) => { delete e.bagTakes?.[id]; },
  stamps: () => Object.entries(bagTakesOf(e)).map(([id, t]) => ({ id, ...t })),
});

test('STORES-AT-BENCH: over a station stand Put everything in, Your Stores and Professions; the first puts in all that is carried, the others open their page (mutants: a door dropped; a door to the other page)', async () => {
  const e = body();
  mintCarried(e, OAK, 10);
  const book = createProfBook({ door: { account: () => 'a', state: async () => ({ ok: true, data: { stores: [], carried: [{ material: OAK, own: 10, bought: 0 }] } }) }, storage: memStorage(), character: () => 'c', sleep: () => Promise.resolve(), carry: hands(e) });
  await book.refresh({ force: true });
  const deposits = [], went = [];
  withDom((dom) => {
    resetProfPages();
    const kit = { el: (tag, cls, text) => { const n = dom.mk(tag); if (cls) n.className = cls; if (text != null) n.textContent = text; return n; }, divider: (w) => { const n = dom.mk('h3'); n.textContent = w; return n; }, meter: () => dom.mk('div'), go: (id) => went.push(id) };
    setProfessionsPages({
      book, name: (k) => k, withdraw: async () => ({ ok: true, text: '' }), inTown: () => true, workbench: () => ({ kind: 'home' }), craft: async () => ({ ok: true, text: '' }), smelt: async () => ({ ok: true, text: '' }),
      carriedHeld: (k) => heldOf(e, k), room: (k) => roomFor(e, k),
      deposit: async (plan) => { deposits.push(...plan.map((d) => [d.material, d.qty])); return plan.map(() => ({ ok: true, text: '' })); },
    });
    assert.equal(professionsKeyAt(), 'craft:workbench');
    const root = dom.mk('div');
    drawStoresBar(root, () => {}, kit);
    const [allIn, stores, professions] = root.querySelectorAll('button');
    assert.deepEqual([allIn, stores, professions].map((b) => b.textContent), [BAG_PAGE_WORDS.allIn, 'Your Stores', 'Professions']);
    stores.onclick();
    professions.onclick();
    assert.deepEqual(went, ['stores', 'professions']);
    allIn.onclick();
  });
  await new Promise((r) => setTimeout(r, 0));
  assert.deepEqual(deposits, [[OAK, 10]], 'everything carried goes in');
});

// The answer to a put-in pressed at a station is read there, and on the Stores page by a player who went there meanwhile.
const words = (n) => (n?.querySelectorAll('p') ?? []).filter((p) => p.className === 'prof-word').map((p) => p.textContent);
test('AUDIT FB1031 P1-P2: the answer reads over the station and on the Stores page too, and a craft\'s window opened again shows no old one (mutants: the answer the station\'s alone; benchWord kept)', async () => {
  const e = body();
  mintCarried(e, OAK, 10);
  const book = createProfBook({ door: { account: () => 'a', state: async () => ({ ok: true, data: { stores: [{ material: 'ore:iron', own: 30, bought: 0 }], carried: [{ material: OAK, own: 10, bought: 0 }] } }) }, storage: memStorage(), character: () => 'c', sleep: () => Promise.resolve(), carry: hands(e) });
  await book.refresh({ force: true });
  let release, kit;
  const mkKit = (dom) => ({ el: (tag, cls, text) => { const n = dom.mk(tag); if (cls) n.className = cls; if (text != null) n.textContent = text; return n; }, divider: (w) => { const n = dom.mk('h3'); n.textContent = w; return n; }, meter: () => dom.mk('div'), go: () => {} });
  withDom((dom) => {
    resetProfPages();
    kit = mkKit(dom);
    setProfessionsPages({
      book, name: (k) => k, withdraw: async () => ({ ok: true, text: '' }), inTown: () => true, forge: () => ({ kind: 'shop', fee: 50 }), workbench: () => null,
      smelt: async () => ({ ok: true, text: '' }), craft: async () => ({ ok: true, text: '' }), stock: async () => ({ ok: true, text: '' }), heatBand: () => 1, planeBand: () => 1,
      carriedHeld: (k) => heldOf(e, k), room: (k) => roomFor(e, k),
      deposit: (plan) => new Promise((r) => { release = () => r(plan.map(() => ({ ok: true, text: '' }))); }),
    });
    const draw = () => {
      const root = dom.mk('div');
      drawStoresBar(root, draw, kit);
      return root;
    };
    draw().querySelectorAll('button')[0].onclick();
    const st = dom.mk('div'); drawStoresPage(st, () => {}, kit);   // Your Stores, mid-flight
  });
  release();
  await new Promise((r) => setTimeout(r, 0));
  withDom((dom) => {
    kit = mkKit(dom);
    const bar = () => { const root = dom.mk('div'); drawStoresBar(root, () => {}, kit); return root; };
    const stores = () => { const root = dom.mk('div'); drawStoresPage(root, () => {}, kit); return root; };
    const answer = [BAG_PAGE_WORDS.allInDone(10, [], null)];
    assert.deepEqual([words(bar()), words(stores())], [answer, answer]);
    forgetStationWords();
    assert.deepEqual(words(bar()), [], 'a window opened again reads no old answer');
    bar().querySelectorAll('button')[0].onclick();
  });
  release();
  await new Promise((r) => setTimeout(r, 0));
  withDom((dom) => {
    kit = mkKit(dom);
    const bar = () => { const root = dom.mk('div'); drawStoresBar(root, () => {}, kit); return words(root); };
    assert.deepEqual(bar(), [BAG_PAGE_WORDS.allInDone(10, [], null)], 'the second put-in has its own');
    resetProfPages();
    assert.deepEqual(bar(), [], 'and a fresh visit none');
  });
  setProfessionsPages(null);
});
