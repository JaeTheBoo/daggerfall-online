// @ts-check
// A gem vein's and an Amber Tree's harvest at the service (server-account/src/gemHarvest.js, professions.js
// harvestNode): the gem the node's own law names, its extras, the experience of the gatherer's own tier, and the
// Unknown Gem with its record. A node only on ground the judge read, taken once, a request
// asked twice answered the same. The two switches, and an ore vein's gems while gem veins are shut. In the Bay and past.
import { mock, test } from 'node:test';
import assert from 'node:assert/strict';

import worker from '../../server-account/src/index.js';
import { standService, T0 } from '../accountDb.mjs';
import { freshSave } from '../realmSeat.mjs';
import { fakeJudge, judgeBound } from '../fakeJudge.mjs';
import {
  AMBER_TREE,
  DEEP_GEM_VEIN,
  GEM_VEIN,
  amberTrees,
  dungeonGemVein,
  gemVeinCount,
  gemVeins,
} from '../../src/net/gemNodes.js';
import { UNKNOWN_GEM_TYPES, VEIN_LOW_GEMS, gemXpTier, gradeOdds } from '../../src/net/gemVeins.js';
import { TREE_YIELD, dungeonNodeKey, nodeKey, veins } from '../../src/net/nodeLaw.js';
import { GEM_PROSPECTOR, GEM_SURVEYOR } from '../../src/net/miningPerks.js';
import { harvestXp, xpForRank } from '../../src/net/professionLaw.js';
import { PINE_WOOD } from '../../src/net/commonDraws.js';
import { utcDay } from '../../src/net/marksLaw.js';
import { CLIMATES, regionOfTheatre } from '../../src/formats/mapsTables.js';
import { forgetJudgedGround } from '../../server-account/src/pixelGround.js';
import { setJewelPart } from '../../server-account/src/jewelParts.js';
import { GEM_SWITCHES_KEEP_S, gemSwitches } from '../../server-account/src/gemHarvest.js';
import { judgeGemRecords } from '../../server-account/src/gemRecords.js';
import { UNKNOWN_GEM_TEMPLATE_BASE } from '../../src/net/unknownGemLaw.js';
import { judgeSave, ledgerPieces } from '../../server-account/src/judge.js';
import { DUPE_GRACE_S } from '../../server-account/src/ledger.js';
import { specialGemById } from '../../src/net/specialGemLaw.js';
import { setGemValue } from '../../src/systems/specialGems/setGems.js';
import { mintSpecialGem, mintUnknownGem } from '../../src/systems/gems.js';
import { FIRM_NODES } from '../../src/net/firmament/firmamentTree.js';
import { seededRng } from '../../src/systems/wind/wind.js';
import { packTree, pathTo, treeStats, yieldPct } from '../../src/net/firmament/firmamentLaw.js';

const NOW = utcDay(T0) * 86_400 + 4 * 3600;
const DAY = utcDay(NOW);
const SKYRIM = regionOfTheatre(3);
const CYRODIIL = regionOfTheatre(9);
const DRAGONTAIL = 1;
/** Dice that all fall at nothing, so a vein that may give an Unknown Gem gives one. */
const SURE = () => 0;
/** A dungeon's ground past the Bay, for ids from RUINS on. */
const RUINS = 0x80000;
const RUIN_GROUND = { climate: CLIMATES.Woodlands, region: CYRODIIL };

const PLACES = /** @type {const} */ ([
  [
    'in the Bay',
    { left: 200, top: 100 },
    { climate: CLIMATES.Mountain, region: DRAGONTAIL, jungle: false },
    { climate: CLIMATES.Woodlands, region: DRAGONTAIL, jungle: false },
  ],
  [
    'past the Bay',
    { left: -160, top: 620 },
    { climate: CLIMATES.Mountain, region: SKYRIM, jungle: false },
    { climate: CLIMATES.Woodlands, region: CYRODIIL, jungle: false },
  ],
]);

