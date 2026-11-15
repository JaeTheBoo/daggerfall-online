// @ts-check
// A touch's moment as the player meets it (horseTouch.js). Its sounds are cued through the moment (a pet's nicker; an
// apple's bite and then the chewing; the oats' chewing) on the horse's volume; with the port's own sounds off, a pet is
// answered by Daggerfall's neigh pitched low and soft, and a feed is silent. In first person on the classic lanes the
// forged close-up plays (tools/sprite-forge/fptouch.py, fpreins.py --touch): my horse in my horse's look, my right hand
// in the gauntlets I wear, the food on my palm until the bite, each shot's three layers drawn in that order. It ends
// early when I walk off or turn away. Stepped and drawn each frame by the mount rig.

import { HORSE_SFX, installHorseSounds } from './horseVoice.js';
import { TOUCH_SECONDS, touchMoment, endTouch, noteTouchShown } from './horseTouch.js';
import { SOUND } from '../soundClips.js';
import { fistArmourKey } from '../../combat/fistArmour.js';
import {
  TOUCH_CANVAS,
  TOUCH_FOODS,
  TOUCH_FOOD_SHOTS,
  TOUCH_HANDS_CANVAS,
  TOUCH_HAND_SHOTS,
  TOUCH_SEQUENCES,
  evictRideArt,
  loadRideForgeArt,
  touchFoodFile,
  touchHandFile,
} from './rideForge.js';
import { loadRideHandsArt } from './rideHands.js';

/** A kind's sequence of shots (rideForge.js TOUCH_SEQUENCES) and the seconds each shot shows. */
const sequenceOf = (kind) => (kind === 'pet' ? TOUCH_SEQUENCES.pet : TOUCH_SEQUENCES.feed);
export const touchFrameSeconds = (kind) => TOUCH_SECONDS[kind] / sequenceOf(kind).length;
/** The seconds into a `kind` moment its sequence first shows `shot`. */
const when = (kind, shot) => sequenceOf(kind).indexOf(shot) * touchFrameSeconds(kind);
/** The bite: the food is gone from the palm as the jaw closes on it (the first shot without it). */
export const touchBite = (kind) => when(kind, 'feed-6');
/** The chewing clip's first chew lands as the jaw first closes after the bite (tools/horseSfx.mjs chew's knock). */
const CHEW_LEAD = 0.02;
/** Each moment's cues: [seconds in, clip]. A pet's nicker as it turns its head in. */
export const TOUCH_CUES = Object.freeze({
  pet: Object.freeze([[when('pet', 'pet-2'), HORSE_SFX.nicker]]),
  apple: Object.freeze([
    [touchBite('apple'), HORSE_SFX.bite],
    [when('apple', 'feed-7') - CHEW_LEAD, HORSE_SFX.chew],
  ]),
  oats: Object.freeze([[when('oats', 'feed-7') - CHEW_LEAD, HORSE_SFX.chew]]),
});
/** The neigh's pitch and share of the volume a pet takes with the port's own sounds off. */
const DFU_PET = Object.freeze({ pitch: 0.7, gain: 0.35 });
/** The moment ends when the look turns this far (radians) or the player moves this far (m) from where it began. */
export const TOUCH_LEAVE = Object.freeze({ turn: 0.4, walk: 0.5 });

/**
 * The close-up's frame at `seconds` into a `kind` moment: its shot, as its sequence plays, each shot an equal share of
 * the moment, and the layers drawn over the horse: my hand (null where it is off the screen) and the food on my palm
 * (null for a pet, and once eaten).
 */
export function touchFrameAt(kind, seconds) {
  const seq = sequenceOf(kind);
  const shot = seq[Math.max(0, Math.min(seq.length - 1, Math.floor(seconds / touchFrameSeconds(kind))))];
  return {
    horse: shot,
    hand: TOUCH_HAND_SHOTS.includes(shot) ? shot : null,
    food: kind !== 'pet' && TOUCH_FOOD_SHOTS.includes(shot) ? `${kind}_${shot}` : null,
  };
}

/** The touch's hand of a set (none: the leather glove), each shot named: [name, file]; and each food's. */
const touchFists = (set) => TOUCH_HAND_SHOTS.map((shot) => [shot, touchHandFile(shot, set)]);
const touchFoods = () =>
  TOUCH_FOODS.flatMap((kind) => TOUCH_FOOD_SHOTS.map((shot) => [`${kind}_${shot}`, touchFoodFile(kind, shot)]));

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
    wantArmour = /** @type {any} */ (undefined),
    askedArt = 0,
    askedHands = 0,
    from = /** @type {{ id: number, yaw: number, pos: number[] | null } | null} */ (null);
  const letGo = (old) => evictRideArt(renderer, old);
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
    if (armour === wantArmour) return; // the frame before's armour: its key is the one wanted
    wantArmour = armour;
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
      const rectOf = (pic) => ({
        x: canvas.width / 2 - pic.width * 0.4 * scaleY,
        y: canvas.height - pic.height * scaleY,
        w: pic.width * 0.8 * scaleY,
        h: pic.height * scaleY,
      });
      renderer.drawScreenQuad(art.shots[frame.horse], rectOf(TOUCH_CANVAS), undefined, tint);
      const over = rectOf(TOUCH_HANDS_CANVAS);
      if (frame.hand && hands.fists[frame.hand])
        renderer.drawScreenQuad(hands.fists[frame.hand], over, undefined, tint);
      if (frame.food && hands.reins[frame.food])
        renderer.drawScreenQuad(hands.reins[frame.food], over, undefined, tint);
      noteTouchShown(true);
      return true;
    },
    /** Tests only: the frames as loaded. */
    art: () => ({ art, hands }),
  };
}
