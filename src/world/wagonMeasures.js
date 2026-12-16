// @ts-check
// The wagons' and their teams' measurements, apart from the models (world/wagonModels.js re-exports them), so code
// that only places a wagon - a carriage stand at a city gate - reads them without the renderer, the art or the rig.

/** Each wagon's measurements in its own frame (metres over the ground, before the models' lift; +x its right, +y up, +z
 *  the way it is pulled, the origin on the ground under its rear wheels' centres), read off the models and pinned by
 *  their tests. `floorY` the bed's (or the caravan's) floor, `sideX` the body's half width outside, `innerX` inside,
 *  `bedZ` the bed's run (back to front), `frontZ` the wagon's foremost point, `rearZ` its rearmost; `bench` the front
 *  bench a driver sits on - `y` its top, `z` the run of the hips on it. */
export const MEASURED = Object.freeze({
  cart: Object.freeze({
    axleY: 0.5445,
    floorY: 0.69,
    innerX: 1.0543,
    sideX: 1.1589,
    bedZ: Object.freeze([-0.37, 2.2]),
    frontZ: 3.14,
    bottomFront: Object.freeze([0.1452, 2.1778]),
    bottomBack: Object.freeze([0.6201, -0.4852]),
  }),
  openWagon: Object.freeze({
    axleY: 0.7811,
    floorY: 1.0142,
    innerX: 1.2,
    sideX: 1.36,
    bedZ: Object.freeze([-0.6, 5.0]),
    frontZ: 5.65,
    frontAxle: Object.freeze([0, 0.824, 3.8659]),
    bench: Object.freeze({ y: 1.54, z: 5.28 }),
  }),
  caravan: Object.freeze({
    axleY: 0.7811,
    floorY: 0.9425,
    innerX: 1.2,
    sideX: 1.36,
    bedZ: Object.freeze([-0.7077, 5.1164]),
    frontZ: 6.25,
    frontAxle: Object.freeze([0, 0.824, 3.8659]),
    rearZ: -0.7077,
    endTopY: 3.5166,
    bench: Object.freeze({ y: 2.476, z: 5.49 }),
  }),
});

/** A team's horses, measured on the horse the cart pool draws, in a horse's own frame (metres: +x its right, +y up, +z
 *  the way it faces, the origin on the ground under its middle). A pair stands `side` either side of the pole; each
 *  horse's traces run from its `collar` back to its singletree (`tree`: `back` behind its middle, `y` over the ground,
 *  `half` its half width); the reins from the driver's hands to its `bit`. The Small Cart's one horse pulls from its
 *  shafts' roots (`cartTrace`, in the wagon's frame); the neck yoke rides `poleTip` past the hitch at `yokeY`. */
export const TEAM = Object.freeze({
  side: 0.65,
  collar: Object.freeze([0.24, 1.35, 0.75]),
  bit: Object.freeze([0, 1.7, 1.3]),
  tree: Object.freeze({ back: 1.55, y: 0.92, half: 0.3 }),
  cartTrace: Object.freeze([0.57, 0.62, 2.2]),
  poleTip: 0.5,
  yokeY: 1.15,
});