/** Runs `body` with the clock at NOW. @param {() => Promise<void>} body */
async function atNow(body) {
  const realNow = Date.now;
  Date.now = () => NOW * 1000;
  try {
    await body();
  } finally {
    Date.now = realNow;
    forgetJudgedGround();
  }
}

/** Runs `body` with the service's dice drawn from `rolls`, the same each time. @template T
 *  @param {() => number} rolls @param {() => Promise<T>} body @returns {Promise<T>} */
async function withDice(rolls, body) {
  const dice = mock.method(globalThis.crypto, 'getRandomValues', (/** @type {Uint8Array} */ bytes) =>
    bytes.set(Array.from(bytes, () => Math.floor(rolls() * 256))),
  );
  try {
    return await body();
  } finally {
    dice.mock.restore();
  }
}

/**
 * The service with a judge that reads `ground` everywhere, `parts` set on the switches, and a gatherer of `rank` in
 * Mining and Logging. @param {any} ground
 * @param {{ parts?: Record<string, string | number>, rank?: number, env?: object, down?: boolean }} [setting]
 */
async function stand(ground, { parts = {}, rank = 40, env = {}, down = false } = {}) {
  forgetJudgedGround();
  const judge = fakeJudge(ground, { down, dungeons: (id) => (id >= RUINS ? RUIN_GROUND : null) });
  const service = await standService({ PROFESSIONS_OPEN: 'on', ...judgeBound(judge), ...env });
  for (const [part, value] of Object.entries(parts))
    assert.ok(await setJewelPart(service.env.DB, part, value, NOW, 'Admin'));
  const raw = service.env.DB._raw;
  const gatherer = await service.seated('Gatherer');
  for (const profession of ['mining', 'logging'])
    raw
      .prepare(
        'INSERT INTO prof_tracks (player, char_id, profession, xp, spec50, spec100, updated_at) VALUES (?, ?, ?, ?, NULL, NULL, ?)',
      )
      .run(gatherer.id, gatherer.character, profession, xpForRank(rank), NOW);
  let requests = 0;
  /** A harvest of node `key` on `where`. @param {string} key @param {{ climate: number, region: number }} where @param {object} [said] */
  const harvest = (key, where, said = {}) =>
    service.call(
      '/v1/prof/harvest',
      {
        character: gatherer.character,
        node: key,
        kind: key.startsWith(AMBER_TREE) ? 'logs' : 'ore',
        climate: where.climate,
        region: where.region,
        act: {},
        at: NOW - 2,
        rid: `gem-${String(requests++).padStart(6, '0')}`,
        carry: true,
        held: 0,
        ...said,
      },
      gatherer.secret,
    );
  return { service, raw, gatherer, harvest };
}

/** Every pixel of a block of the land, with the nodes `nodesOf` stands on it, until `count` nodes are found.
 *  @template Node @param {{ left: number, top: number }} corner @param {string} kind @param {any} ground
 *  @param {(ground: any) => Node[]} nodesOf @param {number} count @returns {(Node & { key: string })[]} */
function nodesNear({ left, top }, kind, ground, nodesOf, count) {
  const found = [];
  for (let index = 0; found.length < count; index++) {
    assert.ok(index < 5000, 'nodes enough on the land');
    const pixel = { x: left + (index % 70), y: top + Math.floor(index / 70) };
    for (const node of nodesOf({ ...pixel, day: DAY, ...ground, confirmed: true }))
      found.push({ ...node, key: nodeKey({ kind, ...pixel, day: DAY, slot: /** @type {any} */ (node).slot }) });
  }
  return found.slice(0, count);
}

