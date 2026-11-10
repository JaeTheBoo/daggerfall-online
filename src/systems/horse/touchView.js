// @ts-check
// A touch's moment as the player meets it (horseTouch.js). Its sounds are cued through the moment (a pet's nicker; an
// apple's bite and then the chewing; the oats' chewing) on the horse's volume; with the port's own sounds off, a pet is
// answered by Daggerfall's neigh pitched low and soft, and a feed is silent. In first person on the classic lanes the
// forged close-up plays (tools/sprite-forge/fptouch.py, fpreins.py --touch): my horse turning its head into my hand, in
// my horse's look, my right hand in the gauntlets I wear, the food on the palm until the bite. It ends early when I walk
// off or turn away. Stepped and drawn each frame by the mount rig.

import { HORSE_SFX, installHorseSounds } from './horseVoice.js';
import { touchMoment, endTouch, noteTouchShown } from './horseTouch.js';
import { SOUND } from '../soundClips.js';
import { fistArmourKey } from '../../combat/fistArmour.js';
import {
  TOUCH_FOODS,
  TOUCH_HANDS_CANVAS,
  TOUCH_POSES,
  loadRideForgeArt,
  touchFoodFile,
  touchHandFile,
} from './rideForge.js';
import { loadRideHandsArt } from './rideHands.js';

/** Each moment's cues: [seconds in, clip]. */
export const TOUCH_CUES = Object.freeze({
  pet: Object.freeze([[0.35, HORSE_SFX.nicker]]),
  apple: Object.freeze([
    [0.85, HORSE_SFX.bite],
    [1.15, HORSE_SFX.chew],
  ]),
  oats: Object.freeze([[0.85, HORSE_SFX.chew]]),
});
/** The neigh's pitch and share of the volume a pet takes with the port's own sounds off. */
const DFU_PET = Object.freeze({ pitch: 0.7, gain: 0.35 });
/** The moment ends when the look turns this far (radians) or the player moves this far (m) from where it began. */
export const TOUCH_LEAVE = Object.freeze({ turn: 0.4, walk: 0.5 });
/** The bite: the food is taken off the palm this many seconds into a feed. */
export const TOUCH_BITE = 0.85;

/**
 * The close-up's frame at `seconds` into a `kind` moment: the horse's shot, the hand's pose and the food on the palm
 * (null once eaten, or for a pet). A pet turns in, strokes four times down the face and turns away; a feed lowers to
 * the palm, bites, chews four beats and lifts away.
 */
export function touchFrameAt(kind, seconds) {
  if (kind === 'pet') {
    if (seconds < 0.45) return { horse: seconds < 0.22 ? 'pet-0' : 'pet-1', hand: 'stroke-0', food: null };
    if (seconds < 1.95) {
      const k = Math.min(3, Math.floor((seconds - 0.45) / 0.375));
      return { horse: `pet-${2 + k}`, hand: ['stroke-0', 'stroke-1', 'stroke-2', 'stroke-1'][k], food: null };
    }
    return { horse: seconds < 2.18 ? 'pet-6' : 'pet-7', hand: 'stroke-0', food: null };
  }
  const food = seconds < TOUCH_BITE ? kind : null;
  const hand = seconds < TOUCH_BITE ? 'offer' : 'offer-1';
  if (seconds < TOUCH_BITE)
    return { horse: seconds < 0.28 ? 'feed-0' : seconds < 0.56 ? 'feed-1' : 'feed-2', hand, food };
  if (seconds < 1.15) return { horse: 'feed-3', hand, food };
  if (seconds < 2.75) return { horse: `feed-${4 + Math.min(3, Math.floor((seconds - 1.15) / 0.4))}`, hand, food };
  return { horse: seconds < 2.97 ? 'feed-8' : 'feed-9', hand, food };
}

/** The touch's hand of a set (none: the leather glove), each pose named: [name, file]. */
const touchFists = (set) => TOUCH_POSES.map((pose) => [pose, touchHandFile(pose, set)]);
const touchFoods = () => TOUCH_FOODS.map((kind) => [kind, touchFoodFile(kind)]);

/**
 * The moment's player: `step(dt, { audio, soundsOn, volume })` plays each cue once as its moment passes it; `draw(canvas,
 * state)` draws the close-up while the gate is open (`on`: first person on the classic lanes) and answers whether it
 * drew - the horse in `look`, the hand in `armour`, under `tint`, the moment ended if `yaw` or `pos` left where it
 * began. `moment`, `load` and `loadHands` are a test's doors.
 */
