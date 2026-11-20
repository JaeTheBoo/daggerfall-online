// src/characters/foeSpacing.js on a real collider.js room: crowds pushed apart frame by frame, pools across pools,
// doorways cleared, door spots and body fits. tests/spacing.rs builds the same room on dfo-motor's Collider.
import { Collider } from '../../../src/player/collider.js';
import * as S from '../../../src/characters/foeSpacing.js';
import { part, rng } from './enc.mjs';

const P = part('spacing');
const R = rng(77);
const pick = (xs) => xs[Math.floor(R() * xs.length)];
const IDENTITY = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1];

/** The room, as triangles (x, y, z per corner): a floor, a 2 m platform with its walls, and a pillar. */
export function room() {
  const t = [];
  const quad = (a, b, c, d) => t.push(...a, ...b, ...c, ...a, ...c, ...d);
  quad([-20, 0, -20], [-20, 0, 20], [20, 0, 20], [20, 0, -20]); // floor
  quad([5, 2, -4], [5, 2, 4], [10, 2, 4], [10, 2, -4]); // platform top
  quad([5, 0, -4], [5, 2, -4], [10, 2, -4], [10, 0, -4]);
  quad([5, 0, 4], [10, 0, 4], [10, 2, 4], [5, 2, 4]);
  quad([5, 0, -4], [5, 0, 4], [5, 2, 4], [5, 2, -4]);
  quad([10, 0, -4], [10, 2, -4], [10, 2, 4], [10, 0, 4]);
  quad([-3, 0, -3], [-3, 3, -3], [-2, 3, -3], [-2, 0, -3]); // pillar faces
  quad([-3, 0, -2], [-2, 0, -2], [-2, 3, -2], [-3, 3, -2]);
  quad([-3, 0, -3], [-3, 0, -2], [-3, 3, -2], [-3, 3, -3]);
  quad([-2, 0, -3], [-2, 3, -3], [-2, 3, -2], [-2, 0, -2]);
  return t;
}
const tris = room();
const col = new Collider();
col.addMesh('room', tris, tris.map((_, i) => i).filter((i) => i < tris.length / 3), IDENTITY);
P.put('room', [tris], null);

const body = () => {
  const onTop = R() < 0.25;
  const b = {
    ai: {
      feet: onTop ? [5 + R() * 5, 2, -4 + R() * 8] : [(R() - 0.5) * 16, 0, (R() - 0.5) * 16],
      height: pick([undefined, 1.8, 0.9, 2.6]), controllerHeight: pick([undefined, undefined, 1.6]),
      centreOffset: pick([undefined, 0.9, 0.45]), flies: R() < 0.1, destination: R() < 0.5 ? [(R() - 0.5) * 20, 0, (R() - 0.5) * 20] : undefined,
    },
    dead: R() < 0.05, puppet: R() < 0.05,
  };
  return b;
};
const spec = (b) => ({ feet: [...b.ai.feet], height: b.ai.height ?? null, controllerHeight: b.ai.controllerHeight ?? null,
  centreOffset: b.ai.centreOffset ?? null, airborne: b.ai.flies, dead: b.dead, puppet: b.puppet, destination: b.ai.destination ?? null });

for (let n = 0; n < 60; n++) {
  // a clump: everyone within a couple of metres of one spot, some on one spot exactly
  const k = 2 + Math.floor(R() * 7);
  const foes = Array.from({ length: k }, body);
  const c = foes[0].ai.feet;
  for (const f of foes.slice(1)) if (R() < 0.7) f.ai.feet = R() < 0.2 ? [...c] : [c[0] + (R() - 0.5) * 1.2, c[1], c[2] + (R() - 0.5) * 1.2];
  const start = foes.map(spec);
  const frames = [];
  for (let s = 0; s < 8; s++) {
    const dt = pick([0, 1 / 60, 1 / 30, 0.1]);
    const moved = S.spaceFoes(foes, col, dt);
    frames.push({ dt, moved, feet: foes.map((f) => [...f.ai.feet]) });
  }
  P.put('space', [start], frames);
}
for (let n = 0; n < 40; n++) {
  const pools = Array.from({ length: 2 + Math.floor(R() * 2) }, () => Array.from({ length: 1 + Math.floor(R() * 3) }, body));
  const c = pools[0][0].ai.feet;
  for (const p of pools) for (const f of p) if (R() < 0.7) f.ai.feet = [c[0] + (R() - 0.5), c[1], c[2] + (R() - 0.5)];
  const start = pools.map((p) => p.map(spec));
  const frames = [];
  for (let s = 0; s < 6; s++) {
    const dt = pick([1 / 60, 0.1, 0]);
    const moved = S.spaceAcross(pools, col, dt);
    frames.push({ dt, moved, feet: pools.map((p) => p.map((f) => [...f.ai.feet])) });
  }
  P.put('across', [start], frames);
}
for (let n = 0; n < 60; n++) {
  const doors = Array.from({ length: 1 + Math.floor(R() * 3) }, () => ({
    pos: [(R() - 0.5) * 12, pick([0, 0, 2, 3.5]), (R() - 0.5) * 12],
    normal: pick([[1, 0, 0], [0, 0, 1], [0.6, 0, 0.8], [0, 1, 0], [-1, 0, 0]]),
  }));
  const foes = Array.from({ length: 1 + Math.floor(R() * 4) }, body);
  for (const f of foes) if (R() < 0.8) { const d = pick(doors); f.ai.feet = [d.pos[0] + (R() - 0.5) * 2.4, 0, d.pos[2] + (R() - 0.5) * 2.4]; }
  const start = foes.map(spec);
  const frames = [];
  for (let s = 0; s < 6; s++) {
    const dt = pick([1 / 60, 0.1, 0.5]);
    const moved = S.clearDoorways(foes, doors, col, dt);
    frames.push({ dt, moved, feet: foes.map((f) => [...f.ai.feet]) });
  }
  P.put('doors', [start, doors], frames);
}
for (let n = 0; n < 100; n++) {
  const yaw = R() * 6.28, s = pick([1, 0.5, 2]);
  const m = [Math.cos(yaw) * s, 0, -Math.sin(yaw) * s, 0, 0, s, 0, 0, Math.sin(yaw) * s, 0, Math.cos(yaw) * s, 0, (R() - 0.5) * 100, R() * 5, (R() - 0.5) * 100, 1];
  const doors = [{ matrix: m, centre: { x: R(), y: R() * 2, z: R() }, normal: { x: pick([0, 1]), y: 0, z: pick([0, 1, -1]) } }, { matrix: null }];
  const near = R() < 0.2 ? null : [(R() - 0.5) * 100, 0, (R() - 0.5) * 100];
  const range = pick([40, 20, 80]);
  P.put('spots', [m, [doors[0].centre.x, doors[0].centre.y, doors[0].centre.z], [doors[0].normal.x, doors[0].normal.y, doors[0].normal.z], near, range], S.doorSpotsNear(doors, near, range));
}
for (let n = 0; n < 300; n++) {
  const feet = [(R() - 0.5) * 16, pick([0, 0, 2, 0.5, -0.1]), (R() - 0.5) * 16], h = pick([1.8, 0.9, 2.6, 0.2]);
  P.put('fits', [feet, h], S.bodyFits(col, feet, h));
}
console.log(`actors/spacing: ${P.done()} cases`);