for (const [where, corner, mountain, wood] of PLACES) {
  test(`a gem vein ${where}: one gem of its region, low gems beside it, the rank's own experience, and once`, () =>
    atNow(async () => {
      const rank = 60;
      const rig = await stand(mountain, { rank });
      const found = nodesNear(corner, GEM_VEIN, mountain, gemVeins, 12);
      let given = 0;
      for (const vein of found) {
        const { status, body } = await rig.harvest(vein.key, mountain);
        assert.equal(status, 200, JSON.stringify(body));
        assert.match(body.material, new RegExp(`^gem:(?:(?:chipped|flawed|flawless|perfect)-)?${vein.gem}$`));
        assert.equal(body.qty, 1, 'one gem a vein');
        assert.match(body.extra, new RegExp(`^gem:(?:chipped|flawed)-${vein.gem}$`));
        const row = rig.raw.prepare('SELECT * FROM node_harvests WHERE node = ?').get(vein.key);
        assert.equal(row.profession, 'mining');
        assert.equal(row.extra_qty, vein.quality.extras + VEIN_LOW_GEMS);
        assert.equal(row.xp, harvestXp(gemXpTier(rank), rank, false));
        if (body.unknownGem) given++;
      }
      assert.equal((await rig.harvest(found[0].key, mountain)).body.error, 'node-taken');
      assert.equal(
        rig.raw.prepare('SELECT COUNT(*) AS count FROM gem_records').get().count,
        given,
        'a record for each Unknown Gem, and none without',
      );
    }));

  test(`a vein ${where} that a Gem Prospector alone finds is a Gem Prospector's alone to mine`, () =>
    atNow(async () => {
      const rig = await stand(mountain, { rank: 60 });
      const prospected = { ...mountain, prospector: true };
      const everyone = new Set(nodesNear(corner, GEM_VEIN, mountain, gemVeins, 40).map(({ key }) => key));
      const own = nodesNear(corner, GEM_VEIN, prospected, gemVeins, 40).find(({ key }) => !everyone.has(key));
      assert.ok(own);
      assert.equal((await rig.harvest(own.key, mountain)).body.error, 'bad-node', 'no such vein for another miner');
      rig.raw
        .prepare("UPDATE prof_tracks SET spec50 = ? WHERE player = ? AND profession = 'mining'")
        .run(GEM_PROSPECTOR, rig.gatherer.id);
      const mined = await rig.harvest(own.key, mountain);
      assert.equal(mined.status, 200, JSON.stringify(mined.body));
      assert.match(mined.body.material, new RegExp(`${own.gem}$`));
    }));

  test(`a Gem Surveyor's gem ${where} is of the best grades on rolls that give another miner a plain one`, () =>
    atNow(async () => {
      const rank = 100;
      const grades = [];
      for (const perk of [null, GEM_SURVEYOR]) {
        const rig = await stand(mountain, { rank, parts: { unknownGems: 'off' } });
        rig.raw
          .prepare("UPDATE prof_tracks SET spec100 = ? WHERE player = ? AND profession = 'mining'")
          .run(perk, rig.gatherer.id);
        const vein = nodesNear(corner, GEM_VEIN, mountain, gemVeins, 40).find(({ quality }) => quality.id === 'sparse');
        assert.ok(vein);
        // a roll under the best two grades' share for anyone, and within it once that share is twice as great
        const odds = gradeOdds(vein.quality, rank);
        const plain = (odds[0] + odds[1] + odds[2]) / odds.reduce((sum, chance) => sum + chance, 0);
        const mined = await withDice(() => plain - 0.01, () => rig.harvest(vein.key, mountain));
        assert.equal(mined.status, 200, JSON.stringify(mined.body));
        grades.push(mined.body.material.replace(vein.gem, ''));
      }
      assert.deepEqual(grades, ['gem:', 'gem:flawless-']);
    }));

  test(`an Amber Tree ${where}: its Pine logs with its Amber beside them, in Logging`, () =>
    atNow(async () => {
      const rig = await stand(wood, { parts: { unknownGems: 'off' } });
      const [sure, ...rest] = nodesNear(corner, AMBER_TREE, wood, amberTrees, 7);
      for (const tree of rest) {
        const { status, body } = await rig.harvest(tree.key, wood);
        assert.equal(status, 200, JSON.stringify(body));
        assert.equal(body.material, PINE_WOOD);
        assert.ok(body.qty >= TREE_YIELD[0] && body.qty <= TREE_YIELD[1] * 2, `${body.qty} logs`);
        assert.match(body.gem, /^gem:(?:(?:chipped|flawed|flawless|perfect)-)?amber$/);
        assert.equal(body.extraQty ?? 0, tree.quality.extras, "a tree's quality alone adds Amber");
        assert.equal(
          rig.raw.prepare('SELECT profession FROM node_harvests WHERE node = ?').get(tree.key).profession,
          'logging',
        );
        assert.equal(body.unknownGem, undefined, 'none while its switch is off');
      }
      const felled = await withDice(SURE, () => rig.harvest(sure.key, wood));
      assert.equal(felled.status, 200, JSON.stringify(felled.body));
      assert.equal(felled.body.unknownGem, undefined, 'none from a tree that would hold one for certain');
    }));

  test(`${where}, a richer vein or Amber Tree is refused below its rank and given at it`, () =>
    atNow(async () => {
      for (const [quality, rank] of /** @type {[string, number][]} */ ([
        ['plentiful', 25],
        ['bountiful', 55],
      ])) {
        for (const [kind, ground, nodesOf] of /** @type {[string, any, (ground: any) => any[]][]} */ ([
          [GEM_VEIN, mountain, gemVeins],
          [AMBER_TREE, wood, amberTrees],
        ])) {
          const node = nodesNear(corner, kind, ground, nodesOf, 120).find((one) => one.quality.id === quality);
          assert.ok(node, `a ${quality} ${kind}`);
          const answerAt = async (/** @type {number} */ held) =>
            (await (await stand(ground, { rank: held })).harvest(node.key, ground)).body;
          assert.equal((await answerAt(rank - 1)).error, 'prof-rank', `${quality} ${kind} at ${rank - 1}`);
          assert.equal((await answerAt(rank)).error, undefined, `${quality} ${kind} at ${rank}`);
        }
      }
    }));
}

