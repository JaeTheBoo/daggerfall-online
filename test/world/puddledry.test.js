// PUDDLE-DRY: a block's puddles and ponds are dry ground, its moat or its sea kept (world/puddleDry.js), served so
// through the block's one door (formats/blocksFile.js getBlock). The fixtures are the producer's: a block's 256 ground
// bytes read by BlocksFile's own ground reader, so every tile is the shape every reader of the ground is handed.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, existsSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { BlocksFile } from '../../src/formats/blocksFile.js';
import { dryPuddles, groundTileWet, keepsWater, groundAsPlaced } from '../../src/world/puddleDry.js';
import { PUDDLE_RECORDS } from '../../src/world/puddleMask.js';
import { SHALLOW_WHOLE, SHALLOW_DRAWN } from '../../src/world/water/waterCorners.js';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const read = (p) => readFileSync(join(ROOT, p), 'utf8');
const ARENA2 = process.env.ARENA2_PATH;

const SAND = 1, GRASS = 2, POOL = 23, ART = 8, TURNED_GRASS = 2 | 0x40;
/** A block's ground as BLOCKS.BSA stores it, read by the reader's own code: `paint(x, y)` answers each tile's byte. */
function ground(paint) {
  const bytes = new Uint8Array(256);
  for (let y = 0; y < 16; y++) for (let x = 0; x < 16; x++) bytes[y * 16 + x] = paint(x, y);
  return new BlocksFile()._readRmbGroundTilesData({ pos: 0 }, { bytes });
}
const bits = (g, x, y) => g[x][y].tileBitfield;

test('PUDDLE-DRY the puddle records: DFU\'s shallow-water art (SHALLOW_WHOLE) and WATER-DRAW1\'s (SHALLOW_DRAWN), one list, WATER-PUDDLE\'s own (audit24: one home)', () => {
  assert.match(read('src/world/puddleDry.js'), /import \{ PUDDLE_RECORDS \} from '\.\/puddleMask\.js';/);
  assert.deepEqual(PUDDLE_RECORDS, [...SHALLOW_WHOLE, ...SHALLOW_DRAWN].sort((a, b) => a - b));
  assert.deepEqual(PUDDLE_RECORDS, [8, 9, 23, 33, 34, 35, 36]);
});

test('PUDDLE-DRY a lone pool in the sand is sand - the tile takes the ground most of its eight dry neighbours stand on, its byte whole (mutants: no tile dried; the least common; the neighbour\'s turn dropped; a wet neighbour taken)', () => {
  const g = ground((x, y) => (x === 5 && y === 5 ? POOL : (x === 4 && y >= 4 && y <= 6 ? TURNED_GRASS : SAND)));
  assert.equal(groundTileWet(g[5][5]), true, 'the pool is water to the draw');
  assert.equal(dryPuddles(g), 1);
  assert.equal(bits(g, 5, 5), SAND, 'five sand neighbours to three grass: sand');
  assert.equal(groundTileWet(g[5][5]), false);
  assert.deepEqual(g[5][5], { tileBitfield: SAND, textureRecord: SAND, isRotated: false, isFlipped: false }, 'the reader\'s shape');
  // water on three diagonals is no ground to take: sand three (two square, one diagonal) to grass two, and the water
  // (three, the first the walk meets) never in the running
  const k = ground((x, y) => {
    const d = `${x - 7},${y - 7}`;
    if (d === '0,0') return POOL;
    if (['-1,-1', '-1,1', '1,1'].includes(d)) return 0;
    if (['0,-1', '1,0', '1,-1'].includes(d)) return SAND;
    if (['-1,0', '0,1'].includes(d)) return GRASS;
    return 3;
  });
  dryPuddles(k);
  assert.equal(bits(k, 7, 7), SAND, 'the dry ground\'s, never the water\'s');
  const h = ground((x, y) => (x === 9 && y === 9 ? ART : TURNED_GRASS));
  dryPuddles(h);
  assert.deepEqual(h[9][9], { tileBitfield: TURNED_GRASS, textureRecord: GRASS, isRotated: true, isFlipped: false }, 'turned grass all round: turned grass');
});

