// A WORLD 2.0 TOWN'S IDENTITY: its ordinal is its map id in the lane's upper half and the editor gives every town it
// places one; the bake reads a document as the editor does, mints each town from its book in the ledger so a building
// that stands again keeps its ids, and refuses a town in its region's blend band, on a pixel a published settlement
// holds, or two towns under one ordinal; two regions whose towns share a map id never install together. Publishing
// refuses a revision drafted over a publication that is no longer live, and a rollback follows publication order.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { settlementMapId, isTownOrdinal, SETTLEMENT_ORDINAL_MAX, WG2_ORDINAL_BASE, mintIds } from '../../../src/world/gen2/settle/buildingRecord.js';
import { opProblems, docTowns, nextOrdinal, newDoc, addOp, addLayer, withLayer, madeTowns } from '../../../src/world/gen2/edit/editLayers.js';
import { bakeTowns } from '../../../src/world/gen2/regionBake.js';
import { decodeBake, bakePrint } from '../../../src/world/gen2/bakeCodec.js';
import { regionSampler } from '../../../src/world/gen2/regionSampler.js';
import { gen2Install, gen2Regions } from '../../../src/world/gen2/gen2Ground.js';
import { generateBakedTown } from '../../../src/world/gen2/settle/settlementGen.js';
import { settlementProblems } from '../../../src/world/gen2/settle/settlementValidate.js';
import { TEST_SETTLEMENTS } from '../../../src/world/gen2/settle/testSettlements.js';
import { worldManifest } from '../../../src/world/gen2/manifest.js';
import { newHistory, saveDraft, advanceRevision, rollback, published } from '../../../src/world/gen2/edit/revisions.js';
import { SETTLEMENT_LANE, SETTLEMENT_ORDINAL_LIMIT } from '../../../src/world/settlement/settlementPlaces.js';
import { readBake, BAKE_DIR, bakeBytes, townLedger } from '../../../tools/wg2Bake.mjs';
import { testRegion } from '../../../src/world/gen2/testRegions.js';
import { settle2BlockOf, settle2BlockName } from '../../../src/world/settle2/settle2Towns.js';

const read = (p) => readFileSync(new URL(`../../../${p}`, import.meta.url), 'utf8');
const bytesOf = (id) => readBake(`${BAKE_DIR}/${id}.wg2.gz`);
const TAVA = TEST_SETTLEMENTS[0];
/** A town as its region's bake ships it. @param {string} region @param {string} id */
const bakedTown = (region, id) => decodeBake(bytesOf(region)).header.towns.find((t) => t.id === id);

test('WG2 IDENTITY: a town\'s ordinal is a whole number from 1 the lane\'s upper half holds; anything else is refused, never minted into the published settlements\' half, and a town of ordinal 0 - whose streamed blocks would stand empty - is refused by the editor\'s check and the validator (mutants: the guard, ordinal 0 let in)', () => {
  for (const bad of [undefined, null, Number.NaN, -1, 1.5, '3', SETTLEMENT_ORDINAL_MAX + 1]) {
    assert.equal(isTownOrdinal(bad), false, `${bad}`);
    assert.throws(() => settlementMapId(/** @type {any} */ (bad)), RangeError, `${bad} refused`);
  }
  assert.equal(isTownOrdinal(0), false, 'no town holds 0: its blocks count from 1');
  assert.equal(settle2BlockOf(settle2BlockName(0, 3, 4)), null);
  assert.deepEqual(opProblems({ kind: 'settlement', spec: { id: 'set-zero', ordinal: 0 } }), ['ordinal']);
  const tava = bakedTown('hammerfell-test', TAVA.id), S = regionSampler(decodeBake(bytesOf('hammerfell-test')), { bare: true });
  assert.ok(settlementProblems(S, { ...tava, ordinal: 0 }, { minted: true }).some((p) => /^ordinal 0$/.test(p)), 'the validator names it, so the bake refuses it');
  assert.ok(!settlementProblems(S, tava, { minted: true }).some((p) => /^ordinal/.test(p)));
  for (const n of [0, 1, 5, SETTLEMENT_ORDINAL_MAX]) {
    const id = settlementMapId(n);
    assert.equal(id >>> 20, SETTLEMENT_LANE);
    assert.ok((id & 0x7ffff) >= WG2_ORDINAL_BASE && WG2_ORDINAL_BASE === SETTLEMENT_ORDINAL_LIMIT, `${n}: the upper half`);
  }
});

