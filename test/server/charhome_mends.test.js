// Mends done in the field, played under `claims on`: the page's own item laws (a repair kit, lamp oil, firewood fed to
// a Campfire, a Wagon Repair Kit, a Varla Stone, a worn piece that repairs objects) over its pack watch and a real
// home. Each mend is told as the piece used up with what it mended (systems/mendTold.js), and the home lets that
// piece's wear rise as far as the cause mends it (net/realm/mendLaw.js). A bot that mends with no kit, spends one kit
// twice, mends past what its kit gives, or names a piece its cause cannot mend is set back to the wear the home holds.
import '../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { standHome } from '../homeHarness.mjs';
import { setPackHome, packRead, PACK_POWER_EVERY } from '../../src/systems/packWatch.js';
import { proofsCleared } from '../../src/systems/proofTold.js';
import { repairKitUse, mintFieldRepairKit } from '../../src/systems/smithItems.js';
import { useItem } from '../../src/systems/useItem.js';
import { useVarlaStone, varlaStone } from '../../src/systems/ayleidStones.js';
import { createCamps } from '../../src/scenes/camps.js';
import { createUpkeep } from '../../src/systems/upkeep/upkeepRuntime.js';
import { WAGON_UPKEEP_HARD } from '../../src/systems/upkeep/upkeepTiers.js';
import { UPKEEP_ITEM } from '../../src/systems/upkeep/upkeepItemRows.js';
import { newWagonItem } from '../../src/systems/wagon/wagonKinds.js';
import { createRestItem, REST_ITEM } from '../../src/systems/rest/restItems.js';
import { createSurvivalItem } from '../../src/systems/survival/items.js';
import { TEMPLATE } from '../../src/systems/survival/food.js';
import { mintCondition, setItemFields } from '../../src/systems/item/itemTemplates.js';
import { weaponOfMaterial } from '../../src/combat/enemyEquipment.js';
import { equipItem } from '../../src/systems/equip.js';
import { doItemEnchantmentPayloads, PAYLOAD, CONDITION_PER_ROUNDS } from '../../src/systems/enchantments.js';
import { ENCHANTMENT_TYPES } from '../../src/formats/magicDef.js';
import { stackKeyOf, printOf, wearVerdict } from '../../src/net/realm/pieceBook.js';
import { mendCaused } from '../../src/net/realm/mendLaw.js';

const settle = async () => {
  for (let n = 0; n < 30; n++) await new Promise((r) => setImmediate(r));
};
const useless = (templateIndex, extra = {}) => mintCondition(setItemFields({ group: 'UselessItems2', templateIndex, ...extra }));

/**
 * A traveller held by a home under `claims` with `items` (each `wear`ing piece worn first, as a page wears it), and
 * the page that plays it: its pack watch over the home, as a page runs it.
 * @param {any} t @param {any[]} items @param {{ claims?: string, wear?: any[] }} [o]
 */
async function traveller(t, items, { claims = 'on', wear = [] } = {}) {
  const dressing = { items };
  for (const it of wear) equipItem(dressing, it);
  const H = await standHome(claims, { goldPieces: 100, items });
  const save = H.kept();
  const entity = { isPlayer: true, items: structuredClone(save.items), wagonItems: [], bagItems: [], goldPieces: save.goldPieces };
  for (const it of entity.items) if (it.equipSlot != null) equipItem(entity, it);
  let q = 0;
  const frames = [];
  const session = {
    pack: async (/** @type {any} */ f) => {
      const n = ++q;
      frames.push(f);
      await H.send({ t: 'pack', q: n, ...f });
      const g = H.ws.frames.find((/** @type {any} */ x) => x.t === 'packed' && x.q === n);
      return g?.ok ? { ok: true, rs: g.rs ?? [], us: g.us ?? [], ws: g.ws ?? [] } : { ok: false, why: g?.why ?? 'timeout' };
    },
  };
  proofsCleared();
  setPackHome(session, entity, { later: () => {} });
  t.after(() => {
    setPackHome(null);
    proofsCleared();
  });
  /** Reads until one tells the wear, as the watch's power reads do: answers the home's answer to it. */
  const wearRead = async () => {
    for (let n = 0; n < PACK_POWER_EVERY * 2; n++) {
      const was = q;
      await packRead();
      await settle();
      if (q > was && frames.at(-1).ws) return H.ws.frames.find((x) => x.t === 'packed' && x.q === q);
    }
    return null;
  };
  // the first reads learn what each piece's wear stands at
  for (let n = 0; n < PACK_POWER_EVERY * 2; n++) await packRead();
  await settle();
  const pageOf = (pred) => entity.items.find(pred);
  /** The wear the home holds of a piece, laid on a checkpoint of the page's save. */
  const heldWear = async (uid) => {
    const after = await H.checkpoint({ ...H.kept(), items: entity.items });
    return after.items.find((it) => it.uid === uid)?.currentCondition;
  };
  return { H, entity, frames, wearRead, pageOf, heldWear };
}