test('PUDDLE-DRY a patch of puddle art alone is a puddle whatever its size; one tile of anything wet is too - a lone water tile, a lone shore sliver, the zero byte\'s pond (mutants: the size rule only; the art rule only)', () => {
  const g = ground((x, y) => {
    if (y === 2 && x >= 2 && x <= 4) return [ART, POOL, 9][x - 2];   // three tiles of art in a row
    if (x === 10 && y === 10) return 0;                                // the zero byte: DFU's one-tile pond
    if (x === 13 && y === 3) return 6;                                 // a lone shore edge
    return GRASS;
  });
  assert.equal(groundTileWet(g[10][10]), true, 'the zero byte is record 0: water');
  assert.equal(dryPuddles(g), 5);
  for (const [x, y] of [[2, 2], [3, 2], [4, 2], [10, 10], [13, 3]]) assert.equal(bits(g, x, y), GRASS, `${x},${y} dried`);
});

test('PUDDLE-DRY a pond dries as one field: its heart and its shore ring the ground most of its border stands on, each border tile once; a hard-edged basin too (mutants: no pond dried; a border tile counted per touch; a patchwork)', () => {
  const pond = new Map([['5,5', 0], ['6,5', 0], ['4,5', 21], ['7,5', 21], ['5,4', 21], ['6,4', 21], ['5,6', 21], ['6,6', 21]]);
  const g = ground((x, y) => {
    if (pond.has(`${x},${y}`)) return pond.get(`${x},${y}`);
    if ((x === 11 || x === 12) && (y === 11 || y === 12)) return 0;   // a 2x2 basin, no shore
    if (x === 10 && y >= 10 && y <= 13) return SAND;                  // sand on the basin's west: four tiles
    return GRASS;
  });
  assert.equal(dryPuddles(g), 12, 'eight of the pond, four of the basin');
  for (const k of pond.keys()) assert.equal(bits(g, ...k.split(',').map(Number)), GRASS, `${k}: the pond is grass, its heart with its shore`);
  // the basin's border: sand four (the west column), grass eight - and a tile by the sand would take sand alone
  for (const [x, y] of [[11, 11], [12, 11], [11, 12], [12, 12]]) assert.equal(bits(g, x, y), GRASS, `${x},${y}: one ground, the border's most`);
  // a basin's border tile once, not once a touch: sand at the four corners and one side (five tiles, six touches),
  // grass on four sides (four tiles, eight touches), stone on three (three, six)
  const paint = new Map([['3,3', SAND], ['6,3', SAND], ['3,6', SAND], ['6,6', SAND], ['4,3', SAND], ['5,3', GRASS], ['4,6', GRASS], ['5,6', GRASS], ['3,4', GRASS], ['3,5', 3], ['6,4', 3], ['6,5', 3]]);
  const h = ground((x, y) => (x >= 4 && x <= 5 && y >= 4 && y <= 5 ? 0 : paint.get(`${x},${y}`) ?? GRASS));
  dryPuddles(h);
  assert.deepEqual([[4, 4], [5, 4], [4, 5], [5, 5]].map(([x, y]) => bits(h, x, y)), [SAND, SAND, SAND, SAND]);
});

test('PUDDLE-DRY whole ground before an edge\'s art, and a pond ringed by edges alone takes its shores\' land (mutants: an edge taken over whole ground; the shores\' land unread; a wet neighbour taken)', () => {
  const EDGE = 11, WATER_GRASS = 21, WATER_DIRT = 6;
  // three edge tiles to two of sand round a lone pool: sand, the whole ground
  const g = ground((x, y) => {
    const d = `${x - 7},${y - 7}`;
    if (d === '0,0') return POOL;
    if (['-1,-1', '0,-1', '1,-1'].includes(d)) return EDGE;
    if (['-1,0', '1,0'].includes(d)) return SAND;
    return EDGE;
  });
  dryPuddles(g);
  assert.equal(bits(g, 7, 7), SAND, 'never the edge, which would run on as a stripe');
  // a pool with edges square to it and open water on its four diagonals, the walk meeting the water first: the edge
  const w = ground((x, y) => (x === 7 && y === 7 ? POOL : Math.abs(x - 7) === 1 && Math.abs(y - 7) === 1 ? 0 : EDGE));
  dryPuddles(w);
  assert.equal(bits(w, 7, 7), EDGE, 'water is no ground to take');
  // a pond of water-grass shores in a ring of edges: grass, the side the ring faces it with; water-dirt shores: dirt
  for (const [shore, land] of [[WATER_GRASS, GRASS], [WATER_DIRT, SAND]]) {
    const k = ground((x, y) => (x >= 5 && x <= 7 && y >= 5 && y <= 7 ? (x === 6 && y === 6 ? 0 : shore) : x >= 4 && x <= 8 && y >= 4 && y <= 8 ? EDGE : GRASS));
    dryPuddles(k);
    for (let x = 5; x <= 7; x++) for (let y = 5; y <= 7; y++) assert.equal(bits(k, x, y), land, `${shore}'s pond: ${x},${y}`);
  }
});

