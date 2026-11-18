// @ts-check
// The ride's forged frames: the Courser, the Morrowind lane's horse, as its rider sees it from the saddle
// (tools/sprite-forge/fpride.py), in place of Daggerfall's riding picture (MRED00I0.CFA). A gait's frames are its
// stride, stepped by the riding animator's clock, and drawn by the classic picture's law (riding.js ridingRect). The
// cart's picture (MRED01I0.CFA) is forged the same way, and a bench wagon's pair from its bench (fpbench.py, drawn by
// benchView.js). A coat is dyed on the 3D horse's own texels (world/horseModel.js horseTexelMap): each frame's coat map
// names the texel every coat pixel shows, so a marking sits on the hide where the 3D horse wears it.

import { snapForgeFrame } from '../../combat/forgeFrames.js';
import { frameToColor32 } from '../../combat/fpsWeapon.js';
import { decodePng } from '../textureReplacement.js';
import { APP_ROOT } from '../appRoot.js';
import { recolorHorse, lookSuffix, horseLookOfCode, horseLookCode, HORSE_MOUNTS } from './horseCoats.js';
import { horseCoatTexels, lookTexels, dyeHidePixel, dyeHairPixel, MOUNT_MATERIALS, DYE_KNEE } from './horseTexelDye.js';
import { RUN_SETS } from '../../combat/runForge.js';
import { forgeArtOn } from '../studioArt/studioArt.js';
import { uploadTextureKey } from '../../render/renderer.js';

/** Where the frames are served from. */
export const RIDE_FORGE_DIR = 'art/ride/';
/** How every forged picture of the ride, a bench, the touch and the hands is uploaded: clamped at its edges. */
export const RIDE_UPLOAD = Object.freeze({ clamp: true });
/**
 * Let go of the pictures `art` uploaded (its `records`), each under the key it was uploaded with: a forged picture's
 * (RIDE_UPLOAD) or the classic frames' plain one (riding.js). The cache keys a clamped upload apart, so the record's
 * plain key would name nothing.
 */
export function evictRideArt(renderer, art) {
  const opts = art?.forged ? RIDE_UPLOAD : undefined;
  for (const record of art?.records ?? []) renderer?.evictTexture?.(uploadTextureKey('img', record, opts));
}
/** Each gait's frames (fpride.py `GAITS`): the stand's one, and the walk's and the gallop's four, the riding animator's
 *  clock's. */
export const RIDE_GAITS = Object.freeze({ stand: 1, walk: 4, gallop: 4 });
/** The ways a gait's frame is also drawn turned: the horse's head into a turn to the rider's left or right. */
export const RIDE_TURNS = Object.freeze(['L', 'R']);
/** The standing fidgets and their frames (fpride.py `FIDGETS`): an ear flicked, named by its side of the screen. */
export const RIDE_FIDGETS = Object.freeze({ earL: 3, earR: 3 });
/** The one canvas every frame of the ride and the cart is cut on: as wide as the horse reaches on the screen in any frame
 *  of either, from the highest row it reaches to the screen's foot (fpride.py `CANVAS`). */
export const RIDE_CANVAS = Object.freeze({ width: 152, height: 111 });

/** A shot's key: frame `k` of `strip` (a gait or a fidget), turned `turn` ('' none), as fpride.py names it. */
export const rideShotKey = (strip, k, turn = '') => `${strip}-${k}${turn ? `_t${turn}` : ''}`;
/** Every shot the ride is drawn in, in fpride.py's order: each gait's frames as they are and turned either way, then
 *  each fidget's. */
export const rideShotKeys = () => [
  ...Object.entries(RIDE_GAITS).flatMap(([gait, n]) =>
    Array.from({ length: n }, (_, k) => ['', ...RIDE_TURNS].map((turn) => rideShotKey(gait, k, turn))).flat(),
  ),
  ...Object.entries(RIDE_FIDGETS).flatMap(([name, n]) => Array.from({ length: n }, (_, k) => rideShotKey(name, k))),
];

