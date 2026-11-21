// src/world/lefayMonument.js against the Rust (crates/dfo-rulesl lefay): fixtures/dfo-rulesl/e_lefay.json. The words
// (the text core's English), the towns, and the spots on made-up towns' walk grids: each grid is laid by the real
// CityNavigation from made-up blocks (setBlockData, the enhanced water table, as lefaySpotOf lays it), written a hex
// nibble a cell (the weight; the low bits are 0).
const src = '../../../src/';
const L = await import(`${src}world/lefayMonument.js`);
const { CityNavigation } = await import(`${src}world/city/cityNavigation.js`);
const { ruleslCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = ruleslCases();
const rng = mulberry32(65);
const pick = (a) => a[Math.floor(rng() * a.length)];

const plain = (o) => ({ title: o.title, subs: [...o.subs], plaque: [...o.plaque], read: [...o.read], laid: o.laid, steal: o.steal });
add('text', ['lefay'], { ...plain(L.LEFAY_TEXT), years: L.LEFAY_TEXT.years, epithet: L.LEFAY_TEXT.epithet });
add('text', ['stewart'], plain(L.STEWART_TEXT));
add('rows', [], L.LEFAY_ROWS.map((r) => [r.id, r.label]));
add('keys', [], [L.LEFAY_KEY, L.STEWART_KEY]);
for (const n of [0, 1, 2, -1, 1.5, 1000, 21]) add('count', [n], L.LEFAY_TEXT.count(n));
for (const [r, name] of [[17, 'Gothway Garden'], [17, 'Daggerfall'], [16, 'Gothway Garden'], [17, 'gothway garden']])
  add('isLefayTown', [r, name], L.isLefayTown({ regionIndex: r, name }));
for (const [key, s] of [['imperial-city', 312], ['imperial-city', 311], ['other', 312], [null, 312]])
  add('isStewartSlice', [key, s], L.isStewartSlice(key ? { capital: { key, s } } : {}));
add('stewartSpot', [], L.stewartSpot());
add('stewartAt', [], [...L.STEWART_AT]);
for (const m of [1.6, 3.6, 5.8, 7]) add('discCells', [m], L.discCells(m));

const gridText = (nav) => Array.from(nav.grid, (b) => (b >> 4).toString(16)).join('');
// a town's blocks: a 16 x 16 ground of patches (grass, dirt, stone, a road band, water), a 64 x 64 automap with
// buildings as boxes
function block(wall = false, shut = false) {
  const base = pick([2, 2, 1, 3]);
  const tiles = Array.from({ length: 16 }, () => Array.from({ length: 16 }, () => base));
  const road = Math.floor(rng() * 16);
  for (let i = 0; i < 16; i++) if (rng() < 0.9) tiles[rng() < 0.5 ? road : i][rng() < 0.5 ? i : road] = pick([46, 47, 55]);
  for (let k = Math.floor(rng() * 3); k > 0; k--) tiles[Math.floor(rng() * 16)][Math.floor(rng() * 16)] = pick([0, 5, 20]);
  const auto = new Uint8Array(64 * 64);
  for (let k = Math.floor(rng() * 6); k > 0; k--) {
    const x0 = Math.floor(rng() * 56), y0 = Math.floor(rng() * 56), w = 4 + Math.floor(rng() * 12), h = 4 + Math.floor(rng() * 12);
    for (let y = y0; y < Math.min(64, y0 + h); y++) for (let x = x0; x < Math.min(64, x0 + w); x++) auto[y * 64 + x] = 1;
  }
  if (wall) for (let i = 0; i < 8 * 64; i++) auto[i] = 1;
  if (shut) auto.fill(1);
  return { dfBlock: { rmbBlock: { fldHeader: { autoMapData: auto, groundData: { groundTiles: tiles.map((c) => c.map((r) => ({ textureRecord: r }))) } } } } };
}
for (let k = 0; k < 20; k++) {
  const wall = k % 4 === 0, shut = k === 7;
  const width = pick([1, 2, 2, 3]), height = pick([1, 2, 2]);
  const blocks = [];
  for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) blocks.push({ x, y, ...block(wall && y === height - 1, shut) });
  const loc = { width, height, blocks };
  const nav = new CityNavigation(width, height);
  for (const b of blocks) {
    const fld = b.dfBlock.rmbBlock.fldHeader;
    nav.setBlockData(b.x, b.y, fld.autoMapData, (tx, ty) => fld.groundData.groundTiles[tx][ty].textureRecord, { enhancedWater: true });
  }
  const g = gridText(nav);
  const from = rng() < 0.5 ? { gx: Math.floor(rng() * nav.width), gy: Math.floor(rng() * nav.height) } : null;
  const spotOf = L.lefaySpotOf(loc);
  const spot = L.lefaySpot(nav, from);
  const carved = spotOf ? L.carveLefay(nav, spotOf) : 0;
  add('grid', [nav.width, nav.height, g, from], {
    entrance: L.northEntrance(navOf(g, nav.width, nav.height)),
    spot,
    spotOf,
    carved,
  });
}
function navOf(g, w, h) {
  const n = new CityNavigation(1, 1);
  n.width = w;
  n.height = h;
  n.grid = Uint8Array.from(g, (c) => parseInt(c, 16) << 4);
  return n;
}
console.log(`e_lefay: ${write('e_lefay.json')} cases`);
