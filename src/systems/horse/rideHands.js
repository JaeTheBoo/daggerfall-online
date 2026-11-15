// @ts-check
// The rider's hands on the reins in first person (tools/sprite-forge/fpreins.py): each rein from its fist to the
// Courser's bit in the shot the ride shows (rideMotion.js), and each fist over its rein. The hands are each their own:
// their hold and their beat differ, they give to the rider's motion and never to the horse's head, and in a turn the
// inside hand draws its rein and the outside hand gives. The left is drawn as a right hand and turned back about the
// screen's middle. A hand that holds something else (a weapon, a light, a shield, a spell) lets its rein go.
// The fists wear the fists' gauntlets, dyed as the running hands' are (combat/runForge.js); a rein is leather, undyed.

import { snapForgeFrame } from '../../combat/forgeFrames.js';
import { frameToColor32 } from '../../combat/fpsWeapon.js';
import { fistArmourKey, fistRecordLook } from '../../combat/fistArmour.js';
import { RUN_LOOK_RECORD } from '../../combat/runForge.js';
import { MIRROR_UV } from '../../combat/twoHands/handsLaw.js';
import { decodePng } from '../textureReplacement.js';
import { forgeArtOn } from '../studioArt/studioArt.js';
import {
  FIST_POSES,
  RIDE_HANDS_CANVAS,
  RIDE_SIDES,
  RIDE_UPLOAD,
  evictRideArt,
  fetchRideFrame,
  fistFile,
  fistPoseOf,
  reinFile,
  rideShotKeys,
} from './rideForge.js';

/** Both hands taken: no rein is drawn. */
export const BOTH_BUSY = Object.freeze({ right: true, left: true });
const BOTH_FREE = Object.freeze({ right: false, left: false });

/** The sides of the screen the weapon's rig drew a held thing on, its last frame (`noteHandsBusy`). */
let _busy = BOTH_FREE;
/** The weapon's rig says, each frame it draws, which sides of the screen its pictures take. */
export function noteHandsBusy(busy) {
  _busy = busy ?? BOTH_BUSY;
}
/** The sides the last frame's held things took. */
export const handsBusy = () => _busy;

/**
 * The sides of the screen a frame's held things take: a weapon or a spell's hands the main hand's, a pair, a light, a
 * shield or a spell the other's. The main hand is on the right, on the left with the handedness flipped. `arm` is a
 * frame whose hands are not the sprites' (the Morrowind arm, the third person): both are taken.
 */
export function handsBusyOf({
  arm = false,
  weapon = false,
  pair = false,
  spell = false,
  light = false,
  shield = false,
  leftHanded = false,
} = {}) {
  if (arm) return BOTH_BUSY;
  const main = weapon || spell,
    off = pair || spell || light || shield;
  return leftHanded ? { right: off, left: main } : { right: main, left: off };
}

/** A set's fists for the ride, each pose of each hand, named: [name, file]. */
const rideFists = (set) =>
  RIDE_SIDES.flatMap((side) => FIST_POSES.map((pose) => [`${pose}_${side}`, fistFile(pose, side, set)]));
/** Every rein of the ride, named by its shot and side: [name, file]. */
const rideReins = () =>
  rideShotKeys().flatMap((key) => RIDE_SIDES.map((side) => [`${key}_${side}`, reinFile(key, side)]));

/**
 * The hands in the gauntlets of `armour` (fistArmour.js fistArmourOf): every rein, and every fist of the set's own,
 * else the leather glove's, never a mix, snapped to the palette, the fists dyed as the running hands' punch is. All or
 * nothing. `reins` and `lines`: the reins' [name, file] and canvas - the ride's, a bench's lines, or the touch's food;
 * `fists` and `fistCanvas`: a set's [name, file] and canvas - the ride's, or the touch's hand. None with the Daggerfall Online
 * art switch off (`on`). `fetchArt`, `decode` and `on` are a test's doors.
 * @returns {Promise<{ forged: true, set: string | null, width: number, height: number, lines: { width: number, height: number }, reins: Record<string, any>, fists: Record<string, any>, records: string[] } | null>}
 */
