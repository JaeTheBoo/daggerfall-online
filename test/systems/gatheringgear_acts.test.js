// What an equipped gathering tool gives the work on the page (src/systems/gatheringGear.js, the five act machines,
// foragingInstall.js, smithItems.js, gatherHost.js): Steady Hand's wider timing, Quick Work's shorter work, Long Wear's
// uses, Keen Eye's compass, the equipped tool used first, the wear that stops at nothing and the repair that ends it.
import { test, afterEach } from 'node:test';
import assert from 'node:assert/strict';

import { GATHERING_TOOL } from '../../src/characters/gatheringSlots.js';
import { mendCaused, ringMended } from '../../src/net/realm/mendLaw.js';
import { printOf } from '../../src/net/realm/pieceBook.js';
import { CHOP_ACT, FISH_ACT, HERB_ACT, MINE_ACT, TRACE_ACT, tracePoints } from '../../src/net/professionLaw.js';
import { toolWorks } from '../../src/net/toolGifts.js';
import { NODE_MARK_M } from '../../src/scenes/gatherHost.js';
import { createChopAct } from '../../src/systems/chopAct.js';
import { repairsObjectsMend, repairsObjectsTarget } from '../../src/systems/enchantments.js';
import { equipItem, unequipItem } from '../../src/systems/equip.js';
import { FLY_S, createFishAct } from '../../src/systems/fishAct.js';
import {
  _setForagingRandomForTests,
  createForagingItem,
  foragingToolIn,
  wearForagingTool,
} from '../../src/systems/foraging/foragingInstall.js';
import { actHelp, givingTool } from '../../src/systems/gatheringGear.js';
import { createHerbAct } from '../../src/systems/herbAct.js';
import { createMineAct } from '../../src/systems/mineAct.js';
import { registerPresenter } from '../../src/systems/notify.js';
import { repairRefusal } from '../../src/systems/repairService.js';
import { mintFieldRepairKit, repairKitTargets, repairKitUse, useRepairKit } from '../../src/systems/smithItems.js';
import { createTraceAct } from '../../src/systems/traceAct.js';
import { rig } from '../gatherRig.mjs';

const affixed = (template, affixes, condition = 50) => ({
  ...createForagingItem(template),
  rarity: 'magic',
  affixes,
  currentCondition: condition,
});
const wearing = (...tools) => {
  const entity = { items: [...tools] };
  for (const tool of tools) equipItem(entity, tool);
  return entity;
};
/** Frames of `dt` until `ended`, and how long they took. */
function runs(act, input, ended, dt = 0.01) {
  let t = 0;
  while (!ended() && t < 120) {
    act.tick(dt, input());
    t += dt;
  }
  return t;
}
const near = (got, want, by, why) => assert.ok(Math.abs(got - want) <= by, `${why}: ${got} for ${want}`);
afterEach(() => _setForagingRandomForTests(Math.random));

test('what an equipped tool gives an act: Steady Hand and Quick Work as shares, and nothing from the pack or a worn-out tool', () => {
  const axe = affixed(GATHERING_TOOL.WoodAxe, [
    { id: 'steadyHand', value: 20 },
    { id: 'quickWork', value: 15 },
  ]);
  const entity = { items: [axe] };
  assert.deepEqual([actHelp(entity, 'tree'), givingTool(entity, 'tree')], [{ steady: 0, haste: 0 }, null]);
  equipItem(entity, axe);
  assert.deepEqual(
    [actHelp(entity, 'tree'), actHelp(entity, 'ambertree'), actHelp(entity, 'vein')],
    [
      { steady: 0.2, haste: 0.15 },
      { steady: 0.2, haste: 0.15 },
      { steady: 0, haste: 0 },
    ],
  );
  assert.equal(givingTool(entity, 'tree'), axe);
  axe.currentCondition = 0;
  assert.deepEqual([actHelp(entity, 'tree'), givingTool(entity, 'tree')], [{ steady: 0, haste: 0 }, null]);
});