test('field mends, played under claims on: a kit, lamp oil, firewood, a wagon kit and a Varla Stone mend, and the home keeps each rise (mutants: the mend unheard; the watch never told; the kit\'s step unbound)', async (t) => {
  const sword = weaponOfMaterial(120, 1);
  sword.currentCondition = Math.round(sword.maxCondition * 0.4);
  const charmed = weaponOfMaterial(119, 1);
  charmed.enchantments = [{ type: ENCHANTMENT_TYPES.FeatherWeight, param: -1 }];
  charmed.currentCondition = Math.round(charmed.maxCondition / 4);
  const lantern = useless(248);
  lantern.currentCondition = 30;
  const fire = createSurvivalItem(TEMPLATE.Campfire);
  fire.currentCondition = 2;
  const wagon = mintCondition(setItemFields(newWagonItem('openWagon')));
  wagon.currentCondition = 0;
  const items = [sword, charmed, lantern, fire, wagon, mintFieldRepairKit(), useless(252, { stackCount: 3 }), createRestItem(REST_ITEM.Firewood, { stackCount: 2 }), useless(UPKEEP_ITEM.WagonKit, { stackCount: 2 }), varlaStone()];
  const c = await traveller(t, items, { wear: [charmed] });
  const page = (tpl) => c.pageOf((it) => it.templateIndex === tpl);
  const s = c.pageOf((it) => it.templateIndex === sword.templateIndex && it.group === 'Weapons' && !it.enchantments);
  // the field kit: fifteen in a hundred of the sword's condition, below its three quarters
  const from = s.currentCondition;
  const kit = page(692);
  assert.equal(repairKitUse(kit, c.entity.items, { target: s }).kind, 'repairKit');
  const step = Math.ceil(s.maxCondition * 0.15);
  assert.equal(s.currentCondition, from + step, 'the page\'s kit mended it');
  assert.equal(page(692), undefined, 'and was spent');
  // lamp oil into the lantern: the bottle's whole fill
  const l = page(248);
  const oil = page(252);
  assert.equal(useItem(oil, c.entity.items, { entity: c.entity }).kind, 'refuelled');
  assert.equal(l.currentCondition, 55);
  // firewood into the Campfire in the pack: three nights
  const camps = createCamps({ entity: c.entity, say: () => {} });
  const kitFire = page(TEMPLATE.Campfire);
  assert.equal(camps.placeItem(page(REST_ITEM.Firewood), c.entity.items), true);
  assert.equal(kitFire.currentCondition, 5);
  // the wagon kit: a quarter of whole
  const w = page(93);
  const u = createUpkeep({ items: () => c.entity.items, now: () => 1e6, wagonUpkeep: () => WAGON_UPKEEP_HARD });
  assert.equal(u.act('kit', 0, { pass: () => {} }).ok, true);
  assert.equal(w.currentCondition, 350);
  // the Varla Stone: every enchanted piece worn, whole
  const ch = c.pageOf((it) => Array.isArray(it.enchantments));
  assert.equal(useVarlaStone(page(574), c.entity.items, c.entity).kind, 'text');
  assert.equal(ch.currentCondition, ch.maxCondition);
  // the rises, told with the next reading of the wear: none set back
  const r = await c.wearRead();
  assert.ok(r, 'the wear was told');
  // each mend was told before its rise, the piece it used up with what it mended
  const told = c.frames.flatMap((f) => f.of ?? []).filter((o) => o.used === 1);
  assert.deepEqual(told.map((o) => o.on), [[s.uid], [l.uid], [kitFire.uid], [w.uid], [ch.uid]]);
  assert.deepEqual(r.ws ?? [], [], JSON.stringify(r));
  assert.deepEqual([s.currentCondition, l.currentCondition, kitFire.currentCondition, w.currentCondition, ch.currentCondition], [from + step, 55, 5, 350, ch.maxCondition]);
  // the save the page checkpoints keeps each rise, and the used pieces are gone
  const after = await c.H.checkpoint({ ...c.H.kept(), items: c.entity.items });
  const at = (uid) => after.items.find((it) => it.uid === uid)?.currentCondition;
  assert.deepEqual([at(s.uid), at(l.uid), at(kitFire.uid), at(w.uid), at(ch.uid)], [from + step, 55, 5, 350, ch.maxCondition]);
  assert.equal(after.items.some((it) => it.templateIndex === 692 || it.templateIndex === 574), false);
});

