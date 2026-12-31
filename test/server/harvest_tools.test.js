// @ts-check
// An equipped gathering tool's part in a harvest at the service (server-account/src/harvestTool.js, professions.js
// harvestNode) and at the character's home (server/src/homeTools.js): the service counts what the home's signed word says
// and nothing else, a node that Rare spawns made richer takes no other tool's affixes, and a tree or a patch that grew back
// is harvested once more. In the Bay and past it.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { standService, T0 } from '../accountDb.mjs';
import { fakeJudge, judgeBound } from '../fakeJudge.mjs';
import { standHome } from '../homeHarness.mjs';
import { GATHERING_SLOT_BY_NAME, GATHERING_TOOL } from '../../src/characters/gatheringSlots.js';
import { CLIMATES, regionOfTheatre } from '../../src/formats/mapsTables.js';
import { GEM_VEIN, gemVeins } from '../../src/net/gemNodes.js';
import { utcDay } from '../../src/net/marksLaw.js';
import { haulKey, herbPatches, nodeKey, schoolCount, trees, veins } from '../../src/net/nodeLaw.js';
import { harvestXp, xpForRank } from '../../src/net/professionLaw.js';
import { SPAWN_VOUCH_LIFE_S, spawnSeed, spawnVoucher, spawnWindowOf } from '../../src/net/realm/spawnLaw.js';
import { toolWord, toolWordTrue } from '../../src/net/realm/toolWord.js';
import { createForagingItem } from '../../src/systems/foraging/foragingInstall.js';
import { forgetJudgedGround } from '../../server-account/src/pixelGround.js';
import { setJewelPart } from '../../server-account/src/jewelParts.js';
import { growsBack, nodeOfRow, takenNodes } from '../../server-account/src/harvestTool.js';

const KEY = 'vault-key-for-the-tool-harvests';
const NOW = utcDay(T0) * 86_400 + 4 * 3600;
const { d: DAY, w: HALF_HOUR } = spawnWindowOf(NOW * 1000);
const SLOT = GATHERING_SLOT_BY_NAME;
const PLACES = /** @type {const} */ ([
  ['in the Bay', 300, { climate: CLIMATES.Woodlands, region: 59, jungle: false }],
  ['past the Bay', -160, { climate: CLIMATES.Woodlands, region: regionOfTheatre(9), jungle: false }],
]);
const ROW = 210;
const GRIZZLY_BEAR = 4;

const realRandom = globalThis.crypto.getRandomValues.bind(globalThis.crypto);
/** Every one of the service's dice at its foot (`0`) or its top (`255`) while `fn` runs. @template T
 *  @param {number} byte @param {() => Promise<T>} fn */
async function steered(byte, fn) {
  globalThis.crypto.getRandomValues = /** @type {any} */ (
    (/** @type {any} */ array) =>
      array.byteLength === 4 ? (new Uint8Array(array.buffer, array.byteOffset, 4).fill(byte), array) : realRandom(array)
  );
  try {
    return await fn();
  } finally {
    globalThis.crypto.getRandomValues = realRandom;
  }
}

/** Runs `body` with the clock at NOW, and answers the lines the service logged of tools. @param {() => Promise<void>} body */
async function atNow(body) {
  const realNow = Date.now;
  const log = console.log;
  const said = /** @type {string[]} */ ([]);
  Date.now = () => NOW * 1000;
  console.log = (/** @type {unknown[]} */ ...words) => {
    if (String(words[0]).startsWith('tools:')) said.push(words.join(' '));
  };
  try {
    await body();
  } finally {
    Date.now = realNow;
    console.log = log;
    forgetJudgedGround();
  }
  return said;
}

/** The service with a judge that reads `ground` everywhere, and a gatherer of `rank` in every gathering craft.
 *  @param {any} ground */