test('Quick Work: the swings, the herb, the bite and the hide’s line are shorter by its share, the timing to hit is not', () => {
  const haste = 0.2;
  const swings = (/** @type {any} */ act) => {
    act.tick(0, { attack: true });
    return runs(
      act,
      () => ({}),
      () => act.swing === 0,
    );
  };
  near(swings(createMineAct({ tier: 6 })), MINE_ACT.swingS, 0.011, 'a strike');
  near(swings(createMineAct({ tier: 6, haste })), MINE_ACT.swingS * 0.8, 0.011, 'a quicker strike');
  near(swings(createChopAct({ tier: 6, haste })), CHOP_ACT.swingS * 0.8, 0.011, 'a quicker chop');
  assert.equal(createMineAct({ tier: 6, haste }).state.glintS, MINE_ACT.glintS);
  assert.equal(createChopAct({ tier: 6, haste }).state.band, createChopAct({ tier: 6 }).state.band);
  assert.equal(createHerbAct({ kind: 'steady', haste }).state.length, HERB_ACT.steadyS * 0.8);
  assert.equal(createHerbAct({ kind: 'hand', haste }).state.length, HERB_ACT.commonS * 0.8);
  assert.equal(createHerbAct({ kind: 'steady', haste }).state.window, createHerbAct({ kind: 'steady' }).state.window);
  const waits = (/** @type {any} */ o) => {
    const act = createFishAct({ rng: () => 0.5, ...o });
    act.tick(0.5, { held: true });
    runs(
      act,
      () => ({}),
      () => act.state.phase === 'wait',
    );
    return act.state;
  };
  assert.ok(FLY_S < 1);
  assert.equal(waits({ haste }).waitS, waits({}).waitS * 0.8);
  assert.equal(waits({ haste }).tugS, FISH_ACT.tugS);
  const line = createTraceAct({ tier: 6, haste, rng: () => 0.5 }).state;
  assert.equal(line.points.length, Math.round(tracePoints(6) * 0.8));
  near(line.points.at(-1)[0] - line.points[0][0], TRACE_ACT.spanYawDeg * 0.8, 1e-9, 'the line’s span');
  assert.equal(line.tol, createTraceAct({ tier: 6 }).state.tol);
  assert.equal(
    createTraceAct({ tier: 1, haste: 0.9 }).state.points.length,
    3,
    'a start, a turn and an end at the least',
  );
  // a line drawn at one speed is as clean on the shorter line as on the whole one
  const drawn = (/** @type {any} */ o) => {
    const act = createTraceAct({ tier: 1, rng: () => 0.5, ...o });
    let yaw = act.state.points[0][0];
    runs(
      act,
      () => ({ held: true, aim: { yaw: (yaw += 0.15), pitch: 0 } }),
      () => act.state.done,
    );
    return act.report();
  };
  assert.deepEqual([drawn({})?.clean, drawn({ haste })?.clean], [true, true]);
  const held = createTraceAct({ tier: 6, haste, gentle: true });
  near(
    runs(
      held,
      () => ({ held: true }),
      () => held.state.done,
    ),
    TRACE_ACT.gentleS * 0.8,
    0.011,
    'the gentle hold',
  );
});

test('Steady Hand widens the net’s tug, and a school past the second is reported', () => {
  assert.equal(createFishAct({ band: 1.1, steady: 0.4 }).state.tugS, FISH_ACT.tugS * 1.5);
  assert.equal(
    createFishAct({ steady: 0.4 }).state.bandW,
    createFishAct({}).state.bandW,
    'the haul is the angler’s own',
  );
  const act = createFishAct({ rng: () => 0.5, gentle: true, schoolAt: () => 2 });
  act.tick(0.5, { held: true });
  runs(
    act,
    () => ({}),
    () => act.state.done,
  );
  assert.equal(act.report()?.school, 2);
});