test('field mends: a worn piece that repairs objects mends the pack with no word, and the home keeps its rises; carried unworn it explains none (mutants: the ring unread; the ring read unworn)', async (t) => {
  const ringed = () => {
    const blade = weaponOfMaterial(116, 1);
    blade.enchantments = [{ type: ENCHANTMENT_TYPES.RepairsObjects, param: -1 }];
    return blade;
  };
  const worn = () => {
    const axe = weaponOfMaterial(121, 1);
    axe.currentCondition = Math.round(axe.maxCondition / 2);
    return axe;
  };
  // worn: a tick of the blade mends the axe, and the home keeps the rise
  const blade = ringed();
  const c = await traveller(t, [blade, worn()], { wear: [blade] });
  const axe = c.pageOf((it) => it.templateIndex === 121);
  const from = axe.currentCondition;
  const b = c.pageOf((it) => Array.isArray(it.enchantments));
  doItemEnchantmentPayloads(PAYLOAD.MagicRound, b, { entity: c.entity, round: CONDITION_PER_ROUNDS });
  assert.ok(axe.currentCondition > from, 'the tick mended the axe');
  const r = await c.wearRead();
  assert.deepEqual(r.ws ?? [], [], JSON.stringify(r));
  assert.equal(await c.heldWear(axe.uid), axe.currentCondition);
  setPackHome(null);
  // carried, never worn: the same rise is the page's word, and is set back
  const d = await traveller(t, [ringed(), worn()]);
  const axe2 = d.pageOf((it) => it.templateIndex === 121);
  const was = axe2.currentCondition;
  axe2.currentCondition = was + 10;
  const r2 = await d.wearRead();
  assert.deepEqual(r2.ws, [[axe2.uid, was]], JSON.stringify(r2));
  assert.equal(axe2.currentCondition, was, 'the page set back to the wear the home holds');
});