async function stand(ground, rank = 60) {
  forgetJudgedGround();
  const service = await standService({ PROFESSIONS_OPEN: 'on', VAULT_KEY: KEY, ...judgeBound(fakeJudge(ground)) });
  for (const part of ['gemVeins', 'unknownGems']) await setJewelPart(service.env.DB, part, 'on', NOW, 'Admin');
  const raw = service.env.DB._raw;
  const who = await service.seated('Gatherer');
  for (const profession of ['mining', 'logging', 'herbalism', 'fishing', 'hunting'])
    raw
      .prepare(
        'INSERT INTO prof_tracks (player, char_id, profession, xp, spec50, spec100, updated_at) VALUES (?, ?, ?, ?, NULL, NULL, ?)',
      )
      .run(who.id, who.character, profession, xpForRank(rank), NOW);
  /** The home's word that the character has a tool of `gifts` in `slot`. @param {number} slot @param {any} gifts */
  const word = (slot, gifts, t = NOW - 5) => toolWord(KEY, who.id, who.character, slot, gifts, t);
  let requests = 0;
  /** @param {string} node @param {string} kind @param {any} [said] */
  const harvest = async (node, kind, said = {}) => {
    const { status, body } = await service.call(
      '/v1/prof/harvest',
      {
        character: who.character,
        node,
        kind,
        ...(node.startsWith('body') ? {} : { climate: ground.climate, region: ground.region }),
        act: {},
        at: NOW - 2,
        rid: `tool-${String(requests++).padStart(6, '0')}`,
        carry: true,
        held: 0,
        ...said,
      },
      who.secret,
    );
    return { status, ...body };
  };
  const taken = async () => (await service.call('/v1/prof/state', { character: who.character }, who.secret)).body.taken;
  return { service, raw, who, word, harvest, taken };
}

/** `count` nodes of the day's, one a pixel, from `left` on. @param {string} kind @param {any} ground @param {number} left
 *  @param {(ground: any) => any[]} nodesOf @param {(node: any) => boolean} fits @param {number} count */
function nodesFrom(kind, ground, left, nodesOf, fits, count) {
  const found = [];
  for (let x = left; found.length < count; x++) {
    assert.ok(x < left + 600, `${kind} enough on the land`);
    const node = nodesOf({ x, y: ROW, day: DAY, ...ground, confirmed: true }).find(fits);
    if (node) found.push({ ...node, x, key: nodeKey({ kind, x, y: ROW, day: DAY, slot: node.slot }) });
  }
  return found;
}