test('PUDDLE-DRY a dried pond is the land\'s own ground: grass by a path that crosses it, never a paved blob; a pond sunk in a paved square paving (mutants: a pond paved over; the paving unread)', () => {
  const PAVING = 46;
  // a marsh with a path across it: paving on more of its border than grass
  const g = ground((x, y) => (x >= 4 && x <= 9 && y >= 4 && y <= 9 ? 0 : y === 3 || y === 10 || x === 3 ? PAVING : GRASS));
  dryPuddles(g);
  assert.equal(bits(g, 6, 6), GRASS, 'the land\'s grass, the path\'s paving the minority it is not');
  const square = ground((x, y) => (x >= 6 && x <= 7 && y >= 6 && y <= 7 ? 0 : x >= 4 && x <= 9 && y >= 4 && y <= 9 ? PAVING : GRASS));
  dryPuddles(square);
  assert.equal(bits(square, 6, 6), PAVING, 'wholly in paving: the square\'s');
});

test('PUDDLE-DRY a castle\'s moat and a ship\'s sea stay, their puddles dry; every other block\'s ponds go (mutants: no block keeps its water; every block keeps it; a moat block\'s puddle kept; the shore ring not part of its pond)', () => {
  for (const name of ['CASTAA25.RMB', 'CARNAA15.RMB', 'RUINAA21.RMB', 'SHIPAA00.RMB', 'CUSTAA04.RMB', 'CUSTAA05.RMB']) assert.equal(keepsWater(name), true, name);
  for (const name of ['RESIAA01.RMB', 'GENRAM00.RMB', 'GRVEAS26.RMB', 'PALABA03.RMB', 'CUSTAA34.RMB', 'CUSTGA15.RMB', 'CUSTAA05.RDB', '', null, undefined]) assert.equal(keepsWater(name), false, String(name));
  const moat = () => ground((x, y) => {
    if (x === 2 && y >= 2 && y <= 13) return 0;                                    // a moat's arm
    if (x === 13 && y === 7) return 0;                                             // a moat's pool, one tile of open water...
    if ((x === 13 && (y === 6 || y === 8)) || (y === 7 && (x === 12 || x === 14))) return 21;   // ...in its shore ring
    if (x === 8 && y === 8) return POOL;                                           // the courtyard's puddles: a pool,
    if (x === 10 && y === 12) return 0;                                            // a lone tile of open water,
    if (y === 4 && x >= 6 && x <= 8) return [ART, POOL, 9][x - 6];                 // three tiles of art in a row
    return GRASS;
  });
  const kept = moat();
  assert.equal(dryPuddles(kept, 'CASTAA25.RMB'), 5, 'the puddles alone');
  assert.equal(groundTileWet(kept[2][7]), true, 'the moat stays');
  assert.deepEqual([kept[13][7], kept[12][7]].map((t) => t.textureRecord), [0, 21], 'the pool with its shore: one patch, not a lone tile');
  for (const [x, y] of [[8, 8], [10, 12], [6, 4], [7, 4], [8, 4]]) assert.equal(bits(kept, x, y), GRASS, `${x},${y}: a puddle, dried`);
  const town = moat();
  assert.equal(dryPuddles(town, 'RESIAA01.RMB'), 22, 'a town block\'s water, all of it');
  assert.equal(dryPuddles(moat()), 22, 'and a block with no name');
});