test('field mends, a cheating bot under claims on: a rise with no kit, a kit spent twice, a mend past the kit\'s step or its ceiling, a piece the cause cannot mend, a stack told as another kind, oil fuller than a bottle: each set back, and a used kit goes to nobody (mutants: the kit\'s ceiling; the wear told before; the kit kept offered; the oil\'s own fill)', async (t) => {
  const blade = (share) => {
    const s = weaponOfMaterial(120, 1);
    s.currentCondition = Math.round(s.maxCondition * share);
    return s;
  };
  const lantern = useless(248);
  lantern.currentCondition = 10;
  const items = [blade(0.4), blade(0.7), lantern, mintFieldRepairKit(), mintFieldRepairKit(), mintFieldRepairKit(), useless(252, { stackCount: 5 }), createRestItem(REST_ITEM.Firewood, { stackCount: 2 })];
  const c = await traveller(t, items);
  const B = await standHome('on', { items: [] }, { beside: c.H, name: 'Brenna' });
  // both stand where the kit was put down, as the relay seats them: a hand-over stands in a place
  await c.H.home._seat('interior:m4326545.66833', true);
  await B.home._seat('interior:m4326545.66833', true);
  const [s1, s2] = c.entity.items.filter((it) => it.group === 'Weapons');
  const [k1, k2, k3] = c.entity.items.filter((it) => it.templateIndex === 692);
  const l = c.pageOf((it) => it.templateIndex === 248);
  const oil = c.pageOf((it) => it.templateIndex === 252);
  const wood = c.pageOf((it) => it.templateIndex === REST_ITEM.Firewood);
  const low = s1.currentCondition;
  const step = Math.ceil(s1.maxCondition * 0.15);
  let q = 1000;
  const frame = async (f) => {
    const n = ++q;
    await c.H.send({ t: 'pack', q: n, ...f });
    return c.H.ws.frames.find((x) => x.t === 'packed' && x.q === n);
  };
  // whole with no kit at all: set back
  let r = await frame({ ws: [[s1.uid, s1.maxCondition]] });
  assert.deepEqual(r.ws, [[s1.uid, low]], JSON.stringify(r));
  // the sword worn down first, told: the kit's step is from there, never from the wear the save held before
  r = await frame({ ws: [[s1.uid, low - 40]] });
  assert.deepEqual(r.ws ?? [], []);
  await frame({ of: [{ uid: k1.uid, it: k1, used: 1, on: [s1.uid] }] });
  r = await frame({ ws: [[s1.uid, low - 40 + step + 1]] });
  assert.deepEqual(r.ws, [[s1.uid, low - 40]], 'past the kit\'s step from the wear told: set back');
  r = await frame({ ws: [[s1.uid, low - 40 + step]] });
  assert.deepEqual(r.ws ?? [], [], 'the kit\'s own step: kept');
  // the same kit used again: it is gone, and mends nothing
  r = await frame({ of: [{ uid: k1.uid, it: k1, used: 1, on: [s1.uid] }], ws: [[s1.uid, low - 40 + step + 5]] });
  assert.deepEqual(r.ws, [[s1.uid, low - 40 + step]], 'a kit spent twice mends nothing');
  // a kit's mend stops at three quarters, however far its step would reach
  const high = s2.currentCondition;
  await frame({ of: [{ uid: k2.uid, it: k2, used: 1, on: [s2.uid] }] });
  r = await frame({ ws: [[s2.uid, Math.floor(s2.maxCondition * 0.75) + 5]] });
  assert.deepEqual(r.ws, [[s2.uid, high]], 'past three quarters: set back');
  // oil mends no sword, and a stick of firewood told with a bottle of oil's piece is no oil
  await frame({ of: [{ key: stackKeyOf(oil), n: 1, used: 1, on: [s1.uid], it: { ...oil, stackCount: 1 } }] });
  r = await frame({ ws: [[s1.uid, low - 40 + step + 5]] });
  assert.deepEqual(r.ws, [[s1.uid, low - 40 + step]], 'oil mends no sword');
  await frame({ of: [{ key: stackKeyOf(wood), n: 1, used: 1, on: [l.uid], it: { ...oil, stackCount: 1 } }] });
  r = await frame({ ws: [[l.uid, 35]] });
  assert.deepEqual(r.ws, [[l.uid, 10]], 'a stack told as another kind mends nothing');
  // oil the bot says holds more than a bottle does: the lantern rises by a bottle, no more
  await frame({ of: [{ key: stackKeyOf(oil), n: 1, used: 1, on: [l.uid], it: { ...oil, stackCount: 1, currentCondition: 90 } }] });
  r = await frame({ ws: [[l.uid, 100]] });
  assert.deepEqual(r.ws, [[l.uid, 10]], 'a bottle fills twenty-five, whatever the page says');
  r = await frame({ ws: [[l.uid, 35]] });
  assert.deepEqual(r.ws ?? [], [], 'the bottle\'s own fill is kept');
  // a kit put down is another character's to find; the one used up went for nowhere
  await frame({ of: [{ uid: k3.uid, it: k3 }] });
  await B.send({ t: 'pack', q: 1, as: [{ i: 'e'.repeat(16), k: 'pile', from: c.H.a.character, it: k3 }] });
  const found = B.ws.frames.find((x) => x.t === 'packed' && x.q === 1);
  assert.equal(found.rs[0].no, undefined, JSON.stringify(found));
  await B.send({ t: 'pack', q: 2, as: [{ i: 'f'.repeat(16), k: 'pile', from: c.H.a.character, it: k1 }] });
  const got = B.ws.frames.find((x) => x.t === 'packed' && x.q === 2);
  assert.ok(got.rs[0].no, JSON.stringify(got));
  assert.equal(JSON.parse(B.home.held.save).items.some((it) => it.uid === k1.uid), false, 'she holds no used kit');
});