export function createTouchView({
  renderer = null,
  palette = null,
  moment = touchMoment,
  load = loadRideForgeArt,
  loadHands = loadRideHandsArt,
} = {}) {
  let playing = /** @type {number | null} */ (null),
    played = 0;
  let art = /** @type {any} */ (null),
    hands = /** @type {any} */ (null),
    wantLook = /** @type {number | null} */ (null),
    wantHands = /** @type {string | null} */ (null),
    askedArt = 0,
    askedHands = 0,
    from = /** @type {{ id: number, yaw: number, pos: number[] | null } | null} */ (null);
  const letGo = (old) => {
    for (const rec of old?.records ?? []) renderer?.evictTexture?.(`img_${rec}`);
  };
  function wantArt(look) {
    if (look === wantLook) return;
    wantLook = look;
    const id = ++askedArt;
    load(palette, renderer, look, { touch: true })
      .then((got) => {
        if (id !== askedArt) return letGo(got);
        if (art && art !== got) letGo(art);
        art = got;
      })
      .catch((e) => console.warn('[touch] the close-up would not load', e?.message ?? e));
  }
  function wantHandsIn(armour) {
    const key = armour ? `${fistArmourKey(armour)}:${armour.handMaterial ?? '-'}` : '-';
    if (key === wantHands) return;
    wantHands = key;
    const id = ++askedHands;
    loadHands(palette, renderer, armour, {
      reins: touchFoods(),
      lines: TOUCH_HANDS_CANVAS,
      fists: touchFists,
      fistCanvas: TOUCH_HANDS_CANVAS,
    })
      .then((got) => {
        if (id !== askedHands) return letGo(got);
        if (hands && hands !== got) letGo(hands);
        hands = got;
      })
      .catch((e) => console.warn('[touch] the hand would not load', e?.message ?? e));
  }
  return {
    step(dt, { audio = null, soundsOn = () => false, volume = () => 1 } = {}) {
      const now = moment();
      if (!now) {
        playing = null;
        return null;
      }
      if (now.id !== playing) {
        playing = now.id;
        played = 0;
      }
      const cues = TOUCH_CUES[now.kind] ?? [];
      const ours = !!soundsOn();
      if (ours && audio) installHorseSounds(audio);
      while (played < cues.length && now.t >= cues[played][0]) {
        const [, clip] = cues[played++];
        if (!audio) continue;
        if (ours) audio.playOneShot(clip, volume());
        else if (clip === HORSE_SFX.nicker)
          audio.playOneShot(SOUND.AnimalHorse, volume() * DFU_PET.gain, DFU_PET.pitch);
      }
      return now;
    },
    draw(canvas, { on = false, look = 0, tint = undefined, armour = null, yaw = 0, pos = null } = {}) {
      const now = moment();
      if (now && from?.id !== now.id) from = { id: now.id, yaw, pos: pos ? [...pos] : null };
      if (now && from) {
        const turned = Math.abs(Math.atan2(Math.sin(yaw - from.yaw), Math.cos(yaw - from.yaw)));
        const walked = pos && from.pos ? Math.hypot(pos[0] - from.pos[0], pos[2] - from.pos[2]) : 0;
        if (turned > TOUCH_LEAVE.turn || walked > TOUCH_LEAVE.walk) endTouch();
      }
      const shown = !!(on && renderer && moment());
      noteTouchShown(false);
      if (!shown) return false;
      wantArt(look);
      wantHandsIn(armour);
      if (!art?.shots || !hands?.fists) return false;
      const current = moment();
      const frame = touchFrameAt(current.kind, current.t);
      const scaleY = canvas.height / 200;
      const rect = {
        x: canvas.width / 2 - 160 * scaleY,
        y: canvas.height - 200 * scaleY,
        w: 320 * scaleY,
        h: 200 * scaleY,
      };
      renderer.drawScreenQuad(art.shots[frame.horse], rect, undefined, tint);
      if (hands.fists[frame.hand]) renderer.drawScreenQuad(hands.fists[frame.hand], rect, undefined, tint);
      if (frame.food && hands.reins[frame.food])
        renderer.drawScreenQuad(hands.reins[frame.food], rect, undefined, tint);
      noteTouchShown(true);
      return true;
    },
    /** Tests only: the frames as loaded. */
    art: () => ({ art, hands }),
  };
}
