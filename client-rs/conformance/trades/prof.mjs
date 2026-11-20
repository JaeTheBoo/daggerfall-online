// The professions (crates/dfo-trades src/professions): professionLaw.js's tables and rules, the ground's and the bag's
// laws the book reads, the trade's items, and profBook.js driven step by step against a scripted door, a fake clock and
// a fake storage - each step's answer, the door's calls, the waits, the state and the kept table as they stand after it.
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';

const src = new URL('../../../src/', import.meta.url).href;
const law = await import(`${src}net/professionLaw.js`);
const node = await import(`${src}net/nodeLaw.js`);
const bag = await import(`${src}net/bagLaw.js`);
const tiles = await import(`${src}net/witnessTileLaw.js`);
const bookMod = await import(`${src}net/profBook.js`);
const recipes = await import(`${src}net/recipeLaw.js`);
const temper = await import(`${src}net/temperLaw.js`);
const account = await import(`${src}net/accountClient.js`);
const items = await import(`${src}systems/professions/profItems.js`);
const templates = await import(`${src}systems/professions/profTemplates.js`);
const survival = await import(`${src}systems/survival/food.js`);

/** A value as JSON carries it: undefined as null, Sets and Maps as arrays and objects. */
const plain = (v) =>
  JSON.parse(
    JSON.stringify(v === undefined ? null : v, (_, x) =>
      x instanceof Set ? [...x] : x instanceof Map ? Object.fromEntries(x) : x === undefined ? null : x,
    ) ?? 'null',
  );

// ---- the law's tables: every export that is no function ----
const tables = {};
for (const [k, v] of Object.entries(law)) if (typeof v !== 'function') tables[k] = plain(v);
for (const k of ['HERB_TABLES', 'DUNGEON_ID_MAX']) tables[k] = plain(node[k]);
for (const k of ['CARRIED_MAX', 'DEPOSIT_MAX', 'LOOSE_ORIGIN']) tables[k] = plain(bag[k]);
for (const k of ['WITNESS_TILE', 'WITNESS_TILES_ASK', 'TILES_SPAN']) tables[k] = plain(tiles[k]);
for (const [k, v] of Object.entries(bookMod)) if (typeof v !== 'function') tables[k] = plain(v);
tables.PROF_ITEM_GROUP = templates.PROF_ITEM_GROUP;
tables.DISH_FOOD_ROWS = plain(templates.DISH_FOOD_ROWS);

// ---- the rules, case by case: [name, args, answer] ----
const cases = [];
const call = (name, fn, ...args) => cases.push([name, plain(args), plain(fn(...args))]);
const ids = [...law.PROFESSIONS.map((p) => p.id), ...law.DISCIPLINES.map((d) => d.id), 'nope', ''];
for (const id of ids) {
  call('trackOf', law.trackOf, id);
  call('disciplinesOf', law.disciplinesOf, id);
  call('disciplineName', law.disciplineName, id);
  call('isProfession', law.isProfession, id);
  call('professionName', law.professionName, id);
  call('isGathering', law.isGathering, id);
  for (const rank of [50, 100, 75]) cases.push(['SPECIALISATIONS', [id, rank], plain(law.SPECIALISATIONS[id]?.[rank] ?? null)]);
}
call('isProfession', law.isProfession, null);
const ranks = [0, 1, 9, 10, 24, 25, 39, 40, 50, 54, 55, 69, 70, 89, 90, 99, 100];
for (const n of ranks) {
  call('xpForRank', law.xpForRank, n);
  call('rankName', law.rankName, n);
  call('topTierOf', law.topTierOf, n);
  call('herbXpTier', law.herbXpTier, n);
  call('haulTier', law.haulTier, n);
  call('fishBand', law.fishBand, n);
  for (const t of [0, 1, 2, 3, 4, 5, 6, 7, 8, 2.5]) call('tierOpen', law.tierOpen, n, t);
  for (const t of [1, 3, 5, 7]) for (const clean of [false, true]) call('harvestXp', law.harvestXp, t, n, clean);
  for (const t of [1, 4, 7]) for (const u of [1, 3]) call('smeltXp', law.smeltXp, t, u, n);
  for (const band of [1, 0.85, 1.3]) {
    call('ringBand', law.ringBand, n, band);
    call('traceTolerance', law.traceTolerance, n, band);
  }
}
for (const xp of [0, 9, 10, 39, 40, 24999, 25000, 99999, 100000, 250000, -5, 12.7, null]) call('rankOfXp', law.rankOfXp, xp);
for (const pay of [0, 7, 120]) call('writXp', law.writXp, pay);
const rows = [
  null,
  { spec50: 'prospector', spec100: null },
  { spec50: 'prospector', spec100: 'stonebreaker', respec_rank: 50, respec_to: 'deep-delver', respec_at: 2000 },
  { spec50: 'a', respec_rank: 100, respec_to: 'b' },
  { spec50: 'a', respec_rank: '50', respec_to: 'b' },
  { spec50_at: 1000, spec100_at: 90000, respec_at: 5000 },
  { spec50_at: 1000.5, respec_at: 'x' },
];
for (const row of rows) {
  call('specsAt', law.specsAt, row, 0);
  for (const now of [0, 1000, 4999, 5000, 87399, 87400, 176400]) {
    call('respecLockUntil', law.respecLockUntil, row, now);
    for (const rank of [50, 100, 75]) call('specTrialUntil', law.specTrialUntil, row, rank, now);
  }
}
for (const track of [null, { trial: { 50: 2000 } }, { trial: { 100: 9e9, 50: 'x' } }, { trial: null }])
  for (const rank of [50, 100]) for (const now of [0, 1999, 2000]) call('specTrialShown', law.specTrialShown, track, rank, now);
const specIds = [...new Set(Object.values(law.SPECIALISATIONS).flatMap((r) => [...r[50], ...r[100]].map((s) => s.id))), 'nope'];
for (const s of specIds) {
  call('specDiscipline', law.specDiscipline, s);
  for (const p of ['mining', 'smithing', 'jewelcrafting', 'provisioning', 'hunting'])
    for (const rank of [50, 100]) {
      call('specOk', law.specOk, p, rank, s);
      call('specOf', law.specOf, p, rank, s);
    }
}
for (const v of ['off', 'dev', 'on', 'ON', '', null]) call('profSwitchOf', law.profSwitchOf, v);
for (const s of ['p0123456789abcde', 'p0123456789abcd', 'pABCDEFGHIJKLMNO', 'q0123456789abcde', 'p0123456789abcdef', 'pzzzzzzzzzzzzzz'])
  cases.push(['PROF_RID_RE', [s], law.PROF_RID_RE.test(s)]);