export async function loadRideHandsArt(
  palette,
  renderer,
  armour = null,
  {
    fetchArt = fetchRideFrame,
    decode = decodePng,
    reins: reinList = rideReins(),
    lines = /** @type {{ width: number, height: number }} */ (RIDE_HANDS_CANVAS),
    fists: fistList = rideFists,
    fistCanvas = /** @type {{ width: number, height: number }} */ (RIDE_HANDS_CANVAS),
    on = forgeArtOn,
  } = {},
) {
  if (!renderer || !palette || !on()) return null;
  const look = armour ? fistRecordLook(armour, RUN_LOOK_RECORD) : null;
  const dye = look?.dye ?? null;
  const read = (files, canvas = /** @type {{ width: number, height: number }} */ (RIDE_HANDS_CANVAS)) =>
    Promise.all(
      files.map(async ([name, file]) => {
        const pic = await decode(await fetchArt(file));
        if (pic?.width !== canvas.width || pic?.height !== canvas.height)
          throw new Error(`${file}: not the canvas's size`);
        return { name, file, pic };
      }),
    );
  const fistsOf = (set) => read(fistList(set), fistCanvas);
  let reins, fists, worn;
  try {
    reins = await read(reinList, lines);
    for (const set of look ? [look.set, null] : [null]) {
      try {
        fists = await fistsOf(set);
        worn = set;
        break;
      } catch (e) {
        if (!set) throw e;
      }
    }
  } catch (e) {
    console.warn('[riding] the hands on the reins would not load; none are drawn', e?.message ?? e);
    return null;
  }
  const records = [];
  const up = (list, tint) =>
    Object.fromEntries(
      list.map(({ name, file, pic }) => {
        const rec = `reins:${file}:${tint ?? '-'}`;
        records.push(rec);
        const c32 = frameToColor32(snapForgeFrame(pic, palette), palette, tint);
        return [name, renderer.uploadTexture('img', rec, c32, RIDE_UPLOAD)];
      }),
    );
  return {
    forged: true,
    set: worn,
    width: RIDE_HANDS_CANVAS.width,
    height: RIDE_HANDS_CANVAS.height,
    lines: { width: lines.width, height: lines.height },
    reins: up(reins, null),
    fists: up(fists, dye),
    records,
  };
}

/**
 * The hands' box under a drawn ride: the ride's own scale, its foot on the ride's foot, in the screen's middle, so the
 * reins meet the bit wherever the ride is lifted. `rideRect` is the ride's box, `ride` its art.
 */
export function rideHandsRect(rideRect, ride, hands = RIDE_HANDS_CANVAS) {
  const scaleX = rideRect.w / ride.width,
    scaleY = rideRect.h / ride.height;
  const width = hands.width * scaleX,
    height = hands.height * scaleY;
  return { x: rideRect.x + rideRect.w / 2 - width / 2, y: rideRect.y + rideRect.h - height, w: width, h: height };
}

/** Where the ride draws a hand's rein and its fist: both on the hands' box (`rideHandsRect`), either side.
 * @param {any} rideRect @param {any} ride @param {any} hands @param {string} [_side] */
export function ridePlace(rideRect, ride, hands, _side) {
  const at = rideHandsRect(rideRect, ride, hands);
  return { rein: at, fist: at };
}

/**
 * The mount's hands: loads the frames in the gauntlets worn (again when they change) and draws each free hand, its rein
 * and then its fist, over the ride. `draw` takes the ride's box and art, the shot the ride shows (rideMotion.js: its
 * `strip`, `k`, `turn` and `key`), the light's tint and the fists' armour; it draws nothing until the frames are in,
 * and over a ride that is not the forge's it neither loads nor draws.
 * `place` answers a side's rein and fist boxes over the ride's (the ride's `ridePlace`, a bench's own).
 */
export function createRideHands({ renderer, palette, load = loadRideHandsArt, place = ridePlace }) {
  let art = null,
    wanted = null,
    wantedArmour = undefined,
    asked = 0;
  const letGo = (old) => evictRideArt(renderer, old);
  function want(armour) {
    if (armour === wantedArmour) return; // the frame before's armour: its key is the one wanted
    wantedArmour = armour;
    const key = armour ? `${fistArmourKey(armour)}:${armour.handMaterial ?? '-'}` : '-';
    if (key === wanted) return;
    wanted = key;
    const id = ++asked;
    load(palette, renderer, armour)
      .then((got) => {
        if (id !== asked) return letGo(got);
        if (art && art !== got) letGo(art);
        art = got;
      })
      .catch((e) => console.warn('[riding] the hands on the reins would not load', e?.message ?? e));
  }
  return {
    draw(rideRect, ride, shot, tint, armour = null) {
      // the reins are cut to the forge's ride: over Daggerfall's picture, the player's or a mod's, no hand is drawn
      if (!ride?.forged || !shot?.key) return false;
      want(armour);
      if (!art) return false;
      const busy = handsBusy();
      let drew = false;
      for (const side of RIDE_SIDES) {
        if (side === 'R' ? busy.right : busy.left) continue;
        const rein = art.reins[`${shot.key}_${side}`],
          fist = art.fists[`${fistPoseOf(shot.strip, shot.k, shot.turn, side)}_${side}`];
        if (!rein || !fist) continue;
        const uv = side === 'L' ? MIRROR_UV : undefined;
        const at = place(rideRect, ride, art, side);
        renderer.drawScreenQuad(rein, at.rein, uv, tint);
        renderer.drawScreenQuad(fist, at.fist, uv, tint);
        drew = true;
      }
      return drew;
    },
    /** Tests only: the frames as loaded. */
    art: () => art,
  };
}