for (const [where, left, ground] of PLACES) {
  test(`Regrowth ${where}: a tree and a patch that grew back are harvested once more, and never a third time`, () =>
    atNow(async () => {
      const rig = await stand(ground);
      const [tree, plain] = nodesFrom('tree', ground, left, trees, (node) => node.tier <= 2, 2);
      const [patch] = nodesFrom('herb', ground, left, herbPatches, (node) => node.tier === 1, 1);
      for (const [node, kind, slot] of /** @type {[any, string, number][]} */ ([
        [tree, 'logs', SLOT.GatheringAxe],
        [patch, 'herbs', SLOT.GatheringHerbs],
      ])) {
        const tool = await rig.word(slot, { regrowth: 12 });
        const first = await steered(0, () => rig.harvest(node.key, kind, { tool }));
        assert.equal(first.status, 200, JSON.stringify(first));
        assert.equal(first.regrown, true);
        assert.ok(!(await rig.taken()).includes(`${node.key}|${kind}`), 'it stands for a page that reads the day');
        const second = await steered(0, () => rig.harvest(node.key, kind, { tool }));
        assert.equal(second.status, 200, JSON.stringify(second));
        assert.equal(second.node, node.key, 'the node’s own name, whatever its row is');
        assert.equal(second.regrown, undefined, 'a second harvest never grows back');
        assert.ok(second.qty >= 1 && second.xp > 0, 'a whole harvest of its own');
        assert.deepEqual(
          (await rig.taken()).filter((/** @type {string} */ said) => said === `${node.key}|${kind}`).length,
          1,
        );
        assert.equal((await rig.harvest(node.key, kind, { tool })).error, 'node-taken');
      }
      const once = await steered(0, () => rig.harvest(plain.key, 'logs'));
      assert.equal(once.regrown, undefined, 'no tool, no regrowth');
      assert.equal((await rig.harvest(plain.key, 'logs')).error, 'node-taken');
      const late = nodesFrom('tree', ground, left + 100, trees, (node) => node.tier <= 2, 1)[0];
      const unlucky = await steered(255, async () =>
        rig.harvest(late.key, 'logs', { tool: await rig.word(SLOT.GatheringAxe, { regrowth: 12 }) }),
      );
      assert.equal(unlucky.regrown, undefined, 'a chance, not a promise');
    }));

  test(`a tool’s word ${where}: the yield it signs is counted, and a word that does not hold gives nothing and is logged`, async () => {
    const said = await atNow(async () => {
      const rig = await stand(ground);
      const ore = nodesFrom('vein', ground, left, veins, (node) => node.tier <= 3, 7);
      const mine = (/** @type {any} */ node, /** @type {any} */ tool) =>
        steered(0, () => rig.harvest(node.key, 'ore', tool === null ? {} : { tool }));
      const plain = (await mine(ore[0], null)).qty;
      const gifts = { oreYield: 20 };
      assert.equal((await mine(ore[1], await rig.word(SLOT.GatheringPick, gifts))).qty, plain + 1);
      const wrong = [
        await rig.word(SLOT.GatheringAxe, { toolYield: 20 }),
        await rig.word(SLOT.GatheringPick, gifts, NOW - SPAWN_VOUCH_LIFE_S - 60),
        String(await rig.word(SLOT.GatheringPick, gifts)).replace('o20', 'o90'),
        await toolWord(KEY, rig.who.id, 'another-character', SLOT.GatheringPick, gifts, NOW - 5),
        { oreYield: 90 },
      ];
      for (const [index, tool] of wrong.entries()) {
        const answer = await mine(ore[2 + index], tool);
        assert.equal(answer.status, 200, 'the harvest goes on');
        assert.equal(answer.qty, plain, `word ${index}`);
      }
    });
    assert.deepEqual(
      said.map((line) => /** @type {any} */ (/\((.*)\)/.exec(line))[1]),
      ['another tool', 'stale', 'unsigned', 'unsigned', 'unsigned'],
    );
  });

  test(`Rare spawns ${where}: a node of a richer roll takes a tool’s affixes only with as much Rare spawns`, () =>
    atNow(async () => {
      const rig = await stand(ground);
      const rolled = [];
      for (let x = left; rolled.length < 3; x++) {
        const seed = /** @type {number} */ (await spawnSeed(KEY, rig.who.character, x, ROW, DAY, HALF_HOUR));
        const place = { x, y: ROW, day: DAY, seed, ...ground, confirmed: true, rareShare: 0.35 };
        const node = veins(place).find((vein) => vein.tier <= 4);
        if (!node) continue;
        const roll = { x, y: ROW, d: DAY, w: HALF_HOUR, made: 0, s: [0, 35, 0] };
        const v = await spawnVoucher(KEY, rig.who.id, rig.who.character, roll, NOW - 5);
        rolled.push({ ...node, key: nodeKey({ kind: 'vein', x, y: ROW, day: DAY, slot: node.slot, w: HALF_HOUR }), v });
      }
      const qty = async (/** @type {any} */ node, /** @type {any} */ gifts) => {
        const tool = gifts && (await rig.word(SLOT.GatheringPick, gifts));
        const answer = await steered(0, () => rig.harvest(node.key, 'ore', { v: node.v, ...(tool ? { tool } : {}) }));
        assert.equal(answer.status, 200, JSON.stringify(answer));
        assert.equal(answer.material, node.material, 'the richer roll’s own ore');
        return answer.qty;
      };
      const plain = await qty(rolled[0], null);
      assert.equal(
        await qty(rolled[1], { oreYield: 20, toolSpawns: 35 }),
        plain + 1,
        'the tool the roll was made with',
      );
      assert.equal(await qty(rolled[2], { oreYield: 20, toolSpawns: 20 }), plain, 'another put in its place');
    }));

  test(`a net ${where}: its third school is a school only for a net that stands one, and a Shoal is one fish more`, () =>
    atNow(async () => {
      const rig = await stand(ground);
      const share = 0.35;
      const withThird = Array.from({ length: 200 }, (_, step) => left + step).filter(
        (x) => schoolCount(x, ROW, DAY, share) === 3,
      );
      let hauls = 0;
      const cast = async (/** @type {number} */ x, /** @type {any} */ gifts, /** @type {number} */ school) => {
        const id = String(hauls++).padStart(12, '0');
        const tool = gifts && (await rig.word(SLOT.GatheringNet, gifts));
        const node = haulKey({ x, y: ROW, day: DAY, id });
        const answer = await steered(255, () =>
          rig.harvest(node, 'fish', { act: { school }, ...(tool ? { tool } : {}) }),
        );
        assert.equal(answer.status, 200, JSON.stringify(answer));
        return answer.qty;
      };
      const [x] = withThird;
      const bare = await cast(x, null, 7);
      assert.equal(await cast(x, null, 2), bare, 'two schools without the affix');
      assert.equal(await cast(x, { toolSpawns: 35 }, 2), bare + 1);
      assert.equal(await cast(x, null, 0), bare + 1);
      const shoal = (/** @type {number} */ school) =>
        steered(0, async () =>
          rig.harvest(haulKey({ x, y: ROW, day: DAY, id: String(hauls++).padStart(12, '0') }), 'fish', {
            act: { school },
            tool: await rig.word(SLOT.GatheringNet, { shoal: 80 }),
          }),
        );
      const [none, one] = [await shoal(7), await shoal(1)];
      assert.equal(one.qty - none.qty, 2, 'the school’s fish and the Shoal’s');
    }));
}