for (const a of [0, 1, 20, 39, 40, 50, 60, 61, 79, 80, 100, 120, -5]) call('actBand', law.actBand, a);
for (const f of [0, 1, 2, 3, 4]) call('basketStep', law.basketStep, f);
// TAMRIEL-WIDE: the regions past the Bay (62-70) as well as its own
for (let r = -1; r <= 72; r++) call('regionPlantGroup', law.regionPlantGroup, r);
for (const t of [7, 8, 14, 21, 25, 32, 33]) for (const r of [0, 1, 17, 23, 44, 62, 66, 70]) {
  call('plantGroupFor', law.plantGroupFor, t, r);
  call('herbKey', law.herbKey, t, r);
}
for (const code of [0, 1, 2, 3, 4, 5, 6]) for (const fruit of ['Apple', 'Orange', null]) call('foodKey', law.foodKey, code, fruit);
for (const p of [0, 10, 11, 50, 51, 100, 101, 250, 251, 500]) call('gemTierOfPrice', law.gemTierOfPrice, p);
const keys = [
  ...law.MINED_KEYS,
  ...law.LOOSE_ONLY_KEYS,
  ...law.FOOD_KEYS,
  'p1:8', 'p1:21', 'p2:21', 'p2:14', 'p3:8', 'p1:x', 'gem:nope', 'plank:nope', 'log:x', '', 'work:ram', 'essence:arcane',
];
for (const k of new Set(keys)) {
  call('looseOnly', law.looseOnly, k);
  call('gemGradeOfKey', law.gemGradeOfKey, k);
  call('woodOf', law.woodOf, k);
  call('stockOf', law.stockOf, k);
  call('withdrawable', law.withdrawable, k);
  call('minedMaterial', law.minedMaterial, k);
  call('material', node.material, k);
  call('keyTemplate', law.keyTemplate, k);
}
for (let t = 0; t <= 300; t += 7) call('ingredientKeys', law.ingredientKeys, t);
for (const t of [8, 21, 25, 31, 32, 33, 0, -1]) call('herbTier', node.herbTier, t);
for (const f of ['herbs', 'food', 'metals', 'stone', 'gems', 'wood', 'hides', 'nope']) call('professionOfFamily', law.professionOfFamily, f);
for (let m = -1; m <= 300; m += 1) if (law.hideOfFoe(m) || m % 50 === 0) call('hideOfFoe', law.hideOfFoe, m);
for (const spec100 of ['trophy-hunter', 'butcher', null]) for (const tier of [3, 4, 5, 6]) for (const clean of [true, false, null])
  cases.push(['trophyHunted', [spec100, tier, clean], law.trophyHunted({ spec100, tier, clean })]);
for (const a of [false, true]) call('tugWindow', law.tugWindow, a);
for (const hr of [0, 7, 12, 17, 23]) for (const s of [false, true]) call('waitMult', law.waitMult, hr, s);
for (const s of [-1, 0, 0.3, 1, 2.5, 9]) call('throwM', law.throwM, s);
for (let t = 0; t <= 8; t++) for (const lj of [false, true]) {
  call('strikesFor', law.strikesFor, t);
  call('glintsMax', law.glintsMax, t);
  call('chopsFor', law.chopsFor, t, lj);
  call('cutsMax', law.cutsMax, t, lj);
  call('tracePoints', law.tracePoints, t);
}
call('tracePoints', law.tracePoints, 2.7);
for (const [i, o] of [[20, 20], [50, 70], [100, 100], [10, 95], [61, 59]]) {
  cases.push(['pickAxeBand', [i, o], law.pickAxeBand({ intelligence: i, agility: o })]);
  cases.push(['woodAxeBand', [i, o], law.woodAxeBand({ intelligence: i, strength: o })]);
  cases.push(['knifeBand', [i, o], law.knifeBand({ intelligence: i, agility: o })]);
}
const works = law.WORK_RECIPES.map((r) => r.id);
for (const id of [...works, 'nope']) {
  const r = law.smeltRecipe(id);
  for (const n of [0, 1, 3]) cases.push(['workEmbers', [id, n], law.workEmbers(r, n)]);
  for (const rank of [0, 50, 100]) cases.push(['workOpen', [id, rank], law.workOpen(r, rank)]);
  if (!r) continue;
  cases.push(['workSpecRank', [id], law.workSpecRank(r)]);
  for (const specs of [{}, { 50: r.spec?.id ?? 'x' }, { 100: r.spec?.id ?? 'x' }, { 50: 'a', 100: 'b' }])
    cases.push(['workSpecOk', [id, specs], law.workSpecOk(r, specs)]);
  const specsAt = r.more ? [{}, { [r.more.profession]: r.more.spec }, { [r.more.profession]: 'x' }] : [{}];
  for (const s of specsAt) cases.push(['workPer', [id, s], law.workPer(r, s)]);
  for (const count of [1, 3, 10]) for (const bought of [[], [0, 5], [3, 1, 9], [-2, 50]])
    cases.push(['smeltOrigin', [id, count, bought], plain(law.smeltOrigin(r, count, bought))]);
}
const rankSets = [{}, { smithing: 60 }, { smithing: 60, building: 51 }, { smithing: 60, building: 51, outfitting: 80 }, { mining: 100, logging: 90, smithing: 50 }];
for (const p of ['smithing', 'jewelcrafting', 'building', 'outfitting', 'mining', 'enchanting'])
  for (const r of rankSets) {
    call('craftXpCap', law.craftXpCap, p, r);
    for (const xp of [0, 25000, 26009, 26010, 90000, null]) call('craftLimit', law.craftLimit, p, r, xp);
  }
const trackLists = [
  [],
  [{ profession: 'smithing', xp: 36000 }, { profession: 'building', xp: 27000 }, { profession: 'outfitting', xp: 100 }],
  [{ profession: 'smithing', xp: 36000 }, { profession: 'building', xp: 27000 }, { profession: 'outfitting', xp: 64000 }, null, { xp: 5 }],
];
for (const list of trackLists) for (const p of ['smithing', 'outfitting', 'jewelcrafting', 'mining']) call('craftLimitOf', law.craftLimitOf, list, p);
for (const [e, r] of [[10, 5], [3, 5], [-4, 5], [null, 5], ['7', 100], [5, 0]]) call('creditedXp', law.creditedXp, e, r);
for (const s of [null, { 50: 'builder' }, { 100: 'fortifier' }, { 100: 'siegewright' }]) {
  call('isBuilder', law.isBuilder, s);
  call('isFortifier', law.isFortifier, s);
  call('isSiegewright', law.isSiegewright, s);
}
for (const n of [0, 1, 9, 10, 400, 1600, 7, -3, 2.5]) for (const b of [false, true]) call('fortificationStone', law.fortificationStone, n, b);
for (const b of [false, true])
  call('fortificationNeeds', law.fortificationNeeds, { 'stone:cut': 400, 'plank:oak': 100, 'stone:rough': 15, mortar: 30, marks: 500 }, b);
for (const s of [0, 1, 2, null, 0.5]) call('fortifierReady', law.fortifierReady, s);
for (const t of [0, 1, 3, -1, 2.5]) for (const f of [false, true]) for (const s of [0, 1])
  cases.push(['wallsOnCapture', [t, f, s], plain(law.wallsOnCapture(t, { fortifier: f, saves: s }))]);
for (const a of [0, 1, 99, 100, 101, 250, -5, null]) call('courtWritCount', law.courtWritCount, a);
for (const [u, v] of [[20, 1], [30, 2], [10, 40], [25, 9]]) call('writPay', law.writPay, u, v);
for (const t of [1, 2, 7]) for (const u of [10, 30, 50]) call('writRenown', law.writRenown, t, u);