/** A shot's frame, as served. */
export const rideFrameFile = (key) => `${RIDE_FORGE_DIR}RIDE_${key}.png`;
/** A shot's coat map, as served: each coat pixel's texel of the 3D horse's coat, its column in red and its row in green,
 *  drawn where the coat shows (not the mane). */
export const rideCoatFile = (key) => `${RIDE_FORGE_DIR}RIDE_${key}_uv.png`;
/** The shop's mount looks the ride has pieces of (tools/sprite-forge/barding.py LOOKS). */
export const RIDE_LOOKS = Object.freeze(['warhorse', 'spectral', 'dawnfire', 'automaton']);
/** A shot's pieces of mount look `look`, as served: the look's own pieces alone where they stand before the horse,
 *  laid over the shot dyed in the look (fpride.py --looks). */
export const rideLookFile = (key, look) => `${RIDE_FORGE_DIR}RIDE_${key}_${look}.png`;
export const rideLookFiles = () => RIDE_LOOKS.flatMap((look) => rideShotKeys().map((key) => rideLookFile(key, look)));
/** A shot of the cart, as served: the same eye and shots, the horse in the Small Cart's driving harness. */
export const cartFrameFile = (key) => `${RIDE_FORGE_DIR}CART_${key}.png`;
export const rideFrameFiles = () => rideShotKeys().map(rideFrameFile);
export const rideCoatFiles = () => rideShotKeys().map(rideCoatFile);
export const cartFrameFiles = () => rideShotKeys().map(cartFrameFile);

/** The hands, each the screen's right ('R') or left ('L'): the left drawn as a right hand and turned back about the
 *  screen's middle (rideHands.js). Each fist pose (fpreins.py `POSES`): still, the walk's and the gallop's four beats
 *  of the rider's own give, and the steering hand's draw ('steerIn') and give ('steerOut'). */
export const RIDE_SIDES = Object.freeze(['R', 'L']);
export const FIST_POSES = Object.freeze([
  'stand-0',
  ...['walk', 'gallop'].flatMap((gait) => [0, 1, 2, 3].map((beat) => `${gait}-${beat}`)),
  'steerIn',
  'steerOut',
]);
/** The beat each hand plays its give a stride (fpreins.py `PHASE`): the left a beat behind the right. */
export const FIST_PHASE = Object.freeze({ R: 0, L: 1 });
/** The fist pose `side`'s hand holds in shot `strip`-`k` turned `turn` (fpreins.py `pose_of`): steering in a turn,
 *  the stride's beat on the move (a beat a frame), else still. */
export function fistPoseOf(strip, k, turn, side) {
  if (turn) return turn === side ? 'steerIn' : 'steerOut';
  if (strip === 'walk' || strip === 'gallop') return `${strip}-${(k + FIST_PHASE[side]) % 4}`;
  return 'stand-0';
}
/** A shot's rein of `side`'s hand, as served: the rein alone, from the fist to the bit, the horse held out. */
export const reinFile = (key, side) => `${RIDE_FORGE_DIR}REIN_${key}_${side}.png`;
/** A fist pose of `side`'s hand, as served: `set` an armour set's gauntlets (`_Iron`), none the leather glove's. */
export const fistFile = (pose, side, set = null) => `${RIDE_FORGE_DIR}FIST_${pose}_${side}${set ? `_${set}` : ''}.png`;
export const reinFiles = () => rideShotKeys().flatMap((key) => RIDE_SIDES.map((side) => reinFile(key, side)));
/** A set's fists (the leather glove's for none), every pose of each hand. */
export const fistFilesOf = (set = null) =>
  RIDE_SIDES.flatMap((side) => FIST_POSES.map((pose) => fistFile(pose, side, set)));
/** Every hand's frame: the reins, then the leather glove's fists and each set's the running hands wear. */
export const rideHandsFiles = () => [...reinFiles(), ...[null, ...RUN_SETS].flatMap((set) => fistFilesOf(set))];
/** The hands' one canvas: centred on the screen's middle, from the highest row a fist or a rein reaches to the screen's
 *  foot (fpreins.py), so a right hand's frame turned back over the same box is the left's. */
