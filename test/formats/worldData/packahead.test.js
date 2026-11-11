// The packs' worker and the page's side of it: a town's block files rebuilt off the page's thread and taken by the
// pack's reader instead of made. Held here: the worker's order (needed files first, never dropped; wanted files
// replaced), a file the worker cannot make answered as an error, the client's hand-over (once, bounded, never waited
// on for ever), the reader taking a made file as its own rebuild, and the door naming the file a block's read owes.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createPackAheadState, openPacks } from '../../../src/formats/worldData/packAheadWorker.js';
import { createPackAhead, packFileKey, PACK_AHEAD_STALE_MS, PACK_AHEAD_READY_MS } from '../../../src/formats/worldData/packAheadClient.js';
import { openWorldDataPack, PACK_FORMAT } from '../../../src/formats/worldData/worldDataPack.js';
import { canonicalJson } from '../../../src/formats/worldData/worldDataJson.js';
import { blockFileOwed, registerWorldDataPack, getDFBlockReplacementData, installWorldDataReplacement, _resetWorldDataReplacement, registerPortBlock, setLayoutPinOracle } from '../../../src/formats/worldData/worldDataReplacement.js';
import { makeLocationKey } from '../../../src/systems/worldDataVariants.js';
import { setValue, resetToDefaults } from '../../../src/systems/settings/settings.js';
import { tinyRmb, fakeBlocks } from '../../wd3Fakes.mjs';

/** A pack of three block files over tinyRmb(7): A and B edits of the classic block, C an edit of A (so A is kept). */
const tinyPack = (vendor = 'tiny') => ({
  format: PACK_FORMAT, vendor, nodes: [], bases: ['TINYAA00.RMB.json'],
  files: {
    'TINYAA00.RMB.json': ['sha-a', ['b', 'TINYAA00.RMB', 7], [['s', ['RmbBlock', 'FldHeader', 'BuildingDataList', 0, 'Quality'], 19]]],
    'TINYBB00.RMB.json': ['sha-b', ['b', 'TINYAA00.RMB', 7], [['s', ['Name'], 'TINYBB00.RMB']]],
    'TINYCC00.RMB.json': ['sha-c', ['f', 'TINYAA00.RMB.json'], [['s', ['Name'], 'TINYCC00.RMB']]],
  },
});
const fakePack = (made = []) => ({ rebuild: (name) => { if (name === 'BAD.json') throw new Error('does not land'); made.push(name); return { Name: name }; }, sha256Of: (name) => `sha:${name}` });

test('the worker makes nothing before its packs are open, needed files first in the order asked and never dropped, then the wanted list as it last stood', async () => {
  const out = [], made = [];
  const st = createPackAheadState((m) => out.push(m), { open: async () => new Map([['v', fakePack(made)]]) });
  st.on({ t: 'want', files: [['v', 'W1.json'], ['v', 'W2.json']] });
  st.on({ t: 'need', files: [['v', 'N1.json'], ['v', 'N2.json']] });
  assert.equal(st.step(), false, 'before the init: nothing');
  await st.init({});
  assert.deepEqual(out, [{ t: 'ready', vendors: ['v'] }]);
  st.on({ t: 'need', files: [['v', 'N2.json'], ['v', 'N3.json'], 'junk', ['v']] });   // one asked twice, and what is no file
  st.on({ t: 'want', files: [['v', 'W3.json'], ['v', 'N3.json']] });   // replaces the wanted list; a needed file is in it too
  assert.equal(st.owed, 5);
  while (st.step()) { /* every file */ }
  assert.deepEqual(made, ['N1.json', 'N2.json', 'N3.json', 'W3.json'], 'needs first and whole; the last wanted list; a needed file made once');
  assert.deepEqual(out[1], { t: 'file', vendor: 'v', name: 'N1.json', json: { Name: 'N1.json' }, sha: 'sha:N1.json' });
  assert.equal(st.step(), false);
});