// ---- the ground and the bag ----
// TAMRIEL-WIDE: pixels past the Bay's 0..999 on both sides, and the edges of the world's grid
const pixels = [[0, 0], [500, 300], [999, 499], [1000, 500], [-1, 0], [-4096, 4095], [4095, -4096], [8191, 0], [-8192, -8192], [8192, 0], [1.5, 2], [-8193, 3]];
for (const [x, y] of pixels) {
  call('pixelKey', node.pixelKey, x, y);
  call('pixelOk', node.pixelOk, x, y);
  call('tileOf', tiles.tileOf, x, y);
}
for (const id of [0, 1, 4294967295, 4294967296, -1, 2.5]) call('dungeonOk', node.dungeonOk, id);
for (const s of [
  'body:20000:0123456789ab', 'body:020000:0123456789ab', 'body:20000:0123456789AB', 'body:20000:0123456789a',
  'haul:-12:900:20000:abcdef012345', 'haul:1200:-3000:20000:abcdef012345', 'haul:9000:0:20000:abcdef012345', 'haul:-0:5:1:abcdef012345',
  'dvein:4294967295:20000:3', 'dvein:4294967296:20000:3', 'dvein:12:20000:03', 'dvein:12:20000:-3',
  'tree:100:200:20000:1', 'vein:-3000:2500:20000:12', 'herb:1:2:3:4', 'boulder:-8192:8191:1:0', 'bush:1:2:3:4',
  'vein:1:2:3', 'vein:01:2:3:4', 'vein:1:2:1234567:4', 'vein:12345:2:3:4', 'tree:1:2:3:4:5', '',
]) call('parseNodeKey', node.parseNodeKey, s);
for (const f of [null, { state: 'confirmed' }, { state: 'disputed' }, { state: 'none' }, {}]) call('factConfirmed', node.factConfirmed, f);
for (const [tx, ty] of [[0, 0], [-128, 127], [127, -128], [128, 0], [0, -129], [1.5, 0], [15, 7]]) {
  call('tileOk', tiles.tileOk, tx, ty);
  call('tileKey', tiles.tileKey, tx, ty);
}
for (const [tx, ty, px] of [
  [0, 0, [[0, 0], [5, 3], [63, 63]]],
  [-47, 31, [[-3008, 1984], [-2945, 2047]]],
  [20, -60, [[1290, -3830]]],
  [3, 4, []],
]) call('unpackTile', tiles.unpackTile, tx, ty, tiles.packTile(tx, ty, px));
for (const s of ['A', 'A!', 'AAB', 5, null, 'é1']) call('unpackTile', tiles.unpackTile, 0, 0, s);
call('unpackTile', tiles.unpackTile, 200, 0, 'AA');
const counts = [
  { own: 5, bought: 3, gold: 2 },
  { own: 5, bought: 3 },
  { own: -2, bought: 4.7, gold: '3' },
  {},
  { own: 2 ** 32 + 5, bought: 0, gold: 1 },
];
for (const c of counts) {
  call('carriedTotal', bag.carriedTotal, c);
  for (const held of [0, 4, 7, 10, 20, -3, 6.9]) {
    call('clampCarried', bag.clampCarried, c, held);
    call('carriedUsable', bag.carriedUsable, c, held);
    call('carriedWorkable', bag.carriedWorkable, c, held);
  }
}
call('carriedTotal', bag.carriedTotal, null);
for (const d of [{ carry: true, extra: 'wood:resin' }, { carry: true, extra: 'wood:resin', extraCarried: { own: 1 } }, { carry: true, extra: 'wood:resin', extraCarried: null }, { carry: 1, extra: 'x' }, { carry: true, extra: 5 }])
  call('extraStored', bag.extraStored, d);
const bytes = [Array.from({ length: 15 }, (_, i) => i * 17), Array.from({ length: 15 }, () => 255), Array.from({ length: 15 }, (_, i) => (36 * i) % 256)];
for (const b of bytes) cases.push(['mintProfRid', [b], bookMod.mintProfRid((u) => u.set(b))]);

// ---- the recipes the book reads (recipeLaw's view of each) ----
const allRecipes = [
  ...recipes.SMITH_RECIPES, ...recipes.CARPENTRY_RECIPES, ...recipes.OUTFITTING_RECIPES, ...recipes.MASONRY_RECIPES, ...recipes.COOKING_RECIPES,
];
const view = (r) => ({
  profession: r.profession ?? null, rank: r.rank ?? 0, later: !!r.later, spec: r.spec ?? null, inputs: r.inputs,
  family: r.family ?? null, kind: r.kind ?? null, product: r.product ?? null, gem: r.gem ?? null,
  takesHeartwood: recipes.takesHeartwood(r), takesCracked: recipes.takesCracked(r), counterMade: !!recipes.counterMade(r),
  temperable: !!temper.temperableRecipe(r),
});
const pick = (f, n) => allRecipes.filter(f).slice(0, n);
const sample = [
  ...allRecipes.slice(0, 3),
  ...pick((r) => recipes.takesHeartwood(r), 3),
  ...pick((r) => recipes.takesCracked(r), 3),
  ...pick((r) => r.family === 'furniture', 3),
  ...pick((r) => r.spec, 2),
  ...pick((r) => r.later, 1),
  ...pick((r) => recipes.counterMade(r), 1),
  ...pick((r) => r.kind === 'dish', 1),
  ...pick((r) => r.product === 'kit', 1),
];
const recipeViews = Object.fromEntries(sample.map((r) => [r.id, plain(view(r))]));
for (const r of sample) {
  for (const heartwood of [false, true]) for (const joiner of [false, true]) for (const cracked of [false, true])
    cases.push(['recipeInputs', [r.id, heartwood, joiner, cracked], plain(recipes.recipeInputs(r, { heartwood, joiner, cracked }))]);
  for (const rank of [0, 30, 100]) for (const specs of [null, { 100: r.spec ?? 'x' }])
    cases.push(['recipeOpen', [r.id, rank, specs], recipes.recipeOpen(r, rank, specs)]);
}