test('WG2 IDENTITY: a settlement op without an ordinal, or with a variant that is no whole number, is refused; the editor\'s next town takes the ordinal past every one given (mutants: the op\'s ordinal and variant, the next one)', () => {
  const spec = { id: 'set-ed-x-6', name: 'S', type: 'village', style: 'redguard', x: 1, y: 1, seed: 1 };
  assert.deepEqual(opProblems({ kind: 'settlement', spec }), ['ordinal']);
  assert.deepEqual(opProblems({ kind: 'settlement', spec: { ...spec, ordinal: 6 } }), []);
  for (const variant of [-1, 1.5, '2']) assert.deepEqual(opProblems({ kind: 'settlement', spec: { ...spec, ordinal: 6, variant } }), ['variant'], `variant ${variant}`);
  assert.deepEqual(opProblems({ kind: 'settlement', spec: { ...spec, ordinal: 6, variant: 3 } }), []);
  assert.equal(nextOrdinal(TEST_SETTLEMENTS.map((t) => t.ordinal)), 6, 'past the prototypes');
  assert.equal(nextOrdinal([3, 9, 4]), 10);
  assert.equal(nextOrdinal([]), 1);
});

test('WG2 IDENTITY: a document\'s towns and the buildings it removes are its visible layers\' alone, in order - the editor\'s view and the bake read it so (mutants: the hidden layer, the removals)', () => {
  let doc = newDoc('hammerfell-test', 'p');
  doc = addOp(doc, 0, { kind: 'settlement', spec: { ...TAVA, id: 'a', ordinal: 7 } });
  doc = addOp(doc, 0, { kind: 'building', id: 'a/b3', remove: true });
  doc = addLayer(doc, 'hidden');
  doc = addOp(doc, 1, { kind: 'settlement', spec: { ...TAVA, id: 'b', ordinal: 8 } });
  doc = addOp(doc, 1, { kind: 'building', id: 'a/b4', remove: true });
  doc = withLayer(doc, 1, { ...doc.layers[1], visible: false });
  const { specs, removed } = docTowns(doc);
  assert.deepEqual(specs.map((s) => s.id), ['a']);
  assert.deepEqual([...removed], ['a/b3']);
  assert.deepEqual(docTowns(null), { specs: [], removed: new Set() });
});

test('WG2 IDENTITY: the bake mints each town from its book and hands the books back, takes out the removed buildings, and refuses two towns under one ordinal or id and a town on a held pixel (mutants: the book, the removal, the twins, the holder)', () => {
  const books = [];
  const made = { id: 'T', buildings: [{ genKey: 'k1', at: { x: 1, y: 1 } }, { genKey: 'k2', at: { x: 1, y: 1 } }] };
  const law = {
    generate: (_S, spec) => ({ ...made, id: spec.id }),
    problems: () => [],
    mapId: (n) => n,
    mint: (id, mapId, buildings, book) => { books.push(book); return { buildings: buildings.map((b, i) => ({ ...b, id: `${id}/b${i + 1}` })), book: { from: book ?? null, id } }; },
  };
  const S = () => ({}), dec = () => ({});
  const spec = (id, ordinal) => ({ id, ordinal, x: 5.5, y: 5.5 });
  const out = bakeTowns(new Uint8Array(0), [spec('A', 1)], S, law, dec, { books: [['A', { was: 1 }]], removed: new Set(['A/b2']) });
  assert.deepEqual(books, [{ was: 1 }], 'minted from its book');
  assert.deepEqual(out.books.get('A'), { from: { was: 1 }, id: 'A' }, 'its book after the minting handed back');
  assert.deepEqual(out.towns[0].buildings.map((b) => b.id), ['A/b1'], 'the removed building taken out');
  assert.throws(() => bakeTowns(new Uint8Array(0), [spec('A', 1), spec('B', 1)], S, law, dec), /share an ordinal or an id/);
  assert.throws(() => bakeTowns(new Uint8Array(0), [spec('A', 1), spec('A', 2)], S, law, dec), /share an ordinal or an id/);
  assert.throws(() => bakeTowns(new Uint8Array(0), [spec('A', 1)], S, law, dec, { held: (px, py) => (px === 5 && py === 5 ? 'Sahr Waters' : null) }), /Sahr Waters holds its pixel/);
});

