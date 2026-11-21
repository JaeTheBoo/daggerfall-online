// The watch's test rig: a real createCityGuards over stub seams that record every die, every stand and every walker
// disabled, in order, so the Rust replays the same trace. CLASS18.CFG is a zeroed record (no ARENA2 data is read).
await import('../../../test/modsOff.js');
export const C = await import('../../../src/scenes/cityGuards.js');

export function makeRig(rng, { collider = {}, enterExitFlags = () => null, guardScale = null, currentPixelKey = () => null, raidHere = () => false, fightHere = () => false, playerEntity = null, extra = {} } = {}) {
  const trace = [];
  // the watchman's own sheet rolls Math.random (makeEnemyEntity, MobileUnit): seeded too, so a rerun writes the same trace
  const seed = Math.floor(rng() * 4294967296);
  let a = seed >>> 0;
  Math.random = () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
  // a stand's own dice (his kit, his voice) are the host's, so the trace keeps none of them between 'begin' and 'stood'
  let inStand = false;
  const rand = () => { const v = rng(); if (!inStand) trace.push(['r', v]); return v; };
  const col = {
    heightAt: () => 0,
    raycast: () => Infinity,
    raycastHit: () => ({ dist: Infinity, normal: null }),
    sphereOverlaps: () => false,
    ...(typeof collider === 'function' ? collider(trace) : collider),
  };
  const g = C.createCityGuards({
    renderer: { createBillboardBatch: () => ({}), destroyBillboardBatch: () => {}, textures: new Map() },
    collider: col,
    fetchBytes: async () => new Uint8Array(4096),
    getTexture: async () => ({ getFrameCount: () => 4, getSize: () => ({ width: 64, height: 100 }), getScale: () => ({ width: 0, height: 0 }) }),
    uploadRecordFrame: () => {},
    currentMinute: () => 523530,
    playerEntity: playerEntity ?? { level: 1, reflexes: 2, skills: 30, stats: { strength: 50, agility: 50, luck: 50 } },
    audio: null,
    onPlayerHurt: () => {},
    rand,
    levelBonus: () => { trace.push(['begin']); inStand = true; return 0; },
    guardScale, enterExitFlags, currentPixelKey, raidHere, fightHere,
    ...extra,
  });
  const push = g.guards.push;
  g.guards.push = function (x) {
    inStand = false;
    trace.push(['stood', [...x.ai.feet], x.ai.yaw, !!x.defender, x.ai.height]);
    return push.call(this, x);
  };
  return { g, trace, col };
}