// ---- the trade's items ----
const lane = await import(`${src}systems/online/onlineLane.js`);
const itemCases = [];
const icall = (name, fn, ...args) => itemCases.push([name, plain(args), plain(fn(...args))]);
const itemKeys = [...new Set([...keys, 'p1:8', 'p1:14', 'p2:21', 'p2:26', 'p2:32', 'food:apple', 'food:fish', 'food:meat', 'metal:iron', 'gem:ruby', 'ore:mithril'])];
for (const k of itemKeys) for (const cc of [false, true]) {
  icall('foodTemplate', items.foodTemplate, k, cc);
  icall('mintMaterialItem', items.mintMaterialItem, k, cc);
  icall('materialLabel', items.materialLabel, k, cc);
  for (const n of [1, 2, 0]) icall('materialCountLabel', items.materialCountLabel, k, n, cc);
}
for (const [key, n, cc, slowRot, noRot] of [
  ['p1:8', 3, false, false, false], ['food:meat', 2, true, true, false], ['food:apple', 2, false, false, true], ['metal:iron', 5, false, false, true],
  ['ore:mithril', 2, false, false, false], ['nope', 2, false, false, false], ['food:egg', 1.5, false, false, false], ['work:ram', 1, false, false, false],
]) {
  const entity = { items: [] };
  const added = items.withdrawIntoPack(entity, key, n, cc, { slowRot, noRot });
  itemCases.push(['withdrawIntoPack', [key, n, cc, slowRot, noRot], plain({ added, items: entity.items })]);
}
for (const search of ['', '?online']) {
  globalThis.location = { search };
  for (const g of ['UselessItems2', 'Weapons']) itemCases.push(['knifeCustomItemsForGroup', [g, lane.isOnlinePage()], templates.knifeCustomItemsForGroup(g)]);
}
delete globalThis.location;
itemCases.push(['DISH_FOOD_ROWS', [], plain(Object.entries(templates.DISH_FOOD_ROWS).map(([t, f]) => [Number(t), f]))]);
itemCases.push(['FOOD', [], plain(survival.FOOD)]);

// ---- the book, driven step by step ----
const REFUSALS = Object.fromEntries(
  ['no-session', 'offline', 'server', 'stores-short', 'prof-closed', 'prof-need-account', 'elsewhere', 'rate', 'auth', 'prof-rank', 'marks-short', 'nope'].map((e) => [e, account.accountRefusalText(e)]),
);

/** A book on a scripted door: `step.door` the answers its calls take in turn ({ r } an answer, { throw: true } a throw). */
function rig({ character = 'c1', acct = 'a1', t0 = 1_760_000_000_000, storage = 'map', turnMs = 0, carry = null, inv = {}, embers = 0 } = {}) {
  const env = { t: t0, character, acct, queue: [], pays: [], calls: [], sleeps: [], log: [], rid: 0, store: new Map(), flush: true };
  const hands = carry ? carryHands(env, carry === 'tracked', inv, embers) : null;
  const door = new Proxy(
    {},
    {
      get(_, method) {
        if (method === 'account') return () => env.acct;
        if (method === 'then') return undefined;
        return (...args) => {
          env.calls.push([method, plain(args)]);
          const a = env.queue.shift();
          if (!a) {
            problems.push(`${here.at}: no answer scripted for ${String(method)}`);
            return Promise.reject(new Error('unscripted'));
          }
          if (a.throw) return Promise.reject(new Error('offline'));
          return Promise.resolve(structuredClone(a.r));
        };
      },
    },
  );
  const st =
    storage === 'map'
      ? { getItem: (k) => env.store.get(k) ?? null, setItem: (k, v) => void env.store.set(k, String(v)) }
      : storage === 'throw'
        ? { getItem: () => { throw new Error('denied'); }, setItem: () => { throw new Error('denied'); } }
        : null;
  const book = bookMod.createProfBook({
    door,
    storage: st,
    character: () => env.character,
    now: () => env.t,
    rid: () => `r${++env.rid}`,
    sleep: (ms) => { env.sleeps.push(ms); env.t += ms; return Promise.resolve(); },
    turnMs,
    carry: hands,
  });
  book.setStationRefund((v, rs) => env.log.push(['refund', v, rs]));
  const pay = (tag) => () => {
    const a = env.pays.shift() ?? { ok: true, st: null };
    env.log.push(['pay', tag]);
    return Promise.resolve(structuredClone(a));
  };
  const mint = (m, q) => env.log.push(['mint', plain(m), plain(q)]);
  const mintPieces = (d, w) => env.log.push(['mintCraft', plain(d), plain(w)]);
  return { env, book, pay, mint, mintPieces };
}
/** The bag and the pack: `room` 50 a material, a mint into the bag, a take with its undo; `tracked` hands give past the
 *  room, stamp each take into the save and flush it, and hold Embers. Every touch is logged. */
function carryHands(env, tracked, inv0, embers0) {
  const inv = new Map(Object.entries(inv0));
  const stamps = [];
  let embers = embers0;
  const held = (k) => inv.get(k) ?? 0;
  const room = (k) => Math.max(0, 50 - held(k));
  const hands = {
    held,
    room,
    mint(k, n) {
      const put = Math.min(n, room(k));
      inv.set(k, held(k) + put);
      env.log.push(['cmint', k, n]);
      return { bag: put, pack: 0, left: n - put };
    },
    take(k, n, stamp = null, order = null, counter = false) {
      const taken = Math.max(0, Math.min(n, held(k)));
      inv.set(k, held(k) - taken);
      env.log.push(['take', k, n, stamp ?? null, order ?? null, counter === true]);
      if (tracked && stamp) stamps.push({ id: stamp, material: k, qty: taken, order });
      return {
        taken,
        back: () => {
          inv.set(k, held(k) + taken);
          env.log.push(['back', k, taken]);
          const i = stamps.findIndex((t) => t.id === stamp);
          if (i >= 0) stamps.splice(i, 1);
        },
      };
    },
  };
  if (!tracked) return hands;
  return Object.assign(hands, {
    give(k, n) {
      inv.set(k, held(k) + n);
      env.log.push(['give', k, n]);
      return { bag: 0, pack: n, over: 0 };
    },
    stamped: (id) => stamps.some((t) => t.id === id),
    unstamp(id) {
      env.log.push(['unstamp', id]);
      const i = stamps.findIndex((t) => t.id === id);
      if (i >= 0) stamps.splice(i, 1);
    },
    stamps: () => stamps.map((t) => ({ ...t })),
    flush() {
      env.log.push(['flush']);
      return env.flush;
    },
    embers: {
      held: () => embers,
      take(n) {
        const taken = Math.min(n, embers);
        embers -= taken;
        env.log.push(['embersTake', n]);
        return { taken, back: () => { embers += taken; env.log.push(['embersBack', taken]); } };
      },
    },
  });
}
const dumpState = (s) => plain({
  open: s.open, day: s.day, character: s.character, account: s.account, readAt: Number.isFinite(s.readAt) ? s.readAt : null,
  tracks: s.tracks, today: s.today, taken: s.taken, stores: s.stores, carried: s.carried, silver: s.silver, writs: s.writs,
  caps: s.caps, made: s.made, master: s.master, marks: s.marks, hunt: s.hunt, hauls: s.hauls, reread: s.reread,
  closed: s.closed, stations: s.stations,
});

