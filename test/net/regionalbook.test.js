// The page's book of the regional tables' versions (src/net/regionalBook.js): it answers at once from what it holds,
// the code's own before any answer; it asks once at a time, again only when a roll began past what its last answer
// covers, and not for a while after an ask failed; and it tells its listeners only an answer that changed the versions.
// The gathering host then stands every pixel again, each by the version in force when its roll began. In the Bay and
// past it.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { createRegionalBook, REGIONAL_RETRY_MS, SPELL_COST_KEEP_MS } from '../../src/net/regionalBook.js';
import { createProfBook } from '../../src/net/profBook.js';
import { imprintGemsOpen, setImprintGemSwitch } from '../../src/net/imprintGemSwitch.js';
import { ENEMY_GEM_SHARE_FIRST, enemyGemShare, setEnemyGemShare } from '../../src/net/enemyGemShare.js';
import { REGIONAL_DEFAULTS, regionalTablesOf } from '../../src/net/regionalNodes.js';
import { oreAt, woodAt, herbAt, regionHolding, nothingRegional } from '../regionalTables.mjs';
import { rollStartMs } from '../../src/net/regionalVersions.js';
import { setSpawnHome } from '../../src/systems/spawnHome.js';
import { spawnWindowOf } from '../../src/net/realm/spawnLaw.js';
import { veins, herbInSeason, daySeason } from '../../src/net/nodeLaw.js';
import { PLANT_GROUP_TEMPLATES } from '../../src/net/professionLaw.js';
import { TREE_HERBS } from '../../src/net/herbLands.js';
import { rig, tick, NOON, WOODS, GLENUMBRA } from '../gatherRig.mjs';

const SKYRIM = 64;
const { d: DAY, w: HALF_HOUR } = spawnWindowOf(NOON * 1000);
const DAY_START = rollStartMs(DAY);
const PLACES = /** @type {const} */ ([['in the Bay', 405, GLENUMBRA], ['past the Bay', -120, SKYRIM]]);
const SEED = 0x2545f491;

/** A herb in season on the test's day, so a patch keeps it. */
// a ground herb: a tree's herb stands only at a free forest tree, which the rig's forest may not have
const HOME_HERB = [...PLANT_GROUP_TEMPLATES.p1, ...PLANT_GROUP_TEMPLATES.p2].find((herb) => !TREE_HERBS.has(herb) && herbInSeason(herb, daySeason(DAY)));

/** Saved tables where every vein of `region`'s woods is Ebony, every tree Ironwood and a herb patch HOME_HERB, Fabled,
 *  or nothing is regional where `region` is null. @param {number | null} region */
const ebonyIn = (region) =>
  region === null
    ? nothingRegional()
    : regionHolding(region, [oreAt('ore:ebony', 1, [WOODS]), woodAt('log:ironwood', 1, [WOODS]), herbAt(/** @type {number} */ (HOME_HERB), 5, 100, [WOODS])]);
/** The service's answer naming `versions`, complete until `until`. @param {any[]} versions @param {number} until */
const answerOf = (versions, until) => ({ ok: true, data: { versions, until } });

/** A book over a fake service whose answers a test releases, and a clock it moves; `first` hears before the count.
 *  @param {(() => void) | null} [first] */
function standBook(first = null) {
  const asks = /** @type {Array<(answer: any) => void>} */ ([]);
  const clock = { ms: DAY_START };
  const book = createRegionalBook({ ask: () => new Promise((answer) => asks.push(answer)), now: () => clock.ms });
  if (first) book.onChanged(first);
  let told = 0;
  book.onChanged(() => { told += 1; });
  return { book, asks, clock, told: () => told };
}