/** A Firmament of every star that raises what mining and logging give. */
function yieldTree() {
  const tree = { start: 'st.start', keys: /** @type {string[]} */ ([]) };
  for (const [key, { stats }] of FIRM_NODES)
    if (stats?.['yield.mining'] || stats?.['yield.logging']) tree.keys.push(...pathTo(tree, key));
  return tree;
}

test("a gem vein gives one gem whatever the gatherer's Firmament, and an Amber Tree's logs follow it", () =>
  atNow(async () => {
    const [, corner, mountain, wood] = PLACES[1];
    const tree = yieldTree();
    assert.ok(yieldPct(treeStats(tree), 'mining') >= 20, 'a sky that would give a second gem in five veins');
    /** What 20 nodes gave, under `sky` or none. @param {any} ground @param {string} kind @param {(ground: any) => any[]} nodesOf @param {string} sky */
    const given = async (ground, kind, nodesOf, sky) => {
      const rig = await stand(ground, { parts: { unknownGems: 'off' }, rank: 60, env: { FIRMAMENT_OPEN: 'on' } });
      rig.raw
        .prepare('INSERT INTO firmament (player, char_id, tree, updated_at) VALUES (?, ?, ?, 1)')
        .run(rig.gatherer.id, rig.gatherer.character, sky);
      const counts = [];
      for (const node of nodesNear(corner, kind, ground, nodesOf, 20))
        counts.push((await rig.harvest(node.key, ground)).body.qty);
      return counts;
    };
    assert.deepEqual(await given(mountain, GEM_VEIN, gemVeins, packTree(tree)), Array(20).fill(1));
    const sum = (/** @type {number[]} */ counts) => counts.reduce((total, count) => total + count, 0);
    const [plain, raised] = [
      await given(wood, AMBER_TREE, amberTrees, ''),
      await given(wood, AMBER_TREE, amberTrees, packTree(tree)),
    ];
    assert.ok(sum(raised) > sum(plain), `${sum(raised)} logs over ${sum(plain)}`);
  }));

