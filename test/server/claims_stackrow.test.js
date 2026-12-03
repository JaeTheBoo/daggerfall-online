// A stack in a checkpoint's save is the home's record of its kind (src/net/realm/pieceBook.js stackPowersKept): the
// grant's, the stock's, the roll's. Its count and where it lies are the page's; its wear, its name, its enchantments
// and a counter's marks are the record's, so a page's save that sets one sets nothing. Honest and cheating bots over
// the real homes: arrows from a hold's grant and from a shop's counter, kept as rolled, through splits and moves.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { ARROW_TEMPLATE, splitStack, addItem } from '../../src/systems/inventory.js';
import { stackKeyOf, stacks, packSettled } from '../../src/net/realm/pieceBook.js';
import { STOCK_PATH } from '../../src/net/realm/stockBook.js';
import { createStock } from '../../game-server/src/stock.js';
import { stockRolledBody } from '../../game-server/src/stockRolls.js';
import { standHome } from '../homeHarness.mjs';

const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const P = 'aabbccddeeff0011';
/** Arrows as a hold rolls them. */
const arrows = (/** @type {number} */ n, more = {}) => ({ group: 'Weapons', templateIndex: ARROW_TEMPLATE, name: 'Arrow', stackCount: n, currentCondition: 1, maxCondition: 1, material: 0, value: 2, ...more });
const KEY = stackKeyOf(arrows(1));
/** Every arrow record a save holds, as `[count, wear, most wear, name, enchanted, a counter's mark]`. @param {any} save */
const rows = (save) =>
  [...(save.items ?? []), ...(save.wagonItems ?? [])]
    .filter((it) => stacks(it) && stackKeyOf(it) === KEY)
    .map((it) => [it.stackCount ?? 1, it.currentCondition, it.maxCondition, it.name, !!it.enchantments?.length, it.counterPaid ?? null]);
const flag = (/** @type {any} */ H, /** @type {string} */ name) => (H.home.held.flags ?? {})[name] ?? 0;
const loot = (/** @type {any} */ H, /** @type {any[]} */ items) => H.home._events(P, items.map((item, i) => ({ s: 1 + i, ci: H.a.character, k: 'loot', gold: 0, item })));
/** The page's save with each arrow stack changed by `f`. @param {any} save @param {(it: any) => void} f */
const paged = (save, f) => {
  for (const it of save.items ?? []) if (stacks(it) && stackKeyOf(it) === KEY) f(it);
  return save;
};
const CHEATS = /** @type {[string, (it: any) => void][]} */ ([
  ['reconditioned', (it) => (it.currentCondition = 2)],
  ['enchanted and reconditioned', (it) => Object.assign(it, { currentCondition: 2, maxCondition: 2, enchantments: [{ type: 1, param: 0 }] })],
  ['renamed', (it) => (it.name = 'Arrow of Doom')],
  ['given a counter\'s marks', (it) => Object.assign(it, { counterBought: true, counterPaid: 0, counterValue: 0 })],
]);

test('stack row, a hold\'s grant: arrows checkpointed before and after the pack are laid as rolled, through a split into the wagon and back; nothing honest is flagged', async () => {
  const H = await standHome('on', { items: [], goldPieces: 100 });
  await loot(H, [arrows(5)]);
  // the page's save holds the grant before it packs: the grant's record is the stack
  let page = H.kept();
  page.items = [...(page.items ?? []), arrows(5)];
  assert.deepEqual(rows(await H.checkpoint(page)), [[5, 1, 1, 'Arrow', false, null]]);
  // two split off into the wagon as the transfer mints them, then merged back
  page = H.kept();
  page.wagonItems = [];
  const stack = page.items.find((/** @type {any} */ it) => stackKeyOf(it) === KEY);
  const picked = splitStack(page.items, stack, 2);
  page.items.splice(page.items.indexOf(picked), 1);
  addItem(page.wagonItems, picked);
  const split = rows(await H.checkpoint(page));
  assert.deepEqual(split.map(([n, c, m]) => [n, c, m]), [[3, 1, 1], [2, 1, 1]], 'each part as rolled');
  page = H.kept();
  for (const it of page.wagonItems.splice(0)) addItem(page.items, it);
  assert.deepEqual(rows(await H.checkpoint(page)).map(([n]) => n), [5]);
  assert.deepEqual([flag(H, 'item-stack-row'), flag(H, 'item-stack-power')], [0, 0], 'nothing honest is flagged');
});

for (const [what, f] of CHEATS)
  test(`stack row, a hold's grant ${what} by the page's save, before and after the pack: laid as rolled`, async () => {
    // before the pack: the checkpoint holds the grant's record
    const H = await standHome('on', { items: [], goldPieces: 100 });
    await loot(H, [arrows(5)]);
    const page = H.kept();
    page.items = [...(page.items ?? []), paged({ items: [arrows(5)] }, f).items[0]];
    assert.deepEqual(rows(await H.checkpoint(page)), [[5, 1, 1, 'Arrow', false, null]]);
    // after it: the save's own record
    assert.deepEqual(rows(await H.checkpoint(paged(H.kept(), f))), [[5, 1, 1, 'Arrow', false, null]]);
    assert.ok(flag(H, 'item-stack-row') + flag(H, 'item-stack-power') >= (what.startsWith('given') ? 0 : 1), 'a rise or a name is flagged');
  });

