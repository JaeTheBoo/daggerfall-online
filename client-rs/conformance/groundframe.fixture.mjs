// The ground frame's law (crates/dfo-hosts land::ground_frame) against src/scenes/groundFrameHost.js: framePixelAt
// over origins and compensations, and recordFrame's groundFrameHeight, groundFrameNative and restandHeight over a grid
// of rows, records, scales and frame laws. The lift, the ground and the moves are plain sums the Rust test repeats
// exactly. Writes fixtures/groundframe/record_frame.json; NaN is written as the string "NaN".
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, 'fixtures', 'groundframe');
mkdirSync(out, { recursive: true });

const { framePixelAt, recordFrame } = await import('../../src/scenes/groundFrameHost.js');

const n = (v) => (Number.isNaN(v) ? 'NaN' : v);

const pixels = [];
for (const origin of [[1200, 300], [0, 499], [2900, 1400]]) {
  for (const c of [[0, 0, 0], [37.5, 4, -812.25], [-4096, 0, 4096]]) {
    for (const [x, z] of [[0, 0], [10, 10], [-1, -1], [1638.4, -3276.8], [-9000.5, 12000.25], [819.2, 819.2]]) {
      const state = { mapOrigin: { x: origin[0], y: origin[1] }, compensation: c };
      pixels.push({ origin, c, x, z, out: framePixelAt(state, x, z) });
    }
  }
}

// The plain sums (scene x, z in; world units out).
const liftAt = (x, z, { before = false } = {}) => (before ? 0.01 * x : 0.02 * x + 0.03 * z + 1);
const heightAt = (x, z) => (x > 400 ? NaN : 100 + 0.1 * x - 0.05 * z);
const bayAt = (x) => x < 0;
const movedAt = (_x, z) => 0.5 + 0.001 * z;
const townMovedAt = (x) => (x > 50 ? 2 : 0);
const meetMovedAt = (_x, z) => (z > 0 ? 0.25 : 0);
const localFromWorld = (nx, nz) => [nx / 2 - 10, nz / 2 + 3];

const records = [];
for (const landform of [false, true]) {
  for (const moves of [false, true]) {
    const state = { compensation: [0, 7, 0], localFromWorld };
    const law = recordFrame({
      landform, liftAt, heightAt, state, bayAt,
      movedAt: moves ? movedAt : null, townMovedAt: moves ? townMovedAt : null, meetMovedAt: moves ? meetMovedAt : null,
    });
    for (const [x, z] of [[-30, 20], [10, -5], [60, 40], [500, 10]]) {
      for (const y of [NaN, 0, 40, 112.5, 250]) {
        const restand = [];
        for (const was of [0, 1.25, 1.5, 2]) {
          for (const frame of [null, 1, 2, 3, 4, 5]) restand.push([was, frame, n(law.restandHeight(y, x, z, was, frame))]);
        }
        records.push({ landform, moves, x, z, y: n(y), height: n(law.groundFrameHeight(y, x, z)), restand });
      }
    }
    for (const [nx, nz] of [[0, 0], [100, -40], [-80, 64]]) {
      records.push({ landform, moves, native: [nx, nz], y: 40, height: n(law.groundFrameNative(nx, nz, 40)) });
    }
  }
}
const scales = [-1, 0, 1.25, 1.5].map((s) => [s, recordFrame({ landform: false, liftAt, heightAt, state: {}, bayAt }).scaleOf(s)]);

writeFileSync(join(out, 'record_frame.json'), JSON.stringify({ pixels, records, scales }, null, 1) + '\n');