test('the Gatherer affix gives one more log of a tree now and then, never past its most, and never a second gem of a vein', () =>
  atNow(async () => {
    const [, corner, mountain, wood] = PLACES[1];
    const TREES = 150;
    /** What `count` nodes gave to a report that names `gatherer`, the service's dice the same for the same node.
     *  @param {any} ground @param {string} kind @param {(ground: any) => any[]} nodesOf @param {number} count @param {number} gatherer */
    const given = async (ground, kind, nodesOf, count, gatherer) => {
      const rig = await stand(ground, { parts: { unknownGems: 'off' }, rank: 60 });
      const counts = [];
      for (const [index, node] of nodesNear(corner, kind, ground, nodesOf, count).entries()) {
        const { body } = await withDice(seededRng(index + 1), () => rig.harvest(node.key, ground, { act: { gatherer } }));
        counts.push(body.qty);
      }
      return counts;
    };
    const plain = await given(wood, AMBER_TREE, amberTrees, TREES, 0);
    const more = (await given(wood, AMBER_TREE, amberTrees, TREES, 1000)).map((logs, index) => logs - plain[index]);
    const extra = more.filter((logs) => logs === 1).length;
    assert.ok(
      more.every((logs) => logs === 0 || logs === 1),
      'one more, or none',
    );
    assert.ok(extra > TREES * 0.12 && extra < TREES * 0.4, `${extra} of ${TREES}, about one in four`);
    assert.deepEqual(await given(mountain, GEM_VEIN, gemVeins, 25, 1000), Array(25).fill(1));
  }));

test("a dungeon's Diamond vein: worked in the dungeon the judge reads, never in one it does not know", () =>
  atNow(async () => {
    const known = (/** @type {number} */ from) =>
      Array.from({ length: 500 }, (_, index) => from + index).find((dungeon) =>
        dungeonGemVein({ dungeon, day: DAY, confirmed: true }),
      );
    const rig = await stand(PLACES[1][2]);
    const ruin = /** @type {number} */ (known(RUINS));
    const { status, body } = await rig.harvest(
      dungeonNodeKey(DEEP_GEM_VEIN, { dungeon: ruin, day: DAY, slot: 0 }),
      RUIN_GROUND,
    );
    assert.equal(status, 200, JSON.stringify(body));
    assert.match(body.material, /^gem:(?:(?:chipped|flawed|flawless|perfect)-)?diamond$/);
    const unread = /** @type {number} */ (known(5000));
    assert.equal(
      (await rig.harvest(dungeonNodeKey(DEEP_GEM_VEIN, { dungeon: unread, day: DAY, slot: 0 }), RUIN_GROUND)).body
        .error,
      'bad-node',
    );
  }));

test('a gem node stands on read ground alone: past the count, on ground the judge cannot read, and on another ground than the one read, it is no node', () =>
  atNow(async () => {
    const [, corner, mountain] = PLACES[1];
    const [vein] = nodesNear(corner, GEM_VEIN, mountain, gemVeins, 1);
    const rig = await stand(mountain);
    const [, x, y] = vein.key.split(':').map(Number);
    const past = gemVeinCount({ x, y, day: DAY, ...mountain, confirmed: true });
    assert.equal(
      (await rig.harvest(nodeKey({ kind: GEM_VEIN, x, y, day: DAY, slot: past }), mountain)).body.error,
      'bad-node',
    );
    assert.equal((await rig.harvest(vein.key, { ...mountain, climate: CLIMATES.Desert })).body.error, 'prof-pixel');
    assert.equal((await rig.harvest(vein.key, mountain, { kind: 'logs' })).status, 400);
    const blind = await stand(mountain, { down: true });
    assert.equal((await blind.harvest(vein.key, mountain)).body.error, 'bad-node');
  }));

