// @ts-check
// COME SAIL AWAY'S PICTURES, OURS: the wind widget's arrow (frame i turned i steps clockwise from ahead,
// comeSailAway.js windWidgetFrameOf's) and the coasts' breakers - two paints of surf, the foam their key lays and the 32
// frames' recipes render/comeSailAwayRender.js composes - painted from numbers on fixed seeds at their first ask; and
// the wake's splash (WakeMaterial's), the sprite forge's render. Come Sail Away 2.1 laid its breakers over Daggerfall's
// snow; ours lay our own foam. Each picture is `{ width, height, data }`, RGBA top-down. Not a DFU member. Ledger A.
import { mulberry32 } from '../../combat/blood/bloodArt.js';
import { fetchForgeRender } from '../studioArt/forgeRender.js';
import { decodePng } from '../textureReplacement.js';
import { dfLook } from '../../world/dfLook.js';
import { WAVE_FRAME_COUNT } from './comeSailAwayWaves.js';
import { windWidgetFrameCount } from './comeSailAway.js';

const picture = (width, height) => ({ width, height, data: new Uint8Array(width * height * 4) });
const put = (img, x, y, red, green, blue, alpha) => {
  const i = (y * img.width + x) * 4;
  img.data[i] = red;
  img.data[i + 1] = green;
  img.data[i + 2] = blue;
  img.data[i + 3] = alpha;
};

/** The wind widget's size (square) and its arrow's colours: a pale shaft and head, a darker rim. */
export const WIND_WIDGET_SIZE = 128;
const ARROW = Object.freeze({ fill: [196, 222, 246], rim: [44, 84, 138], tail: [120, 164, 210] });

/** How far a point is inside the arrow pointing up from the widget's middle (positive inside, in texels). */
function arrowDepth(x, y) {
  const shaft = Math.min(9 - Math.abs(x), y + 46, 10 - y);
  const along = (y - 8) / 40;
  const head = along >= 0 && along <= 1 ? Math.min((1 - along) * 26 - Math.abs(x), (y - 8) * 0.6 + 2) : -1e9;
  const fin = y <= -30 && y >= -46 ? Math.min(20 - Math.abs(x) - (y + 46) * 0.6, y + 46, -30 - y) : -1e9;
  return Math.max(shaft, head, fin);
}

/** Wind widget frame `i`: the arrow turned `i` steps clockwise from straight up (the wind blowing the way you face). */
export function windWidgetFrame(i) {
  const size = WIND_WIDGET_SIZE,
    img = picture(size, size);
  const a = (i * 2 * Math.PI) / windWidgetFrameCount();
  const cos = Math.cos(a),
    sin = Math.sin(a);
  for (let py = 0; py < size; py++)
    for (let px = 0; px < size; px++) {
      // the texel's centre, y up, turned back by the frame's angle into the upright arrow's frame (4x supersampled)
      let inside = 0,
        rim = 0,
        tail = 0;
      for (let k = 0; k < 4; k++) {
        const x = px + 0.25 + (k & 1) * 0.5 - size / 2,
          y = size / 2 - (py + 0.25 + (k >> 1) * 0.5);
        const uprightX = cos * x - sin * y,
          uprightY = sin * x + cos * y;
        const depth = arrowDepth(uprightX, uprightY);
        if (depth > 0) inside++;
        if (depth > 0 && depth < 2.5) rim++;
        if (depth > 0 && uprightY < -28) tail++;
      }
      if (!inside) continue;
      const col = rim >= 2 ? ARROW.rim : tail >= 2 ? ARROW.tail : ARROW.fill;
      put(img, px, py, col[0], col[1], col[2], Math.round((inside / 4) * 255));
    }
  return img;
}

/** The wake's splash, the sprite forge's render (tools/sprite-forge/items/particles.py): a crown of spray and its
 *  droplets seen from above, 52 x 41 - built that much wider than round, so the wake's square quad draws it round -
 *  every pixel whole or clear (the wake cuts it at half its alpha). Its path under the studio. */
export const SPLASH_PATH = 'forge/particles/112395_0-0.png';

/**
 * The splash, fetched and decoded at its first ask and snapped to the player's palette with no grain, as every forge
 * render is. The fetch and the decode are handed in so a test can serve the render from the tree.
 * @param {{ fetchBytes?: (path: string) => Promise<Uint8Array>,
 *   decode?: (bytes: Uint8Array) => Promise<{ width: number, height: number, data: Uint8Array }> | { width: number, height: number, data: Uint8Array } }} [io]
 */
export async function splashPicture({ fetchBytes = fetchForgeRender, decode = decodePng } = {}) {
  return dfLook(await decode(await fetchBytes(SPLASH_PATH)), 0, 0);
}

/** A breaker frame's size, square, and the paints' key: the texel the foam is laid in. */
export const WAVE_SIZE = 640;
export const WAVE_KEY = 'ff00ffff';
const KEY = Object.freeze([255, 0, 255, 255]);
/** The foam's picture (tiled under the key). */
export const FOAM_SIZE = 64;