/** The ops a step may take: each the book's own call, its arguments as JSON. */
async function run(x, step) {
  const { book, pay, mint, mintPieces } = x;
  const a = step.args ?? [];
  switch (step.op) {
    case 'refresh': return book.refresh({ force: a[0] === true });
    case 'stale': return book.stale();
    case 'closed': return book.closed(a[0]);
    case 'track': return book.track(a[0]);
    case 'limit': return book.limit(a[0]);
    case 'store': return book.store(a[0]);
    case 'held': return [book.storesHeld(a[0]), book.storesWorkable(a[0]), book.held(a[0]), book.workable(a[0]), book.walled(a[0]), book.carried(a[0]), book.silver(a[0]), book.carryFull(a[0]), book.embers()];
    case 'applyStore': return book.applyStore(a[0]);
    case 'storesFull': return [law.storesFullIn(book, a[0]), law.fullWordsIn(book), law.goneIn(book, a[1] ?? '', 'vein')];
    case 'pixel': return [book.pixel(a[0], a[1]), book.pixelWanted(a[0], a[1])];
    case 'askPixels': return book.askPixels(a[0]);
    case 'dungeon': return [book.dungeon(a[0]), book.dungeonWanted(a[0])];
    case 'askDungeon': return book.askDungeon(a[0]);
    case 'groundTile': return [book.groundTile(a[0], a[1]), book.groundKey()];
    case 'askGround': return book.askGround(a[0]);
    case 'gone': return [book.taken(a[0], a[1]), book.counting(a[0], a[1]), book.gone(a[0], a[1])];
    case 'harvest': return book.harvest(a[0]);
    case 'pending': return [book.pendingHarvests, book.pendingWithdrawals, book.pendingCrafts, book.pendingDeposits];
    case 'pump': {
      const out = [];
      const p = book.pump((h, r, rank) => out.push([h, r, rank ?? null]));
      if (!p) return null;
      await p;
      return out;
    }
    case 'withdraw': return book.withdraw(a[0], a[1], mint);
    case 'settle': return book.settle(mint, a[0] === true ? mintPieces : null);
    case 'deposit': return book.deposit(a[0], a[1], { order: a[2] ?? 'all', counter: a[3] === true });
    case 'craft': {
      const o = { ...(a[1] ?? {}) };
      if (o.pay === true) o.pay = pay('pay'); else delete o.pay;
      return book.craft(a[0], o, mintPieces);
    }
    case 'brew': return book.brew(a[0], a[1], { fee: a[2] ?? 0, seat: a[3] ?? null, ...(a[4] === true ? { pay: pay('pay') } : {}) }, mintPieces);
    case 'disenchant': return book.disenchant(a[0], a[1] ?? null, a[2] === true ? { pay: pay('pay') } : {});
    case 'temper': return book.temper(a[0], a[1], a[2] ?? null, a[3] === true ? { pay: pay('pay') } : {});
    case 'reforge': return book.reforge(a[0], a[1] ?? 0, a[2] === true ? { pay: pay('pay') } : {});
    case 'stock': return book.stock(a[0], a[1]);
    case 'forgetWrits': return book.forgetWrits();
    case 'writs': return book.writs(a[0], { force: a[1] === true });
    case 'deliver': return book.deliver(a[0], a[1], a[2] ?? null);
    case 'craftDeliver': return book.craftDeliver(a[0], a[1] ?? null, a[2] ?? null);
    case 'smelt': return book.smelt(a[0], a[1], { clean: a[2] === true, stay: a[3] === true, ...(typeof a[4] === 'string' ? { pay: pay(a[4]) } : {}) });
    case 'choose': return book.choose(a[0], a[1], a[2], a[3] ?? {});
    case 'clock': x.env.t += a[0]; return null;
    case 'character': x.env.character = a[0]; return null;
    case 'account': x.env.acct = a[0]; return null;
    default: throw new Error(`unknown op ${step.op}`);
  }
}
const problems = [];
const here = { at: '' };
async function scenario(name, opts, steps) {
  Math.random = () => 0.5;
  const x = rig(opts);
  const out = [];
  for (const step of steps) {
    here.at = `${name}/${out.length}/${step.op}`;
    x.env.queue = [...(step.door ?? [])];
    x.env.pays = [...(step.pays ?? [])];
    x.env.flush = step.flush !== false;
    x.env.calls = [];
    x.env.sleeps = [];
    x.env.log = [];
    const answer = plain(await run(x, step));
    if (x.env.queue.length) problems.push(`${name}/${out.length}/${step.op}: ${x.env.queue.length} answers unasked`);
    const raw = x.env.store.get(bookMod.PROF_KEPT_KEY);
    out.push({
      ...step, answer, calls: x.env.calls, sleeps: x.env.sleeps, log: x.env.log, t: x.env.t,
      state: dumpState(x.book.state), kept: raw == null ? null : JSON.parse(raw),
    });
  }
  return { name, opts, steps: out };
}

const T0 = 1_760_000_000_000;
const DAY = Math.floor(T0 / 86_400_000);
const S0 = Math.floor(T0 / 1000);
const ok = (data) => ({ r: { ok: true, data } });
const no = (error, more = {}) => ({ r: { ok: false, error, ...more } });
const THROW = { throw: true };
const stateAnswer = (more = {}) => ok({
  day: DAY,
  character: 'c1',
  tracks: [
    { profession: 'mining', xp: 2500, rank: 15, specs: { 50: null, 100: null } },
    { profession: 'smithing', xp: 36000, rank: 60, specs: { 50: 'quartermaster', 100: null } },
    { profession: 'building', xp: 27000, rank: 51, specs: { 50: null, 100: null } },
  ],
  today: { mining: 2 },
  taken: ['vein:100:200:20000:1|vein', 'vein:100:200:20000:1|vein'],
  stores: [{ material: 'metal:iron', own: 5, bought: 2, silver: 0 }, { material: 'cloth:linen', own: 1, bought: 3, silver: 2, loose: 4 }, { material: 'ingot:iron', own: 9, bought: 0 }],
  carried: [],
  silver: { 'cloth:linen': 2, 'cloth:silk': 0, bad: 1.5 },
  writs: { today: 1, max: 3 },
  caps: { highHides: 3 },
  hunt: { hides: 1, high: 0 },
  hauls: 2,
  made: { crafts: ['dagger:iron', 'dagger:iron'], works: ['ingot:iron'], brews: [] },
  master: { made: false },
  stations: 1,
  ...more,
});
const vein = (x, y) => `vein:${x}:${y}:${DAY}:1`;
const harvestReq = (nodeKey, more = {}) => ({ node: nodeKey, kind: 'vein', climate: 226, region: 17, act: { strikes: 4, glints: 2 }, at: S0, ...more });
const harvestAnswer = (more = {}) => ok({
  store: { material: 'ore:moonstone', own: 3, bought: 0 },
  track: { profession: 'mining', xp: 2560, rank: 16, specs: { 50: null, 100: null } },
  today: 3,
  hunt: { hides: 2, high: 1 },
  ...more,
});

