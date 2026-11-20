// The Aurum coffer: which dungeons hold one, where it stands, its facing, the device's note and the press's flow
// (aurum_cache_host.rs), driven through standAurumCache with a fake collider, store and service.
import { aurumCachePlaceOf, aurumCacheFoot, aurumCofferYaw, standAurumCache, _resetAurumCaches, AURUM_CACHE_KEY, AURUM_CACHE_STORE } from '../../../src/scenes/aurumCacheHost.js';
import { aurumCacheSpotOf } from '../../../src/net/aurumCacheLaw.js';
import { madeLevelOf } from '../../../src/systems/madeLevel.js';
import { accountRefusalText } from '../../../src/net/accountClient.js';
import { worldLaneMapId, ABYSS_WORLD_LANE } from '../../../src/world/worldWide/worldLanes.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();
const flush = () => new Promise((r) => setTimeout(r, 0));

// ── aurumCachePlaceOf ──
const locs = [
  { mapTableData: { mapId: 123456 }, hasDungeon: true },
  { mapTableData: { mapId: 0x12345 | 0x100000 } },
  { mapTableData: { mapId: worldLaneMapId(ABYSS_WORLD_LANE, -3000, 2500) }, hasDungeon: true },
  { mapTableData: { mapId: 0xf0000001 } },
  { mapTableData: { mapId: -1 } },
  { mapTableData: { mapId: 1.5 } },
  { mapTableData: { mapId: '77' } },
  { mapTableData: { mapId: 4321 }, hasDungeon: true, superTier: true },
  { mapTableData: { mapId: 4321 }, hasDungeon: false, superTier: true },
  { mapTableData: { mapId: 4321 }, hasDungeon: true, elite: true },
  { mapTableData: { mapId: 4321 }, arenaFloor: 'x', dungeon: { recordElement: { header: { locationId: 0x7ffff100 } } } },
  { mapTableData: { mapId: 4321 }, arenaFloor: 1, dungeon: { recordElement: { header: { locationId: 0x7ffff100 } } } },
  { mapTableData: { mapId: 4321 }, arenaUndercroft: true, dungeon: { recordElement: { header: { locationId: 55398 } } } },
  { mapTableData: { mapId: 4321 }, arenaUndercroft: true, dungeon: { recordElement: { header: { locationId: 55399 } } } },
  { mapTableData: {} },
  null,
];
for (const loc of locs) c.add('aurumCachePlaceOf', [loc, madeLevelOf(loc) !== null], aurumCachePlaceOf(loc));

// ── a fake collider every client reads alike ──
const mod = (a, b) => a % b;
const collider = {
  bucketBoxes: () => [{ min: [1, 0, 1], max: [1.5, 1, 1.5] }],
  raycastHit(from) {
    if (from[0] > 6) return { key: 'door', dist: 0.5 };
    if (from[2] < -6) return null;
    return { key: 'dungeon', dist: 0.5 + (mod(Math.round(from[0]), 2) === 0 ? 0 : 0.1) };
  },
  raycast(from, dir, max) {
    if (dir[1] === -1) {
      const fy = mod(Math.round(from[0] * 2 + from[2]), 3) === 0 ? 0.2 : 0;
      const d = from[1] - fy;
      return d <= max ? d : Infinity;
    }
    if (dir[1] === 1) return from[0] > 4 && from[0] < 5 ? 0.3 : Infinity;
    const h = Math.abs(Math.round(from[0] * 5 + from[2] * 3 + dir[0] * 7 + dir[2] * 11)) % 7;
    return h === 0 ? max / 2 : Infinity;
  },
};
const P = (x, y, z, hx, hy, isFixed = false) => ({ pos: [x, y, z], lawHalf: [hx, hy], ...(isFixed ? { isFixed } : {}) });
const pileSets = [
  [],
  [P(0, 0, 0, 0.3, 0.2)],
  [P(0, 0, 0, 0.3, 0.2, true), P(3, 0, -2, 0.25, 0.25), P(-2, 0.1, 4, 0.4, 0.3)],
  [P(7, 0, 0, 0.3, 0.2), P(0, 0, -7, 0.3, 0.2), P(1.2, 0, 1.2, 0.2, 0.2)],
  [P(4.5, 0, 0, 0.3, 0.2, true), P(-1, 0, -1, 0.3, 0.2, true)],
];
for (const piles of pileSets)
  for (const spot of [{ pile: 0, bearing: 0 }, { pile: 0.5, bearing: 1 }, { pile: 0.99, bearing: 4 }, { pile: 0.3, bearing: 2.5 }]) {
    const foot = aurumCacheFoot(piles, spot, collider);
    c.add('aurumCacheFoot', [piles, spot], foot);
    c.add('aurumCofferYaw', [piles, foot ?? [0.5, 0, 0.5]], aurumCofferYaw(piles, foot ?? [0.5, 0, 0.5]));
  }