test('field mends, the law alone: a kit mends only weapons and armour, one piece, from the wear told; a Varla Stone every enchanted piece named; nothing for an offer that is no mend (mutants: one kit mending two)', () => {
  const kit = { uid: 'a'.repeat(16), group: 'UselessItems2', templateIndex: 692, fieldKit: true };
  const sword = { uid: 'b'.repeat(16), group: 'Weapons', templateIndex: 120, currentCondition: 100, maxCondition: 1000 };
  const shirt = { uid: 'c'.repeat(16), group: 'MensClothing', templateIndex: 141, currentCondition: 10, maxCondition: 100 };
  const charm = { uid: 'd'.repeat(16), group: 'Weapons', templateIndex: 113, currentCondition: 10, maxCondition: 200, enchantments: [{ type: 11, param: -1 }] };
  const stone = { uid: 'e'.repeat(16), group: 'UselessItems2', templateIndex: 574, currentCondition: 1000, maxCondition: 1000 };
  const hands = { by: new Map([kit, sword, shirt, charm, stone].map((it) => [it.uid, it])), counts: new Map() };
  const offered = (it) => ({ of: [[it.uid, printOf(it)]] });
  assert.deepEqual(mendCaused(offered(kit), { uid: kit.uid, used: 1, on: [sword.uid] }, hands).rp, [[sword.uid, 250]]);
  assert.deepEqual(mendCaused({ ...offered(kit), wr: [[sword.uid, 40, 0]] }, { uid: kit.uid, used: 1, on: [sword.uid] }, hands).rp, [[sword.uid, 190]]);
  assert.equal(mendCaused(offered(kit), { uid: kit.uid, used: 1, on: [shirt.uid] }, hands), null, 'a kit mends no shirt');
  assert.equal(mendCaused(offered(kit), { uid: kit.uid, used: 1, on: [sword.uid, charm.uid] }, hands), null, 'nor two pieces');
  assert.equal(mendCaused(offered(kit), { uid: kit.uid, on: [sword.uid] }, hands), null, 'an offer not used is no mend');
  assert.deepEqual(mendCaused(offered(stone), { uid: stone.uid, used: 1, on: [charm.uid, sword.uid] }, hands).rp, [[charm.uid, 200]], 'the stone mends the enchanted piece alone');
  assert.equal(mendCaused({}, { uid: kit.uid, used: 1, on: [sword.uid] }, hands), null, 'a kit never offered is no mend');
});