const scenarios = [];
scenarios.push(await scenario('harvests', {}, [
  { op: 'refresh', door: [stateAnswer()] },
  { op: 'refresh', door: [stateAnswer({ hauls: 3 })] },
  { op: 'stale' },
  { op: 'track', args: ['mining'] },
  { op: 'track', args: ['jewelcrafting'] },
  { op: 'track', args: ['fishing'] },
  { op: 'limit', args: ['outfitting'] },
  { op: 'store', args: ['metal:iron'] },
  { op: 'store', args: ['ore:mithril'] },
  { op: 'held', args: ['cloth:linen'] },
  // TAMRIEL-WIDE: a vein past the Bay
  { op: 'harvest', args: [harvestReq(vein(-3000, 2500), { foe: 7, jungle: true, watch: 'w1', material: 'ore:x' })], door: [harvestAnswer()] },
  { op: 'gone', args: [vein(-3000, 2500), 'vein'] },
  { op: 'harvest', args: [harvestReq(vein(5, 6))], door: [THROW] },
  { op: 'pending' },
  { op: 'gone', args: [vein(5, 6), 'vein'] },
  { op: 'pump' },
  { op: 'clock', args: [1000] },
  { op: 'pump' },
  { op: 'clock', args: [1500] },
  { op: 'pump', door: [no('rate')] },
  { op: 'clock', args: [5000] },
  { op: 'pump', door: [harvestAnswer({ track: { profession: 'mining', xp: 3000, rank: 17 } })] },
  { op: 'pending' },
  { op: 'harvest', args: [harvestReq(vein(7, 8))], door: [no('prof-deep-cap')] },
  { op: 'closed', args: ['deep'] },
  { op: 'harvest', args: [harvestReq(vein(9, 10))], door: [no('stores-full')] },
  { op: 'harvest', args: [harvestReq(vein(11, 12))], door: [no('node-taken')] },
  { op: 'harvest', args: [harvestReq(vein(13, 14))], door: [no('prof-hunt-high')] },
  { op: 'harvest', args: [harvestReq(vein(15, 16))], door: [no('prof-rate')] },
  { op: 'clock', args: [700_000] },
  { op: 'pump' },
  { op: 'stale' },
  { op: 'harvest', args: [harvestReq(vein(17, 18))], door: [no('prof-closed')] },
  { op: 'harvest', args: [harvestReq(vein(19, 20))], door: [no('rate')] },
  { op: 'character', args: ['c2'] },
  { op: 'pending' },
  { op: 'pump' },
  { op: 'character', args: ['c1'] },
  { op: 'clock', args: [3000] },
  { op: 'pump', door: [THROW] },
  { op: 'character', args: [null] },
  { op: 'harvest', args: [harvestReq(vein(21, 22))] },
]));
scenarios.push(await scenario('stores', {}, [
  { op: 'withdraw', args: ['metal:iron', 2], door: [no('prof-need-account')] },
  { op: 'refresh', door: [stateAnswer()] },
  { op: 'withdraw', args: ['metal:iron', 2], door: [ok({ store: { material: 'metal:iron', own: 3, bought: 2 }, qty: 2 })] },
  { op: 'withdraw', args: ['metal:iron', 1], door: [THROW, THROW, THROW] },
  { op: 'pending' },
  { op: 'withdraw', args: ['ingot:iron', 4], door: [no('rate')] },
  { op: 'settle', door: [ok({ store: { material: 'metal:iron', own: 2, bought: 2 }, material: 'metal:iron' }), no('stores-short')] },
  { op: 'withdraw', args: ['metal:iron', 50], door: [no('stores-short')] },
  { op: 'withdraw', args: ['metal:iron', 1], door: [no('prof-closed')] },
  { op: 'refresh', door: [stateAnswer({ stations: 0, made: null, master: null, writs: null })] },
  { op: 'deposit', args: ['metal:iron', 2] },
  { op: 'stock', args: ['plank:oak', 4], door: [ok({ store: { material: 'plank:oak', own: 0, bought: 4 }, balance: 96 })] },
  { op: 'stock', args: ['plank:oak', 4], door: [THROW, THROW, THROW] },
  { op: 'stock', args: ['plank:oak', 4], door: [no('marks-short')] },
  { op: 'applyStore', args: [{ material: 'gem:ruby', own: 1, bought: 0 }] },
  { op: 'store', args: ['gem:ruby'] },
  { op: 'storesFull', args: ['gem:ruby'] },
  { op: 'applyStore', args: [{ material: 'gem:ruby', own: 4000, bought: 500, gold: 500 }] },
  { op: 'storesFull', args: ['gem:ruby'] },
  { op: 'refresh', args: [true], door: [stateAnswer({ caps: { stores: 20, highHides: 3 } })] },
  { op: 'applyStore', args: [{ material: 'gem:ruby', own: 10, bought: 9.5, gold: 1 }] },
  { op: 'storesFull', args: ['gem:ruby'] },
  { op: 'storesFull', args: ['metal:iron', 'vein:100:200:20000:1'] },
  { op: 'account', args: ['a2'] },
  { op: 'stale' },
  { op: 'withdraw', args: ['metal:iron', 1], door: [ok({ store: { material: 'metal:iron', own: 1, bought: 2 } })] },
]));
const temperable = sample.find((r) => temper.temperableRecipe(r))?.id;
const dish = sample.find((r) => r.kind === 'dish')?.id;
const counter = sample.find((r) => recipes.counterMade(r))?.id;
scenarios.push(await scenario('crafts', {}, [
  { op: 'refresh', door: [stateAnswer()] },
  { op: 'craft', args: ['dagger:iron', { chain: false, clean: true, name: 'Mark', fee: 5, dye: 3, seat: 12, pay: true }], pays: [{ ok: true, st: { v: 'v1', n: 50 } }], door: [ok({ stores: [{ material: 'ingot:iron', own: 8, bought: 0 }], track: { profession: 'smithing', xp: 36100, rank: 60 }, pieces: [1] })] },
  { op: 'craft', args: ['dagger:iron', { chain: false, pay: true }], pays: [{ ok: false, text: 'No gold' }] },
  { op: 'craft', args: ['dagger:iron', { chain: false, heartwood: true, cracked: true, seat: -1, dye: 2.5 }], door: [THROW, THROW, THROW] },
  { op: 'pending' },
  { op: 'settle', args: [true], door: [ok({ stores: [], track: { profession: 'smithing', xp: 36200, rank: 60 } })] },
  { op: 'craft', args: ['dagger:iron', { chain: false, pay: true }], pays: [{ ok: true, st: { v: 'v2' } }], door: [no('prof-rank', { rs: 'sig' })] },
  { op: 'craft', args: [dish, { chain: false }], door: [ok({ stores: [] })] },
  { op: 'craft', args: [counter, { chain: false }], door: [ok({ stores: [], firstPaid: false })] },
  { op: 'craft', args: [counter, { chain: false }], door: [ok({ stores: [], firstPaid: true })] },
  { op: 'craft', args: ['dagger:iron', { chain: false, master: ['a', 5, 'b'] }], door: [ok({ day: Math.floor(S0 / 86400), card: 1 })] },
  { op: 'craft', args: ['dagger:iron', { chain: false, master: ['a'] }], door: [no('prof-master-day')] },
  { op: 'craft', args: ['nope', { chain: false }], door: [no('prof-recipe')] },
  { op: 'brew', args: ['Cure Poison', ['p1:8', 'p1:9'], 25, 3, true], pays: [{ ok: true, st: { v: 'v3' } }], door: [ok({ stores: [{ material: 'p1:8', own: 0, bought: 0 }], track: { profession: 'provisioning', xp: 10 } })] },
  { op: 'brew', args: ['Cure Poison', null, 2.5, -1], door: [no('server'), no('server'), no('server')] },
  { op: 'disenchant', args: ['prov1', null, true], pays: [{ ok: true, st: { v: 'v4' } }], door: [ok({ store: { material: 'essence:arcane', own: 3, bought: 0 }, track: { profession: 'enchanting', xp: 40 } })] },
  { op: 'disenchant', args: ['prov2', { realm: 1 }], door: [THROW] },
  { op: 'disenchant', args: ['prov2', null, true], pays: [{ ok: false, text: 'Short' }] },
  { op: 'disenchant', args: ['prov3'], door: [no('rate')] },
  { op: 'disenchant', args: ['prov3'], door: [ok({ rs: 'sig2' })] },
  { op: 'temper', args: [temperable, 2, 'prov9', true], pays: [{ ok: true, st: { v: 'v5' } }], door: [ok({ stores: [{ material: 'ingot:iron', own: 7 }], track: { profession: 'smithing', xp: 36300 } })] },
  { op: 'temper', args: [temperable, 2, null], door: [no('prof-temper', { data: { rs: 'sig3' } })] },
  { op: 'temper', args: [temperable, 3, null, true], pays: [{ ok: false, text: 'No' }] },
  { op: 'reforge', args: [3, 2, true], pays: [{ ok: true, st: { v: 'v6' } }], door: [ok({ store: { material: 'essence:arcane', own: 1 } })] },
  { op: 'reforge', args: [3], door: [no('offline'), no('offline'), no('offline')] },
  { op: 'reforge', args: [3], door: [no('prof-closed')] },
  { op: 'stale' },
]));
scenarios.push(await scenario('works', {}, [
  { op: 'refresh', door: [stateAnswer()] },
  { op: 'smelt', args: ['ingot:iron', 2, true, false, 'at:ingot:iron'], pays: [{ ok: true, st: { v: 'v7' } }], door: [ok({ store: { material: 'ingot:iron', own: 11 }, stores: [{ material: 'metal:iron', own: 1 }], track: { profession: 'smithing', xp: 36400 }, xp: 20, own: 2 })] },
  { op: 'smelt', args: ['ingot:iron', 2, false, true], door: [THROW, THROW, THROW] },
  { op: 'smelt', args: ['ingot:iron', 2, false, true], door: [no('stores-short')] },
  { op: 'smelt', args: ['ingot:iron', 1, false, false, 'pay'], pays: [{ ok: false, text: 'Fee' }] },
  { op: 'smelt', args: ['ingot:daedric', 1], door: [ok({ store: { material: 'ingot:daedric', own: 1 } })] },
  { op: 'smelt', args: ['nope', 1], door: [no('prof-recipe')] },
  { op: 'writs', args: [17], door: [ok({ writs: [{ id: 'w1', tier: 1 }], today: 1, max: 3 })] },
  { op: 'writs', args: [17] },
  { op: 'writs', args: [17, true], door: [ok({ writs: [], today: 2, max: 3 })] },
  { op: 'writs', args: [62], door: [no('offline'), no('offline'), no('offline')] },
  { op: 'forgetWrits' },
  { op: 'writs', args: [17], door: [no('prof-closed')] },
  { op: 'refresh', args: [true], door: [stateAnswer()] },
  { op: 'deliver', args: ['w1', 17], door: [ok({ store: { material: 'metal:iron', own: 0 }, track: { profession: 'mining', xp: 2600 }, marks: 10, today: 2 })] },
  { op: 'deliver', args: ['w2', 17, { card: 1 }], door: [THROW, THROW, THROW] },
  { op: 'deliver', args: ['w2', 17], door: [no('writ-done')] },
  { op: 'craftDeliver', args: ['cw1', [{ id: 'piece1' }], null], door: [ok({ track: { profession: 'smithing', xp: 36500 }, today: 3 })] },
  { op: 'craftDeliver', args: ['cw2'], door: [no('rate')] },
  { op: 'choose', args: ['mining', 50, 'prospector', {}], door: [ok({ track: { profession: 'mining', xp: 25000, rank: 50, specs: { 50: 'prospector', 100: null } }, marks: 900 })] },
  { op: 'choose', args: ['smithing', 50, 'weaponsmith', { trial: true }], door: [no('prof-respec-lock')] },
  { op: 'choose', args: ['jewelcrafting', 50, 'gemcutter', { trial: false }], door: [THROW, THROW, THROW] },
  { op: 'choose', args: ['smithing', 50, 'armoursmith'], door: [no('prof-spec-stale'), stateAnswer()] },
  { op: 'track', args: ['mining'] },
]));
scenarios.push(await scenario('ground', {}, [
  { op: 'askPixels', args: [[[1, 2]]], door: [no('prof-closed')] },
  { op: 'refresh', door: [stateAnswer()] },
  // TAMRIEL-WIDE: pixels past the Bay's 0..999
  { op: 'askPixels', args: [[[100, 200], [-3000, 2500], [1500, -40]]], door: [ok({ pixels: [
    { x: 100, y: 200, state: 'confirmed', climate: 226, region: 17 },
    { x: -3000, y: 2500, state: 'disputed', climate: 229, region: 63, jungle: true },
    { x: 1500, y: -40, state: 'none' },
  ] })] },
  { op: 'pixel', args: [100, 200] },
  { op: 'pixel', args: [-3000, 2500] },
  { op: 'pixel', args: [7, 7] },
  { op: 'askPixels', args: [[[100, 200], [-3000, 2500]]] },
  { op: 'harvest', args: [harvestReq(vein(100, 200))], door: [harvestAnswer()] },
  { op: 'pixel', args: [100, 200] },
  { op: 'askPixels', args: [[[100, 200]]], door: [ok({ pixels: [{ x: 100, y: 200, state: 'confirmed', climate: 226, region: 17 }] })] },
  { op: 'askPixels', args: [[[5, 5]]], door: [no('prof-closed')] },
  { op: 'refresh', args: [true], door: [stateAnswer()] },
  { op: 'askDungeon', args: [77], door: [ok({ dungeons: [{ id: 77, state: 'confirmed', climate: 1, region: 2 }] })] },
  { op: 'dungeon', args: [77] },
  { op: 'askDungeon', args: [77] },
  { op: 'askDungeon', args: [78], door: [ok({ dungeons: [] })] },
  { op: 'dungeon', args: [78] },
  { op: 'harvest', args: [{ node: `dvein:77:${DAY}:2`, kind: 'vein', climate: 1, region: 2, act: {}, at: S0 }], door: [harvestAnswer()] },
  { op: 'dungeon', args: [77] },
  { op: 'askDungeon', args: [77], door: [ok({ dungeons: [{ id: 77, state: 'confirmed' }] })] },
  { op: 'groundTile', args: [1, 3] },
  { op: 'askGround', args: [[[1, 3], [-47, 39], [500, 0], 'x', [1, 3]]], door: [ok({ day: DAY, laid: true, tiles: [
    [1, 3, tiles.packTile(1, 3, [[100, 200], [101, 201]])],
    [-47, 39, tiles.packTile(-47, 39, [[-3000, 2500]])],
  ] })] },
  { op: 'groundTile', args: [1, 3] },
  { op: 'groundTile', args: [-47, 39] },
  { op: 'askGround', args: [[[2, 2]]] },
  { op: 'clock', args: [1000] },
  { op: 'askGround', args: [[[2, 2]]], door: [ok({ day: DAY - 1, laid: true, tiles: [] })] },
  { op: 'clock', args: [30_000] },
  { op: 'askGround', args: [[[2, 2]]], door: [ok({ day: DAY, laid: true, tiles: [[2, 2, 5]] })] },
  { op: 'groundTile', args: [2, 2] },
  { op: 'clock', args: [86_400_000] },
  { op: 'groundTile', args: [1, 3] },
  { op: 'pixel', args: [100, 200] },
]));
const carriedState = stateAnswer({ carried: [
  { material: 'metal:iron', own: 3, bought: 1, gold: 0 },
  { material: 'plank:oak', own: 2, bought: 0, gold: 1 },
  { material: 'metal:tin', own: 3, bought: 0 },
  { material: 'ingot:ebony', own: 2, bought: 0 },
  { material: 'part:daedra-heart', own: 2, bought: 0 },
] });
const carryInv = { 'metal:iron': 4, 'plank:oak': 2, 'metal:tin': 3, 'ore:moonstone': 49, 'ingot:ebony': 2, 'part:daedra-heart': 2 };
const carriedHarvest = ok({
  carry: true, material: 'ore:moonstone', qty: 2, gem: 'gem:ruby', extra: 'food:meat', extraQty: 2,
  carried: { material: 'ore:moonstone', own: 51, bought: 0 }, gemCarried: { material: 'gem:ruby', own: 1, bought: 0 },
  track: { profession: 'mining', xp: 2600, rank: 16 }, today: 4,
});
for (const kind of ['tracked', 'plain']) {
  scenarios.push(await scenario(`carrying ${kind}`, { carry: kind, inv: carryInv, embers: 3 }, [
    { op: 'refresh', door: [carriedState] },
    { op: 'held', args: ['metal:iron'] },
    { op: 'held', args: ['plank:oak'] },
    { op: 'held', args: ['ore:moonstone'] },
    { op: 'harvest', args: [harvestReq(vein(30, 40), { material: 'ore:moonstone' })], door: [carriedHarvest] },
    { op: 'held', args: ['ore:moonstone'] },
    { op: 'storesFull', args: ['ore:moonstone'] },
    { op: 'storesFull', args: ['metal:iron'] },
    { op: 'deposit', args: ['metal:iron', 2], door: [ok({ store: { material: 'metal:iron', own: 7, bought: 2 }, carried: { material: 'metal:iron', own: 1, bought: 1 } })] },
    { op: 'deposit', args: ['metal:iron', 1], flush: false, door: kind === 'plain' ? [ok({ store: { material: 'metal:iron', own: 8, bought: 2 } })] : [] },
    { op: 'deposit', args: ['plank:oak', 1], door: [THROW, THROW, THROW] },
    { op: 'pending' },
    { op: 'deposit', args: ['plank:oak', 1], door: [no('rate')] },
    { op: 'pending' },
    { op: 'settle', door: [no('stores-full'), ok({ store: { material: 'plank:oak', own: 1 }, carried: { material: 'plank:oak', own: 1, bought: 0, gold: 1 } })] },
    { op: 'deposit', args: ['metal:iron', 10] },
    { op: 'deposit', args: ['metal:iron', 0] },
    { op: 'withdraw', args: ['metal:iron', 2], door: [ok({ store: { material: 'metal:iron', own: 5, bought: 2 }, carried: { material: 'metal:iron', own: 3, bought: 1 }, qty: 2 })] },
    { op: 'craft', args: ['dagger:iron', { chain: false }], door: [ok({ store: { material: 'metal:tin', own: 1 } }), ok({ stores: [{ material: 'metal:tin', own: 0 }] })] },
    { op: 'harvest', args: [harvestReq(vein(31, 41), { material: 'ore:moonstone' })], door: [THROW] },
    { op: 'withdraw', args: ['metal:iron', 1], door: [THROW, THROW, THROW] },
    { op: 'clock', args: [700_000] },
    { op: 'pump', door: [no('prof-node')] },
    { op: 'settle', door: [ok({ store: { material: 'metal:iron', own: 4, bought: 2 }, carried: { material: 'metal:iron', own: 4, bought: 1 }, qty: 1 })] },
    { op: 'held', args: ['metal:iron'] },
    { op: 'smelt', args: ['ingot:daedric', 1, false, true], door: [ok({ store: { material: 'ingot:ebony', own: 1 } }), ok({ store: { material: 'part:daedra-heart', own: 1 } }), no('stores-short')] },
    { op: 'smelt', args: ['ingot:daedric', 1, false, true], door: [ok({ store: { material: 'ingot:daedric', own: 1 }, stores: [{ material: 'ingot:ebony', own: 0 }] })] },
    { op: 'smelt', args: ['ingot:daedric', 5, false, true] },
    { op: 'smelt', args: ['ingot:iron', 2], door: [ok({ store: { material: 'ingot:iron', own: 11 }, own: 2 }), ok({ store: { material: 'ingot:iron', own: 9 }, carried: { material: 'ingot:iron', own: 2 }, qty: 2 })] },
    { op: 'held', args: ['ingot:iron'] },
  ]));
}
scenarios.push(await scenario('no storage', { storage: null }, [
  { op: 'refresh', door: [stateAnswer()] },
  { op: 'harvest', args: [harvestReq(vein(1, 1))], door: [THROW] },
  { op: 'pending' },
]));
scenarios.push(await scenario('storage throws', { storage: 'throw', turnMs: 3_600_000 }, [
  { op: 'refresh', door: [no('offline'), stateAnswer()] },
  { op: 'harvest', args: [harvestReq(vein(1, 1))], door: [THROW] },
  { op: 'pending' },
  { op: 'gone', args: [vein(1, 1), 'vein'] },
  { op: 'clock', args: [2500] },
  { op: 'pump', door: [harvestAnswer()] },
  { op: 'pending' },
]));
scenarios.push(await scenario('refused reads', {}, [
  { op: 'refresh', door: [no('prof-closed')] },
  { op: 'stale' },
  { op: 'refresh' },
  { op: 'clock', args: [30_000] },
  { op: 'refresh', door: [no('offline'), no('offline'), no('offline')] },
  { op: 'clock', args: [30_000] },
  { op: 'refresh', door: [stateAnswer({ day: 'x', character: null, stores: [null, { material: 7 }], silver: [] })] },
]));

if (problems.length) throw new Error(`the book's script is off:\n${problems.join('\n')}`);

export default async function (outDir) {
  writeFileSync(join(outDir, 'law.json'), JSON.stringify({ tables, cases, recipes: recipeViews }));
  writeFileSync(join(outDir, 'items.json'), JSON.stringify({ cases: itemCases }));
  writeFileSync(join(outDir, 'book.json'), JSON.stringify({ refusals: REFUSALS, recipes: recipeViews, scenarios }));
}