test('WG2 IDENTITY: the shipped bakes are remade from the ledger\'s books to the same prints, and the ledger names every prototype under its ordinal (mutant: the ledger unread)', () => {
  const ledger = townLedger();
  for (const t of TEST_SETTLEMENTS) assert.equal(ledger[t.id]?.ordinal, t.ordinal, `${t.id} in the ledger`);
  const spec = testRegion('blackmarsh-test'), again = bakeBytes(spec);
  assert.equal(again.print, bakePrint(bytesOf('blackmarsh-test')), 'the shipped bake again');
  assert.deepEqual(JSON.parse(JSON.stringify(again.books.get('set-hist-shallows'))), ledger['set-hist-shallows'].book, 'the book is a fixed point');
  // a ledger whose book has minted past a thousand and keeps no building: every building takes a new id from it
  const moved = { ...ledger, 'set-hist-shallows': { ordinal: 5, book: { ...ledger['set-hist-shallows'].book, next: 1000, byKey: {} } } };
  const from = bakeBytes(spec, null, false, moved).books.get('set-hist-shallows');
  assert.ok(Object.values(from.byKey).every((b) => Number(String(b.id).split('/b')[1]) >= 1000), 'its ids follow the ledger it is given');
  // a book that has minted a building keeps it: the same town minted from it gives every building its id again
  const S = regionSampler(decodeBake(bytesOf('blackmarsh-test')), { bare: true }), hist = TEST_SETTLEMENTS.find((t) => t.id === 'set-hist-shallows');
  const town = generateBakedTown(S, hist), shipped = decodeBake(bytesOf('blackmarsh-test')).header.towns.find((t) => t.id === hist.id);
  const kept = mintIds(town.id, settlementMapId(hist.ordinal), town.buildings, { ...ledger[hist.id].book, next: ledger[hist.id].book.next + 100 });
  assert.deepEqual(kept.buildings.map((b) => b.id), shipped.buildings.map((b) => b.id), 'its book, not a fresh count, gives the ids: the shipped town\'s');
  assert.ok(kept.buildings.every((b) => Number(String(b.id).split('/b')[1]) < ledger[hist.id].book.next), 'none from the count past it');
});

test('WG2 IDENTITY: a town in its region\'s blend band is refused - its models stand on the region\'s ground alone (mutant: the band)', () => {
  const S = regionSampler(decodeBake(bytesOf('hammerfell-test'))), R = S.header.rect;
  const inBand = { ...TAVA, id: 'band', x: R.x + 3.5, y: TAVA.y };
  assert.ok(S.weight(R.x + 3, TAVA.y) < 1, 'the pixel is in the band');
  assert.ok(settlementProblems(S, generateBakedTown(S, inBand)).some((p) => /blend band/.test(p)), 'refused');
  assert.ok(!settlementProblems(S, generateBakedTown(S, TAVA)).some((p) => /blend band/.test(p)), 'Tava Wells stands clear of it');
});