test('an Unknown Gem: its record its own, the same gem to a request asked twice, and none to a page that carries no goods', () =>
  atNow(async () => {
    const [, corner, mountain] = PLACES[0];
    const rig = await stand(mountain);
    const [first, second] = nodesNear(corner, GEM_VEIN, mountain, gemVeins, 2);
    const plain = await withDice(SURE, () => rig.harvest(first.key, mountain, { carry: false, held: undefined }));
    assert.equal(plain.status, 200, JSON.stringify(plain.body));
    assert.equal(plain.body.unknownGem, undefined);
    const found = await withDice(SURE, () => rig.harvest(second.key, mountain, { rid: 'gem-again-1' }));
    const { type, id } = found.body.unknownGem;
    assert.ok(UNKNOWN_GEM_TYPES.includes(type));
    assert.match(id, /^[0-9a-f]{16}$/);
    const record = { ...rig.raw.prepare('SELECT * FROM gem_records').get() };
    assert.deepEqual(record, {
      id,
      kind: 'unknown',
      type,
      source: second.key,
      player: rig.gatherer.id,
      char_id: rig.gatherer.character,
      found_at: NOW,
      spent_at: null,
      gem: null,
    });
    const again = await rig.harvest(second.key, mountain, { rid: 'gem-again-1' });
    assert.deepEqual(again.body.unknownGem, { type, id });
    assert.equal(rig.raw.prepare('SELECT COUNT(*) AS count FROM gem_records').get().count, 1);
  }));

test("a save's Unknown Gems are held to their records: true ones pass; an id never written, another type, a spent one and a second of the same are named", async () => {
  const service = await standService();
  const { _raw: raw } = service.env.DB;
  const record = raw.prepare(
    "INSERT INTO gem_records (id, kind, type, source, player, char_id, found_at, spent_at) VALUES (?, 'unknown', ?, 'gemvein:1:1:1:0', 'someone', 'r1', ?, ?)",
  );
  record.run('a'.repeat(16), 'weapon', NOW, null);
  record.run('b'.repeat(16), 'accessory', NOW, null);
  record.run('c'.repeat(16), 'armour', NOW, NOW);
  const gem = (/** @type {string} */ letter, /** @type {number} */ type) => ({
    id: letter.repeat(16),
    t: UNKNOWN_GEM_TEMPLATE_BASE + type,
  });
  const named = async (/** @type {any[]} */ gems, nowS = NOW) =>
    (await judgeGemRecords(service.env.DB, gems, nowS)).map((finding) => [finding.code, finding.at[0]]);
  assert.deepEqual(await named([gem('a', 0), gem('b', 3)]), []);
  assert.deepEqual(await named([gem('d', 0)]), [], "the game server's word of it may still be on its way");
  assert.deepEqual(await named([gem('d', 0)], NOW + DUPE_GRACE_S - 1), []);
  assert.deepEqual(
    await named([gem('d', 0)], NOW + DUPE_GRACE_S),
    [['provenance', 'd']],
    'later than that it never comes, whoever shows it: the wait began when it was first shown',
  );
  assert.deepEqual(await named([{ id: '', t: UNKNOWN_GEM_TEMPLATE_BASE }]), [['provenance', undefined]], 'no id at all');
  assert.deepEqual(await named([gem('a', 1)]), [['provenance', 'a']]);
  assert.deepEqual(await named([gem('c', 2)]), [['provenance', 'c']]);
  assert.deepEqual(await named([gem('a', 0), gem('a', 0)]), [['provenance', 'a']]);
  const many = Array.from({ length: 250 }, (_, index) => ({
    id: index.toString(16).padStart(16, '0'),
    t: UNKNOWN_GEM_TEMPLATE_BASE,
  }));
  assert.equal((await named(many)).length, 0);
  assert.equal((await named(many, NOW + DUPE_GRACE_S)).length, many.length, 'more ids than one statement binds');
});