export const RIDE_HANDS_CANVAS = Object.freeze({ width: 390, height: 65 });
/** The rider's fists on the Dwarven Dragon's saddle posts (fpreins.py --dragon): at rest, and pushed in on the volley. */
export const DRAGON_FIST_POSES = Object.freeze(['rest', 'fire']);
/** A dragon fist pose of `side`'s hand, as served: `set` an armour set's gauntlets (`_Iron`), none the leather glove's. */
export const dragonFistFile = (pose, side, set = null) =>
  `${RIDE_FORGE_DIR}DRAGONFIST_${pose}_${side}${set ? `_${set}` : ''}.png`;
/** Every dragon fist: the leather glove's, then each set's the running hands wear, each pose of each hand. */
export const dragonFistFiles = () =>
  [null, ...RUN_SETS].flatMap((set) =>
    RIDE_SIDES.flatMap((side) => DRAGON_FIST_POSES.map((pose) => dragonFistFile(pose, side, set))),
  );
/** The dragon fists' one canvas (fpreins.py `dragon_out`) in the ride eye's texels, 400 across the screen and 200 down:
 *  its size, and its left texel and top row. Centred on the screen's middle, so a right fist turned back is the left. */
export const DRAGON_FISTS_CANVAS = Object.freeze({ width: 222, height: 33, x: 89, y: 167 });
/** The bench wagons' kinds the bench is forged for (fpbench.py `KINDS`; systems/wagon/wagonKinds.js). */
export const BENCH_KINDS = Object.freeze(['openWagon', 'caravan']);
/** The one canvas every frame of both bench pairs is cut on (fpbench.py `CANVAS`): the screen's width, from the highest
 *  row either pair reaches to the screen's foot. */
export const BENCH_CANVAS = Object.freeze({ width: 400, height: 144 });
/** The bench's lines' canvas (fpreins.py `BENCH_CANVAS`): the screen's width, from the highest row a line reaches. */
export const BENCH_LINES_CANVAS = Object.freeze({ width: 400, height: 96 });
/** On the bench the right fist is drawn this far in toward the middle and down from its ride's place, in texels of the
 *  400-texel screen, the left the mirror (fpreins.py `BENCH_HANDS`): the hands sit between the horses. */
export const BENCH_HANDS = Object.freeze({ x: -70, y: 8 });
/** A bench shot's frame and its coat map (both horses on the 3D horse's texels), as served. */
export const benchFrameFile = (kind, key) => `${RIDE_FORGE_DIR}BENCH_${kind}_${key}.png`;
export const benchCoatFile = (kind, key) => `${RIDE_FORGE_DIR}BENCH_${kind}_${key}_uv.png`;
/** A bench shot's lines of `side`'s hand, as served: its line forked to both horses, the pair held out. */
export const benchLineFile = (kind, key, side) => `${RIDE_FORGE_DIR}BENCHREIN_${kind}_${key}_${side}.png`;
export const benchFrameFiles = (kind) => rideShotKeys().map((key) => benchFrameFile(kind, key));
export const benchCoatFiles = (kind) => rideShotKeys().map((key) => benchCoatFile(kind, key));
export const benchLineFiles = (kind) =>
  rideShotKeys().flatMap((key) => RIDE_SIDES.map((side) => benchLineFile(kind, key, side)));
/** Every bench file of both kinds. */
export const benchFiles = () =>
  BENCH_KINDS.flatMap((kind) => [...benchFrameFiles(kind), ...benchCoatFiles(kind), ...benchLineFiles(kind)]);
/** My horse up close as I pet it or feed it (fptouch.py `PET_SHOTS`, `FEED_SHOTS`): a pet's twelve, and a feed's
 *  fourteen for an apple and oats alike. */
export const TOUCH_SHOTS = Object.freeze([
  ...Array.from({ length: 12 }, (_, k) => `pet-${k}`),
  ...Array.from({ length: 14 }, (_, k) => `feed-${k}`),
]);
/** The order each kind's shots play in (fptouch.py `SEQUENCES`): a pet strokes down the nose and back twice, a feed
 *  chews twice. */