/** A character seated in a general store whose home asks the real stock. */
async function shop() {
  const H = await standHome('on', { items: [], goldPieces: 100_000 });
  const stock = createStock({ run: async (bytes) => stockRolledBody(JSON.parse(Buffer.from(bytes).toString('utf8'))) });
  H.env.GS_JUDGE_KEY = 'k'.repeat(32);
  H.env.JUDGE = {
    fetch: async (/** @type {Request} */ req) => {
      if (!req.url.endsWith(STOCK_PATH)) return new Response('{}', { status: 503 });
      const a = await stock.ask(await req.json());
      return new Response(JSON.stringify(a.body), { status: a.status });
    },
  };
  const at = 'interior:m4242.7';
  await H.home._seat(at, true);
  await H.send({ t: 'roll', q: 1, s: [{ k: 'shelf', i: 0, bt: BUILDING_TYPES.WeaponSmith }] });
  const list = H.ws.last('rolled').ls?.[0] ?? [];
  return { H, rec: list.find((/** @type {any} */ it) => it.group === 'Weapons' && it.templateIndex === ARROW_TEMPLATE) };
}

test('stack row, a shop\'s arrows: bought with the counter\'s marks, kept as the stock made them; reconditioned, enchanted or renamed by the page\'s save, laid as made', async () => {
  const { H, rec } = await shop();
  assert.ok(rec, 'the smith sells arrows');
  await H.send({ t: 'pack', q: 2, as: [{ i: U(1), k: 'find', it: { ...rec, stackCount: 1, counterBought: true, counterPaid: 1 }, n: 10 }] });
  const got = H.ws.last('packed').rs[0];
  assert.equal(got.no, undefined, JSON.stringify(got));
  const made = rows(H.kept());
  assert.equal(made.reduce((n, [c]) => n + c, 0), 10);
  assert.equal(made[0][5], null, 'laid as the stock\'s record: what it cost is the home\'s book, never a mark');
  // honest: the save as the page holds it, a split moved and put back
  assert.deepEqual(rows(await H.checkpoint(H.kept())), made);
  let page = H.kept();
  page.wagonItems = [];
  const stack = page.items.find((/** @type {any} */ it) => stackKeyOf(it) === KEY);
  const picked = splitStack(page.items, stack, 4);
  page.items.splice(page.items.indexOf(picked), 1);
  addItem(page.wagonItems, picked);
  const split = rows(await H.checkpoint(page));
  assert.deepEqual(split.map(([n]) => n), [6, 4]);
  page = H.kept();
  for (const it of page.wagonItems.splice(0)) addItem(page.items, it);
  assert.deepEqual(rows(await H.checkpoint(page)).map(([n]) => n), [10]);
  assert.deepEqual([flag(H, 'item-stack-row'), flag(H, 'item-stack-power')], [0, 0]);
  for (const [what, f] of CHEATS) {
    const kept = rows(await H.checkpoint(paged(H.kept(), f)));
    assert.deepEqual(kept, made, `${what}: laid as made`);
  }
  assert.ok(flag(H, 'item-stack-row') >= 2, 'the rise and the name are flagged');
});

test('stack row, the rule alone: wear that fell, a stolen mark, where it lies and a name the home holds of its shape stay the page\'s', () => {
  const held = { items: [arrows(5), arrows(3, { currentCondition: 0, name: 'Old Arrow' })] };
  const page = { items: [arrows(5, { stolen: true, currentCondition: 0, equipSlot: 20, locked: true, name: 'Old Arrow' })] };
  const s = packSettled(page, structuredClone(held), null, { on: true, mint: () => U(9) });
  assert.deepEqual([s.said, s.laid], [{}, 0]);
  const [it] = page.items;
  assert.deepEqual([it.stolen, it.currentCondition, it.equipSlot, it.locked, it.name], [true, 0, 20, true, 'Old Arrow']);
  // of two records of a shape, the page may hold the less worn: its wear stands
  const whole = { items: [arrows(5)] };
  const w2 = packSettled(whole, { items: [arrows(3, { currentCondition: 0 }), arrows(5)] }, null, { on: true, mint: () => U(9) });
  assert.deepEqual([whole.items[0].currentCondition, w2.said, w2.laid], [1, {}, 0]);
  // the page's wear above the record's, a counter's marks, a name of its own: the record's
  const up = { items: [arrows(5, { currentCondition: 9, counterValue: 1, name: 'Mine' })] };
  const t = packSettled(up, structuredClone({ items: [arrows(5)] }), null, { on: true, mint: () => U(9) });
  assert.deepEqual([up.items[0].currentCondition, up.items[0].counterValue, up.items[0].name, t.said['stack-row']], [1, undefined, 'Arrow', 1]);
  // watched only: room the home gave a kind with no record behind it is no power's finding
  const roomy = { items: [arrows(2), arrows(3, { timeForItemToDisappear: 9 })] };
  const r = packSettled(roomy, { items: [arrows(5)] }, { sk: { [KEY]: 3 } }, { on: false, mint: () => U(9) });
  assert.deepEqual([r.said, r.book?.uc ?? null], [{}, null]);
  // watched only: the page's copy stands, and it is said
  const log = { items: [arrows(5, { currentCondition: 9 })] };
  const w = packSettled(log, structuredClone({ items: [arrows(5)] }), null, { on: false, mint: () => U(9) });
  assert.deepEqual([log.items[0].currentCondition, w.said['stack-row']], [9, 1]);
});
