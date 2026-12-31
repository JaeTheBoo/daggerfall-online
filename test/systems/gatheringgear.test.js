// The equipped gathering tools on the page (src/systems/gatheringGear.js): the word of the home on them kept for the next
// harvests and asked again after a change, the harvest that carries it, and the node that grew back, which stands for one
// harvest more. In the Bay and past it.
import { test, afterEach } from 'node:test';
import assert from 'node:assert/strict';

import { GATHERING_SLOT_BY_NAME, GATHERING_TOOL } from '../../src/characters/gatheringSlots.js';
import { REGROW_S, createNodeRegrowth } from '../../src/scenes/nodeRegrowth.js';
import { equipItem, unequipItem } from '../../src/systems/equip.js';
import { createForagingItem } from '../../src/systems/foraging/foragingInstall.js';
import {
  equippedTool,
  giftsForNode,
  onToolsChanged,
  rareSpawnShare,
  toolWordAt,
} from '../../src/systems/gatheringGear.js';
import { VOUCHER_KEEP_MS, setSpawnHome } from '../../src/systems/spawnHome.js';
import { MINE_ACT } from '../../src/net/professionLaw.js';
import { WOODS, rig, tick } from '../gatherRig.mjs';

const SLOT = GATHERING_SLOT_BY_NAME;
afterEach(() => setSpawnHome(null));

const toolOf = (template, affixes = []) => ({
  ...createForagingItem(template),
  ...(affixes.length ? { rarity: 'magic', affixes } : {}),
});
/** A home's session whose word on a slot's tool gives `codes[slot]`, its asks counted. */
function fakeHome(codes) {
  const home = {
    asked: /** @type {number[]} */ ([]),
    codes,
    askSpawns() {},
    vouch: async () => ({ ok: false, why: 'gone' }),
    async toolWord(slot) {
      home.asked.push(slot);
      const code = home.codes[slot];
      return code ? { ok: true, v: `${slot}.${code}.${home.asked.length}.sig` } : { ok: false, why: 'none' };
    },
  };
  return home;
}

test('the home’s word on an equipped tool: kept a while, asked again for another tool, and none for a tool that gives nothing', async () => {
  const pick = toolOf(GATHERING_TOOL.PickAxe, [{ id: 'oreYield', value: 12 }]);
  const better = toolOf(GATHERING_TOOL.PickAxe, [{ id: 'oreYield', value: 9 }]);
  const entity = { items: [pick, better] };
  const home = fakeHome({ [SLOT.GatheringPick]: 'o12' });
  setSpawnHome(home);
  assert.equal(await toolWordAt(entity, 'vein', 0), null, 'a tool in the pack has no word');
  equipItem(entity, pick);
  assert.equal(equippedTool(entity, SLOT.GatheringPick), pick);
  const word = await toolWordAt(entity, 'vein', 1000);
  assert.equal(word, `${SLOT.GatheringPick}.o12.1.sig`);
  assert.equal(
    await toolWordAt(entity, 'gemvein', 1000 + VOUCHER_KEEP_MS - 1),
    word,
    'one word for every node it works',
  );
  assert.equal(home.asked.length, 1);
  assert.notEqual(await toolWordAt(entity, 'vein', 1000 + VOUCHER_KEEP_MS), word, 'an old one is asked anew');
  // another tool, of which the home's save has not heard: its word is on the old one, and is neither sent nor kept
  equipItem(entity, better);
  assert.equal(await toolWordAt(entity, 'vein', 2000 + VOUCHER_KEEP_MS), null);
  home.codes[SLOT.GatheringPick] = 'o9';
  assert.match(String(await toolWordAt(entity, 'vein', 2000 + VOUCHER_KEEP_MS)), /\.o9\./);
  assert.equal(await toolWordAt(entity, 'tree', 1000), null, 'an empty slot');
  better.currentCondition = 0;
  assert.equal(await toolWordAt(entity, 'vein', 3000 + VOUCHER_KEEP_MS), null, 'worn to nothing');
  assert.deepEqual(giftsForNode(entity, 'vein'), {});
  const net = toolOf(GATHERING_TOOL.FishingNet, [{ id: 'toolSpawns', value: 10 }]);
  entity.items.push(net);
  assert.equal(rareSpawnShare(entity, 'haul'), 0);
  equipItem(entity, net);
  assert.equal(rareSpawnShare(entity, 'haul'), 0.1);
});