test('the book answers from what it holds, asks one at a time and only past what it holds, and tells a change once (mutants: the page\'s versions)', async () => {
  const { book, asks, clock, told } = standBook();
  assert.equal(book.tablesAt(DAY_START), REGIONAL_DEFAULTS, 'before any answer: the code\'s own');
  assert.equal(book.tablesAt(DAY_START + 1), REGIONAL_DEFAULTS);
  assert.equal(asks.length, 1, 'one ask in flight');
  const until = DAY_START + 3_600_000;
  const first = { v: 1, from: DAY_START, tables: ebonyIn(GLENUMBRA) };
  asks[0](answerOf([first], until));
  await tick();
  assert.deepEqual(book.tablesAt(DAY_START), regionalTablesOf(ebonyIn(GLENUMBRA)), 'the answer\'s version');
  assert.equal(book.tablesAt(DAY_START - 1), REGIONAL_DEFAULTS, 'before it: the code\'s own');
  assert.equal(told(), 1, 'told once');
  book.tablesAt(until - 1);
  assert.equal(asks.length, 1, 'inside what it holds: no ask');
  book.tablesAt(until);
  assert.equal(asks.length, 2, 'past it: asked again');
  asks[1](answerOf([first], until + 3_600_000));
  await tick();
  assert.equal(told(), 1, 'the same versions: nothing told');
  book.tablesAt(until + 1);
  assert.equal(asks.length, 2, 'the new answer covers more');
  clock.ms = DAY_START + 7_200_000;
  assert.deepEqual(book.tablesNow(), regionalTablesOf(ebonyIn(GLENUMBRA)), 'the map\'s words: in force now');
});

test("an answer says the gems' switches: the veins stand once it opens them, a change is told, and the enemies' share is taken, one that is no share let go", async () => {
  const { book, asks, told } = standBook();
  assert.equal(book.gemVeinsOpen(), false, 'none before an answer');
  book.tablesAt(DAY_START);
  let at = DAY_START;
  const hears = async (/** @type {any} */ gems) => {
    at += 3_600_000;
    asks.at(-1)?.({ ok: true, data: { versions: [], until: at, gems } });
    await tick();
    book.tablesAt(at);
  };
  try {
    await hears({ veins: true, enemyShare: 50 });
    assert.deepEqual([book.gemVeinsOpen(), told(), enemyGemShare()], [true, 1, 0.5]);
    await hears({ veins: true, enemyShare: 101 });
    assert.deepEqual([told(), enemyGemShare()], [1, 0.5], 'the same switch: nothing told; no share past the whole');
    await hears(undefined);
    assert.deepEqual([book.gemVeinsOpen(), told(), enemyGemShare()], [false, 2, 0.5], 'an answer with no word shuts the veins');
  } finally {
    setEnemyGemShare(ENEMY_GEM_SHARE_FIRST);
  }
});

test("an answer says whether worn armour adds spell cost: each price of a cast reads the last word, and only one ten minutes old is asked for again", async () => {
  const { book, asks, clock, told } = standBook();
  assert.equal(book.spellCostOpen(), false, 'not before an answer');
  assert.equal(book.spellCostOpen(), false);
  assert.equal(asks.length, 1, 'one ask in flight');
  asks[0]({ ok: true, data: { versions: [], until: DAY_START + 1000, gems: { spellCost: true } } });
  await tick();
  assert.equal(told(), 0, 'nothing on the ground changed');
  clock.ms += SPELL_COST_KEEP_MS - 1;
  assert.deepEqual([book.spellCostOpen(), asks.length], [true, 1], 'kept past what the tables cover');
  clock.ms += 1;
  assert.deepEqual([book.spellCostOpen(), asks.length], [true, 2], 'the last word while it asks');
  asks[1]({ ok: false });
  await tick();
  assert.deepEqual([book.spellCostOpen(), asks.length], [true, 2], 'a failed ask changes nothing, and waits');
  clock.ms += REGIONAL_RETRY_MS;
  book.spellCostOpen();
  asks[2]({ ok: true, data: { versions: [], until: clock.ms, gems: {} } });
  await tick();
  assert.equal(book.spellCostOpen(), false, 'an answer with no word: no cost');
});