// ── the press's flow ──
const codes = ['cache-taken', 'cache-closed', 'cache-id', 'server', 'nope'];
const refusals = Object.fromEntries(codes.map((k) => [k, accountRefusalText(k)]));
refusals.null = accountRefusalText(undefined);
const loc = { mapTableData: { mapId: 123456 }, hasDungeon: true };
const piles = pileSets[2];
const id = aurumCachePlaceOf(loc);
const script = (name, note, answers, ops) => ({ name, note, answers, ops });
const scripts = [
  script('found', null, [{ ok: true, data: { aurum: 42 } }], [['press', AURUM_CACHE_KEY], ['press', AURUM_CACHE_KEY], ['flush'], ['press', AURUM_CACHE_KEY], ['press', 'other']]),
  script('found unsized', '{"acct1":["d1:2899"],"other":["x:2900", 5],"bad":3}', [{ ok: true, data: { aurum: 1.5 } }], [['press', AURUM_CACHE_KEY], ['flush']]),
  script('kept', JSON.stringify({ acct1: [`${id}:2900`] }), [], [['press', AURUM_CACHE_KEY]]),
  script('taken', '[1,2]', [{ ok: false, error: 'cache-taken' }], [['press', AURUM_CACHE_KEY], ['flush'], ['press', AURUM_CACHE_KEY]]),
  script('closed', 'not json', [{ ok: false, error: 'cache-closed' }], [['press', AURUM_CACHE_KEY], ['flush'], ['press', AURUM_CACHE_KEY], ['flush']]),
  script('id', null, [{ ok: false, error: 'cache-id' }], [['press', AURUM_CACHE_KEY], ['flush'], ['press', AURUM_CACHE_KEY]]),
  script('server', null, [{ ok: false }, { ok: true }], [['press', AURUM_CACHE_KEY], ['flush'], ['press', AURUM_CACHE_KEY], ['flush']]),
  script('late', null, [{ ok: true, data: { aurum: 9 } }], [['press', AURUM_CACHE_KEY], ['teardown'], ['flush']]),
  script('late refused', null, [{ ok: false, error: 'cache-taken' }], [['press', AURUM_CACHE_KEY], ['teardown'], ['flush']]),
];
for (const s of scripts) {
  _resetAurumCaches();
  let text = s.note;
  const storage = { getItem: (k) => (k === AURUM_CACHE_STORE ? text : null), setItem: (k, v) => { if (k === AURUM_CACHE_STORE) text = v; } };
  const says = [], late = [];
  let chimes = 0, teardown = null, namer = null, targets = null, n = 0;
  const ctx = {
    collider,
    hudSay: (l) => says.push(l),
    addActivationTargets: (f) => (targets = f),
    addActivationNamer: (f) => (namer = f),
    addTeardown: (f) => (teardown = f),
  };
  const coffer = standAurumCache(ctx, loc, piles, {
    storage,
    online: () => true,
    session: () => ({ id: 'acct1' }),
    claim: async () => s.answers[n++],
    audio: { play3d: () => chimes++ },
    lateSay: (l) => late.push(l),
    week: () => 2900,
  });
  const state = (ret) => {
    const out = { ret, says: says.splice(0), late: late.splice(0), chimes, note: text, open: coffer?.open ?? null, title: namer?.(AURUM_CACHE_KEY)?.title ?? null, targets: targets?.().length ?? null };
    chimes = 0;
    return out;
  };
  const out = [state(coffer ? { id: coffer.id, foot: coffer.foot, yaw: coffer.yaw } : null)];
  for (const [op, key] of coffer ? s.ops : []) {
    if (op === 'press') out.push(state(coffer.press(key)));
    else if (op === 'teardown') out.push(state(teardown() ?? null));
    else { await flush(); out.push(state(null)); }
  }
  c.add('aurumStand', [s, piles, refusals, aurumCacheSpotOf(id)], out);
}

console.log('scenes_aurum', c.write('scenes_aurum.json'));