test('a change of the equipped tools is told once, and any other change of gear is not', () => {
  const axe = toolOf(GATHERING_TOOL.WoodAxe, [{ id: 'toolYield', value: 6 }]);
  const ring = { group: 'Jewellery', templateIndex: 133, stackCount: 1 };
  const entity = { items: [axe, ring] };
  let told = 0;
  onToolsChanged(entity, () => told++);
  equipItem(entity, ring);
  assert.equal(told, 0);
  equipItem(entity, axe);
  assert.equal(told, 1);
  equipItem({ items: [toolOf(GATHERING_TOOL.WoodAxe)] }, toolOf(GATHERING_TOOL.WoodAxe));
  assert.equal(told, 1, 'another’s tool');
  unequipItem(entity, axe);
  assert.equal(told, 2);
});

test('a node that grew back is said at once and stands again when its fall has played', () => {
  const said = [];
  const stood = [];
  const regrowth = createNodeRegrowth({ say: (text) => said.push(text), restand: (key) => stood.push(key) });
  regrowth.step(1);
  regrowth.grewBack('tree:1');
  assert.deepEqual([said.length, stood.length], [1, 0]);
  regrowth.step(REGROW_S - 0.1);
  assert.deepEqual(stood, []);
  regrowth.step(0.2);
  regrowth.step(10);
  assert.deepEqual(stood, ['tree:1']);
});

for (const [where, px, region] of [
  ['in the Bay', 405, 59],
  ['past the Bay', -120, 64],
]) {
  test(`a harvest ${where} carries the home’s word on the equipped tool`, async () => {
    const pick = toolOf(GATHERING_TOOL.PickAxe, [{ id: 'oreYield', value: 12 }]);
    const home = fakeHome({ [SLOT.GatheringPick]: 'o12' });
    setSpawnHome(home);
    const bodies = [];
    const t = await rig({
      px,
      answer: (body) => {
        bodies.push(body);
        return undefined;
      },
      extra: { pixelInfo: () => ({ climate: WOODS, region }) },
    });
    t.entity.items.push(pick);
    equipItem(t.entity, pick);
    const [vein, next] = t.host.nodesOf(px, 150).filter((node) => node.what === 'vein');
    const work = async (node) => {
      t.face(node);
      t.host.tick(0.016);
      assert.equal(t.host.press(), true);
      for (let i = 0; i < 4; i++) await tick();
      for (let i = 0; i < 12 && t.host.acting(); i++) {
        t.input.v = { held: false, attack: false, choice: false };
        t.host.tick(MINE_ACT.swingS + 0.01);
        t.input.v = { held: false, attack: true, choice: false };
        t.host.tick(0.001);
      }
      t.input.v = { held: false, attack: false, choice: false };
      for (let i = 0; i < 6; i++) await tick();
      for (const answer of t.gate.answers) answer(undefined);
      for (let i = 0; i < 6; i++) await tick();
    };
    await work(vein);
    assert.deepEqual([bodies[0].node, bodies[0].tool], [vein.key, `${SLOT.GatheringPick}.o12.1.sig`]);
    unequipItem(t.entity, pick);
    if (next) {
      await work(next);
      assert.equal(bodies.at(-1).tool, undefined, 'none for a tool in the pack');
    }
    t.host.dispose();
  });
}

test('a harvest answered `regrown` leaves its node untaken, and the page’s book lets it be harvested again', async () => {
  const t = await rig({
    answer: (body) => ({
      ok: true,
      data: { node: body.node, kind: body.kind, material: 'metal:iron', qty: 3, xp: 22, track: null, regrown: t.first },
    }),
  });
  t.first = true;
  const vein = t.host.nodesOf(405, 150).find((node) => node.what === 'vein');
  const ask = async () => {
    const asked = t.book.harvest({ node: vein.key, kind: 'ore', climate: WOODS, region: 59, act: {}, at: 0 });
    for (const answer of t.gate.answers.splice(0)) answer(undefined);
    return asked;
  };
  assert.equal((await ask()).ok, true);
  assert.equal(t.book.gone(vein.key, 'ore'), false);
  t.first = undefined;
  assert.equal((await ask()).ok, true);
  assert.equal(t.book.gone(vein.key, 'ore'), true);
  t.host.dispose();
});
