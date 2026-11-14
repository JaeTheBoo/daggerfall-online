// @ts-check
// The running arms' forged frames: the first-person forge's punching arm (tools/sprite-forge/specs/RUN.json, posed by
// tools/sprite-forge/fprun.py) through one stride, a frame an eighth of it, the fist's back to the eye. The right arm
// is painted; a hand on the left of the screen is it mirrored, half a stride behind (twoHands.js drawRun). A frame is a
// whole picture in the gauntlets' armour set, or the leather glove's with none, dyed as the fists' frames are. Until
// every frame is in, the running hands draw the fists' jab frame, moved by the pump.

import { snapForgeFrame } from './forgeFrames.js';
import { frameToColor32 } from './fpsWeapon.js';
import { fistRecordLook } from './fistArmour.js';
import { mirrorRect } from './twoHands/handsLaw.js';
import { NATIVE_W, NATIVE_H } from '../ui/native/nativePanel.js';
import { WEAPON_MATERIALS, weaponDyeColor } from '../characters/weapons.js';
import { decodePng } from '../systems/textureReplacement.js';
import { APP_ROOT } from '../systems/appRoot.js';
import { GUILD_SETS } from '../systems/guildSets.js';
import { forgeArtOn } from '../systems/studioArt/studioArt.js';

/** Where the frames are served from. */
export const RUN_FORGE_DIR = 'art/run/';
/** The stride's frames, and their one canvas on the classic 320x200 view as RUN.json lays it: the right arm's place,
 *  its foot on the bottom edge, wide enough for every armour set's frames. */
export const RUN_FRAMES = 8;
export const RUN_CANVAS = Object.freeze({ x: 177, y: 100, width: 105, height: 100 });
/** The fists' record whose armour set the running arm wears: the jab's, a punch (fistArmour.js). */
export const RUN_LOOK_RECORD = 2;

/** Frame `k` of the stride, as served: `set` an armour set's own (`_Iron`), none the leather glove's. */
export const runFrameFile = (k, set = null) => `${RUN_FORGE_DIR}RUN_0-${k}${set ? `_${set}` : ''}.png`;

/** The armour sets the stride is rendered in (fistArmour.js armourSetOf's names), and the guilds' own. */
export const RUN_SETS = Object.freeze(['Leather', 'Chain', 'Iron', 'Steel', 'Silver', 'Elven', 'Dwarven', 'Mithril',
  'Adamantium', 'Ebony', 'Orcish', 'Daedric', ...GUILD_SETS]);

/** Every forged frame of the stride, the leather glove's and each set's, as served. */
export const runForgeFiles = () => [null, ...RUN_SETS].flatMap((set) => Array.from({ length: RUN_FRAMES }, (_, k) => runFrameFile(k, set)));

/** The frame a hand shows at the stride's `phase` (handsLaw.js pumpOf's): the right arm's frame k at k eighths of the
 *  stride, the left half a stride behind. */
export function runFrameAt(phase, hand) {
  const turn = ((Number.isFinite(phase) ? phase : 0) + (hand === 'L' ? Math.PI : 0)) / (2 * Math.PI);
  return ((Math.round(turn * RUN_FRAMES) % RUN_FRAMES) + RUN_FRAMES) % RUN_FRAMES;
}

/** A frame's box on `canvas`: the stride's canvas at the classic view's scale, its foot on the bottom edge above the
 *  HUD's offset as FPSWeapon places a frame, mirrored about the middle for a hand on the left. */
export function runFrameRect(canvas, { left = false, offsetHeight = 0 } = {}) {
  const scaleX = canvas.width / NATIVE_W,
    scaleY = canvas.height / NATIVE_H;
  const w = RUN_CANVAS.width * scaleX,
    height = RUN_CANVAS.height * scaleY;
  const rect = { x: RUN_CANVAS.x * scaleX, y: canvas.height - height - offsetHeight, w, h: height };
  return left ? mirrorRect(rect, canvas.width) : rect;
}

/** A forged frame's bytes, fetched from the build beside the page. */
async function fetchRunFrame(file) {
  const response = await fetch(new URL(file, APP_ROOT ?? globalThis.document?.baseURI ?? 'https://invalid.invalid/').href);
  if (!response.ok) throw new Error(`${file}: ${response.status}`);
  return new Uint8Array(await response.arrayBuffer());
}

/**
 * The running arms in the gauntlets of `armour` (fistArmour.js fistArmourOf): every frame of the set's own, else every
 * frame of the leather glove's, never a mix. Each is snapped to the player's palette and baked with the dye the fists'
 * punch wears: the set's, or the plain frames' (`material`, the fists' atlas's own). All or nothing: null when a frame
 * will not load or is not the canvas's size. `fetchArt` and `decode` are the doors a test comes through.
 * @returns {Promise<{ forged: true, set: string | null, width: number, height: number, frames: any[] } | null>}
 */
export async function loadRunForgeArt(
  palette,
  renderer,
  armour = null,
  { fetchArt = fetchRunFrame, decode = decodePng, material = 0 } = {},
) {
  if (!renderer || !palette) return null;
  const look = armour ? fistRecordLook(armour, RUN_LOOK_RECORD) : null;
  const dye = look ? look.dye : material === WEAPON_MATERIALS.Steel ? null : weaponDyeColor(material);
  const all = (set) =>
    Promise.all(
      Array.from({ length: RUN_FRAMES }, async (_, k) => {
        const file = runFrameFile(k, set);
        const pic = await decode(await fetchArt(file));
        if (pic?.width !== RUN_CANVAS.width || pic?.height !== RUN_CANVAS.height) throw new Error(`${file}: not the canvas's size`);
        return { file, pic };
      }),
    );
  let frames = null;
  for (const set of look ? [look.set, null] : [null]) {
    try {
      frames = { set, pics: await all(set) };
      break;
    } catch (e) {
      if (!set) {
        console.warn('[running hands] the forged arms would not load; the fists stand in', e?.message ?? e);
        return null;
      }
    }
  }
  if (!frames) return null;
  const textures = frames.pics.map(({ file, pic }) =>
    renderer.uploadTexture('img', `fprun:${file}:${dye ?? '-'}`, frameToColor32(snapForgeFrame(pic, palette), palette, dye), { clamp: true }),
  );
  return { forged: true, set: frames.set, width: RUN_CANVAS.width, height: RUN_CANVAS.height, frames: textures };
}

/** The forged running arms laid on the fists' art (`art.run`) once they load, for the running hands to draw. None with
 *  the forge's art off (`on`), nor over fists the player's own frames or a mod's draw (`art.own`, fpsWeapon.js
 *  loadFpsWeaponArt): their jab runs then, as it does without the forge. */
export function attachRunArt(art, palette, renderer, armour, { on = forgeArtOn(), ...opts } = {}) {
  if (!on || art?.own) return Promise.resolve(art);
  return loadRunForgeArt(palette, renderer, armour, opts).then((run) => {
    if (run && art) art.run = run;
    return art;
  });
}