export const TOUCH_SEQUENCES = Object.freeze({
  pet: Object.freeze([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 4, 5, 6, 7, 8, 9, 10, 11].map((k) => `pet-${k}`)),
  feed: Object.freeze([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 8, 9, 10, 11, 12, 13].map((k) => `feed-${k}`)),
});
/** The shots my hand is seen in (fptouch.py `hand_targets`), and those with the food still on my palm. */
export const TOUCH_HAND_SHOTS = Object.freeze([
  ...Array.from({ length: 10 }, (_, k) => `pet-${k + 1}`),
  ...Array.from({ length: 7 }, (_, k) => `feed-${k + 1}`),
]);
export const TOUCH_FOOD_SHOTS = Object.freeze(Array.from({ length: 5 }, (_, k) => `feed-${k + 1}`));
/** The touch's canvases (fptouch.py `CANVAS`: the screen whole; fpreins.py `TOUCH_HANDS_CANVAS`: its width, from the
 *  highest row a hand reaches to its foot). */
export const TOUCH_CANVAS = Object.freeze({ width: 400, height: 200 });
export const TOUCH_HANDS_CANVAS = Object.freeze({ width: 400, height: 150 });
/** The food on the palm held out. */
export const TOUCH_FOODS = Object.freeze(['apple', 'oats']);
export const touchFrameFile = (key) => `${RIDE_FORGE_DIR}TOUCH_${key}.png`;
export const touchCoatFile = (key) => `${RIDE_FORGE_DIR}TOUCH_${key}_uv.png`;
export const touchHandFile = (shot, set = null) => `${RIDE_FORGE_DIR}TOUCHHAND_${shot}${set ? `_${set}` : ''}.png`;
export const touchFoodFile = (kind, shot) => `${RIDE_FORGE_DIR}TOUCHFOOD_${kind}_${shot}.png`;
/** Every touch file: the horse's frames and coat maps, the hand in the glove and each set, the food. */
export const touchFiles = () => [
  ...TOUCH_SHOTS.map(touchFrameFile),
  ...TOUCH_SHOTS.map(touchCoatFile),
  ...[null, ...RUN_SETS].flatMap((set) => TOUCH_HAND_SHOTS.map((shot) => touchHandFile(shot, set))),
  ...TOUCH_FOODS.flatMap((kind) => TOUCH_FOOD_SHOTS.map((shot) => touchFoodFile(kind, shot))),
];
/** Every file the forged ride is served as. */
export const rideForgeFiles = () => [
  ...rideFrameFiles(),
  ...rideCoatFiles(),
  ...rideLookFiles(),
  ...rideHandsFiles(),
  ...cartFrameFiles(),
  ...benchFiles(),
  ...touchFiles(),
  ...dragonFistFiles(),
];

/** How far each gait's frames are eased toward one height: a frame sunk this share of the rows its ears stand above the
 *  gait's lowest-eared frame. The forged gallop lifts the ears 45 rows between frames at eight a second, where
 *  Daggerfall's riding picture (MRED00I0.CFA) keeps them within a row; sinking never leaves a gap under the neck. */
export const RIDE_EASE = Object.freeze({ stand: 0, walk: 0, gallop: 0.5 });

/** The highest row a frame draws on. @param {{ width: number, height: number, data: Uint8Array }} pic */
export function topRowOf(pic) {
  for (let y = 0; y < pic.height; y++)
    for (let x = 0; x < pic.width; x++) if (pic.data[(y * pic.width + x) * 4 + 3]) return y;
  return pic.height;
}

/** Each gait's frames' top rows, in RIDE_GAITS' order, off a ride's shots (`keys`, `pics` beside them); 0 for a shot
 *  the ride does not hold (the touch's). Pure. */
function gaitTops(/** @type {string[]} */ keys, /** @type {{ pic: any }[]} */ pics) {
  const at = new Map(keys.map((key, i) => [key, i]));
  return Object.entries(RIDE_GAITS).flatMap(([gait, n]) =>
    Array.from({ length: n }, (_, k) => {
      const i = at.get(rideShotKey(gait, k));
      return i == null ? 0 : topRowOf(pics[i].pic);
    }),
  );
}

