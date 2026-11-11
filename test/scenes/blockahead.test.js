// A pixel's town blocks readied before its build reads them (scenes/blockAhead.js): which blocks a town owes, which
// neighbours' outlines a build would read, the wait on the packs' worker and the reads a breath apart after it, the
// page's own reads when no worker stands, and the files asked ahead for the stream's next pixels.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createBlockAhead, BLOCK_AHEAD_WAIT_MS, BLOCK_AHEAD_POLL_MS, BLOCK_AHEAD_PIXELS } from '../../src/scenes/blockAhead.js';
import { createTownMeets, meetsTown } from '../../src/scenes/townMeetsHost.js';
import { LOCATION_TYPES } from '../../src/formats/mapsFile.js';

const town = (id, w, h, names, type = LOCATION_TYPES.TownCity) => ({ id, regionIndex: 17, locationIndex: id, mapTableData: { locationType: type }, exterior: { exteriorData: { width: w, height: h, blockNames: names } } });
/** A stage: towns by pixel, a door that owes every block named `P*` until it is read, a worker the test drives. */
function stage({ worker = true, upcoming = () => [] } = {}) {
  const towns = new Map(), cached = new Set(), log = [], kept = new Set(), held = new Set(), needs = [], wants = [];
  let t = 0, breaths = 0, alive = worker, taken = 0;
  const client = { get alive() { return alive; }, has: (v, f) => held.has(`${v}|${f}`), need: (files) => needs.push(files.map((f) => f[1])), want: (files) => wants.push(files.map((f) => f[1])), get held() { return held.size; }, get taken() { return taken; } };
  const blocks = {
    checkName: (n) => (n === 'ALT' ? 'PALT' : n),
    getBlockIndex: (n) => (n ? n.length : -1),
    getBlock: (i) => { const n = blocks.reading; log.push(`read ${n}`); cached.add(n); if (held.delete(`v|${n}.json`)) taken++; return { i }; },
    reading: null,
  };
  const maps = { getRmbBlockName: (loc, bx, by) => { const n = loc.exterior.exteriorData.blockNames[by * loc.exterior.exteriorData.width + bx]; log.push(`name ${loc.id}`); blocks.reading = blocks.checkName(n); return n; } };
  const a = createBlockAhead({
    groundLocationAt: (x, y) => towns.get(`${x},${y}`) ?? null, maps, blocks, meets: meetsTown,
    outlineAt: (x, y) => { log.push(`outline ${x},${y}`); kept.add(`${x},${y}`); },
    outlineKept: (x, y) => kept.has(`${x},${y}`),
    client: () => (worker ? client : null),
    owed: (name) => (name.startsWith('P') && !cached.has(name) ? { vendor: 'v', file: `${name}.json` } : null),
    bay: (x, y) => x >= 0 && y >= 0,
    upcoming,
    sleep: async (ms) => { t += ms; stageHooks.onSleep?.(t); },
    now: () => t,
  });
  const stageHooks = { onSleep: null };
  return { a, towns, cached, log, kept, held, needs, wants, client, breathe: async () => { breaths++; log.push('breath'); }, get breaths() { return breaths; }, get t() { return t; }, kill: () => { alive = false; }, hooks: stageHooks };
}

test('a town owes the blocks a pack would rebuild at their first read: each once, by its checked name, never a wall\'s carrier, never one served', () => {
  const s = stage();
  const loc = town(1, 3, 2, ['PA', 'PA', 'CLASSIC', 'ALT', 'WALLAA00.RMB', 'PB']);
  assert.deepEqual(s.a.owedOf(loc).map((o) => [o.name, o.bx, o.by, o.file]), [['PA', 0, 0, 'PA.json'], ['PALT', 0, 1, 'PALT.json'], ['PB', 2, 1, 'PB.json']]);
  s.cached.add('PA');
  assert.deepEqual(s.a.owedOf(loc).map((o) => o.name), ['PALT', 'PB']);
  assert.deepEqual(s.a.owedOf(null), []); assert.deepEqual(s.a.owedOf({ exterior: null }), []);
});

