// How the crossbow handles in first person: the pistol lane's row (combat/gun/gunFeel.js PISTOLET_FEEL is the shape,
// read field for field by combat/gun/pistolLane.js and the rig), with the crossbow's own numbers. Its frames draw their
// own reload - lowered to span the prod and back up loaded - so it lowers by nothing more while it reloads, and it has
// no muzzle flash. Its sounds are Daggerfall's own, from the player's data: the bow's loose and its equip.
import { SOUND } from '../systems/soundClips.js';
import { crossbowMetal } from '../characters/crossbowIds.js'; // the icon's and the doll's mapping, so all agree

/** The crossbow's clips: the loose (the hit frame), the prod spanned (the reload's start) and the bolt laid (its end). */
export const CROSSBOW_SFX = Object.freeze({ fire: SOUND.ArrowShoot, open: SOUND.EquipBow, close: SOUND.EquipShortBlade });

/** One strip a metal, seven cells side by side: the rest, then the cycle that follows it. Each cell is the owner's
 *  frame (`frameW` x `frameH`, at its top-left) with the stock rendered on past its right and bottom edges, so a bob or
 *  a slide never shows where the frame was cut. */
export const CROSSBOW_STRIP = Object.freeze({ frames: 7, cellW: 282, cellH: 204, frameW: 218, frameH: 156, dir: 'art/crossbow' });

const STRIP_METALS = Object.freeze(['iron', 'steel', 'silver', 'elven', 'dwarven', 'mithril']);
/** A crossbow's metal by the material ladder's index (the six it is made in): one it was never made in is drawn as the
 *  finest it is made in, as its icon and the doll draw it (crossbowMetal). */
export const crossbowMetalName = (material) => STRIP_METALS[crossbowMetal(material)];
/** The strip's file for a metal. A pair's strip is its own: the same cycle and cells, the crossbow rendered farther off
 *  and across, so each stays in its own half of the screen. */
export const crossbowStripFile = (material, pair = false) =>
  `${CROSSBOW_STRIP.dir}/crossbow-${crossbowMetalName(material)}${pair ? '-pair' : ''}.png`;

export const CROSSBOW_FEEL = Object.freeze({
  scale: 1, // the owner's frames are drawn at Daggerfall's own scale: a design pixel each
  raise: 0,
  offset: 0,
  frames: CROSSBOW_STRIP.frames, // the cycle: raised, loosed, the string forward, lowered, spanned low, spanned, raised loaded
  fps: 7, // a second from the loose to the bolt laid again
  reloadMs: 600, // and the rest held, loaded, before the next can be loosed
  hitFrame: 1, // the loose: the bolt leaves on the cycle's second frame
  kick: 1.5,
  back: 0,
  stiff: 400,
  damp: 36,
  shake: 6,
  shakeRot: 0.8,
  shakeFreq: 40,
  shakeDecay: 6,
  roomShake: 0,
  sfxVolume: 1,
  sfxVary: 0.12,
  sfx: CROSSBOW_SFX,
  hiddenTarget: Object.freeze([0, 0]), // the frames lower it themselves
  sheathTarget: Object.freeze([0, 1]),
  flashLight: 0, // no flash: a crossbow lights no room
  flashGain: 0,
  flashRange: 0,
  alphaCut: 128, // the screen quad's 0.5
  boltTip: Object.freeze({ x: 109, y: 92 }), // where the laid bolt's head sits on the rest frame, in its own pixels
  pairBoltTip: Object.freeze({ x: 120, y: 98 }), // and on the pair's rest frame
  widget: Object.freeze({
    'Offset.Speed': 1,
    'Bob.Length': 146,
    'Bob.SizeX': 1,
    'Bob.SizeY': 0.7,
    'Bob.SpeedMove': 1,
    'Bob.SpeedState': 1,
    'Bob.Shape': 0,
    'Bob.BobWhileIdle': true,
    'Inertia.Scale': 1, // half the Pistolet's slide: a crossbow is a bigger thing to swing
    'Inertia.Speed': 2,
    'Inertia.ForwardDepth': 0,
    'Inertia.ForwardSpeed': 1,
  }),
});
