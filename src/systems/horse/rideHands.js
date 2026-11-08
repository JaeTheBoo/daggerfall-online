// @ts-check
// The rider's hands on the reins in first person: the right fist round its rein to the Courser's bit, in the forged
// ride's own frames (tools/sprite-forge/fpreins.py), and the left that fist mirrored about the screen's middle. A gait's
// frames step on the riding animator's clock, so the hands are still at a stand, give with the head at a walk and push
// with it at a gallop. A hand that holds something else (a weapon, a light, a shield, a spell) lets its rein go.
// The hands wear the fists' gauntlets, dyed as the running hands' are (combat/runForge.js).

import { snapForgeFrame } from '../../combat/forgeFrames.js';
import { frameToColor32 } from '../../combat/fpsWeapon.js';
import { fistArmourKey, fistRecordLook } from '../../combat/fistArmour.js';
import { RUN_LOOK_RECORD } from '../../combat/runForge.js';
import { MIRROR_UV } from '../../combat/twoHands/handsLaw.js';
import { decodePng } from '../textureReplacement.js';
import { RIDE_GAITS, RIDE_HANDS_CANVAS, fetchRideFrame, rideHandsFile, ridingFrame } from './rideForge.js';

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

/**
 * The hands in the gauntlets of `armour` (fistArmour.js fistArmourOf): every frame of the set's own, else every frame
 * of the leather glove's, never a mix, snapped to the player's palette and dyed as the running hands' punch is. All or
 * nothing: null when a frame will not load or is not the canvas's size. `fetchArt` and `decode` are a test's doors.
 * @returns {Promise<{ forged: true, set: string | null, width: number, height: number, frames: any[], gaits: Record<string, any[]>, records: string[] } | null>}
 */
export async function loadRideHandsArt(
  palette,
  renderer,
  armour = null,
  { fetchArt = fetchRideFrame, decode = decodePng } = {},
) {
  if (!renderer || !palette) return null;
  const look = armour ? fistRecordLook(armour, RUN_LOOK_RECORD) : null;
  const dye = look?.dye ?? null;
  const order = Object.entries(RIDE_GAITS);
  const all = (set) =>
    Promise.all(
      order.flatMap(([gait, n]) =>
        Array.from({ length: n }, async (_, k) => {
          const file = rideHandsFile(gait, k, set);
          const pic = await decode(await fetchArt(file));
          if (pic?.width !== RIDE_HANDS_CANVAS.width || pic?.height !== RIDE_HANDS_CANVAS.height)
            throw new Error(`${file}: not the canvas's size`);
          return { file, pic };
        }),
      ),
    );
  let pics = null,
    worn = null;
  for (const set of look ? [look.set, null] : [null]) {
    try {
      pics = await all(set);
      worn = set;
      break;
    } catch (e) {
      if (!set) {
        console.warn('[riding] the hands on the reins would not load; none are drawn', e?.message ?? e);
        return null;
      }
    }
  }
  if (!pics) return null;
  const records = pics.map(({ file }) => `reins:${file}:${dye ?? '-'}`);
  const frames = pics.map(({ pic }, i) =>
    renderer.uploadTexture('img', records[i], frameToColor32(snapForgeFrame(pic, palette), palette, dye), {
      clamp: true,
    }),
  );
  const gaits = {};
  let at = 0;
  for (const [gait, n] of order) {
    gaits[gait] = frames.slice(at, at + n);
    at += n;
  }
  return {
    forged: true,
    set: worn,
    width: RIDE_HANDS_CANVAS.width,
    height: RIDE_HANDS_CANVAS.height,
    frames,
    gaits,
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

/**
 * The mount's hands: loads the frames in the gauntlets worn (again when they change) and draws each free hand on its
 * rein over the ride. `draw` takes the ride's box and art, the animator's frame, the gait, the light's tint and the
 * fists' armour; it draws nothing until the frames are in.
 */
export function createRideHands({ renderer, palette, load = loadRideHandsArt }) {
  let art = null,
    wanted = null,
    asked = 0;
  const letGo = (old) => {
    for (const rec of old?.records ?? []) renderer?.evictTexture?.(`img_${rec}`);
  };
  function want(armour) {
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
    draw(rideRect, ride, frame, gait, tint, armour = null) {
      want(armour);
      if (!art || !ride?.forged) return false;
      const tex = ridingFrame(art, frame, gait);
      const rect = rideHandsRect(rideRect, ride, art);
      const busy = handsBusy();
      if (!busy.right) renderer.drawScreenQuad(tex, rect, undefined, tint);
      if (!busy.left) renderer.drawScreenQuad(tex, rect, MIRROR_UV, tint);
      return !busy.right || !busy.left;
    },
    /** Tests only: the frames as loaded. */
    art: () => art,
  };
}
