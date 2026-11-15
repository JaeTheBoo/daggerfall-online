// A patch the Sickle reaped stands cut while its harvest is counted. A harvest the book kept and the service then
// refused (or let lapse) stands the patch whole again: its plants come back up, never left reaped for the day.
import '../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { setForagingHost, createForagingItem, installForaging, _setForagingRandomForTests } from '../../src/systems/foraging/foragingInstall.js';
import { FT } from '../../src/systems/foraging/foragingLaw.js';
import { _resetModSettings } from '../../src/systems/modSettings.js';
import { _resetForTests as resetPrefs } from '../../src/systems/uiPrefs.js';
import { CLIMATES, LOCATION_TYPES } from '../../src/formats/mapsFile.js';
import { FATIGUE_MULTIPLIER } from '../../src/systems/statMods.js';
import { createGatherHost, aimAt } from '../../src/scenes/gatherHost.js';
import { herbKind } from '../../src/scenes/herbHost.js';
import { veins, utcDayOfMs } from '../../src/net/nodeLaw.js';
import { HEIGHTMAP_DIMENSION, TERRAIN_SIZE } from '../../src/world/terrain/terrainSampler.js';

installForaging({ fetchBytes: async () => new Uint8Array(0) });
const WOODS = CLIMATES.Mountain, GLENUMBRA = 59;   // a mountain pixel's patches hold herbs the Sickle reaps
const WILD = Object.freeze({ inside: false, insideDungeon: false, insideCastle: false, locationType: LOCATION_TYPES.None, inLocationRect: false,
  hour: 12, climate: WOODS, region: 17, enemiesNear: false, carriedWeight: 10, maxEncumbrance: 100, swimming: false, exteriorWater: 'None' });
const PX = 405, PY = 150;
const NOON_MS = (20500 * 86_400 + 43_200) * 1000;
const DAY = utcDayOfMs(NOON_MS);
const tick = () => new Promise((r) => setImmediate(r));
const NONE = Object.freeze({ held: false, attack: false, choice: false });