test('field mends, played: two bottles of oil poured back to back fill the lantern twice, and the home keeps the whole rise (mutants: the second bottle counted from the wear told)', async (t) => {
  const lantern = useless(248);
  lantern.currentCondition = 20;
  const c = await traveller(t, [lantern, useless(252, { stackCount: 3 })]);
  const page = (/** @type {number} */ tpl) => c.entity.items.find((/** @type {any} */ it) => it.templateIndex === tpl);
  const l = page(248);
  assert.equal(useItem(page(252), c.entity.items, { entity: c.entity }).kind, 'refuelled');
  assert.equal(useItem(page(252), c.entity.items, { entity: c.entity }).kind, 'refuelled');
  assert.deepEqual([l.currentCondition, page(252).stackCount], [70, 1], 'the page poured both');
  const r = await c.wearRead();
  assert.ok(r, 'the wear was told');
  assert.deepEqual(r.ws ?? [], [], `nothing set back: ${JSON.stringify(r)}`);
  assert.equal(l.currentCondition, 70, 'the lantern holds both bottles');
  const after = await c.H.checkpoint({ ...c.H.kept(), items: c.entity.items });
  assert.equal(after.items.find((/** @type {any} */ it) => it.uid === l.uid)?.currentCondition, 70, 'and the home keeps it');
});

test('field mends, two bottles before a save: each fills on top of the one before, to the lantern\'s brim and no further, and a rise told spends them (mutants: the second bottle counted from the wear told)', () => {
  const OIL = { group: 'UselessItems2', templateIndex: 252, name: 'Oil', value: 5, maxCondition: 25, currentCondition: 25, stackCount: 1 };
  const lantern = { uid: 'f'.repeat(16), group: 'UselessItems2', templateIndex: 248, name: 'Lantern', currentCondition: 20, maxCondition: 100 };
  const hands = { by: new Map([[lantern.uid, lantern]]), counts: new Map() };
  const pour = (/** @type {any} */ book) => mendCaused(book, { key: stackKeyOf(OIL), n: 1, used: 1, on: [lantern.uid], it: { ...OIL } }, hands);
  // sixteen bottles put down for the mends, as the page's offers of them are taken
  let book = /** @type {any} */ ({ os: { [stackKeyOf(OIL)]: 16 } });
  book = pour(book);
  assert.deepEqual(book.rp, [[lantern.uid, 45]], 'one bottle: 20 and a fill');
  book = pour(book);
  assert.deepEqual(book.rp, [[lantern.uid, 70]], 'a second, poured before the first was told: on top of it');
  book = pour(book);
  book = pour(book);
  assert.deepEqual(book.rp, [[lantern.uid, 100]], 'to the brim, and no further');
  assert.equal(pour(book), null, 'a bottle poured on a full lantern mends nothing');
  // the page tells the lantern's wear: the rise the bottles paid for is kept, and nothing past it
  const kept = wearVerdict({ rp: [[lantern.uid, 70]] }, lantern, [lantern.uid, 70], 1, {});
  assert.deepEqual([kept.ok, kept.book?.rp ?? []], [true, []], 'two bottles\' rise is the lantern\'s, and the mends are spent');
  assert.equal(wearVerdict({ rp: [[lantern.uid, 70]] }, lantern, [lantern.uid, 71], 1, {}).ok, false, 'a point past them is the page\'s word');
  // once told, the next bottle counts from the wear told, never from a mend long spent
  const later = mendCaused({ os: { [stackKeyOf(OIL)]: 1 }, wr: [[lantern.uid, 30, 2]] }, { key: stackKeyOf(OIL), n: 1, used: 1, on: [lantern.uid], it: { ...OIL } }, hands);
  assert.deepEqual(later.rp, [[lantern.uid, 55]]);
  // a mend paid that stands under the wear told lifts nothing by itself
  const under = mendCaused({ os: { [stackKeyOf(OIL)]: 1 }, wr: [[lantern.uid, 60, 2]], rp: [[lantern.uid, 45]] }, { key: stackKeyOf(OIL), n: 1, used: 1, on: [lantern.uid], it: { ...OIL } }, hands);
  assert.deepEqual(under.rp, [[lantern.uid, 85]]);
});
