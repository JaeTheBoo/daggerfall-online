// A held stack's power at a checkpoint (src/net/realm/pieceBook.js stackPowersKept), on the real home over the real
// vault and account service. A stack's kind is its key and its count; its power (a Potent brew's share, a conjured
// stack's end) and its make (its worth, everything but its free fields) are the home's. An honest character keeps
// plain and Potent potions of one recipe as they are through drinks, splits, moves and a put-down; a cheating page
// that turns plain into Potent, raises a share or a worth, or merges plain into Potent is held to the home's copy.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { standHome } from '../homeHarness.mjs';
import { brewItems } from '../../src/systems/alchemyItems.js';
import { splitStack, addItem, ARROW_TEMPLATE } from '../../src/systems/inventory.js';
import { stackKeyOf, stacks, packSettled } from '../../src/net/realm/pieceBook.js';
import { setPackHome, packPut } from '../../src/systems/packWatch.js';

/** `n` Potions of Healing as a brew mints them, Potent at `potent`. */
const potion = (n, potent = 0) => ({ ...brewItems({ potion: 'healing', count: 1, potent })[0], stackCount: n });
const KEY = stackKeyOf(potion(1));
/** Every Healing record a save's lists hold, as `[share, count, value]`, in the order they stand. */
const healing = (save) =>
  [...(save.items ?? []), ...(save.wagonItems ?? [])]
    .filter((it) => stacks(it) && stackKeyOf(it) === KEY)
    .map((it) => [it.potent ?? 0, it.stackCount ?? 1, it.value]);
/** How many of each share a save holds: `[plain, Potent 25, Potent 40]`. */
const shares = (save) => [0, 25, 40].map((pt) => healing(save).filter(([p]) => p === pt).reduce((n, [, c]) => n + c, 0));
const flag = (H, name) => (H.home.held.flags ?? {})[name] ?? 0;
const potionsOf = (save) => (save.items ?? []).filter((it) => stacks(it) && stackKeyOf(it) === KEY);

test('stack power, honest under claims on: a save that held plain and Potent potions before keeps both; drinks, a split into the wagon and a merge back keep each power (mutants: no power rule; a split not the home\'s)', async () => {
  const H = await standHome('on', { items: [potion(5), potion(3, 25)] });
  assert.deepEqual(shares(H.kept()), [5, 3, 0], 'the old save\'s Potent potions stand');
  let page = H.kept();
  assert.deepEqual(shares(await H.checkpoint(page)), [5, 3, 0]);
  // two plain and one Potent drunk
  page = H.kept();
  const [plain, strong] = potionsOf(page);
  plain.stackCount = 3;
  strong.stackCount = 2;
  assert.deepEqual(shares(await H.checkpoint(page)), [3, 2, 0], 'the right stack falls');
  // one Potent split off into the wagon, two plain too, as the transfer splits them (DFU's fresh mint)
  page = H.kept();
  const [p2, s2] = potionsOf(page);
  page.wagonItems = [];
  for (const [stack, n] of [[s2, 1], [p2, 2]]) {
    const picked = splitStack(page.items, stack, n);
    page.items.splice(page.items.indexOf(picked), 1);
    addItem(page.wagonItems, picked);
  }
  let kept = await H.checkpoint(page);
  assert.deepEqual(shares(kept), [3, 2, 0], 'moved, each power kept');
  assert.deepEqual(healing(kept).map(([p, c]) => [p, c]), [[0, 1], [25, 1], [25, 1], [0, 2]], 'as the page laid them');
  // and merged back into the pack
  page = H.kept();
  for (const it of page.wagonItems.splice(0)) addItem(page.items, it);
  kept = await H.checkpoint(page);
  assert.deepEqual(healing(kept).map(([p, c]) => [p, c]), [[0, 3], [25, 2]]);
  assert.equal(flag(H, 'item-stack-power'), 0, 'nothing honest is flagged');
  // a cheat beside it: the plain made Potent, same count, is held to the home's
  page = H.kept();
  potionsOf(page)[0].potent = 25;
  assert.deepEqual(shares(await H.checkpoint(page)), [3, 2, 0]);
  assert.equal(flag(H, 'item-stack-power'), 1);
});

