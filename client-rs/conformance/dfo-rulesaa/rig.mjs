// The watch's test rig: a real createCityGuards over stub seams that record every die, every stand and every walker
// disabled, in order, so the Rust replays the same trace. CLASS18.CFG is a zeroed record (no ARENA2 data is read).
await import('../../../test/modsOff.js');
export const C = await import('../../../src/scenes/cityGuards.js');

export function makeRig(rng, { collider = {}, enterExitFlags = () => null, guardScale = null, currentPixelKey = () => null, raidHere = () => false, fightHere = () => false } = {}) {
  const trace = [];
  const rand = () => { const v = rng(); trace.push(['r', v]); return v; };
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
    playerEntity: { level: 1, reflexes: 2, skills: 30, stats: { strength: 50, agility: 50, luck: 50 } },
    audio: null,
    onPlayerHurt: () => {},
    rand,
    levelBonus: () => { trace.push(['begin']); return 0; },
    guardScale, enterExitFlags, currentPixelKey, raidHere, fightHere,
  });
  const push = g.guards.push;
  g.guards.push = function (x) {
    trace.push(['stood', [...x.ai.feet], x.ai.yaw, !!x.defender, x.ai.height]);
    return push.call(this, x);
  };
  return { g, trace, col };
}