/** Each gait's frames' sinks, canvas rows, from their top rows (`tops`, in the frames' order). */
export function rideSinks(/** @type {number[]} */ tops, ease = RIDE_EASE) {
  /** @type {Record<string, number[]>} */
  const sinks = {};
  let at = 0;
  for (const [gait, n] of Object.entries(RIDE_GAITS)) {
    const own = tops.slice(at, at + n),
      low = Math.max(...own),
      share = /** @type {any} */ (ease)[gait] ?? 0;
    sinks[gait] = own.map((top) => Math.round((low - top) * share));
    at += n;
  }
  return sinks;
}

/** Where a dyed channel starts to bend toward white rather than stop at it (horseTexelDye.js). */
export { DYE_KNEE };
/**
 * A forged frame dyed by its coat map: each coat pixel is the texel it shows, dyed, lit as the frame lights that texel
 * in the bay (the pixel's light over the bay texel's). The grade's tint (the bay's hue moved toward Daggerfall's) is
 * carried as far as the dyed texel is coloured like a coat, so a bay pixel stays as drawn, a chestnut warms with it,
 * and white, grey and black keep their own hue. `bay`, `dyed`: RGBA texels, `width` a row; `glow` a look's, unlit.
 * @param {{ width: number, height: number, data: Uint8Array }} pic @param {{ data: Uint8Array }} map
 * @param {Uint8Array} bay @param {Uint8Array} dyed @param {number} width @param {Uint8Array|null} [glow]
 */
export function dyeRideFrame(pic, map, bay, dyed, width, glow = null) {
  const out = new Uint8Array(pic.data),
    look = { bay, dyed, glow, width };
  for (let at = 0; at < out.length; at += 4) {
    if (!pic.data[at + 3] || !map.data[at + 3]) continue;
    dyeHidePixel(out, at, pic.data, at, look, (map.data[at + 1] * width + map.data[at]) * 4);
  }
  return { width: pic.width, height: pic.height, data: out };
}
/** A colour's saturation (0 grey .. 1 pure). */
const satOf = (/** @type {ArrayLike<number>} */ rgba, /** @type {number} */ at) => {
  const hi = Math.max(rgba[at], rgba[at + 1], rgba[at + 2]);
  return hi ? (hi - Math.min(rgba[at], rgba[at + 1], rgba[at + 2])) / hi : 0;
};
/** Under this saturation a pixel off the coat map is the mane's hair (the bridle's leather is coloured); a strand at
 *  least MANE_MIN_PX big is the mane, and a fleck it all but surrounds (MANE_FILL of its eight neighbours) is too,
 *  under MANE_FLECK_SAT, so the leather caught between strands keeps its colour. */
const MANE_SAT = 0.2,
  MANE_FLECK_SAT = 0.45,
  MANE_MIN_PX = 40,
  MANE_FILL = 5;

/** The mane's pixels in a forged frame: 1 where the hair is. @param {{ width: number, height: number, data: Uint8Array }} pic
 *  @param {{ data: Uint8Array }} map */
export function rideManeMask(pic, map) {
  const { width: w, height: tall, data } = pic,
    n = w * tall;
  const hair = new Uint8Array(n);
  for (let i = 0; i < n; i++) if (data[i * 4 + 3] && !map.data[i * 4 + 3] && satOf(data, i * 4) < MANE_SAT) hair[i] = 1;
  const mask = new Uint8Array(n),
    seen = new Uint8Array(n);
  const around = (/** @type {number} */ i, /** @type {(next: number) => void} */ fn) => {
    const x = i % w,
      y = (i / w) | 0;
    for (let dy = -1; dy <= 1; dy++)
      for (let dx = -1; dx <= 1; dx++) {
        const x1 = x + dx,
          y1 = y + dy;
        if ((dx || dy) && x1 >= 0 && y1 >= 0 && x1 < w && y1 < tall) fn(y1 * w + x1);
      }
  };
  for (let i = 0; i < n; i++) {
    if (!hair[i] || seen[i]) continue;
    const run = [i],
      stack = [i];
    seen[i] = 1;
    while (stack.length)
      around(/** @type {number} */ (stack.pop()), (next) => {
        if (hair[next] && !seen[next]) {
          seen[next] = 1;
          run.push(next);
          stack.push(next);
        }
      });
    if (run.length >= MANE_MIN_PX) for (const k of run) mask[k] = 1;
  }
  const flecks = [];
  for (let i = 0; i < n; i++) {
    if (mask[i] || !data[i * 4 + 3] || map.data[i * 4 + 3] || satOf(data, i * 4) >= MANE_FLECK_SAT) continue; // never the bridle's leather
    let near = 0;
    around(i, (next) => {
      near += mask[next];
    });
    if (near >= MANE_FILL) flecks.push(i);
  }
  for (const i of flecks) mask[i] = 1;
  return mask;
}