test('an answer says whether imprint gems can be made and set: they can until one closes them, and an older service with no word leaves them open', async () => {
  const { book, asks, clock } = standBook();
  assert.equal(book.imprintGemsOpen(), true, 'before an answer');
  asks[0]({ ok: true, data: { versions: [], until: DAY_START + 1000, gems: { imprintGems: false } } });
  await tick();
  clock.ms += SPELL_COST_KEEP_MS - 1;
  assert.deepEqual([book.imprintGemsOpen(), asks.length], [false, 1], 'the last word is kept');
  clock.ms += 1;
  assert.deepEqual([book.imprintGemsOpen(), asks.length], [false, 2], 'and asked for again after ten minutes');
  asks[1]({ ok: true, data: { versions: [], until: clock.ms, gems: {} } });
  await tick();
  assert.equal(book.imprintGemsOpen(), true, 'an answer with no word');
});

test("the page's own rules ask its professions' book whether imprint gems are open", async () => {
  const closed = { ok: true, data: { versions: [], until: Date.now() + DAY_START, gems: { imprintGems: false } } };
  createProfBook({ door: /** @type {any} */ ({ tables: async () => closed }) });
  try {
    assert.equal(imprintGemsOpen(), true, 'before an answer');
    await tick();
    assert.equal(imprintGemsOpen(), false);
  } finally {
    setImprintGemSwitch(null);
  }
});

test("an answer says whether the stations' crafts take gems: a page that asks early is told once when it comes, and an answer with no word closes them", async () => {
  const { book, asks, clock, told } = standBook();
  let wakes = 0;
  const wake = () => { wakes += 1; };
  assert.equal(book.gemCraftingOpen(wake), false, 'not before an answer');
  assert.equal(book.gemCraftingOpen(wake), false);
  assert.equal(asks.length, 1, 'one ask in flight');
  const until = DAY_START + 3_600_000;
  asks[0]({ ok: true, data: { versions: [], until, gems: { crafting: true } } });
  await tick();
  assert.equal(wakes, 1, 'the page is told once');
  assert.equal(told(), 0, 'nothing on the ground changed');
  assert.equal(book.gemCraftingOpen(wake), true);
  await tick();
  assert.deepEqual([asks.length, wakes], [1, 1], 'an answer that covers now is not asked for again');
  clock.ms = until;
  assert.equal(book.gemCraftingOpen(wake), true, 'the last word until the next');
  assert.equal(asks.length, 2);
  asks[1]({ ok: true, data: { versions: [], until: until + 3_600_000 } });
  await tick();
  assert.deepEqual([book.gemCraftingOpen(), wakes], [false, 2]);
});

test('an answer says whether sockets can be tried for, apart from the crafts, and a page that asks early is told once', async () => {
  const { book, asks } = standBook();
  let wakes = 0;
  assert.equal(book.socketsOpen(() => { wakes += 1; }), false, 'not before an answer');
  asks[0]({ ok: true, data: { versions: [], until: DAY_START + 3_600_000, gems: { sockets: true } } });
  await tick();
  assert.deepEqual([book.socketsOpen(), book.gemCraftingOpen(), wakes, asks.length], [true, false, 1, 1]);
  const closed = standBook();
  closed.book.socketsOpen();
  closed.asks[0]({ ok: true, data: { versions: [], until: DAY_START + 3_600_000, gems: { crafting: true } } });
  await tick();
  assert.equal(closed.book.socketsOpen(), false, 'an answer with no word of them closes them');
});

test('an answer says whether the stations make mail and Brigandine, and one with no word of them closes them', async () => {
  const { book, asks, clock } = standBook();
  let wakes = 0;
  assert.equal(book.chainArmourOpen(() => { wakes += 1; }), false, 'not before an answer');
  const until = DAY_START + 3_600_000;
  asks[0]({ ok: true, data: { versions: [], until, gems: { chain: true } } });
  await tick();
  assert.deepEqual([book.chainArmourOpen(), book.socketsOpen(), wakes, asks.length], [true, false, 1, 1]);
  clock.ms = until;
  book.chainArmourOpen();
  asks[1]({ ok: true, data: { versions: [], until: until + 3_600_000, gems: { sockets: true } } });
  await tick();
  assert.equal(book.chainArmourOpen(), false);
});

