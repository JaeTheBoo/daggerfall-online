// The held map warmed as a world stands: its painting, its places' names and the Bay's lines, for a player who wears it.
import '../modsOff.js';
import { test, beforeEach, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { warmWorldMap } from '../../src/scenes/mapInkHost.js';
import { keptPlaceName } from '../../src/ui/map/keptPlaceNames.js';
import { setMapInkClient } from '../../src/ui/ink/mapInkClient.js';
import { setPref } from '../../src/systems/uiPrefs.js';
import { MAP_WIDTH, MAP_HEIGHT } from '../../src/formats/woodsFile.js';

const REGIONS = 3;
// a browser's idle moments: node has none, and the timer that stands in for them never keeps a test alive
beforeEach(() => {
  globalThis.requestIdleCallback = (idle) => setTimeout(idle, 0);
});
afterEach(() => {
  delete globalThis.requestIdleCallback;
  setMapInkClient(null);
  setPref('heldMap', true);
});

/** A world whose roads stand from the `roadsAt`-th look, and what the warm-up read and asked of it: each job's kind, and
 *  the roads it was handed. */
function world({ roadsAt = 1 } = {}) {
  const jobs = [],
    regions = [];
  let looks = 0;
  const net = { source: 'basic-roads', roads: new Uint8Array(MAP_WIDTH * MAP_HEIGHT), tracks: new Uint8Array(MAP_WIDTH * MAP_HEIGHT) };
  setMapInkClient({
    onWorker: true,
    run: async (kind, { roads }) => {
      jobs.push({ kind, roads });
      throw new Error('asked, and answered by no one here');
    },
    dispose() {},
  });
  const maps = {
    regionCount: REGIONS,
    getRegion: (region) => (regions.push(region), { mapNames: ['a place'] }),
    getClimateIndex: () => 231,
    getPoliticIndex: () => 128,
  };
  const woods = { heightMapBuffer: new Uint8Array(MAP_WIDTH * MAP_HEIGHT).fill(40) };
  return { jobs, regions, net, deps: { woods, maps, roads: () => (++looks >= roadsAt ? net : null) } };
}

test("a world that stands warms the held map: the painting cut, every region's names read, the Bay's lines once its roads stand", async (t) => {
  t.mock.method(console, 'warn', () => {});
  const { jobs, regions, net, deps } = world({ roadsAt: 3 });
  await warmWorldMap(deps);
  const lines = jobs.filter(({ kind }) => kind === 'bayChains');
  assert.deepEqual([lines.length, lines[0]?.roads === net.roads], [1, true]);
  assert.equal(keptPlaceName(deps.maps, 1, 0), 'a place');
  assert.deepEqual(regions, [0, 1, 2]);
});

test('nothing is warmed for a player whose map is the classic one', async () => {
  setPref('heldMap', false);
  const { jobs, regions, deps } = world();
  await warmWorldMap(deps);
  assert.deepEqual([jobs.map(({ kind }) => kind), regions], [[], []]);
});