test('a file the worker cannot make is answered as an error and the next is made: a throw, a vendor with no pack, packs that did not open', async () => {
  const out = [];
  const st = createPackAheadState((m) => out.push(m), { open: async () => new Map([['v', fakePack()]]) });
  await st.init({});
  st.on({ t: 'need', files: [['v', 'BAD.json'], ['other', 'X.json'], ['v', 'OK.json']] });
  while (st.step()) { /* all three */ }
  assert.deepEqual(out.slice(1).map((m) => [m.t, m.vendor, m.name]), [['error', 'v', 'BAD.json'], ['error', 'other', 'X.json'], ['file', 'v', 'OK.json']]);
  assert.match(out[1].message, /does not land/);
  const none = [];
  const dead = createPackAheadState((m) => none.push(m), { open: async () => { throw new Error('no archive'); } });
  await dead.init({});
  assert.deepEqual(none, [{ t: 'ready', vendors: [] }], 'packs that did not open: ready, with none');
});

test('the worker\'s packs are opened over its own copy of the archive, a pack that does not fetch left out', async () => {
  // a BLOCKS.BSA that does not load is the init's failure; the fetch is handed in
  await assert.rejects(() => openPacks({ bsa: new ArrayBuffer(8), packs: [] }, async () => new Uint8Array(0)));
});

/** A worker the test drives: what the page posted, and `say` a message back. */
const fakeWorker = () => { const w = { posted: [], transfers: [], terminated: false, onmessage: null, onerror: null, postMessage(m, t) { w.posted.push(m); w.transfers.push(t ?? []); }, terminate() { w.terminated = true; }, say: (m) => w.onmessage({ data: m }) }; return w; };
const clientOf = (o = {}) => { const w = fakeWorker(); let t = 0; const c = createPackAhead({ bsa: new Uint8Array([1, 2, 3, 4]), packs: [{ vendor: 'v', url: 'u' }], makeWorker: () => w, log: { warn() {} }, now: () => t, ...o }); return { w, c, tick: (ms) => { t += ms; } }; };

test('the client hands the worker a copy of the archive, and a made file over once', () => {
  const bsa = new Uint8Array([1, 2, 3, 4]);
  const { w, c } = clientOf({ bsa });
  assert.equal(w.posted[0].t, 'init');
  assert.deepEqual([...new Uint8Array(w.posted[0].bsa)], [1, 2, 3, 4]);
  assert.equal(w.transfers[0][0], w.posted[0].bsa, 'the copy is moved');
  assert.notEqual(w.posted[0].bsa, bsa.buffer, 'and the page keeps its own');
  assert.deepEqual(w.posted[0].packs, [{ vendor: 'v', url: 'u' }]);
  w.say({ t: 'ready', vendors: ['v'] });
  assert.equal(c.has('v', 'A.json'), false);
  assert.equal(c.take('v', 'A.json'), null, 'not made yet: the page makes it');
  assert.equal(c.missed, 1);
  w.say({ t: 'file', vendor: 'v', name: 'A.json', json: { Name: 'A' }, sha: 's' });
  assert.equal(c.has('v', 'A.json'), true);
  assert.deepEqual(c.take('v', 'A.json'), { json: { Name: 'A' }, sha: 's' });
  assert.equal(c.take('v', 'A.json'), null, 'handed over once');
  assert.equal(c.taken, 1); assert.equal(c.held, 0);
  assert.equal(packFileKey('v', 'A.json'), 'v|A.json');
});