test('the equipped tool is used first; one worn out leaves the work to a plain tool of the pack', () => {
  const plain = createForagingItem(GATHERING_TOOL.PickAxe);
  const pick = affixed(GATHERING_TOOL.PickAxe, [{ id: 'oreYield', value: 5 }]);
  const entity = { items: [plain, pick] };
  assert.equal(foragingToolIn(entity, GATHERING_TOOL.PickAxe), plain);
  equipItem(entity, pick);
  assert.equal(foragingToolIn(entity, GATHERING_TOOL.PickAxe), pick);
  pick.currentCondition = 0;
  assert.equal(foragingToolIn(entity, GATHERING_TOOL.PickAxe), plain);
  unequipItem(entity, pick);
  entity.items = [pick];
  assert.equal(foragingToolIn(entity, GATHERING_TOOL.PickAxe), null);
  // the Sickle and the Basket share a slot: the one asked for is the one answered
  const basket = createForagingItem(GATHERING_TOOL.Basket);
  const sickle = createForagingItem(GATHERING_TOOL.Sickle);
  const herbs = { items: [sickle, basket] };
  equipItem(herbs, basket);
  assert.deepEqual(
    [GATHERING_TOOL.Sickle, GATHERING_TOOL.Basket].map((template) => foragingToolIn(herbs, template)),
    [sickle, basket],
  );
});

test('a tool with affixes stops at nothing and stays in its slot; Long Wear leaves its share of the uses unspent; a plain one breaks', () => {
  const said = [];
  const away = registerPresenter({ hudText: (text) => said.push(text) });
  const tool = affixed(GATHERING_TOOL.Sickle, [{ id: 'longWear', value: 100 }], 2);
  const entity = wearing(tool);
  _setForagingRandomForTests(() => 0.51);
  wearForagingTool(tool, entity);
  assert.equal(tool.currentCondition, 2, 'half the uses are free at +100%');
  _setForagingRandomForTests(() => 0.49);
  wearForagingTool(tool, entity);
  assert.deepEqual([tool.currentCondition, said.length], [1, 0]);
  wearForagingTool(tool, entity);
  assert.deepEqual([tool.currentCondition, said.length, entity.items.includes(tool)], [0, 1, true]);
  assert.match(said[0], /worn out/);
  assert.notEqual(tool.equipSlot ?? null, null, 'still in its slot');
  wearForagingTool(tool, entity);
  assert.equal(tool.currentCondition, 0, 'and never less than nothing');
  const other = affixed(GATHERING_TOOL.Sickle, [{ id: 'toolYield', value: 5 }], 2);
  _setForagingRandomForTests(() => 0.99);
  wearForagingTool(other, wearing(other));
  assert.equal(other.currentCondition, 1, 'every use without Long Wear');
  const plain = { ...createForagingItem(GATHERING_TOOL.Sickle), currentCondition: 1 };
  const owner = wearing(plain);
  wearForagingTool(plain, owner);
  assert.deepEqual(owner.items, []);
  away();
});

test('one repair kit makes a tool with affixes whole, and only where the player names it', () => {
  const tool = affixed(GATHERING_TOOL.WoodAxe, [{ id: 'toolYield', value: 5 }], 0);
  const plain = { ...createForagingItem(GATHERING_TOOL.WoodAxe), currentCondition: 3 };
  const sword = { group: 'Weapons', templateIndex: 120, material: 0, currentCondition: 500, maxCondition: 1000 };
  const kit = mintFieldRepairKit();
  const pack = [kit, tool, plain, sword];
  wearing(tool);
  assert.deepEqual(repairKitTargets(kit, pack), [sword, tool], 'gear first, and no plain tool');
  assert.deepEqual(repairKitTargets({ ...kit, fieldKit: false, kitMetal: 7 }, pack), [tool], 'a kit of any metal');
  // with nothing else to mend the kit asks before it is spent on a tool, and a quick key keeps it
  const alone = [kit, tool];
  assert.equal(repairKitUse(kit, alone, { chooseTarget: true }).kind, 'chooseTarget');
  assert.equal(repairKitUse(kit, alone).refused, true);
  assert.equal(alone.length, 2);
  const done = useRepairKit(kit, alone, { target: tool });
  assert.deepEqual([done?.from, done?.to, tool.currentCondition, alone.length], [0, 100, tool.maxCondition, 1]);
  tool.currentCondition = 10;
  assert.equal(repairRefusal(tool), null, 'a smith takes it');
});