test('the book waits after a failed ask, and a listener that throws stops no other (mutants: the page\'s versions)', async () => {
  let thrown = 0;
  const { book, asks, clock, told } = standBook(() => {
    thrown += 1;
    throw new Error('a broken listener');
  });
  book.tablesAt(DAY_START);
  asks[0]({ ok: false, error: 'offline' });
  await tick();
  book.tablesAt(DAY_START);
  assert.equal(asks.length, 1, 'no ask straight after a failure');
  clock.ms += REGIONAL_RETRY_MS - 1;
  book.tablesAt(DAY_START);
  assert.equal(asks.length, 1);
  clock.ms += 1;
  book.tablesAt(DAY_START);
  assert.equal(asks.length, 2, 'asked again once the wait is over');
  asks[1](answerOf([], 'later'));
  await tick();
  clock.ms += REGIONAL_RETRY_MS - 1;
  book.tablesAt(DAY_START);
  assert.equal(asks.length, 2, 'an answer with no time it covers is a failure');
  clock.ms += 1;
  book.tablesAt(DAY_START);
  asks[2](answerOf([{ v: 1, from: DAY_START, tables: ebonyIn(null) }], DAY_START + 60_000));
  await tick();
  assert.deepEqual([thrown, told()], [1, 1], 'the listener after a broken one still told');
});

for (const [where, x, region] of PLACES) {
  test(`the gathering host ${where} stands each pixel by the version in force when its roll began, and again when the versions change (mutants: the host's tables)`, async () => {
    setSpawnHome(null);
    const answers = [
      answerOf([{ v: 1, from: DAY_START, tables: ebonyIn(region) }], DAY_START + 1),
      answerOf([{ v: 1, from: DAY_START, tables: ebonyIn(region) }, { v: 2, from: rollStartMs(DAY, HALF_HOUR), tables: ebonyIn(null) }], NOON * 1000 + 60_000),
    ];
    let asked = 0;
    const t = await rig({ px: x, tables: () => answers[Math.min(asked++, answers.length - 1)], extra: { pixelInfo: () => ({ climate: WOODS, region }) } });
    for (let i = 0; i < 6; i++) await tick();
    const veinsHere = () => t.host.nodesOf(x, 150).filter((node) => node.what === 'vein');
    const treesHere = () => t.host.nodesOf(x, 150).filter((node) => node.what === 'tree');
    const herbsHere = () => t.host.nodesOf(x, 150).filter((node) => node.kind === 'herb');
    assert.equal(asked, 1);
    assert.ok(veinsHere().length > 0 && veinsHere().every((node) => node.material === 'ore:ebony'), 'the day\'s nodes: the version at the day\'s start');
    assert.ok(treesHere().length > 0 && treesHere().every((node) => node.material === 'log:ironwood'), 'every tree by it');
    assert.ok(herbsHere().some((node) => node.herb === HOME_HERB && node.tier === 5), 'a herb patch by it');
    const home = { askSpawns() {}, async vouch() { return { ok: false }; }, /** @type {any} */ onSpawns: null };
    setSpawnHome(home);
    home.onSpawns({ t: 'spawns', at: [x, 150], r: [[x, 150, DAY, HALF_HOUR, SEED]] });
    for (let i = 0; i < 6; i++) await tick();
    assert.equal(asked, 2, 'a roll past what the book holds: asked again');
    const law = veins({ x, y: 150, day: DAY, seed: SEED, climate: WOODS, region, confirmed: true, tables: regionalTablesOf(ebonyIn(null)) ?? undefined });
    assert.deepEqual(veinsHere().map((node) => node.material), law.map((vein) => vein.material), 'the noon roll: the version in force at noon');
    assert.ok(!veinsHere().some((node) => node.material === 'ore:ebony'));
    assert.ok(treesHere().length > 0 && !treesHere().some((node) => node.material === 'log:ironwood'), 'nor a tree');
    assert.ok(herbsHere().length > 0 && !herbsHere().some((node) => node.tier === 5), 'nor a herb patch');
    setSpawnHome(null);
    t.host.dispose();
  });
}
