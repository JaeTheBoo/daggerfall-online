// The living world's rule files against the Rust (crates/dfo-rulesg): livingWatch.js watchStep, roadStrike.js
// strikeRoad, troubleFoes.js troubleFoesOf (on the Bay and past it) and remainsGoods.js's goods (livingRemainsLay).
await import('../items/boot.mjs');
const src = '../../../src/';
const { watchStep, WATCH_WAIT } = await import(`${src}scenes/livingWorld/livingWatch.js`);
const { createRoadStrike, ROAD_SPARED, ROAD_STRUCK } = await import(`${src}scenes/livingWorld/roadStrike.js`);
const { troubleFoesOf } = await import(`${src}scenes/livingWorld/troubleFoes.js`);
const { livingRemainsLay } = await import(`${src}scenes/livingWorld/remainsGoods.js`);
const { faunaBandAt } = await import(`${src}systems/tamrielFauna.js`);
const loot = await import(`${src}systems/loot/loot.js`);
const tt = await import(`${src}systems/item/itemTemplates.js`);
const rri = await import(`${src}systems/roleplayRealismItems/rriItems.js`);
const { setModSetting } = await import(`${src}systems/modSettings.js`);
const books = await import(`${src}systems/books.js`);
const { ENEMY_BASICS } = await import(`${src}characters/enemy/enemyBasics.js`);
const { rulesgCases, mulberry32, recorder } = await import('./cases.mjs');

const { add, write } = rulesgCases();
const rng = mulberry32(2727);

// ── livingWatch ──
{
  const log = [];
  const town = (name) => ({
    name,
    lend: (res) => log.push(['lend', name, res.id]),
    slain: (p) => log.push(['slain', name, p.living.id, p.pos]),
    killed: (p) => log.push(['killed', name, p.living.id, p.pos]),
    back: (res) => log.push(['back', name, res.id]),
  });
  const T = { A: town('A'), B: town('B') };
  const R = { r1: { id: 'r1', guard: true }, r2: { id: 'r2', guard: false }, r3: { id: 'r3', guard: true }, r4: { id: 'r4', guard: true },
    r5: { id: 'r5', guard: true }, r6: { id: 'r6', guard: true }, r7: { id: 'r7', guard: true } };
  const homes = { r1: 'A', r2: 'A', r3: 'B', r5: 'B', r6: 'A', r7: 'B' };
  const G = {};
  const mk = (id, res, known) => {
    G[id] = { id, livingFrom: known ? { id: res, res: R[res], town: T[homes[res]] } : { id: res }, ai: { feet: [id * 10, 1, -id * 1000] } };
    return G[id];
  };
  // a script of beats: [standing guard ids, deaths {id: [corpse, by]}, ids resolvable this beat]
  const script = [
    [[1, 2], {}, []],
    [[1, 2, 3, 4], {}, []],
    [[1, 2, 3, 4], { 1: [true, 'player'] }, []],
    [[1, 3, 4, 5], { 2: [true, 'player'] }, ['r3']],
    [[1, 3, 4, 5, 6], { 5: [true, 'beast'] }, []],
    [[1, 4, 6], {}, []],
    [[4, 6, 7], { 6: [false, 'player'] }, ['r7']],
    [[4, 7], { 7: [true, null] }, []],
  ];
  const plan = { 1: ['r1', true], 2: ['r2', true], 3: ['r3', false], 4: ['r4', false], 5: ['r5', true], 6: ['r6', true], 7: ['r7', false] };
  const turned = [];
  const beats = [];
  let resolvable = new Set();
  const step = (standing, deaths) => {
    for (const [id, [corpse, by]] of Object.entries(deaths)) Object.assign(G[id], { dead: true, corpse, killedBy: by });
    const guards = standing.map((id) => G[id] ?? mk(id, ...plan[id]));
    log.length = 0;
    watchStep(turned, guards, {
      resolve: (id) => (resolvable.has(id) ? { res: R[id], town: T[homes[id]] } : null),
      localOf: (t, feet) => (feet ? [feet[0] - (t.name === 'A' ? 100 : 200), feet[1], feet[2]] : null),
    });
    beats.push([...log]);
  };
  for (const [standing, deaths, res] of script) {
    resolvable = new Set(res);
    step(standing, deaths);
  }
  resolvable = new Set();
  for (let i = 0; i < WATCH_WAIT + 3; i++) step([4, 7], {});
  add('watchStep', [script, plan, homes, WATCH_WAIT + 3], { beats, left: turned.map((w) => w.guard.id) });
}