test('a worn piece that repairs objects mends the tools too, one in its slot as worn gear', () => {
  const worn = affixed(GATHERING_TOOL.WoodAxe, [{ id: 'toolYield', value: 5 }], 0);
  const plain = { ...createForagingItem(GATHERING_TOOL.PickAxe), currentCondition: 40 };
  const carried = { ...createForagingItem(GATHERING_TOOL.WoodAxe), currentCondition: 3 };
  const sword = { group: 'Weapons', templateIndex: 120, material: 0, currentCondition: 500, maxCondition: 1000 };
  wearing(worn);
  equipItem({ items: [plain] }, plain);
  const pack = [carried, sword, plain, worn];
  assert.equal(repairsObjectsTarget(pack), worn, 'the worn-out tool in its slot, before the pack');
  worn.currentCondition += repairsObjectsMend(worn);
  assert.equal(worn.currentCondition, 1, 'a tick gives a use back, and the tool works again');
  assert.equal(toolWorks(worn), true);
  worn.currentCondition = worn.maxCondition;
  assert.equal(repairsObjectsTarget(pack), plain, 'then the plain tool in its slot');
  plain.currentCondition = plain.maxCondition;
  assert.equal(repairsObjectsTarget(pack), carried, "then the pack's, the most worn first");
});

test('the character’s home takes the uses a worn repair gives a tool, and none without it', () => {
  const tool = { ...affixed(GATHERING_TOOL.WoodAxe, [{ id: 'toolYield', value: 5 }], 0), uid: 'b'.repeat(16) };
  const told = (/** @type {boolean} */ worn, /** @type {number} */ uses) =>
    ringMended({}, worn, tool, [tool.uid, uses]);
  assert.deepEqual(told(true, 1).rp, [[tool.uid, 1]]);
  assert.equal(told(false, 1).rp, undefined);
  assert.equal(told(true, tool.maxCondition + 1).rp, undefined, 'never past whole');
});

test('the character’s home lets a kit make such a tool whole, and no plain one', () => {
  const kit = { ...mintFieldRepairKit(), uid: 'a'.repeat(16) };
  const tool = { ...affixed(GATHERING_TOOL.WoodAxe, [{ id: 'toolYield', value: 5 }], 0), uid: 'b'.repeat(16) };
  const plain = { ...createForagingItem(GATHERING_TOOL.WoodAxe), currentCondition: 3, uid: 'c'.repeat(16) };
  const hands = { by: new Map([kit, tool, plain].map((piece) => [piece.uid, piece])), counts: new Map() };
  const book = { of: [[kit.uid, printOf(kit)]] };
  const mended = (/** @type {any} */ piece) => mendCaused(book, { uid: kit.uid, used: 1, on: [piece.uid] }, hands);
  assert.deepEqual(mended(tool)?.rp, [[tool.uid, tool.maxCondition]]);
  assert.equal(mended(plain), null);
});

test('Keen Eye: the compass marks the equipped tool’s own nodes from farther away, and no other’s', async () => {
  const t = await rig();
  const pick = affixed(GATHERING_TOOL.PickAxe, [{ id: 'keenEye', value: 150 }]);
  t.entity.items.push(pick);
  const reaches = () => {
    const marks = t.host
      .nodesOf(405, 150)
      .flatMap((node) => t.host.marks(node.local).map((m) => [m.profession, m.reach]));
    return Object.fromEntries(marks);
  };
  const plain = reaches();
  assert.equal(plain.mining, NODE_MARK_M);
  equipItem(t.entity, pick);
  const keen = reaches();
  assert.equal(keen.mining, NODE_MARK_M + 150);
  for (const [profession, reach] of Object.entries(keen)) if (profession !== 'mining') assert.equal(reach, NODE_MARK_M);
  t.host.dispose();
});