test('stack power, a cheating page under claims on: plain made Potent, a share raised, a worth raised and plain merged into Potent are each held to the home\'s copy, and flagged (mutants: no power rule; the count of a power unheld; a make unheld)', async () => {
  // plain potions checkpointed as Potent ones of the same count
  let H = await standHome('on', { items: [potion(5)] });
  const plainValue = potionsOf(H.kept())[0].value;
  let page = H.kept();
  Object.assign(potionsOf(page)[0], { potent: 40, value: plainValue * 2 });
  let kept = await H.checkpoint(page);
  assert.deepEqual(healing(kept), [[0, 5, plainValue]], 'kept plain, at the plain worth');
  assert.equal(flag(H, 'item-stack-power'), 1);
  // a Potent share raised from 25 to 40
  H = await standHome('on', { items: [potion(3, 25)] });
  const value25 = potionsOf(H.kept())[0].value;
  page = H.kept();
  Object.assign(potionsOf(page)[0], { potent: 40 });
  assert.deepEqual(healing(await H.checkpoint(page)), [[25, 3, value25]]);
  // a stack's worth raised, its power the same
  page = H.kept();
  potionsOf(page)[0].value = value25 * 50;
  assert.deepEqual(healing(await H.checkpoint(page)), [[25, 3, value25]], 'the home\'s worth stands');
  assert.equal(flag(H, 'item-stack-power'), 2);
  // plain merged into a Potent stack: three Potent made, eight claimed
  H = await standHome('on', { items: [potion(5), potion(3, 25)] });
  page = H.kept();
  const [plain, strong] = potionsOf(page);
  page.items.splice(page.items.indexOf(plain), 1);
  strong.stackCount = 8;
  kept = await H.checkpoint(page);
  assert.deepEqual(shares(kept), [5, 3, 0], 'three Potent, the rest plain again');
  assert.equal(flag(H, 'item-stack-power'), 1);
});

test('stack power, a conjured stack under claims on: arrows that vanish checkpointed as arrows that stay are held to their end (mutants: no power rule)', async () => {
  const conjured = { group: 'Weapons', templateIndex: ARROW_TEMPLATE, stackCount: 20, timeForItemToDisappear: 900_000 };
  const H = await standHome('on', { items: [conjured] });
  const arrows = () => (H.kept().items ?? []).filter((it) => it.templateIndex === ARROW_TEMPLATE);
  assert.equal(arrows()[0]?.timeForItemToDisappear, 900_000, 'the save holds the conjured arrows');
  const page = H.kept();
  delete page.items.find((it) => it.templateIndex === ARROW_TEMPLATE).timeForItemToDisappear;
  await H.checkpoint(page);
  assert.deepEqual(arrows().map((it) => [it.stackCount, it.timeForItemToDisappear]), [[20, 900_000]]);
  assert.equal(flag(H, 'item-stack-power'), 1);
});