test('PUDDLE-DRY a waterway stays in any block: open water reaching its block\'s edge runs on past it, a canal or a harbour; a pond whose shore alone meets the edge dries (mutants: no waterway kept; a shore at the edge a waterway)', () => {
  const canal = ground((x, y) => (x >= 6 && x <= 8 ? (x === 7 ? 0 : 21) : GRASS));   // open water from edge to edge, its banks
  assert.equal(dryPuddles(canal, 'RESIAA01.RMB'), 0, 'a town block\'s canal stays');
  const bank = ground((x, y) => (x >= 6 && x <= 8 && y <= 4 ? (x === 7 && y >= 1 && y <= 3 ? 0 : 21) : GRASS));   // its shore at the edge, its water not
  assert.equal(dryPuddles(bank, 'RESIAA01.RMB'), 15, 'a pond at the edge, its open water inside: dried');
});

test('PUDDLE-DRY the ground a town\'s places were laid on: its ponds kept, its puddles dried as they always were - each tile its dry neighbours\' most common byte, an edge\'s art too; an undried ground its own (mutants: no placing ground; its ponds dried; its puddle the new rule\'s)', () => {
  const EDGE = 11;
  const g = ground((x, y) => {
    if (x >= 3 && x <= 4 && y >= 3 && y <= 4) return 0;                             // a pond, 2x2
    if (x === 10 && y === 10) return POOL;                                          // a puddle...
    if (Math.abs(x - 10) <= 1 && Math.abs(y - 10) <= 1) return y === 9 ? SAND : EDGE;   // ...edges five round it, sand three
    return GRASS;
  });
  assert.equal(groundAsPlaced(g), g, 'undried: its own');
  dryPuddles(g, 'RESIAA01.RMB');
  const placed = groundAsPlaced(g);
  assert.notEqual(placed, g, 'a grid of its own');
  assert.deepEqual([placed[3][3], placed[4][4]].map((t) => t.textureRecord), [0, 0], 'the pond as it was');
  assert.equal(placed[10][10].tileBitfield, EDGE, 'the puddle its neighbours\' most, as it always was');
  assert.equal(bits(g, 10, 10), SAND, 'served, whole ground first');
  assert.equal(bits(g, 3, 3), GRASS, 'and the pond dry');
  const lone = ground((x, y) => (x === 5 && y === 5 ? POOL : SAND));
  dryPuddles(lone);
  assert.equal(groundAsPlaced(lone)[5][5].tileBitfield, SAND, 'a lone puddle the same both ways');
});

test('PUDDLE-DRY once a ground, and never from nothing: a second call dries nothing, a puddle with no dry neighbour stays, a random marker is no water and no ground to take (mutants: the once unkept; a marker read as ground)', () => {
  const g = ground((x, y) => (x === 3 && y === 3 ? POOL : SAND));
  assert.equal(dryPuddles(g), 1);
  g[3][3] = ground(() => POOL)[3][3];
  assert.equal(dryPuddles(g), 0, 'a dried ground is not walked again');
  const sea = ground(() => 0);
  assert.equal(dryPuddles(sea), 0, 'all water: no border, no ground to take');
  const marked = ground((x, y) => (x === 6 && y === 6 ? POOL : 60));   // MeshReader.cs:487's marker all round
  assert.equal(groundTileWet(marked[0][0]), false, 'a marker is no water');
  assert.equal(dryPuddles(marked), 0, 'and no ground to take: the pool stays');
  assert.equal(dryPuddles(null), 0);
});

test('PUDDLE-DRY one door: getBlock serves BLOCKS.BSA\'s block and a world-data mod\'s dried, readClassicBlock keeps the bytes (mutants: either arm undried)', () => {
  const src = read('src/formats/blocksFile.js');
  assert.match(src, /^import \{ dryPuddles \} from '\.\.\/world\/puddleDry\.js';/m);
  assert.match(src, /const dryBlock = \(dfBlock\) => \{\n\s*dryPuddles\(dfBlock\?\.rmbBlock\?\.fldHeader\?\.groundData\?\.groundTiles, dfBlock\?\.name\);\n\s*return dfBlock;\n\s*\};/, 'by its name');
  assert.match(src, /return dryBlock\(replacement\);/, 'a mod\'s block');
  assert.match(src, /return dryBlock\(this\._blocks\[block\]\.dfBlock\);/, 'BLOCKS.BSA\'s');
  const classic = src.slice(src.indexOf('  readClassicBlock(block) {'), src.indexOf('  /** Discard a block from memory. */'));
  assert.doesNotMatch(classic, /dry/, 'the diff base is the file\'s');
  // no reader of the ground keeps a puddle law of its own
  for (const f of ['src/world/terrain/terrainTiles.js', 'src/scenes/exterior.js', 'src/world/rmbLayout.js', 'src/world/city/cityNavigation.js']) {
    assert.doesNotMatch(read(f), /dryPuddles|PUDDLE_RECORDS/, `${f} reads the served ground`);
  }
});