test('a knife: a Butcher’s Cut is one meat more, and Rare Finds makes a plain pelt a clean one, never a torn one', () =>
  atNow(async () => {
    const rig = await stand(PLACES[0][2]);
    let bodies = 0;
    const skin = async (/** @type {any} */ act, /** @type {any} */ gifts, byte = 0) => {
      const node = `body:${DAY}:${String(bodies++).padStart(12, '0')}`;
      const tool = gifts && (await rig.word(SLOT.GatheringKnife, gifts));
      const answer = await steered(byte, () =>
        rig.harvest(node, 'hide', { foe: GRIZZLY_BEAR, act, ...(tool ? { tool } : {}) }),
      );
      assert.equal(answer.status, 200, JSON.stringify(answer));
      return answer;
    };
    assert.equal((await skin({}, null)).extraQty, 1);
    assert.equal((await skin({}, { butchersCut: 60 })).extraQty, 2);
    assert.equal((await skin({}, { butchersCut: 60 }, 255)).extraQty, 1);
    const xp = (/** @type {boolean} */ clean) => harvestXp(2, 60, clean);
    assert.equal((await skin({}, null)).xp, xp(false));
    assert.equal((await skin({}, { toolFinds: 35 })).xp, xp(true));
    assert.equal((await skin({ torn: true }, { toolFinds: 35 })).xp, xp(false));
    assert.equal((await skin({}, { toolFinds: 35 }, 255)).xp, xp(false));
  }));

test('a Sickle’s Rare Finds is a second, rarer herb', () =>
  atNow(async () => {
    const [, left, ground] = PLACES[1];
    const rig = await stand(ground);
    const [bare, patch] = nodesFrom('herb', ground, left, herbPatches, (node) => node.tier === 1, 2);
    assert.equal((await steered(0, () => rig.harvest(bare.key, 'herbs'))).extra, undefined);
    const tool = await rig.word(SLOT.GatheringHerbs, { toolFinds: 35 });
    const found = await steered(0, () => rig.harvest(patch.key, 'herbs', { tool }));
    assert.match(found.extra, /^herb:/);
    assert.notEqual(found.extra, found.material);
  }));

