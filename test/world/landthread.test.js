// The land past the Bay loaded off the page's thread (src/world/tamriel/landingClient.js, landingWorker.js): the worker
// answers the trace, the fit and the finds the page would make itself, the page takes the finds instead of seeking them
// again, and it loads the land itself wherever the worker cannot.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { drawnBay } from '../drawnBay.mjs';
import { inProcessWorker } from '../inProcessWorker.mjs';
import { memoryIdb } from '../memoryIdb.mjs';
import { defaultSameAnswer } from '../../src/systems/threads/jobClient.js';
import { answerOf, movedAnswer } from '../../src/systems/threads/jobServer.js';
import { arenaPixels, arenaPlaces } from '../../src/world/arenaPlaces.js';
import { capitalOnPixel, capitalStands } from '../../src/world/tamrielCapitals.js';
import { loadLanding } from '../../src/world/tamriel/landingClient.js';
import { adoptLandingFinds, landingFinds } from '../../src/world/tamriel/landingFinds.js';
import { landJob } from '../../src/world/tamriel/landingWorker.js';
import { preloadLoreTrace } from '../../src/world/tamriel/loreTrace.js';
import { bayBytes, bayOfBytes, bayPrint, loreStore } from '../../src/world/tamriel/loreTraceCache.js';
import { keptLandRegions } from '../../src/world/tamriel/tamrielBootCache.js';
import { setTamrielFit } from '../../src/world/tamriel/tamrielFrame.js';
import { pictureHarbours, pictureLakes, setTamrielTrace, tamrielTrace } from '../../src/world/tamriel/tamrielLand.js';
import { peaksLine } from '../../src/world/tamriel/tamrielRelief.js';

/** IDBKeyRange.bound as the in-memory IndexedDB reads it. */
const keyRange = { bound: (lower, upper) => ({ lower, upper }) };
const storeOf = () => loreStore(memoryIdb(), keyRange);
/** A land installed on this thread as the host installs it. @param {{ trace: any, fit: any }} landed */
function install({ trace, fit }) {
  setTamrielTrace(trace);
  setTamrielFit({ ...fit });
}
/** Two lands or finds alike. A failed deepEqual would print millions of cells side by side, for minutes. */
const assertAlike = (actual, expected, what) => assert.ok(defaultSameAnswer(actual, expected), `${what} differ`);
/** A log that keeps each warning's text. */
function warningsLog() {
  const warnings = [];
  return { warnings, warn: (...parts) => warnings.push(parts.join(' ')) };
}
/** A worker that runs the landing's own job over `store`, its answer changed by `change`. */
const landingWorkerOver = (store, change = (answer) => answer) =>
  inProcessWorker({
    jobs: {
      land: async (input) => {
        const moved = await landJob(input, { store });
        return movedAnswer(change(answerOf(moved)), moved.transfer);
      },
    },
  });

/** The finds with every peaks' line one higher, so a reader of them is told from one that sought its own. */
const withHigherPeaks = (finds) => ({
  ...finds,
  peaks: new Map([...finds.peaks].map(([province, line]) => [province, line + 1])),
});

// The land is built once for the file, and every load below takes it back from this store.
const store = storeOf();
const own = await preloadLoreTrace(drawnBay, { store });
install(own);
const ownFinds = landingFinds();
const ownSeaDistances = tamrielTrace().dist;

test('the Bay read off its bytes is the Bay the build reads, and its print is the same (mutant: a field of the pixel shifted)', () => {
  const bytes = bayBytes(drawnBay);
  const back = bayOfBytes(bytes);
  assert.deepEqual([back.width, back.height, bytes.length], [1000, 500, 1000 * 500 * 3]);
  assert.equal(bayPrint(back), bayPrint(drawnBay));
  let landPixels = 0;
  for (let y = 0; y < 500; y += 7)
    for (let x = 0; x < 1000; x += 7) {
      assert.equal(back.landAt(x, y), drawnBay.landAt(x, y), `land at ${x},${y}`);
      if (!drawnBay.landAt(x, y)) continue;
      landPixels++;
      assert.deepEqual([back.heightAt(x, y), back.provinceAt(x, y)], [drawnBay.heightAt(x, y), drawnBay.provinceAt(x, y)]);
    }
  assert.ok(landPixels > 1000);
});