test("a save's special gems are held to their records, loose and set: one of another gem, one spent, one never written and one in two pieces are named", async () => {
  const service = await standService();
  const record = service.env.DB._raw.prepare(
    "INSERT INTO gem_records (id, kind, type, gem, source, player, char_id, found_at, spent_at) VALUES (?, ?, 'weapon', ?, 'open', 'someone', 'r1', ?, ?)",
  );
  record.run('a'.repeat(16), 'special', 'fire-opal', NOW, null);
  record.run('b'.repeat(16), 'special', 'fire-opal', NOW, NOW);
  record.run('c'.repeat(16), 'unknown', null, NOW, null);
  /** A sword with these gems set. @param {...[string, string]} gems */
  const sword = (...gems) => ({
    group: 'Weapons',
    templateIndex: 120,
    sockets: gems.map(([gem, letter]) => setGemValue(gem, letter.repeat(16))),
  });
  const loose = (/** @type {string} */ gem, /** @type {string} */ letter) => mintSpecialGem(gem, letter.repeat(16));
  const named = async (/** @type {any[]} */ items) =>
    (await judgeGemRecords(service.env.DB, judgeSave({ items }).gems, NOW)).map((finding) => [finding.at[0], finding.t]);
  const opal = Number(specialGemById('fire-opal')?.templateIndex);
  assert.deepEqual(await named([loose('fire-opal', 'a')]), []);
  assert.deepEqual(await named([sword(['fire-opal', 'a'])]), []);
  assert.deepEqual(await named([loose('zircon', 'a')]), [['a', specialGemById('zircon')?.templateIndex]]);
  assert.deepEqual(await named([sword(['fire-opal', 'b'])]), [['b', opal]], 'traded in, or opened again');
  assert.deepEqual(await named([sword(['fire-opal', 'c'])]), [['c', opal]], 'an Unknown Gem never opened');
  assert.deepEqual(await named([sword(['fire-opal', 'd'])]), [['d', opal]], 'the service writes these itself: no grace');
  assert.deepEqual(await named([sword(['fire-opal', 'a']), loose('fire-opal', 'a')]), [['a', opal]]);
});

test('the ledger follows a gem by its own record, loose or set, so setting one moves nothing', () => {
  const record = 'a'.repeat(16);
  const gem = mintSpecialGem('fire-opal', record);
  const [followed] = ledgerPieces({ items: [gem] });
  assert.deepEqual(followed, { key: record, fp: `${specialGemById('fire-opal')?.templateIndex}:-` });
  const sword = { group: 'Weapons', templateIndex: 120, material: 5, rarity: 'rare', uid: 'b'.repeat(16) };
  const set = { ...sword, sockets: [setGemValue('fire-opal', record)] };
  assert.deepEqual(ledgerPieces({ items: [set] }), [{ key: 'b'.repeat(16), fp: '120:5' }, followed]);
});

