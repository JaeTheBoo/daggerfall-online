// combat/weapon/weaponRig.js against the Rust: the swing's ray on the action objects, the muzzle ray, the climb's
// lowering, and the sheathe flip over PlayerWeapon.toggleSheath.
import * as R from '../../../src/combat/weapon/weaponRig.js';
import { PlayerWeapon } from '../../../src/combat/playerWeapon.js';
import { weaponTypeForItem } from '../../../src/combat/fpsWeapon.js';
import { rayAabb } from '../../../src/player/activate.js';
import { rulesdCases, mulberry32 } from './cases.mjs';

const { add, write } = rulesdCases();
const rng = mulberry32(11);
const r = (a, b) => a + rng() * (b - a);
const KINDS = ['door', 'action', 'relay', 'effect', 'door'];
// the fake world, the same on both sides: boxes near the eye, walls as planes x = wall, the first box hit by key
for (let n = 0; n < 160; n++) {
  const objs = Array.from({ length: 1 + Math.floor(rng() * 5) }, (_, i) => {
    const c = [r(-1, 3), r(-1, 1), r(-1, 1)], s = r(0.1, 0.8);
    return { key: `o${i}`, kind: KINDS[Math.floor(rng() * 5)], special: rng() < 0.5, modelIdNum: rng() < 0.5 ? 7 : null,
      aabb: rng() < 0.9 ? { min: c.map((v) => v - s), max: c.map((v) => v + s) } : null };
  });
  const wall = rng() < 0.4 ? r(0.2, 3) : null, meshHit = rng() < 0.8;
  const eye = [0, 0, 0], dir = [1, r(-0.3, 0.3), r(-0.3, 0.3)];
  const log = [];
  const actions = { objects: new Map(objs.map((o) => [o.key, o])), receive: (o, t) => log.push(['receive', o.key, t]), attemptBash: (o, roll) => log.push(['bash', o.key, roll]) };
  const firstKey = () => {
    let k = null, bd = Infinity;
    for (const o of objs) { if (!o.aabb) continue; const d = rayAabb(eye, dir, o.aabb); if (d !== null && d < bd) { bd = d; k = o.key; } }
    return wall !== null && wall < bd ? null : k;
  };
  const collider = {
    raycast: (e, d, max) => (wall !== null && wall <= max ? wall : Infinity),
    ...(meshHit ? { raycastHit: () => ({ key: firstKey() }) } : {}),
  };
  const out = R.envAttack(actions, collider, eye, dir, () => 0.25);
  add('envAttack', [objs, wall, meshHit, dir], [out, log]);
}
const drawn = (o) => ({ rect: { x: 300, y: 400, w: 200, h: 150 }, canvasW: 1280, canvasH: 720, muzzle: { x: 0.3, y: 0.2 }, flip: false, ...o });
for (const d of [null, {}, drawn({}), drawn({ flip: true }), drawn({ canvasW: 0 }), drawn({ viewport: { x: 0, y: 0.2, w: 1, h: 0.8 } }), drawn({ viewport: { x: 0, y: 0, w: 0, h: 1 } }), drawn({ aspect: 2.1 }), drawn({ aspect: -1 })])
  for (const fov of [1.2, 0, NaN]) add('muzzleRay', [d, fov], R.muzzleRay(d, fov));
for (const l of [0, 0.3, 0.996, 1, -0.2, NaN]) for (const c of [true, false]) for (const dt of [0.016, 0, -1, 0.5]) add('climbLowerStep', [l, c, dt], R.climbLowerStep(l, c, dt));
for (const l of [0, 0.25, 0.5, 1, 2, -1, NaN]) for (const h of [720, 151, 0]) add('climbDrop', [l, h], R.climbDrop(l, h));
for (const [rect, dip, h] of [[{ x: 1, y: 2, w: 3, h: 4 }, 0.1, 720], [{ x: 0, y: -5, w: 1, h: 1 }, -0.05, 1080]]) add('techniqueDipRect', [rect, dip, h], R.techniqueDipRect(rect, dip, h).y);
const WEAPONS = [null, { templateIndex: 113 }, { templateIndex: 120 }, { templateIndex: 121 }, { templateIndex: 131 }, { werecreatureClaws: true }, { templateIndex: 9999 }];
for (const w of WEAPONS) for (const sh of [true, false]) {
  const pw = new PlayerWeapon();
  pw.weapon = w;
  pw.sheathed = sh;
  const drew = pw.toggleSheath();
  add('toggleSheath', [weaponTypeForItem(pw.weapon), sh], [pw.sheathed, drew]);
}
console.log(`rulesd combat_weapon_rig: ${write('combat_weapon_rig.json')} cases`);