test("the worker's land and everything it finds on it are the page's own (mutants: a find left out; the sea's distances not sent)", async () => {
  setTamrielTrace(null);
  setTamrielFit({ ox: 0, oy: 0, ppu: 10 }); // the job installs its own land and fit, whatever stood before
  const moved = await landJob({ bay: bayBytes(drawnBay) }, { store });
  const { trace, fit, finds } = structuredClone(moved.answer, { transfer: moved.transfer });
  assert.ok(moved.transfer.length >= 7, 'the arrays are moved, not copied');
  const { dist, ...landed } = trace;
  assertAlike(landed, own.trace, 'the traces');
  assertAlike(dist, ownSeaDistances, "the sea's distances");
  assert.deepEqual(fit, own.fit);
  for (const find of Object.keys(ownFinds)) assertAlike(finds[find], ownFinds[find], find);
  assert.ok(finds.places.pixels.stood.length > 200, 'the places past the Bay stand');
  assert.ok(finds.capitals.filter(Boolean).length > 5, 'the capitals stand');
  assert.ok(finds.waters.lakes.some(Boolean) && finds.waters.harbours.some(Boolean));
  assert.ok(finds.peaks.size > 5);
});

test('adopted finds are what the page reads, so none is sought again (mutants: each adopting left out)', async () => {
  const { trace, fit, finds } = answerOf(await landJob({ bay: bayBytes(drawnBay) }, { store }));
  install({ trace, fit });
  adoptLandingFinds(withHigherPeaks(finds));
  assert.ok(arenaPlaces() === finds.places.model, 'the places');
  assert.ok(arenaPixels() === finds.places.pixels, 'their pixels');
  assert.ok(capitalStands() === finds.capitals, 'the capitals');
  assert.ok(pictureLakes(tamrielTrace()) === finds.waters.lakes, 'the lakes');
  assert.ok(pictureHarbours(tamrielTrace()) === finds.waters.harbours, "the harbours' water");
  for (const [province, line] of finds.peaks) assert.equal(peaksLine(province), line + 1, province);
  finds.capitals.forEach((pixel, ordinal) => {
    if (pixel) assert.deepEqual([capitalOnPixel(pixel.px, pixel.py).k, capitalOnPixel(pixel.px, pixel.py).centre], [ordinal, pixel]);
  });
  install(own);
  assert.ok(arenaPlaces() !== finds.places.model, 'another land, another search');
  assert.ok(capitalStands() !== finds.capitals);
});

test("the page takes the worker's land, lets the worker go, and reads the kept regions itself (mutants: the finds dropped; the worker kept; the regions unread)", async () => {
  const log = warningsLog();
  let worker;
  const change = (answer) => ({ ...answer, finds: withHigherPeaks(answer.finds) });
  const makeWorker = () => (worker = landingWorkerOver(storeOf(), change));
  const load = () => loadLanding(drawnBay, { makeWorker, store, search: '', log });
  const { trace, fit, adopt } = await load();
  assert.equal(worker.terminated, true);
  assert.equal(worker.posted.length, 1);
  assertAlike(trace.land, own.trace.land, 'the lands');
  install({ trace, fit });
  adopt();
  assertAlike(landingFinds(), withHigherPeaks(ownFinds), "the worker's finds and what the page reads");
  // a start of the roads keeps its regions in the page's store, and the next launch takes them from there
  const regions = [{ i: 0, j: 0 }, { i: 1, j: 0 }];
  let scans = 0;
  const landRegions = () =>
    regions.map(keptLandRegions({ lattice: { x0: 0, y0: 0, cols: 2, rows: 1 }, scan: () => ++scans > 0, ground: 'ground' }));
  landRegions();
  for (let turn = 0; turn < 20; turn++) await new Promise((resolve) => setTimeout(resolve, 0));
  await load();
  scans = 0;
  landRegions();
  assert.equal(scans, 0, 'the regions kept beside the trace');
  assert.deepEqual(log.warnings, []);
});

test('with no worker, or one that fails, the page loads the land itself and finds each thing at its first read', async () => {
  const failing = () => inProcessWorker({ jobs: { land: () => Promise.reject(new Error('no memory')) } });
  for (const makeWorker of [() => null, failing]) {
    const { trace, fit, adopt } = await loadLanding(drawnBay, { makeWorker, store, search: '', log: warningsLog() });
    assertAlike(trace, own.trace, 'the traces');
    assert.deepEqual(fit, own.fit);
    install({ trace, fit });
    adopt();
    assertAlike(arenaPixels(), ownFinds.places.pixels, "the places' pixels");
  }
});

test('?landingthread=verify keeps the page\'s land and says where the worker\'s differs (mutants: either comparison left out)', async () => {
  const verified = async (change) => {
    const log = warningsLog();
    const landed = await loadLanding(drawnBay, {
      makeWorker: () => landingWorkerOver(store, change),
      store,
      search: '?landingthread=verify',
      log,
    });
    assertAlike(landed.trace, own.trace, 'the traces');
    install(landed);
    landed.adopt();
    return log.warnings;
  };
  assert.deepEqual(await verified((answer) => answer), []);
  assert.equal((await verified((answer) => ({ ...answer, fit: { ...answer.fit, ox: 0 } }))).length, 1, 'the fit');
  const warnings = await verified((answer) => ({ ...answer, finds: withHigherPeaks(answer.finds) }));
  assert.equal(warnings.length, 1);
  assert.match(warnings[0], /finds differ/);
});