/** A forged frame's mane in its look's mane (horseTexelDye.js): `hair` a look's texels (lookTexels: its ramp and
 *  glow) or a mount look's number (horseCoats.js HORSE_MOUNTS); the rest of the frame as it was. */
export function dyeRideMane(
  /** @type {{ width: number, height: number, data: Uint8Array }} */ pic,
  /** @type {{ data: Uint8Array }} */ map,
  /** @type {any} */ hair,
) {
  const material = typeof hair === 'number' ? /** @type {any} */ (MOUNT_MATERIALS)[HORSE_MOUNTS[hair]] : hair;
  const mask = rideManeMask(pic, map),
    out = new Uint8Array(pic.data);
  if (!material?.hair) return { width: pic.width, height: pic.height, data: out };
  for (let i = 0; i < mask.length; i++) if (mask[i]) dyeHairPixel(out, i * 4, pic.data, i * 4, material);
  return { width: pic.width, height: pic.height, data: out };
}
/** The coat's texels in look `look`, laid as the 3D horse lays them (horseTexelDye.js lookTexels): `{ bay, dyed,
 *  glow, width, hair, hairGlow }`. `coat` the 3D horse's coat's loader. */
export async function coatInLook(look, coat = horseCoatTexels) {
  return lookTexels(horseLookOfCode(look), await coat());
}
/** A forged frame's bytes, fetched from the build beside the page. */
export async function fetchRideFrame(file) {
  const response = await fetch(
    new URL(file, APP_ROOT ?? globalThis.document?.baseURI ?? 'https://invalid.invalid/').href,
  );
  if (!response.ok) throw new Error(`${file}: ${response.status}`);
  return new Uint8Array(await response.arrayBuffer());
}

/**
 * The forged ride in look `look` (horseCoats.js): every frame dyed on the coat's texels (`dyeRideFrame`), snapped
 * to the palette and uploaded under its own record. All or nothing: null when a frame or coat map will not load or is
 * not the canvas's size, and null with the Daggerfall Online art switch off (`on`). Where the 3D horse's coat will not load, a
 * look is dyed as the classic picture is. `cart` the cart's undyed frames; `bench` (a `BENCH_KINDS` kind) that bench's
 * pair; `touch` the touch's close-up. `fetchArt`, `decode`, `coat` and `on` are a test's doors.
 * @returns {Promise<{ forged: true, fileName: string, width: number, height: number, frames: any[], shots: Record<string, any>, gaits: Record<string, any[]>, sinks: Record<string, number[]>, look: number, records: string[] } | null>}
 */
