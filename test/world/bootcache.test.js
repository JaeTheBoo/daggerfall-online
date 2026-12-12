// The roads' regions with land, kept beside the trace in the boot's store (world/tamriel/tamrielBootCache.js): a returning
// boot over the same trace, ground and lattice takes the answers instead of scanning every region again.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { memoryIdb } from '../memoryIdb.mjs';
import { loadKeptLands, keptLandRegions } from '../../src/world/tamriel/tamrielBootCache.js';
import { loreStore } from '../../src/world/tamriel/loreTraceCache.js';

const settle = async (n = 30) => { for (let k = 0; k < n; k++) await new Promise((r) => setTimeout(r, 0)); };

test('BOOT-CACHE the roads\' regions with land kept: with no kept trace every start scans and keeps nothing; a boot whose trace was kept scans once and keeps the answer, a returning boot on the same ground (and lattice) takes it - no region scanned, the same regions - and another ground or lattice scans again (mutants: the kept answer unread; the ground out of the print; the lattice out of it; kept before the last region)', async () => {
  const lattice = { x0: 0, y0: 0, cols: 3, rows: 2 }, regs = [];
  for (let j = 0; j < 2; j++) for (let i = 0; i < 3; i++) regs.push({ i, j });
  let scans = 0;
  const scan = (r) => { scans++; return (r.i + r.j) % 2 === 0; };
  regs.map(keptLandRegions({ lattice, scan, ground: 'g1' }));
  scans = 0;
  regs.map(keptLandRegions({ lattice, scan, ground: 'g1' }));
  assert.equal(scans, 6, 'no kept trace: scanned again');
  const store = loreStore(memoryIdb());
  await loadKeptLands(store, 'trace-k');
  scans = 0;
  const first = regs.map(keptLandRegions({ lattice, scan, ground: 'g1' }));
  assert.equal(scans, 6);
  await settle();
  await loadKeptLands(store, 'trace-k');   // a returning boot
  scans = 0;
  const p = keptLandRegions({ lattice, scan, ground: 'g1' });
  assert.deepEqual(regs.map(p), first);
  assert.deepEqual(first, [true, false, true, false, true, false]);
  assert.equal(scans, 0, 'taken, none scanned');
  scans = 0;
  regs.map(keptLandRegions({ lattice, scan, ground: 'g2' }));
  assert.equal(scans, 6, 'another ground, scanned');
  scans = 0;
  const wide = { ...lattice, cols: 4 }, more = [...regs, { i: 3, j: 0 }, { i: 3, j: 1 }];
  more.map(keptLandRegions({ lattice: wide, scan, ground: 'g2' }));
  assert.equal(scans, 8, 'another lattice, scanned');
  // half a scan keeps nothing: a start broken off is no answer
  await loadKeptLands(store, 'trace-k2');
  const half = keptLandRegions({ lattice, scan, ground: 'g3' });
  regs.slice(0, 3).map(half);
  scans = 0;
  regs.map(keptLandRegions({ lattice, scan, ground: 'g3' }));
  assert.equal(scans, 6);
});