test('a needed file is asked once; a wanted list leaves out what is held, failed or asked, and is said only when it changes', () => {
  const { w, c } = clientOf();
  w.say({ t: 'ready', vendors: ['v'] });
  c.need([['v', 'A.json'], ['v', 'B.json']]);
  c.need([['v', 'A.json'], ['v', 'C.json']]);
  assert.deepEqual(w.posted.slice(1), [{ t: 'need', files: [['v', 'A.json'], ['v', 'B.json']] }, { t: 'need', files: [['v', 'C.json']] }]);
  assert.equal(c.asked, 3);
  w.say({ t: 'file', vendor: 'v', name: 'A.json', json: {} });
  w.say({ t: 'error', vendor: 'v', name: 'B.json', message: 'x' });
  assert.equal(c.asked, 1);
  assert.equal(c.has('v', 'B.json'), true, 'a file the worker could not make is never waited on');
  assert.equal(c.take('v', 'B.json'), null, 'and the page makes it');
  c.want([['v', 'A.json'], ['v', 'B.json'], ['v', 'C.json'], ['v', 'D.json'], ['v', 'E.json']]);
  assert.deepEqual(w.posted.at(-1), { t: 'want', files: [['v', 'D.json'], ['v', 'E.json']] });
  const n = w.posted.length;
  c.want([['v', 'D.json'], ['v', 'E.json']]);
  assert.equal(w.posted.length, n, 'the same list is not said again');
  c.need([]);
  assert.equal(w.posted.length, n, 'nor an empty need');
});

test('what is held is bounded, and a file nobody took is let go', () => {
  const { w, c, tick } = clientOf({ keep: 3 });
  w.say({ t: 'ready', vendors: ['v'] });
  for (const n of ['A', 'B', 'C', 'D']) w.say({ t: 'file', vendor: 'v', name: n, json: { n } });
  assert.equal(c.held, 3);
  assert.equal(c.has('v', 'A'), false, 'the oldest let go');
  tick(PACK_AHEAD_STALE_MS + 1);
  w.say({ t: 'file', vendor: 'v', name: 'E', json: {} });
  assert.equal(c.held, 1, 'the ones nobody took in a minute are let go as the next arrives');
  assert.equal(c.has('v', 'E'), true);
});

test('the fallback is the page\'s own work: no worker, a worker that fails, one that opens no pack, one that never says it is ready', () => {
  const none = createPackAhead({ bsa: new Uint8Array(1), packs: [], makeWorker: () => { throw new Error('no Worker'); }, log: { warn() {} }, now: () => 0 });
  assert.equal(none.alive, false);
  assert.equal(none.take('v', 'A'), null);
  none.need([['v', 'A']]); none.want([['v', 'A']]);   // nothing to say it to
  const failing = clientOf();
  failing.w.say({ t: 'file', vendor: 'v', name: 'A', json: {} });
  failing.w.onerror({ message: 'boom' });
  assert.equal(failing.c.alive, false); assert.equal(failing.w.terminated, true);
  assert.equal(failing.c.take('v', 'A'), null, 'what it held is let go with it');
  const empty = clientOf();
  empty.w.say({ t: 'ready', vendors: [] });
  assert.equal(empty.c.alive, false, 'no pack opened there');
  const slow = clientOf();
  assert.equal(slow.c.alive, true);
  slow.tick(PACK_AHEAD_READY_MS + 1);
  assert.equal(slow.c.alive, false, 'never ready: let go');
  const ok = clientOf();
  ok.w.say({ t: 'ready', vendors: ['v'] });
  ok.tick(PACK_AHEAD_READY_MS + 1);
  assert.equal(ok.c.alive, true);
  ok.c.dispose();
  assert.equal(ok.c.alive, false);
});