/** The foam: churned white over a pale green-blue, tileable. */
export function foamPicture() {
  const size = FOAM_SIZE,
    img = picture(size, size);
  const die = mulberry32(0xf0a3);
  const lat = Array.from({ length: 64 }, () => die());
  const at = (i, j) => lat[(((j % 8) + 8) % 8) * 8 + (((i % 8) + 8) % 8)];
  const smooth = (along) => along * along * (3 - 2 * along);
  for (let y = 0; y < size; y++)
    for (let x = 0; x < size; x++) {
      const cellX = x / 8,
        cellY = y / 8,
        i = Math.floor(cellX),
        j = Math.floor(cellY);
      const blendX = smooth(cellX - i),
        blendY = smooth(cellY - j);
      const n =
        at(i, j) * (1 - blendX) * (1 - blendY) +
        at(i + 1, j) * blendX * (1 - blendY) +
        at(i, j + 1) * (1 - blendX) * blendY +
        at(i + 1, j + 1) * blendX * blendY;
      const shade = n > 0.42 ? 236 + Math.round(n * 19) : 168 + Math.round(n * 120);
      put(img, x, y, shade - 10, shade, Math.min(255, shade + 8), 255);
    }
  return img;
}

/** The surf's rows down a paint, and the rows between two of them. */
export const WAVE_FRONTS = 5;
export const WAVE_FRONT_SPACING = WAVE_SIZE / WAVE_FRONTS;

/** The crest's broken edge: teeth a crest, up to WAVE_TOOTH rows deep. */
export const WAVE_TEETH = 28;
export const WAVE_TOOTH = 2;

/**
 * Breaker paint `paintIndex` (0 or 1): rows of surf running across it, each a crest of foam (the key) over the wave's face -
 * blue-green, opaque - and clear water between, the fronts wavering along x. Tileable both ways. The frames alternate
 * the two paints, so both lay the same fronts and only the crest's teeth trade places: the foam churns, never jumps.
 */
export function wavePaint(paintIndex) {
  const size = WAVE_SIZE,
    img = picture(size, size);
  const die = mulberry32(0x3a7e);
  // one front, laid WAVE_FRONTS times down the paint: it repeats at their spacing, so a loop scrolled by it has no seam
  const front = {
    waves: [1, 2, 3].map((harmonic) => [harmonic, (die() * 2 - 1) * (10 / harmonic), die() * Math.PI * 2]),
    face: 34 + Math.floor(die() * 14),
    crest: 9 + Math.floor(die() * 6),
    churn: die() * Math.PI * 2,
  };
  const fronts = Array.from({ length: WAVE_FRONTS }, (_, n) => ({ ...front, y0: (n + 0.5) * WAVE_FRONT_SPACING }));
  for (const front of fronts)
    for (let x = 0; x < size; x++) {
      const frontY =
        front.y0 +
        front.waves.reduce(
          (sum, [harmonic, amp, phase]) => sum + amp * Math.sin((2 * Math.PI * harmonic * x) / size + phase),
          0,
        );
      const tooth = Math.round(
        WAVE_TOOTH * Math.sin((2 * Math.PI * WAVE_TEETH * x) / size + front.churn + paintIndex * Math.PI),
      );
      for (let depth = -front.crest - tooth; depth < front.face; depth++) {
        const y = (((Math.round(frontY) + depth) % size) + size) % size;
        if (depth < 0) {
          put(img, x, y, KEY[0], KEY[1], KEY[2], KEY[3]);
          continue;
        }
        const along = depth / front.face;
        const green = Math.round(150 - 60 * along),
          b = Math.round(176 - 40 * along);
        put(img, x, y, Math.round(70 - 30 * along), green, b, along > 0.92 ? 0 : 255);
      }
    }
  return img;
}

/** The 32 frames' recipes, in the shape render/comeSailAwayRender.js setWaveFrames reads: frame i shows paint i % 2
 *  scrolled a step every two frames, its foam laid from a point that walks along with it. A loop scrolls the paint by
 *  one front's spacing and walks the foam one tile, so its last frame steps into its first as any frame into the next. */
export function waveSpecs() {
  const scrollStep = WAVE_FRONT_SPACING / (WAVE_FRAME_COUNT / 2),
    tileStep = FOAM_SIZE / WAVE_FRAME_COUNT;
  return Array.from({ length: WAVE_FRAME_COUNT }, (_, i) => ({
    paint: i % 2,
    scroll: (WAVE_SIZE - scrollStep * Math.floor(i / 2)) % WAVE_SIZE,
    tile: [0, (((FOAM_SIZE - tileStep * i) % FOAM_SIZE) + FOAM_SIZE) % FOAM_SIZE],
    size: [WAVE_SIZE, WAVE_SIZE],
  }));
}

/** Everything the breakers' pass is given (render/comeSailAwayRender.js setWaveFrames). */
export const waveFrames = () => ({ paints: [wavePaint(0), wavePaint(1)], snow: foamPicture(), specs: waveSpecs() });