export async function loadRideForgeArt(
  palette,
  renderer,
  look = 0,
  {
    fetchArt = fetchRideFrame,
    decode = decodePng,
    coat = undefined,
    cart = false,
    bench = '',
    touch = false,
    on = forgeArtOn,
  } = {},
) {
  if (!renderer || !palette || !on()) return null;
  let pics, maps;
  if (cart) look = 0;
  const canvas = touch ? TOUCH_CANVAS : bench ? BENCH_CANVAS : RIDE_CANVAS;
  const keys = touch ? [...TOUCH_SHOTS] : rideShotKeys();
  const load = (files) =>
    Promise.all(
      files.map(async (file) => {
        const pic = await decode(await fetchArt(file));
        if (pic?.width !== canvas.width || pic?.height !== canvas.height)
          throw new Error(`${file}: not the canvas's size`);
        return { file, pic };
      }),
    );
  try {
    [pics, maps] = await Promise.all([
      load(
        touch ? keys.map(touchFrameFile) : bench ? benchFrameFiles(bench) : cart ? cartFrameFiles() : rideFrameFiles(),
      ),
      touch ? load(keys.map(touchCoatFile)) : bench ? load(benchCoatFiles(bench)) : cart ? [] : load(rideCoatFiles()),
    ]);
  } catch (e) {
    console.warn('[riding] the forged ride would not load; the classic picture stands in', e?.message ?? e);
    return null;
  }
  let dye = null;
  if (horseLookCode(horseLookOfCode(look))) {
    try {
      dye = await coatInLook(look, coat);
    } catch (e) {
      console.warn("[riding] the 3D horse's coat would not load; the look is dyed on the picture", e?.message ?? e);
    }
  }
  const records = pics.map(({ file }) => `ride:${file}${lookSuffix(look)}`); // a cart's are its own files'
  // a mount look's own pieces over the ride (never the cart's, the bench's or the touch's): each shot's, or none
  const piecesOf = dye?.mount && !cart && !bench && !touch && RIDE_LOOKS.includes(dye.mount) ? dye.mount : null;
  const pieces = piecesOf
    ? await Promise.all(
        keys.map((key) =>
          fetchArt(rideLookFile(key, piecesOf))
            .then(decode)
            .catch(() => null),
        ),
      )
    : [];
  const frames = pics.map(({ pic }, i) => {
    let own = dye ? dyeRideFrame(pic, maps[i].pic, dye.bay, dye.dyed, dye.width, dye.glow) : pic;
    if (dye) own = dyeRideMane(own, maps[i].pic, dye); // the coat's own mane, or the mount look's
    const over = pieces[i];
    if (over?.width === own.width && over?.height === own.height) {
      for (let offset = 0; offset < over.data.length; offset += 4) {
        if (!over.data[offset + 3]) continue;
        own.data.set(over.data.subarray(offset, offset + 3), offset);
        own.data[offset + 3] = 255;
      }
    }
    let c32 = frameToColor32(snapForgeFrame(own, palette), palette, null);
    if (!dye) c32 = recolorHorse(c32, look, { bottomFirst: false, legs: false, tack: false });
    return renderer.uploadTexture('img', records[i], c32, RIDE_UPLOAD);
  });
  const shots = Object.fromEntries(keys.map((key, i) => [key, frames[i]]));
  const gaits = Object.fromEntries(
    Object.entries(RIDE_GAITS).map(([gait, n]) => [
      gait,
      Array.from({ length: n }, (_, k) => shots[rideShotKey(gait, k)]),
    ]),
  );
  return {
    forged: true,
    fileName: RIDE_FORGE_DIR,
    width: canvas.width,
    height: canvas.height,
    frames,
    shots,
    gaits,
    sinks: rideSinks(gaitTops(keys, pics)),
    look,
    records,
  };
}

/** How many of its canvas rows the picture a mount shows this frame is sunk (RIDE_EASE); the classic picture's none. */
export function ridingSink(art, frame, { standing = false, walking = false } = {}) {
  const strip = art?.sinks ? (standing ? art.sinks.stand : walking ? art.sinks.walk : art.sinks.gallop) : null;
  return strip?.length ? strip[standing ? 0 : frame % strip.length] : 0;
}

/** The picture a mount shows this frame. A forged ride shows the shot the ride's motion names (`now.key`,
 *  rideMotion.js), else its stand while still and its walk's or its gallop's frame at the animator's `frame` on the
 *  move; the classic picture shows its `frame` of four. */
export function ridingFrame(art, frame, { standing = false, walking = false, key = '' } = {}) {
  if (!art?.gaits) return art?.frames?.[frame];
  if (key && art.shots?.[key]) return art.shots[key];
  const strip = standing ? art.gaits.stand : walking ? art.gaits.walk : art.gaits.gallop;
  return strip[standing ? 0 : frame % strip.length];
}
