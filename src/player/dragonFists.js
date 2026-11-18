// @ts-check
// The rider's fists on the Dwarven Dragon's saddle in first person (tools/sprite-forge/fpreins.py --dragon): each closed
// round its control post just under the crystal knob, and pushed in on the cannons' volley. They are the ride's fists'
// kin: the same loader (systems/horse/rideHands.js), the gauntlets worn and their dye, the left drawn as a right hand
// turned back about the screen's middle, and a hand that holds something else lets its post go. The mount's rig wires
// them once (player/mountRig.js), so an Admin's ride and a tamed dragon's draw the same fists over the same saddle.
import { MIRROR_UV } from '../combat/twoHands/handsLaw.js';
import { fistArmourKey } from '../combat/fistArmour.js';
import {
  DRAGON_FISTS_CANVAS,
  DRAGON_FIST_POSES,
  RIDE_SIDES,
  dragonFistFile,
  evictRideArt,
} from '../systems/horse/rideForge.js';
import { handsBusy, loadRideHandsArt } from '../systems/horse/rideHands.js';

/** A set's fists on the posts, each pose of each hand, named: [name, file]. @param {string | null} set */
const dragonFists = (set) =>
  RIDE_SIDES.flatMap((side) => DRAGON_FIST_POSES.map((pose) => [`${pose}_${side}`, dragonFistFile(pose, side, set)]));

/** The ride eye's screen in texels: 400 across, each 0.8 of a pixel wide, and 200 rows down. */
const EYE = Object.freeze({ width: 400, height: 200 });

/**
 * The fists' box over the saddle drawn in `rect` from its picture `saddle`: the saddle is as wide as the screen with
 * its foot on the screen's, so its rows are the screen's last ones.
 * @param {{ x: number, y: number, w: number, h: number }} rect @param {{ height: number }} saddle
 */
export function dragonFistsRect(rect, saddle) {
  const scaleX = rect.w / EYE.width,
    scaleY = rect.h / saddle.height;
  const top = DRAGON_FISTS_CANVAS.y - (EYE.height - saddle.height);
  return {
    x: rect.x + DRAGON_FISTS_CANVAS.x * scaleX,
    y: rect.y + top * scaleY,
    w: DRAGON_FISTS_CANVAS.width * scaleX,
    h: DRAGON_FISTS_CANVAS.height * scaleY,
  };
}

/**
 * The fists: loads them in the gauntlets worn (again when they change) and draws each free hand's over the saddle.
 * `armour()` the fists' armour (combat/fistArmour.js fistArmourOf); `load` the reins' loader (a test's door).
 * @param {{ renderer: any, palette: any, armour?: () => any, load?: typeof loadRideHandsArt }} deps
 */
export function createDragonFists({ renderer, palette, armour = () => null, load = loadRideHandsArt }) {
  /** @type {any} */
  let art = null,
    wanted = /** @type {string | null} */ (null),
    asked = 0;
  function want(worn) {
    const key = worn ? `${fistArmourKey(worn)}:${worn.handMaterial ?? '-'}` : '-';
    if (key === wanted) return;
    wanted = key;
    const id = ++asked;
    load(palette, renderer, worn, { reins: [], fists: dragonFists, fistCanvas: DRAGON_FISTS_CANVAS })
      .then((got) => {
        if (id !== asked) return evictRideArt(renderer, got);
        if (art && art !== got) evictRideArt(renderer, art);
        art = got;
      })
      .catch((e) => console.warn('[dragon] the fists on the saddle would not load', e?.message ?? e));
  }
  return {
    /** Each free hand's fist over the saddle in `rect` (its picture `saddle`), pushed in while the cannons fire.
     *  @param {{ x: number, y: number, w: number, h: number }} rect @param {{ height: number }} saddle @param {boolean} [firing] */
    draw(rect, saddle, firing = false) {
      want(armour());
      if (!art) return false;
      const busy = handsBusy();
      const at = dragonFistsRect(rect, saddle);
      let drew = false;
      for (const side of RIDE_SIDES) {
        if (side === 'R' ? busy.right : busy.left) continue;
        const fist = art.fists[`${firing ? 'fire' : 'rest'}_${side}`];
        if (!fist) continue;
        renderer.drawScreenQuad(fist, at, side === 'L' ? MIRROR_UV : undefined, undefined, { blend: true });
        drew = true;
      }
      return drew;
    },
    /** Tests only: the frames as loaded. */
    art: () => art,
  };
}

/** @type {ReturnType<typeof createDragonFists> | null} */
let _wired = null;
/** The mount's rig hands the fists their renderer, palette and the gauntlets worn; null unwires them.
 *  @param {Parameters<typeof createDragonFists>[0] | null} deps */
export function wireDragonFists(deps) {
  _wired = deps ? createDragonFists(deps) : null;
}
/** The wired fists over the saddle; nothing until the mount's rig wires them.
 *  @param {{ x: number, y: number, w: number, h: number }} rect @param {{ height: number }} saddle @param {boolean} [firing] */
export const drawDragonFists = (rect, saddle, firing = false) => _wired?.draw(rect, saddle, firing) ?? false;