test('PUDDLE-DRY on BLOCKS.BSA: every block served with no puddle, and no pond but a castle\'s moat or a ship\'s sea, whole; the file\'s own bytes kept (needs ARENA2_PATH)', { skip: !(ARENA2 && existsSync(join(ARENA2, 'BLOCKS.BSA'))) && 'no ARENA2' }, () => {
  const blocks = new BlocksFile();
  blocks.load(new Uint8Array(readFileSync(join(ARENA2, 'BLOCKS.BSA'))));
  const PUDDLE = new Set(PUDDLE_RECORDS);
  let rmb = 0, puddles = 0, astray = 0, waterways = 0, dried = 0, kept = 0;
  const patchesOf = (g) => {
    const out = [], seen = new Set();
    for (let x = 0; x < 16; x++) for (let y = 0; y < 16; y++) {
      if (seen.has(x * 16 + y) || !groundTileWet(g[x][y])) continue;
      const patch = [], stack = [[x, y]];
      seen.add(x * 16 + y);
      while (stack.length) {
        const [cx, cy] = stack.pop();
        patch.push({ textureRecord: g[cx][cy].textureRecord, edge: cx === 0 || cy === 0 || cx === 15 || cy === 15 });
        for (const [dx, dy] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) {
          const nx = cx + dx, ny = cy + dy;
          if (nx >= 0 && ny >= 0 && nx < 16 && ny < 16 && !seen.has(nx * 16 + ny) && groundTileWet(g[nx][ny])) { seen.add(nx * 16 + ny); stack.push([nx, ny]); }
        }
      }
      out.push(patch);
    }
    return out;
  };
  for (let i = 0; i < blocks.count; i++) {
    const name = blocks.getBlockName(i);
    if (!/\.RMB$/i.test(name)) continue;
    rmb++;
    const served = patchesOf(blocks.getBlock(i).rmbBlock.fldHeader.groundData.groundTiles);
    const classic = patchesOf(blocks.readClassicBlock(i).rmbBlock.fldHeader.groundData.groundTiles);
    puddles += served.filter((p) => p.length === 1 || p.every((t) => PUDDLE.has(t.textureRecord))).length;
    if (!keepsWater(name)) { waterways += served.length; astray += served.filter((p) => !p.some((t) => t.textureRecord === 0 && t.edge)).length; }
    dried += classic.length - served.length;
    kept += served.length;
  }
  assert.equal(rmb, 920);
  assert.equal(puddles, 0, 'no puddle served');
  assert.equal(astray, 0, 'no pond served outside a castle\'s or a ship\'s block but a waterway, its open water at its edge');
  assert.equal(waterways, 27, 'Sentinel\'s canals and Wayrest\'s streams, and their copies');
  assert.equal(dried, 1129, 'the census: 1,129 puddles and ponds dried, of 1,246');
  assert.equal(kept, 117, 'and 117 moats, seas and waterways kept');
  const largest = (g) => Math.max(...patchesOf(g).map((p) => p.length));
  const ground = (name, classic) => (classic ? blocks.readClassicBlock(blocks.getBlockIndex(name)) : blocks.getBlock(blocks.getBlockIndex(name))).rmbBlock.fldHeader.groundData.groundTiles;
  for (const [name, size] of [['CASTAA25.RMB', 202], ['SHIPAA00.RMB', 256], ['CUSTAA05.RMB', 123]]) {
    assert.equal(largest(ground(name)), size, `${name}: the moat or the sea whole`);
    assert.equal(largest(ground(name, true)), size, 'as the file lays it');
  }
  assert.equal(largest(ground('CUSTGA15.RMB')), 48, 'a canal of Sentinel\'s, run to its block\'s edge');
  // a garden pond in the grass (FILLAA00) and a graveyard's ring of water (GRVEAS26), served as the grass round them
  for (const name of ['FILLAA00.RMB', 'GRVEAS26.RMB']) {
    assert.equal(patchesOf(ground(name)).length, 0, `${name}: dry`);
    assert.ok(patchesOf(ground(name, true)).length > 0, `${name}: the file's water`);
  }
});