test('the pack\'s reader takes a file made ahead as its own rebuild: the same JSON, kept where another file is laid on it, checked as a rebuild is', () => {
  const classic = tinyRmb();
  const own = openWorldDataPack(tinyPack(), { blocks: fakeBlocks(classic) });
  const worker = openWorldDataPack(tinyPack(), { blocks: fakeBlocks(classic) });
  const asked = [], checked = [];
  const held = new Map([['TINYAA00.RMB.json', { json: structuredClone(worker.rebuild('TINYAA00.RMB.json')), sha: 'sha-a' }], ['TINYBB00.RMB.json', { json: structuredClone(worker.rebuild('TINYBB00.RMB.json')), sha: null }]]);
  const blocks = fakeBlocks(classic);
  const page = openWorldDataPack(tinyPack(), { blocks, onRebuilt: (name, json, sha) => checked.push([name, sha]), take: (name) => { asked.push(name); const v = held.get(name) ?? null; held.delete(name); return v; } });
  const a = page.rebuild('TINYAA00.RMB.json'), b = page.rebuild('TINYBB00.RMB.json');
  assert.equal(canonicalJson(a), canonicalJson(own.rebuild('TINYAA00.RMB.json')), 'the JSON this thread would make');
  assert.equal(canonicalJson(b), canonicalJson(own.rebuild('TINYBB00.RMB.json')));
  assert.equal(blocks.reads.size, 0, 'the classic block is never read here for a file made ahead');
  assert.deepEqual(checked, [['TINYAA00.RMB.json', 'sha-a'], ['TINYBB00.RMB.json', 'sha-b']], 'checked against the author\'s sha, the pack\'s own where none came with it');
  assert.equal(page.isKept('TINYAA00.RMB.json'), true, 'a base file is kept');
  assert.equal(page.isKept('TINYBB00.RMB.json'), false);
  assert.equal(page.rebuild('TINYAA00.RMB.json'), a, 'and answered kept, not asked again');
  assert.deepEqual(asked, ['TINYAA00.RMB.json', 'TINYBB00.RMB.json']);
  // a file laid on the kept one, with nothing made ahead for it: made here, on a copy of the taken base
  const c = page.rebuild('TINYCC00.RMB.json');
  assert.equal(canonicalJson(c), canonicalJson(own.rebuild('TINYCC00.RMB.json')));
  assert.equal(a.Name, 'TINYAA00.RMB', 'the kept base untouched');
  // nothing made ahead: the reader makes it, as it always did
  const plain = openWorldDataPack(tinyPack(), { blocks: fakeBlocks(classic), take: () => null });
  assert.equal(canonicalJson(plain.rebuild('TINYBB00.RMB.json')), canonicalJson(own.rebuild('TINYBB00.RMB.json')));
});

test('the door names the pack file a block\'s first read owes, and nothing once it is served, kept, the port\'s own, pinned apart or behind a shut door', () => {
  resetToDefaults(); setValue('Enhancements', 'AssetInjection', 'True');
  _resetWorldDataReplacement(); installWorldDataReplacement();
  try {
    const classic = tinyRmb();
    const pack = openWorldDataPack(tinyPack(), { blocks: fakeBlocks(classic) });
    let on = true;
    registerWorldDataPack(pack, () => on, { priority: 10 });
    assert.deepEqual(blockFileOwed('TINYBB00.RMB', 17, 4), { vendor: 'tiny', file: 'TINYBB00.RMB.json' });
    assert.equal(blockFileOwed('NOPE0000.RMB', 17, 4), null, 'no pack carries it');
    assert.equal(blockFileOwed('', 17, 4), null);
    on = false;
    assert.equal(blockFileOwed('TINYBB00.RMB', 17, 4), null, 'the mod off');
    on = true;
    setLayoutPinOracle((key) => (key === makeLocationKey(17, 9) ? { out: new Set(['tiny']), in: new Set() } : null));
    assert.equal(blockFileOwed('TINYBB00.RMB', 17, 9), null, 'a town a pin reads apart');
    assert.ok(blockFileOwed('TINYBB00.RMB', 17, 4), 'another town is not');
    setLayoutPinOracle(null);
    assert.ok(blockFileOwed('TINYAA00.RMB', 17, 4));
    pack.rebuild('TINYAA00.RMB.json');
    assert.equal(blockFileOwed('TINYAA00.RMB', 17, 4), null, 'a file its pack keeps rebuilt');
    assert.ok(getDFBlockReplacementData(900, 'TINYBB00.RMB'));
    assert.equal(blockFileOwed('TINYBB00.RMB', 17, 4), null, 'a block served already');
    registerPortBlock('PORT0000.RMB', {}, 901);
    assert.equal(blockFileOwed('PORT0000.RMB', 17, 4), null, 'the port\'s own');
    setValue('Enhancements', 'AssetInjection', 'False');
    _resetWorldDataReplacement({ assets: false }); installWorldDataReplacement();
    assert.equal(blockFileOwed('TINYCC00.RMB', 17, 4), null, 'the door shut');
  } finally { setLayoutPinOracle(null); _resetWorldDataReplacement(); resetToDefaults(); }
});
