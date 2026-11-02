import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readdirSync } from 'node:fs';
import { graph } from '../importGraph.mjs';

const SIM_FILES = readdirSync('src/sim', { recursive: true })
  .map((f) => `src/sim/${String(f).split('\\').join('/')}`)
  .filter((f) => f.endsWith('.js'));
const BANNED = ['src/render/', 'src/ui/', 'src/scenes/'];

test('src/sim reaches nothing in the renderer, the UI or the scene hosts', () => {
  const reached = new Set(SIM_FILES.flatMap((f) => graph(f)));
  assert.deepEqual([...reached].filter((f) => BANNED.some((b) => f.startsWith(b))), []);
});

test('src/sim loads in plain Node, with no browser globals', async () => {
  assert.equal(typeof globalThis.window, 'undefined');
  assert.equal(typeof globalThis.document, 'undefined');
  const sim = await import('../../src/sim/index.js');
  assert.equal(sim.SIM_TICK_MS, 50);
});