test('WG2 IDENTITY: two regions whose towns share a map id never install together (mutant: the shared id)', () => {
  const fit = worldManifest().fit, hammer = bytesOf('hammerfell-test'), marsh = bytesOf('blackmarsh-test');
  const view = new DataView(marsh.buffer, marsh.byteOffset, marsh.byteLength), len = view.getUint32(4, true);
  const header = JSON.parse(new TextDecoder().decode(marsh.subarray(8, 8 + len))), oldPad = (4 - ((8 + len) % 4)) % 4;
  header.towns[0].mapId = settlementMapId(TAVA.ordinal);
  const head = new TextEncoder().encode(JSON.stringify(header)), pad = (4 - ((8 + head.length) % 4)) % 4, planes = marsh.subarray(8 + len + oldPad);
  const twin = new Uint8Array(8 + head.length + pad + planes.length);
  twin.set(marsh.subarray(0, 4)); new DataView(twin.buffer).setUint32(4, head.length, true); twin.set(head, 8); twin.set(planes, 8 + head.length + pad);
  try {
    assert.equal(gen2Install([hammer, marsh], fit).length, 2, 'apart, both install');
    assert.deepEqual(gen2Install([hammer, twin], fit).map((r) => r.id), ['hammerfell-test'], 'a town under another region\'s map id: left out');
  } finally {
    gen2Install([], fit);
  }
  assert.equal(gen2Regions().length, 0);
});

test('WG2 IDENTITY: a revision drafted over a publication no longer live is refused at publishing; a rollback restores the publication before the live one in the order they were published (mutants: the parent, the order)', () => {
  const doc = (n) => ({ format: 'wg2-edit', region: 'r', base: 'p', revision: n, layers: [] });
  const publish = (h, n) => { for (const step of [{ by: 'ana', problems: [] }, { by: 'bo' }, { by: 'bo', staged: true, conflicts: [] }]) h = advanceRevision(h, n, { at: 't', ...step }).history ?? h; return h; };
  let h = publish(saveDraft(newHistory(), doc(1), { author: 'ana', note: 'a', at: 't' }), 1);
  h = saveDraft(h, doc(2), { author: 'ana', note: 'b', at: 't' });
  h = saveDraft(h, doc(3), { author: 'ana', note: 'c', at: 't' });
  h = publish(h, 3);
  assert.equal(published(h).n, 3);
  for (const step of [{ by: 'ana', problems: [] }, { by: 'bo' }]) h = advanceRevision(h, 2, { at: 't', ...step }).history;
  assert.deepEqual(advanceRevision(h, 2, { by: 'bo', at: 't', staged: true, conflicts: [] }).refused, ['made over #1, not the live #3: draft it again from the live one']);
  // a history whose numbers and publications disagree: #2 published after #3
  const seq = (r, k) => Object.freeze({ ...r, state: 'retired', log: Object.freeze([{ from: 'staging', to: 'published', by: 'bo', at: 't', seq: k }]) });
  const live = Object.freeze({ ...h.revisions[2], state: 'published', log: Object.freeze([{ from: 'staging', to: 'published', by: 'bo', at: 't', seq: 4 }]) });
  const mixed = { revisions: [seq(h.revisions[0], 1), seq(h.revisions[1], 3), seq(h.revisions[2], 2), Object.freeze({ ...live, n: 4 })] };
  assert.equal(rollback(mixed, { by: 'bo', at: 't', conflicts: [] }).history.revisions[4].note, 'rollback to 2', 'the one published before the live one, not the highest number');
});