test('stack power, a put-down under claims on: plain potions put down for others leave the home\'s plain stack, so the Potent ones stay; a page that then calls plain Potent is held (mutants: a put-down by its kind alone; the put-down\'s record untold)', async (t) => {
  const H = await standHome('on', { items: [potion(5), potion(3, 25)] });
  let q = 0;
  // the page's pack watch over the home, as a page plays it
  const entity = { items: structuredClone(H.kept().items), wagonItems: [], bagItems: [], goldPieces: H.kept().goldPieces };
  const session = {
    pack: async (f) => {
      const n = ++q;
      await H.send({ t: 'pack', q: n, ...f });
      const g = H.ws.frames.find((x) => x.t === 'packed' && x.q === n);
      return g?.ok ? { ok: true, rs: g.rs ?? [], us: g.us ?? [], ws: g.ws ?? [] } : { ok: false, why: g?.why ?? 'timeout' };
    },
  };
  setPackHome(session, entity, { later: () => {} });
  t.after(() => setPackHome(null));
  // two plain split off and laid in a shared chest: the watch tells the home with the record
  const picked = splitStack(entity.items, potionsOf(entity)[0], 2);
  entity.items.splice(entity.items.indexOf(picked), 1);
  packPut(picked, 2);
  for (let n = 0; n < 30; n++) await new Promise((r) => setImmediate(r));
  assert.deepEqual(shares(H.kept()), [3, 3, 0], 'the save held gives up plain ones, not the Potent');
  assert.deepEqual(shares(await H.checkpoint({ ...H.kept(), items: entity.items })), [3, 3, 0]);
  assert.equal(flag(H, 'item-stack-power'), 0);
  setPackHome(null);
  // the cheat: one more plain put down, and the two left called Potent
  const page = H.kept();
  const p = potionsOf(page)[0];
  await H.send({ t: 'pack', q: ++q, of: [{ key: KEY, n: 1, it: { ...p, stackCount: 1 } }] });
  assert.equal(H.ws.last('packed').ok, true, JSON.stringify(H.ws.last('packed')));
  Object.assign(p, { stackCount: 2, potent: 25 });
  assert.deepEqual(shares(await H.checkpoint(page)), [2, 3, 0]);
  assert.equal(flag(H, 'item-stack-power'), 1);
});

test('stack power, room the home gave: a Potent grant not yet in the save stands beside plain ones drunk, and room is no more than it gave (mutants: the room a power\'s)', () => {
  const saveOf = (items) => ({ items, wagonItems: [] });
  const mint = () => 'f'.repeat(16);
  // three plain drunk and three Potent granted, the grant not yet laid in the save the home holds
  const page = saveOf([potion(2), potion(3, 25)]);
  const granted = new Map([[KEY, [{ it: potion(1, 25), n: 3 }]]]);
  const s = packSettled(page, saveOf([potion(5)]), { sk: { [KEY]: 3 } }, { on: true, mint, served: granted });
  assert.deepEqual([s.said, shares(page)], [{}, [2, 3, 0]]);
  // four Potent on room for three: the one past it is plain again
  const over = saveOf([potion(1), potion(4, 25)]);
  const t = packSettled(over, saveOf([potion(5)]), { sk: { [KEY]: 3 } }, { on: true, mint, served: granted });
  assert.deepEqual([t.said, shares(over)], [{ 'stack-power': 1 }, [2, 3, 0]]);
  // room the home holds no record of is no power: the three Potent are the plain ones the save holds unused
  const blind = saveOf([potion(2), potion(3, 25)]);
  const u = packSettled(blind, saveOf([potion(5)]), { sk: { [KEY]: 3 } }, { on: true, mint });
  assert.deepEqual([u.said, shares(blind)], [{ 'stack-power': 1 }, [5, 0, 0]]);
  // only watched: the room the grant's records stand for is theirs, so Potent past them is counted
  const watched = saveOf([potion(2), potion(6, 25)]);
  const w = packSettled(watched, saveOf([potion(5)]), { sk: { [KEY]: 3 } }, { on: false, mint, served: granted });
  assert.deepEqual([w.said, shares(watched)], [{ 'stack-power': 1 }, [2, 6, 0]]);
});

test('stack power, watched under claims log: the page\'s copy is kept and the finding counted', async () => {
  const H = await standHome('log', { items: [potion(5), potion(3, 25)] });
  const page = H.kept();
  const [plain, strong] = potionsOf(page);
  page.items.splice(page.items.indexOf(plain), 1);
  strong.stackCount = 8;
  assert.deepEqual(shares(await H.checkpoint(page)), [0, 8, 0], 'the page\'s word, as the home only watches');
  assert.equal(flag(H, 'log-item-stack-power'), 1);
  assert.equal(flag(H, 'item-stack-power'), 0);
  assert.equal(H.home._pieceBook(H.home.held)?.uc?.[KEY], 5, 'the five past the Potent made are marked the page\'s word');
});