async function stage() {
  _resetModSettings();
  globalThis.location = { search: '?online=1' };
  const S = { asked: [], input: NONE, moved: [], pumped: null, lit: null };
  const e = { stats: { intelligence: 62, strength: 55, agility: 50, endurance: 50, luck: 45 }, items: [FT.Sickle, FT.Basket].map((t) => createForagingItem(t)), wagonItems: [],
    fatigue: 40 * FATIGUE_MULTIPLIER, health: 20, maxHealth: 100, magicka: 5, maxMagicka: 50, level: 5, skills: {} };
  const book = {
    state: { open: true, today: {}, caps: { stores: 5000 } },
    stale: () => false, refresh: async () => ({ ok: true }), pixel: () => ({ state: 'none' }), askPixels: async () => [],
    pump: (cb) => { S.pumped = cb; },
    dungeon: () => null, askDungeon: async () => false, held: () => 0, taken: () => false,
    counting: (k, h) => S.asked.some((a) => a.node === k && a.kind === h),
    track: () => ({ rank: 100, specs: { 50: null, 100: null } }),
    harvest: (h) => { S.asked.push(h); return Promise.resolve({ ok: false, kept: true, error: 'prof-rate' }); },
  };
  const law = veins({ x: PX, y: PY, day: DAY, climate: WOODS, region: GLENUMBRA });
  const entry = {
    px: PX, py: PY, samples: new Float32Array(HEIGHTMAP_DIMENSION * HEIGHTMAP_DIMENSION).fill(0.5), tilemap: new Uint8Array(128 * 128).fill(2),
    locationRect: null, batches: [], rocks: law.map((v) => [v.u * TERRAIN_SIZE - 2, 0, v.v * TERRAIN_SIZE + 4, v.u * TERRAIN_SIZE + 2, 6, v.v * TERRAIN_SIZE + 8]),
  };
  const feet = [400, 0, 400];
  const view = { yaw: 0, pitch: 0 };
  const rad = Math.PI / 180;
  S.host = createGatherHost({
    book, kinds: [herbKind({ book })],
    hud: { setPrompt: () => {}, setMeter: () => {}, toast: () => {}, banner: () => {}, setChip: () => {}, frame: () => {}, dispose: () => {} },
    renderer: {
      createBillboardBatch: (a, r, size, centers, o) => ({ centers: centers.map((c) => [...c]), dynamic: !!o?.dynamic }), destroyBatch: () => {},
      // a patch's plants moved (a burst of leaves is a dynamic batch of its own): how many stand off the place they stood
      moveBillboardBatch: (b, centers) => { if (!b.dynamic) S.moved.push(centers.filter((c, i) => c[1] !== b.centers[i][1]).length); return true; },
    },
    getTexture: async () => ({ recordCount: 999 }), uploadRecord: () => {},
    billboardSize: () => ({ w: 0.3, h: 0.3 }), flatBatchAabb: () => [0, 0, 0, 0, 0, 0],
    built: () => new Map([[`${PX},${PY}`, entry]]), pixelTranslation: (x, y, out) => { out[0] = 0; out[1] = 0; out[2] = 0; return out; },
    pixelInfo: () => ({ climate: WOODS, region: GLENUMBRA }), nowMs: () => NOON_MS,
    eye: () => ({ pos: [feet[0], feet[1] + 1.6, feet[2]], dir: [Math.sin(view.yaw * rad) * Math.cos(view.pitch * rad), Math.sin(view.pitch * rad), Math.cos(view.yaw * rad) * Math.cos(view.pitch * rad)] }),
    view: () => view, feet: () => feet, entity: () => e,
    keyLabel: (a) => ({ Interact: 'E', ActChoice: 'Up' })[a] ?? '?', input: () => S.input,
    active: () => true, activeDungeon: () => false,
    plaque: () => true, lit: (key) => (S.lit && S.lit.key === key ? S.lit.id : null), choose: () => false, step: () => true,
  });
  setForagingHost({ world: () => WILD, monthValue: () => 5, entity: () => null, startQuest: () => true, professionsOpen: () => true, keyLabel: () => 'E', professionUse: () => false });
  _setForagingRandomForTests(() => 0.99);
  S.host.onBuilt(entry);
  await tick(); await tick();
  S.face = (n) => {
    const [x, y, z] = n.local;
    feet[0] = x; feet[1] = y; feet[2] = z - 1.5;
    const a = aimAt([x, y + 1.6, z - 1.5], [x, y + (n.lift ?? 0.3), z], { yaw: 0, pitch: 0 });
    view.yaw = -a.yaw; view.pitch = -a.pitch;
    S.host.tick(0.016);
  };
  S.done = () => { S.host.dispose(); _setForagingRandomForTests(null); setForagingHost(null); delete globalThis.location; resetPrefs(); };
  return S;
}

test('a kept harvest of a reaped patch, refused at last, stands its plants up again; one let lapse too (mutant: the pump\'s refusal undoes no cut)', async () => {
  for (const error of ['stores-full', 'lapsed']) {
    const s = await stage();
    try {
      const patch = s.host.nodesOf(PX, PY).find((n) => n.kind === 'herb' && n.tier > 1);
      assert.ok(patch, 'a patch the Sickle reaps');
      s.face(patch);
      s.lit = { key: `prof:${patch.key}`, id: 'herbs' };
      assert.equal(s.host.press(), true, 'the Sickle\'s act');
      for (let i = 0; i < 400 && s.host.acting(); i++) { s.input = { ...NONE, held: true, attack: i % 2 === 0 }; s.host.tick(0.05); }
      s.input = NONE;
      assert.equal(s.host.acting(), false, 'reaped to its end');
      for (let i = 0; i < 40; i++) { s.host.tick(0.05); await tick(); }
      assert.deepEqual(s.asked.map((h) => h.kind), ['herbs'], 'the harvest asked, and kept');
      assert.ok(s.moved.at(-1) > 0, 'its plants down while it is counted (each moved off the place it stood)');
      s.pumped({ node: patch.key, kind: 'herbs' }, { ok: false, error }, 0);
      for (let i = 0; i < 4; i++) { s.host.tick(0.016); await tick(); }
      assert.equal(s.moved.at(-1), 0, `${error}: every plant stands again`);
    } finally { s.done(); }
  }
});