// ── roadStrike ──
for (let c = 0; c < 160; c++) {
  const eye = [rng() * 10 - 5, 1 + rng(), rng() * 10 - 5];
  const a = rng() * Math.PI * 2;
  const dir = [Math.sin(a), rng() * 0.4 - 0.2, Math.cos(a)];
  const seats = Array.from({ length: c % 5 }, (_, i) => ({
    pos: [eye[0] + dir[0] * (0.5 + rng() * 3) + rng() * 0.6 - 0.3, eye[1] - 1.6 + rng() * 0.4, eye[2] + dir[2] * (0.5 + rng() * 3) + rng() * 0.6 - 0.3],
    person: { k: i, spared: rng() < 0.2, ok: rng() < 0.85 },
  }));
  const wall = c % 7 === 0 ? 0.5 : c % 7 === 1 ? NaN : Infinity;
  const open = c % 11 !== 0;
  const blood = [];
  const strike = createRoadStrike({
    roads: () => (c % 13 === 0 ? null : { talkSeats: () => seats, slain: (p) => p.ok }),
    open: () => open,
    collider: { raycast: () => wall },
    cityGuards: { playerSparesPerson: (p) => p.spared },
    hitEffects: { showBloodSplash: (_k, at) => blood.push(at) },
    playerEntity: {},
  });
  const got = strike(eye, dir);
  add('strikeRoad', [c % 13 !== 0 && open, eye, dir, seats.map((s) => [s.pos, s.person]), wall],
    { got: got === false ? 'missed' : got === ROAD_SPARED ? 'spared' : got === ROAD_STRUCK ? 'struck' : 'other', blood });
}

// ── troubleFoes ──
{
  const foesOf = troubleFoesOf({ faunaAt: (px, py) => faunaBandAt(px, py) });
  const spots = [[200, 300], [-1200, 1400], [3800, 1500], [1700, -600], [2400, 900], [null, null], [-6000, -6000]];
  const bands = spots.map(([px, py]) => [px, py, px == null ? null : faunaBandAt(px, py)]);
  for (let c = 0; c < 140; c++) {
    const [px, py] = spots[c % spots.length];
    const q = { climateIndex: [223, 224, 226, 227, 229, 230, 231, 232, 500][c % 9], px: px ?? undefined, py: py ?? undefined,
      dungeonType: c % 6 === 5 ? c % 18 : undefined, minute: (c * 97) % 1440 + (c % 10 === 9 ? 1440 * 3 : 0), level: 1 + (c % 30), size: 1 + (c % 6) };
    const r = recorder(c + 1);
    const got = foesOf({ ...q, rolls: r.roll });
    add('troubleFoes', [{ ...q, px: px ?? null, py: py ?? null, dungeonType: q.dungeonType ?? null }, r.rolls], got);
  }
  add('faunaBands', [], bands);
}

// ── remainsGoods ──
// The generator as the item fixtures boot it, with no MAGIC.DEF and no spells (both read from ARENA2) and the other
// systems' pile extras taken off, so the chain is held alone; loot.js itself is dfo-loot's, held by its own fixtures.
for (const n of ['REST', 'field-repair-kit', 'healing-potion', 'lockpick']) loot.registerEnemyLootExtra(n, null);
for (const n of ['REST', 'field-repair-kit', 'healing-potion', 'foraging']) loot.registerTabledLootHandler(n, null);
const GROUPS = ['Weapons', 'Armor', 'MensClothing', 'WomensClothing', 'Books', 'ReligiousItems', 'Gems', 'Jewellery'];
add('lootState', [], { customs: Object.fromEntries(GROUPS.map((g) => [g, tt.customItemsForGroup(g)])), bookIds: books.SHELF_BOOK_IDS.slice(0, books.CLASSIC_BOOK_COUNT) });
for (const on of [true, false]) {
  setModSetting(rri.RRI_VENDOR, 'lootRebalance', on);
  setModSetting(rri.RRI_VENDOR, 'conditionBasedPrices', on);
  for (let c = 0; c < 24; c++) {
    const cls = [128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 145, 0, 9999][c % 20];
    const res = { id: `lw:${c}:${on}`, name: ['Aldo', 'Brenna', 'Cyrus'][c % 3], cls, level: [1, 0, 3.7, 12, 30, -2][c % 6], sex: c % 2 ? 'female' : 'male',
      town: c * 1000003 - 5, home: c % 4 === 0 ? c : undefined };
    const key = c % 5 === 0 ? `remains:${c}` : res.id;
    const items = livingRemainsLay({ layRemains: (it) => it }, res, [0, 0, 0], key);
    add('remainsGoods', [on, { ...res, home: res.home ?? null }, ENEMY_BASICS[cls]?.lootTableKey ?? null, key, !!ENEMY_BASICS[cls]?.corpseTexture],
      items === null ? null : JSON.parse(JSON.stringify(items)));
  }
}

console.log(`rulesg b_living: ${write('b_living.json')} cases`);