test('the towns about a pixel are the eight neighbours\' meeting towns on the Bay whose outline is not kept - never its own, a dungeon, a spawn or a capital', () => {
  const s = stage();
  s.towns.set('5,5', town(1, 1, 1, ['PA']));
  s.towns.set('4,5', town(2, 1, 1, ['PB']));
  s.towns.set('6,6', town(3, 1, 1, ['PC'], LOCATION_TYPES.DungeonKeep));
  s.towns.set('6,4', { ...town(4, 1, 1, ['PD']), spawned: true });
  s.towns.set('5,6', { ...town(5, 1, 1, ['PE']), capital: {} });
  s.towns.set('7,5', town(6, 1, 1, ['PF']));   // two away
  s.towns.set('4,4', town(7, 1, 1, ['PG'], LOCATION_TYPES.TownVillage));
  assert.deepEqual(s.a.townsAbout(5, 5).map((t) => t.loc.id), [7, 2]);
  s.kept.add('4,5');
  assert.deepEqual(s.a.townsAbout(5, 5).map((t) => t.loc.id), [7]);
  s.towns.set('-1,0', town(8, 1, 1, ['PH']));
  assert.deepEqual(s.a.townsAbout(0, 0), [], 'off the Bay: none');
});

test('a build waits on the worker for its towns\' files, then reads each block a breath apart: the neighbours first, each outline kept as its blocks are in, its own places last', async () => {
  const s = stage();
  const own = town(1, 2, 1, ['PA', 'PB']), near = town(2, 1, 1, ['PN']);
  s.towns.set('5,5', own); s.towns.set('4,5', near);
  // the worker answers two polls later
  s.hooks.onSleep = (t) => { if (t >= 2 * BLOCK_AHEAD_POLL_MS) for (const f of ['PN', 'PA', 'PB']) s.held.add(`v|${f}.json`); };
  const read = await s.a.ahead(5, 5, [own, own, null], s.breathe);
  assert.equal(read, 3);
  assert.deepEqual(s.needs, [['PN.json'], ['PA.json', 'PB.json']], 'each town\'s files asked as needed, the neighbour\'s first');
  assert.deepEqual(s.log, ['name 2', 'read PN', 'breath', 'outline 4,5', 'name 1', 'read PA', 'breath', 'name 1', 'read PB', 'breath'], 'the town named before each read, a breath after each; the build\'s own place once');
  assert.equal(s.t, 2 * BLOCK_AHEAD_POLL_MS, 'waited only until the files were held');
  // the same build again owes nothing: no ask, no read, no breath
  s.log.length = 0;
  assert.equal(await s.a.ahead(5, 5, [own], s.breathe), 0);
  assert.deepEqual(s.log, []); assert.equal(s.needs.length, 2);
});

test('the wait ends when the worker dies, when a block is read by another build, and at its limit - the page reads what is left itself', async () => {
  const dead = stage();
  const own = town(1, 2, 1, ['PA', 'PB']);
  dead.towns.set('5,5', own);
  dead.hooks.onSleep = (t) => { if (t >= 3 * BLOCK_AHEAD_POLL_MS) dead.kill(); };
  assert.equal(await dead.a.ahead(5, 5, [own], dead.breathe), 2);
  assert.equal(dead.t, 3 * BLOCK_AHEAD_POLL_MS);
  const other = stage();
  other.towns.set('5,5', own);
  other.hooks.onSleep = () => { other.cached.add('PA'); other.held.add('v|PB.json'); };   // PA read elsewhere meanwhile
  assert.equal(await other.a.ahead(5, 5, [own], other.breathe), 1, 'only the one still owed is read');
  assert.deepEqual(other.log.filter((l) => l.startsWith('read')), ['read PB']);
  const never = stage();
  never.towns.set('5,5', own);
  assert.equal(await never.a.ahead(5, 5, [own], never.breathe), 2);
  assert.ok(never.t >= BLOCK_AHEAD_WAIT_MS && never.t < BLOCK_AHEAD_WAIT_MS + 2 * BLOCK_AHEAD_POLL_MS, 'the limit, once');
});

test('with no worker the reads are the page\'s own, a breath apart, and nothing is waited on', async () => {
  const s = stage({ worker: false });
  const own = town(1, 2, 1, ['PA', 'PB']);
  s.towns.set('5,5', own);
  assert.equal(await s.a.ahead(5, 5, [own], s.breathe), 2);
  assert.equal(s.t, 0); assert.equal(s.breaths, 2); assert.deepEqual(s.needs, []);
  s.a.sweep([{ px: 5, py: 5 }]);
  assert.deepEqual(s.wants, []);
});