for (const [where, left, region] of /** @type {[string, number, number][]} */ ([
  ['in the Bay', 200, 1],
  ['past the Bay', -160, regionOfTheatre(3)],
]))
  test(`a Pick-Axe’s Gem Yield ${where} is more low gems of the vein, and never a second of its own`, () =>
    atNow(async () => {
      const ground = { climate: CLIMATES.Mountain, region, jungle: false };
      const rig = await stand(ground);
      const [vein, richer] = nodesFrom(GEM_VEIN, ground, left, gemVeins, (node) => node.quality.id === 'sparse', 2);
      const bare = await steered(0, () => rig.harvest(vein.key, 'ore'));
      assert.deepEqual([bare.qty, bare.extraQty], [1, 1]);
      const tool = await rig.word(SLOT.GatheringPick, { gemYield: 40 });
      const gems = await steered(0, () => rig.harvest(richer.key, 'ore', { tool }));
      assert.match(gems.extra, /^gem:/);
      assert.deepEqual([gems.qty, gems.extraQty], [1, 2]);
    }));

test('only a tree and a herb patch can grow back, and never an Amber Tree', () => {
  const kinds = ['tree', 'herb', 'ambertree', 'vein', 'boulder', 'dvein', GEM_VEIN, 'haul', 'body'];
  assert.deepEqual(kinds.filter(growsBack), ['tree', 'herb']);
});

test('the day’s nodes as a page reads them: one that grew back stands until its second harvest', () => {
  const row = (/** @type {string} */ node, regrown = 0) => ({ node, kind: 'logs', regrown });
  assert.deepEqual(takenNodes([row('tree:1'), row('tree:2', 1), row('tree:3', 1), row('tree:3+')]), [
    'tree:1|logs',
    'tree:3|logs',
  ]);
  assert.equal(nodeOfRow('tree:3+'), 'tree:3');
  assert.equal(nodeOfRow('tree:3'), 'tree:3');
});

test('a home signs what the equipped tool gives by the save it holds, and rolls with its Rare spawns', async () => {
  const pick = {
    ...createForagingItem(GATHERING_TOOL.PickAxe),
    rarity: 'rare',
    affixes: [
      { id: 'oreYield', value: 12 },
      { id: 'toolSpawns', value: 20 },
      { id: 'steadyHand', value: 25 },
    ],
  };
  const forged = {
    ...createForagingItem(GATHERING_TOOL.WoodAxe),
    rarity: 'magic',
    affixes: [{ id: 'toolYield', value: 90 }],
  };
  const items = [
    { ...pick, equipSlot: SLOT.GatheringPick },
    { ...forged, equipSlot: SLOT.GatheringAxe },
  ];
  const home = await standHome(null, { items });
  const ask = async (/** @type {any} */ frame) => {
    await home.send({ t: 'tool', ...frame });
    return home.ws.last('tooled');
  };
  const signed = await ask({ q: 1, s: SLOT.GatheringPick });
  assert.deepEqual((await toolWordTrue(home.env.VAULT_KEY, home.home.held.player, home.a.character, signed.v))?.gifts, {
    toolSpawns: 20,
    oreYield: 12,
  });
  assert.deepEqual(
    await ask({ q: 2, s: SLOT.GatheringAxe }),
    { t: 'tooled', q: 2, why: 'none' },
    'a value no tool rolls',
  );
  assert.deepEqual(await ask({ q: 3, s: SLOT.GatheringNet }), { t: 'tooled', q: 3, why: 'none' });
  assert.deepEqual(await ask({ q: 4, s: 3 }), { t: 'tooled', q: 4, why: 'shape' });
});
