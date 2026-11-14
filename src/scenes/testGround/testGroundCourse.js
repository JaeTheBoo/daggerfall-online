// @ts-check
// THE TEST GROUND'S FLOOR: a small place's open ground in the location host (scenes/exterior.js), with a course of
// blocks laid on it to jump, vault, mantle and climb. The place is a real one, so the ground, the light and the sky are
// the game's own; the blocks are plain boxes in one of Daggerfall's wood textures, drawn and solid. `?testground` on
// the game's page asks for it (main.js routes it to the location host). Pure geometry and parsing, so node checks it.

/** The place the test ground stands in when the link names none: a shrine's one block, mostly open ground. */
export const TEST_GROUND_PLACE = Object.freeze({ region: 'Daggerfall', loc: 'Jhim Sei Shrine' });
/** The picture the blocks wear: a wood texture of Daggerfall's own. */
export const COURSE_TEXTURE = Object.freeze({ archive: 67, record: 1 });
/** The collider bucket the blocks stand in. */
export const COURSE_BUCKET = 'testground';

/**
 * What a test-ground link asks: whether it is one, its place (the location host's `region` and `loc`), the view it opens
 * in (`view=third`), and the forge's art switch as the link sets it (`art=on`, `art=off`; null leaves the player's).
 * Null for a link that is not one.
 * @param {URLSearchParams} params
 */
export function readTestGround(params) {
  if (!params?.has('testground')) return null;
  const view = params.get('view') === 'third' ? 'third' : 'first';
  return {
    region: params.get('region') || TEST_GROUND_PLACE.region,
    loc: params.get('loc') || TEST_GROUND_PLACE.loc,
    view,
    art: params.get('art') === 'off' ? false : params.get('art') === 'on' ? true : null,
  };
}
/** Fill a test-ground link's place in, so the router boots the location host on it. @param {URLSearchParams} params */
export function testGroundPlace(params) {
  const asked = readTestGround(params);
  if (!asked) return false;
  params.set('region', asked.region);
  params.set('loc', asked.loc);
  params.set('exterior', '');
  return true;
}

/**
 * The course, each block a box on the ground in front of the stand: `x` to the right, `z` ahead (metres, its centre),
 * `w` wide, `d` deep, `h` high. Steps, a low wall to vault, a crate to mantle, a ledge to climb onto, a tall wall to
 * climb, and stairs up to a platform to jump from.
 */
export const COURSE = Object.freeze([
  { name: 'step 1', x: -9, z: 4.4, w: 1.2, d: 0.8, h: 0.3 },
  { name: 'step 2', x: -9, z: 5.2, w: 1.2, d: 0.8, h: 0.6 },
  { name: 'step 3', x: -9, z: 6.0, w: 1.2, d: 0.8, h: 0.9 },
  { name: 'low wall', x: -5.5, z: 5, w: 2.5, d: 0.3, h: 1.0 },
  { name: 'crate', x: -2, z: 5, w: 1.2, d: 1.2, h: 1.4 },
  { name: 'ledge', x: 2, z: 5.5, w: 3, d: 2, h: 2.3 },
  { name: 'tall wall', x: 6.5, z: 5, w: 4, d: 0.5, h: 4 },
  ...Array.from({ length: 8 }, (_, i) => ({ name: `stair ${i + 1}`, x: 11, z: 3 + i * 0.35, w: 1.5, d: 0.35, h: 0.25 * (i + 1) })),
  { name: 'platform', x: 11, z: 6.8, w: 2, d: 2, h: 2 },
]);
/** The ground the course and its figures take, round the stand: `x0..x1` across, `z0..z1` ahead (metres). */
export const COURSE_FOOTPRINT = Object.freeze({ x0: -11, x1: 13, z0: -4, z1: 9 });

/** Each face of a box: its normal, and the two axes its picture runs along (u across, v up). */
const FACES = Object.freeze([
  { normal: [0, 0, -1], u: [1, 0, 0], v: [0, 1, 0] },
  { normal: [0, 0, 1], u: [-1, 0, 0], v: [0, 1, 0] },
  { normal: [-1, 0, 0], u: [0, 0, -1], v: [0, 1, 0] },
  { normal: [1, 0, 0], u: [0, 0, 1], v: [0, 1, 0] },
  { normal: [0, 1, 0], u: [1, 0, 0], v: [0, 0, 1] },
]);

/**
 * The course as one model in the world (the renderer's createMesh shape and the collider's): each block a box stood on
 * `ground` at `stand`, turned to face `yaw` (radians, the motor's: ahead is sin, cos). Each face is laid both ways, so
 * it shows from either side whatever the pass culls. The picture repeats once a metre across and once every two up.
 * @param {number[]} stand feet [x, y, z] @param {number} yaw @param {{ archive: number, record: number }} [texture]
 */