test('WG2 IDENTITY: a region\'s towns made as the editor makes them - its prototypes on the bake\'s own ground, from the ledger\'s books - stand as its bake ships them; a district drawn again is the same town however often it is made, its kept buildings their ids, and no book is written (mutants: the book written back, the prototypes left out)', () => {
  const d = decodeBake(bytesOf('blackmarsh-test')), S = regionSampler(d, { bare: true });
  const books = new Map(Object.entries(townLedger()).map(([id, row]) => [id, row.book])), was = JSON.stringify([...books]);
  const law = { generate: generateBakedTown, mint: mintIds, mapId: settlementMapId }, protos = TEST_SETTLEMENTS.filter((t) => t.region === 'blackmarsh-test');
  const shape = (towns) => towns.map((t) => [t.id, t.mapId, t.buildings.map((b) => [b.id, b.slot.join(','), b.home?.key ?? null, b.at.x, b.at.y])]);
  const shipped = madeTowns(S, protos, null, books, law).map((made) => made.town);
  assert.deepEqual(shape(shipped), shape(d.header.towns), 'the prototypes as the bake ships them');
  const [hist] = shipped, district = hist.buildings.find((b) => b.role === 'house').district;
  const spec = { ...protos[0], variant: 1, regenerate: [district], keep: { roads: hist.roads, buildings: hist.buildings, features: hist.features, terrainOps: hist.terrainOps } };
  const doc = addOp(newDoc('blackmarsh-test', d.print), 0, { kind: 'settlement', spec });
  const once = madeTowns(S, protos, doc, books, law).map((made) => made.town), twice = madeTowns(S, protos, doc, books, law).map((made) => made.town);
  assert.equal(once.length, 1, 'the document\'s town of the prototype\'s id stands in its place');
  assert.deepEqual(shape(twice), shape(once));
  const kept = new Set(hist.buildings.filter((b) => b.district !== district).map((b) => b.id));
  assert.ok(once[0].buildings.filter((b) => kept.has(b.id)).length === kept.size, 'every building outside the district keeps its id');
  assert.equal(JSON.stringify([...books]), was, 'the ledger\'s books unwritten');
});

test('WG2 IDENTITY: the editor makes a region\'s towns as the bake does - its prototypes and the document\'s, minted from the ledger\'s books, never a book of its own - and its publishing gates are the revision\'s own: staging recorded, protected records imported and judged against the change from the live publication, the rollback\'s too (mutants: the editor\'s gates, the prototypes unseen, the session\'s book, the retired ids untold)', () => {
  const ed = read('src/tools/worldEditor.js');
  assert.match(ed, /madeTowns\(townGround\(doc\), prototypes\(\), doc, LEDGER_BOOKS, TOWN_LAW\)/);
  assert.match(ed, /const prototypes = \(\) => TEST_SETTLEMENTS\.filter\(\(prototype\) => prototype\.region === state\.region\.header\.id\)/);
  assert.doesNotMatch(ed, /books\.set\(|state\.books/i, 'no view mints a book of its own');
  assert.match(ed, /state\.bare = regionSampler\(decoded, \{ bare: true \}\)/, 'the ground the bake makes its towns on');
  assert.doesNotMatch(ed, /staged: true/);
  assert.doesNotMatch(ed, /propertyConflicts\([^)]*, \[\]\)/);
  assert.match(ed, /problems: check\(last\.doc\), staged: state\.staged\.has\(last\.print\), conflicts: protectedConflicts\(last\.doc\)/);
  assert.match(ed, /propertyConflicts\(from, doc, state\.protected, \{ retired: retiredBy\(towns\(from\), towns\(doc\)\) \}\)/);
  assert.match(ed, /from = published\(state\.revs\)\?\.doc \?\? null/);
  assert.match(ed, /rollback\(state\.revs, \{ by: byId\('who'\)\.value, at: at\(\), conflicts: target \? protectedConflicts\(target\.doc\) : \[\] \}\)/);
  assert.match(read('tools/wg2Bake.mjs'), /const \{ removed \} = docTowns\(doc\), towns = regionTowns\(/, 'the bake reads its towns through the same door (editLayers.js regionTowns reads docTowns)');
  assert.match(ed, /const remade = \(spec\) => \(\{ \.\.\.spec, variant: \(spec\.variant \?\? 0\) \+ 1, regenerate: \[best\.b\.district\],/, 'a district made again: the next drawing, the town\'s seed its own');
  assert.doesNotMatch(ed, /seed: operation\.spec\.seed \+ 1/);
});