test("a save that holds an Unknown Gem no vein gave is found out by the save's own check, and one that a vein gave is not", async () => {
  const service = await standService();
  const holder = await service.seated('Holder');
  const { _raw: raw } = service.env.DB;
  raw
    .prepare(
      "INSERT INTO gem_records (id, kind, type, source, player, char_id, found_at) VALUES (?, 'unknown', 'weapon', 'gemvein:1:1:1:0', ?, ?, ?)",
    )
    .run('a'.repeat(16), holder.id, holder.character, NOW);
  /** The findings a save with an Unknown Gem of `id` is written with. @param {string} id */
  const found = async (id) => {
    const { lease, seq } = holder.at();
    const response = await worker.fetch(
      new Request(`https://accounts.invalid/v1/realm/${holder.character}/data`, {
        method: 'PUT',
        headers: {
          authorization: `Bearer ${holder.secret}`,
          'x-realm-lease': lease,
          'x-realm-seq': String(seq + 1),
          'x-realm-summary': JSON.stringify({ level: 1 }),
        },
        body: JSON.stringify(freshSave({ name: 'Holder', items: [mintUnknownGem('weapon', id)] })),
      }),
      service.env,
    );
    assert.equal(response.status, 200);
    return raw
      .prepare("SELECT detail FROM realm_findings WHERE char_id = ? AND kind = 'law'")
      .all(holder.character)
      .flatMap((/** @type {any} */ row) =>
        JSON.parse(row.detail).findings.map((/** @type {any} */ finding) => finding.code),
      );
  };
  assert.deepEqual(await found('a'.repeat(16)), []);
  raw.prepare('INSERT INTO gem_waits (id, shown_at) VALUES (?, 1)').run('d'.repeat(16));
  assert.deepEqual(await found('d'.repeat(16)), ['provenance']);
});

test("the switches: veins shut to everyone at off, to all but developers at dev, and the page told which, with the share of the enemies' gems", () =>
  atNow(async () => {
    const [, corner, mountain] = PLACES[1];
    const [vein] = nodesNear(corner, GEM_VEIN, mountain, gemVeins, 1);
    const cases = /** @type {const} */ ([
      ['off', {}, false],
      ['off', { DEVELOPER_HANDLES: 'gatherer' }, false],
      ['dev', {}, false],
      ['dev', { DEVELOPER_HANDLES: 'gatherer' }, true],
      ['on', {}, true],
    ]);
    for (const [state, env, open] of cases) {
      const rig = await stand(mountain, { parts: { gemVeins: state, enemyGems: 12 }, env });
      const tables = await rig.service.call(
        '/v1/prof/tables',
        { character: rig.gatherer.character },
        rig.gatherer.secret,
      );
      assert.deepEqual(
        tables.body.gems,
        {
          veins: open,
          enemyShare: 12,
          crafting: true,
          sockets: true,
          chain: true,
          spellCost: true,
          newAffixes: true,
          harderEnemies: true,
          toolAffixes: true,
          imprintGems: true,
          unknownGems: true,
          closedGems: [],
        },
        `${state}`,
      );
      const { body } = await rig.harvest(vein.key, mountain);
      assert.equal(body.error ?? null, open ? null : 'prof-gems-off', state);
    }
  }));

test('a switch an Admin turns is read again within its keep, from the primary, whatever session asks', async () => {
  const service = await standService();
  const { DB } = service.env;
  const read = async (/** @type {number} */ nowS) =>
    (await gemSwitches({ db: DB.withSession('first-unconstrained'), primary: DB, nowS })).gemVeins;
  assert.equal(await read(NOW), 'on');
  await setJewelPart(DB, 'gemVeins', 'off', NOW, 'Admin');
  assert.equal(await read(NOW + GEM_SWITCHES_KEEP_S - 1), 'on', 'kept');
  assert.equal(await read(NOW + GEM_SWITCHES_KEEP_S), 'off');
});

test('an ore vein holds gems only while gem veins are shut', () =>
  atNow(async () => {
    const [, corner, mountain] = PLACES[0];
    const gemsOf = async (/** @type {string} */ state) => {
      const rig = await stand(mountain, { parts: { gemVeins: state }, rank: 100 });
      let gems = 0;
      for (const [index, vein] of nodesNear(corner, 'vein', mountain, veins, 60).entries()) {
        const struck = () => rig.harvest(vein.key, mountain, { act: { glints: 9, clean: true } });
        if ((await withDice(seededRng(index + 1), struck)).body.gem) gems++;
      }
      return gems;
    };
    assert.equal(await gemsOf('on'), 0);
    assert.ok((await gemsOf('off')) > 0);
  }));