export function courseModel(stand, yaw, texture = COURSE_TEXTURE, course = COURSE) {
  const positions = [], normals = [], uvs = [], indices = [];
  const right = [Math.cos(yaw), 0, -Math.sin(yaw)], ahead = [Math.sin(yaw), 0, Math.cos(yaw)];
  const toWorld = (/** @type {number} */ x, /** @type {number} */ y, /** @type {number} */ z) =>
    [stand[0] + right[0] * x + ahead[0] * z, stand[1] + y, stand[2] + right[2] * x + ahead[2] * z];
  const turn = (/** @type {number[]} */ vec) => [right[0] * vec[0] + ahead[0] * vec[2], vec[1], right[2] * vec[0] + ahead[2] * vec[2]];
  for (const box of course) {
    const half = [box.w / 2, box.h / 2, box.d / 2], centre = [box.x, box.h / 2, box.z];
    for (const face of FACES) {
      const n = face.normal;
      const corner = (/** @type {number} */ across, /** @type {number} */ rising) =>
        [0, 1, 2].map((k) => centre[k] + n[k] * half[k] + face.u[k] * across * half[k] + face.v[k] * rising * half[k]);
      const quad = [corner(-1, -1), corner(1, -1), corner(1, 1), corner(-1, 1)];
      const span = [0, 1, 2].reduce((sum, k) => sum + Math.abs(face.u[k]) * box[/** @type {'w'} */ (['w', 'h', 'd'][k])], 0);
      const rise = [0, 1, 2].reduce((sum, k) => sum + Math.abs(face.v[k]) * box[/** @type {'w'} */ (['w', 'h', 'd'][k])], 0);
      const faceUv = [[0, 0], [span, 0], [span, rise / 2], [0, rise / 2]];
      for (const side of [1, -1]) {
        const base = positions.length / 3;
        quad.forEach((point, i) => {
          positions.push(...toWorld(point[0], point[1], point[2]));
          normals.push(...turn(n.map((part) => part * side)));
          uvs.push(...faceUv[i]);
        });
        indices.push(...(side > 0 ? [base, base + 1, base + 2, base, base + 2, base + 3] : [base, base + 2, base + 1, base, base + 3, base + 2]));
      }
    }
  }
  return {
    positions: new Float32Array(positions), normals: new Float32Array(normals), uvs: new Float32Array(uvs),
    indices: new Uint32Array(indices),
    subMeshes: [{ textureArchive: texture.archive, textureRecord: texture.record, startIndex: 0, primitiveCount: indices.length / 3 }],
  };
}

/**
 * Where the test ground stands me: the open spot nearest the place's middle whose whole footprint (COURSE_FOOTPRINT,
 * facing +z) no model stands on - each metre of it cast down at and found clear to the ground. `cast(origin, dir, max)`
 * is the collider's raycast; `box` the place's ground ({ min, max }); `ground` its height. Null for none.
 * @param {(origin: number[], dir: number[], max: number) => number} cast
 * @param {{ min: number[], max: number[] } | null} box @param {number} ground
 */
export function clearStand(cast, box, ground, footprint = COURSE_FOOTPRINT) {
  if (!box) return null;
  const middle = [(box.min[0] + box.max[0]) / 2, (box.min[2] + box.max[2]) / 2];
  const from = 30;
  const clear = (/** @type {number} */ spotX, /** @type {number} */ spotZ) => {
    for (let x = footprint.x0; x <= footprint.x1; x += 1) {
      for (let z = footprint.z0; z <= footprint.z1; z += 1) {
        const hit = cast([spotX + x, ground + from, spotZ + z], [0, -1, 0], from + 1);
        if (Number.isFinite(hit) && hit < from - 0.15) return false;
      }
    }
    return true;
  };
  const reach = Math.max(box.max[0] - box.min[0], box.max[2] - box.min[2]) / 2;
  for (let ring = 0; ring * 4 <= reach; ring++) {
    for (let step = 0; step < Math.max(1, ring * 8); step++) {
      const angle = (step / Math.max(1, ring * 8)) * Math.PI * 2;
      const spotX = middle[0] + Math.cos(angle) * ring * 4, spotZ = middle[1] + Math.sin(angle) * ring * 4;
      const inside = spotX + footprint.x0 >= box.min[0] && spotX + footprint.x1 <= box.max[0] && spotZ + footprint.z0 >= box.min[2] && spotZ + footprint.z1 <= box.max[2];
      if (inside && clear(spotX, spotZ)) return [spotX, ground, spotZ];
    }
  }
  return null;
}
