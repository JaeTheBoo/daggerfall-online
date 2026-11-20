// Makes sd_end.json from the JS (scenes/superDungeon/sdEnd.js): a scripted end, never game data.
// Run from the repo root: node client-rs/crates/dfo-hosts/src/halls/testdata/sd_end.mjs
import { writeFileSync } from 'node:fs';
import { createSdEnd } from '../../../../../../src/scenes/superDungeon/sdEnd.js';
import { SD_RIFT_OPEN_LOOK, SD_RIFT_CLOSED } from '../../../../../../src/world/superDungeon/sdDungeon.js';

let t = 1000,
  id = 0;
const renderer = {
  createMesh: () => ({ id: ++id }),
  uploadTexture() {},
  uploadEmissionTexture() {},
  destroyMesh() {},
};
const steps = [];
const end = createSdEnd({
  renderer,
  now: () => t,
  look: () => (t >= 9000 ? SD_RIFT_CLOSED : SD_RIFT_OPEN_LOOK),
  onRift: () => steps.push(`${t}:Rift`),
  onReturn: () => steps.push(`${t}:Return`),
});
const probe = { ray: (o, d) => (d[0] > 0.5 ? 4 + o[1] : null) };
end.stand({ rift: { at: [10, 0, 20], size: 7, face: [0.6, 0, 0.8] }, retAt: [13, 0, 20], probe });
// the rift's draws by their stand order: statics 1, gear 2, ring 3, iris 4, shards 5..7; the return's arch 8, hand 9
const byId = (n) => end.parts.draws.find((d) => d.gpu.id === n);
let retIds = [8, 9, null];
const feetAt = (t) => {
  if (t < 3000) return [10, 0, 23];
  if (t < 3250) return [10, 0, 21.8]; // nearing, under a jump
  if (t < 5000) return [10, 0, 20.5]; // in the rift
  if (t < 6000) return [10, 0, 22];
  if (t < 6500) return [10, 0, 20.4]; // in again, by a jump: forgotten
  if (t < 7500) return [12, 0, 21];
  if (t < 8500) return [12.8, 0, 20.2]; // into the return
  if (t < 9500) return null;
  return [10, 0, 21.5];
};
const frames = [];
for (t = 1250; t <= 14000; t += 250) {
  if (t === 7000) end.pulse('refused', t);
  if (t === 11000) {
    end.returnOut();
    retIds = null;
  }
  if (t === 12000) {
    const before = id;
    end.standReturn([-5, 0, 3], 0, { yaw: 0.4, scale: 1.5 });
    // its parts 1..5, then arch, hand, plate
    retIds = [before + 6, before + 7, [1, 2, 3, 4, 5].map((k) => before + k)];
  }
  end.frame(feetAt(t), [10, 1.5, 0]);
  const L = t >= 9000 ? SD_RIFT_CLOSED : SD_RIFT_OPEN_LOOK;
  const rift = [2, 3, 5, 7].flatMap((n) => Array.from(byId(n).object.matrix));
  let ret = null;
  if (retIds) {
    ret = [...byId(retIds[0]).object.matrix, ...byId(retIds[1]).object.matrix];
    if (retIds[2] && retIds[2].every((n) => byId(n))) for (const n of retIds[2]) ret.push(...byId(n).object.matrix);
  }
  const glows = [
    ...end.halos().flatMap((h) => [...h.at, h.size, ...h.color]),
    ...end.lights().flatMap((l) => [l.x, l.y, l.z, l.range, ...l.color]),
  ];
  const lk = end.look([0, 0, 0], { map: {} }, 12);
  frames.push({
    t,
    feet: feetAt(t),
    aperture: end.parts.aperture,
    rift,
    ret,
    glows,
    floor: lk.floor ? [lk.floor.reach, lk.floor.gear, lk.floor.pulse, ...lk.floor.color, ...lk.floor.radii] : [],
    window: lk.window ? [lk.window.light, lk.window.ember, lk.window.ripple[2], lk.window.ripple[3], lk.window.radius] : [],
    look: L.state,
  });
}
writeFileSync(new URL('sd_end.json', import.meta.url), JSON.stringify({ frames, steps }));
