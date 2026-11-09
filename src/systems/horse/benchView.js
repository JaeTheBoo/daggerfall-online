// @ts-check
// The bench in first person: my bench wagon's pair as I see it from the driver's seat (tools/sprite-forge/fpbench.py),
// each hand's line forked to both horses (fpreins.py --bench) and the fists over the lines. It is drawn by the riding
// picture's law (riding.js ridingRect) over the world, in the ride's shots (rideMotion.js). The pair stands at the
// wagon's hitch, not under the eye, so the picture slides across the screen as the look turns from the wagon's heading.
// A turn is read off the front axle's steer, as the pair swings with the pole. While it shows, the world's own team,
// its traces and the pole stand down (scenes/horseCartPool.js `benchShown`), so the pair is not drawn twice.

import {
  BENCH_HANDS,
  BENCH_LINES_CANVAS,
  RIDE_SIDES,
  benchLineFile,
  loadRideForgeArt,
  ridingFrame,
  rideShotKeys,
} from './rideForge.js';
import { createRideHands, loadRideHandsArt } from './rideHands.js';
import { createRideMotion } from './rideMotion.js';

/** The first-person forge's lens (fpride.py `FOCAL`): pixels of the 320-wide screen a unit of tangent spans. */
export const BENCH_FOCAL = 300.447;
/** The front axle's lock the forged turns swing the pair to (fpbench.py `LOCK`, wagonModels.js steerLimitOf), degrees.
 *  A steer past half of it shows the turn. */
export const BENCH_LOCK = 6.85;
/** Past this angle between the look and the wagon's heading the pair is off the screen, and nothing is drawn. */
const OFF_SCREEN = (70 * Math.PI) / 180;

/** My driven bench wagon's team this frame, the cart pool's word: `{ kind, yaw, steer }` (its kind, its heading in the
 *  camera's radians, its front axle's steer in degrees), or null while I drive none. */
let _team = /** @type {{ kind: string, yaw: number, steer: number } | null} */ (null);
let _shown = false;
/** The cart pool's word each frame (scenes/horseCartPool.js). */
export function noteBenchTeam(team) {
  _team = team ?? null;
}
export const benchTeam = () => _team;
/** Whether the bench's picture showed last frame, for the team still told: the world's own team stands down while it
 *  does. */
export const benchShown = () => _shown && _team !== null;

/** The turn a front axle's `steer` (degrees, rising to the right) shows: 'L', 'R' or '' under half the lock. */
export const benchTurnOf = (steer) => (Math.abs(steer) < BENCH_LOCK / 2 ? '' : steer > 0 ? 'R' : 'L');

/** An angle wrapped into (-PI, PI]. */
const wrap = (/** @type {number} */ a) => Math.atan2(Math.sin(a), Math.cos(a));

/**
 * The bench picture's box on `canvas`: the riding picture's law (bottom-centre, 200 rows high, texels 0.8 as wide as
 * tall), lifted `hudOffset`, slid aside by the look's turn from the wagon's heading (`look - heading`, radians, rising to
 * the right): the pair stands where the world's would. Null when it is off the screen.
 */
export function benchRect(canvas, art, look = 0, heading = 0, hudOffset = 0) {
  const turned = wrap(look - heading);
  if (!(Math.abs(turned) < OFF_SCREEN)) return null;
  const scaleY = canvas.height / 200;
  const width = art.width * scaleY * 0.8,
    height = art.height * scaleY;
  const slide = -Math.tan(turned) * BENCH_FOCAL * scaleY;
  return { x: canvas.width / 2 - width / 2 + slide, y: canvas.height - height - hudOffset, w: width, h: height };
}

/** Where the bench draws a hand's line and its fist: the line on the lines' canvas over the bench's box, the fist on the
 *  hands' canvas moved by `BENCH_HANDS` (the left the mirror), both on the bench's scale and its foot. */
export function benchPlace(benchBox, bench, hands, side) {
  const scaleX = benchBox.w / bench.width,
    scaleY = benchBox.h / bench.height;
  const mid = benchBox.x + benchBox.w / 2,
    foot = benchBox.y + benchBox.h;
  const lineWidth = hands.lines.width * scaleX,
    lineHeight = hands.lines.height * scaleY;
  const fistWidth = hands.width * scaleX,
    fistHeight = hands.height * scaleY;
  const dx = (side === 'R' ? BENCH_HANDS.x : -BENCH_HANDS.x) * scaleX;
  return {
    rein: { x: mid - lineWidth / 2, y: foot - lineHeight, w: lineWidth, h: lineHeight },
    fist: { x: mid - fistWidth / 2 + dx, y: foot - fistHeight + BENCH_HANDS.y * scaleY, w: fistWidth, h: fistHeight },
  };
}

/**
 * The bench's view. `draw(canvas, state)` each frame, with the frame's seconds, the gate (`on`: I drive from a bench in
 * first person and its team stands as billboards), the riding animator's frame, still and walking, the look's yaw, the
 * horses' look (a look code), the light's tint, the fists' armour and the large HUD's lift. It loads a kind's pair in a
 * look, and its hands, when first asked, and answers whether it drew. `load` and `loadHands` are a test's doors.
 */
export function createBenchView({ renderer, palette, load = loadRideForgeArt, loadHands = loadRideHandsArt }) {
  const motion = createRideMotion();
  const hands = new Map();
  let art = null,
    wanted = '',
    asked = 0;
  const letGo = (old) => {
    for (const rec of old?.records ?? []) renderer?.evictTexture?.(`img_${rec}`);
  };
  function want(kind, look) {
    const key = `${kind}:${look}`;
    if (key === wanted) return;
    wanted = key;
    const id = ++asked;
    load(palette, renderer, look, { bench: kind })
      .then((got) => {
        if (id !== asked) return letGo(got);
        if (art && art !== got) letGo(art);
        art = got ? { ...got, kind } : null;
      })
      .catch((e) => console.warn('[bench] the bench would not load', e?.message ?? e));
  }
  /** A kind's hands: the fists and that kind's lines. */
  const handsOf = (kind) => {
    if (!hands.has(kind)) {
      const lines = rideShotKeys().flatMap((key) =>
        RIDE_SIDES.map((side) => [`${key}_${side}`, benchLineFile(kind, key, side)]),
      );
      const loadKind = (paletteNow, rendererNow, armour) =>
        loadHands(paletteNow, rendererNow, armour, { reins: lines, lines: BENCH_LINES_CANVAS });
      hands.set(kind, createRideHands({ renderer, palette, load: loadKind, place: benchPlace }));
    }
    return hands.get(kind);
  };
  return {
    draw(
      canvas,
      {
        dt = 0,
        on = false,
        frame = 0,
        standing = false,
        walking = false,
        yaw = 0,
        look = 0,
        tint = undefined,
        armour = null,
        hudOffset = 0,
      } = {},
    ) {
      const team = on ? _team : null;
      _shown = false;
      if (!team || !renderer) return false;
      want(team.kind, look);
      const shot = motion.step(dt, { frame, standing, walking, steer: benchTurnOf(team.steer) });
      if (art?.kind !== team.kind) return false;
      const box = benchRect(canvas, art, yaw, team.yaw, hudOffset);
      if (box) {
        renderer.drawScreenQuad(ridingFrame(art, frame, { ...shot, standing, walking }), box, undefined, tint);
        handsOf(team.kind).draw(box, art, shot, tint, armour);
      }
      return (_shown = true);
    },
    /** Tests only: the pair as loaded. */
    art: () => art,
  };
}