test('the sweep asks ahead the files of the stream\'s next pixels in the queue\'s order, and looks again only when the queue\'s head or the worker\'s hold moves', () => {
  const s = stage();
  s.towns.set('5,5', town(1, 1, 1, ['PA'])); s.towns.set('4,5', town(2, 1, 1, ['PN']));
  s.towns.set('9,9', town(3, 1, 1, ['PZ']));
  const queue = [{ px: 5, py: 5 }, { px: 9, py: 9 }, { px: 20, py: 20 }, { px: 4, py: 5 }];
  assert.equal(BLOCK_AHEAD_PIXELS, 3);
  s.a.sweep(queue);
  assert.deepEqual(s.wants, [['PN.json', 'PA.json', 'PZ.json']], 'the first three pixels: each one\'s neighbours\' towns, then its own');
  s.a.sweep(queue);
  assert.equal(s.wants.length, 1, 'the same head and hold: not looked at again');
  s.held.add('v|PN.json');
  s.a.sweep(queue);
  assert.equal(s.wants.length, 2, 'the hold moved');
  queue.shift();
  s.a.sweep(queue);
  assert.deepEqual(s.wants.at(-1), ['PZ.json', 'PA.json', 'PN.json'], 'the head moved: 4,5 is among the three now, its neighbour 5,5\'s town with it');
  s.a.sweep([]);
  assert.equal(s.wants.length, 3);
});

test('as a build begins, the files of the pixels the stream owes after it are asked ahead - never its own', async () => {
  const s = stage({ upcoming: () => [{ px: 5, py: 5 }, { px: 9, py: 9 }] });
  const own = town(1, 1, 1, ['PA']);
  s.towns.set('5,5', own); s.towns.set('9,9', town(3, 1, 1, ['PZ']));
  s.hooks.onSleep = () => { s.held.add('v|PA.json'); };
  await s.a.ahead(5, 5, [own], s.breathe);
  assert.deepEqual(s.wants, [['PZ.json']], 'the next pixel, asked before the wait');
  assert.deepEqual(s.needs, [['PA.json']]);
});

test('the towns\' host makes its block-ahead over its own outlines, and the build and the stream\'s owed pixels are wired to it', async () => {
  // a town the outline's own read can stand: one block with a house on its automap
  const auto = new Uint8Array(64 * 64);
  for (let r = 20; r < 44; r++) for (let c = 12; c < 30; c++) auto[r * 64 + c] = 5;
  const groundTiles = Array.from({ length: 16 }, () => Array.from({ length: 16 }, () => ({ textureRecord: 2, tileBitfield: 2 })));
  const block = { name: 'PN.RMB', rmbBlock: { fldHeader: { groundData: { groundTiles }, autoMapData: auto }, misc3dObjectRecords: [], miscFlatObjectRecords: [] } };
  const loc = { name: 'near', climate: 231, politic: 0, regionIndex: 17, locationIndex: 2, mapTableData: { mapId: 902, locationType: LOCATION_TYPES.TownCity, longitude: 0, latitude: 0 }, exterior: { buildings: [], exteriorData: { width: 1, height: 1, blockNames: ['PN.RMB'], mapId: 902, locationId: 902 } } };
  const reads = [];
  const blocks = { checkName: (n) => n, getBlockIndex: () => 3, getBlock: () => { reads.push('block'); return block; } };
  const meets = createTownMeets({ groundLocationAt: (x, y) => (x === 4 && y === 5 ? loc : null), maps: { getRmbBlockName: (l, bx, by) => l.exterior.exteriorData.blockNames[by * l.exterior.exteriorData.width + bx] }, blocks });
  assert.equal(typeof meets.ahead, 'function');
  assert.equal(await meets.ahead(5, 5, [null], async () => {}), 0, 'the door shut in a test: no block owed, none read a breath apart');
  assert.ok(reads.length > 0, 'the outline of the neighbour town is read and kept there, before the build asks');
  const n = reads.length;
  assert.ok(meets.about(5, 5)?.some((t) => t.px === 4 && t.py === 5), 'and what the build asks is answered by the kept one');
  await meets.ahead(5, 5, [null], async () => {});
  assert.equal(reads.length, n, 'a kept outline is not read again');
  const build = readFileSync(new URL('../../src/scenes/pixelBuild.js', import.meta.url), 'utf8');
  const awaitAt = build.indexOf('await townMeets?.ahead?.(px, py, [groundLocation, dfLocation], () => breather.breathe());'), readAt = build.indexOf('if (groundLocation) locationRect = setLocationTiles(');
  assert.ok(awaitAt > 0 && readAt > awaitAt && readAt - awaitAt < 1200, 'the build readies the blocks of its towns just before it reads them');
  const frame = readFileSync(new URL('../../src/scenes/groundFrameHost.js', import.meta.url), 'utf8');
  assert.ok(frame.includes('townMeets.owes(() => [...host.state.loaded.values()].filter((p) => !built.has(`${p.px},${p.py}`)).sort(nearestFirstFrom(host.state.current)));'), 'the pixels the stream owes are handed to it, nearest first');
});
