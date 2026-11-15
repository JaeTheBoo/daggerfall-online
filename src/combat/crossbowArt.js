// The crossbow's first-person art: one strip a metal (combat/crossbowFeel.js CROSSBOW_STRIP), the owner's seven frames
// cut to one bit and answered in the Pistolet's shape (combat/gun/pistoletArt.js), so the rig draws one crossbow or a
// pair through the same door (combat/gun/gunViewmodel.js gunFrameRect). Each metal is its own model and colours, so
// nothing here is dyed. Each cell runs on past the frame's own edges, so the anchor is read off the frame alone: the
// crossbow sits where the owner drew it, and what runs on hangs past the screen's corner. A pair draws each hand from
// the metal's pair strip (`pair`): smaller, and clear of the other hand through the whole cycle.

import { contentBox, unionBox } from './gun/gunSheet.js';
import { cropImage, hardenAlpha } from './gun/pistolStrip.js';
import { CROSSBOW_FEEL, CROSSBOW_STRIP, crossbowStripFile } from './crossbowFeel.js';
import { shimmer } from './thunderlockArt.js';
import { decodePng } from '../systems/textureReplacement.js';
import { toScreenOrder } from '../formats/color32Order.js';
import { WEAPON_TYPES, getWeaponAnims } from './fpsWeapon.js';
import { APP_ROOT } from '../systems/appRoot.js';
import { forgeArtOn } from '../systems/studioArt/studioArt.js'; // the carry at a run is the forge's, with its art on
import { loadCrossbowSprint } from './crossbowSprint.js';

/** Cell `i` of a decoded strip, copied out and cut to one bit at `cut`. */
export function cutCrossbowCell(strip, i, cut = CROSSBOW_FEEL.alphaCut) {
  const { cellW, cellH } = CROSSBOW_STRIP;
  const img = cropImage(strip, { x: i * cellW, y: 0, w: cellW, h: cellH });
  hardenAlpha(img, cut);
  return img;
}

/**
 * The frames as the game draws them: cut, enchanted when `magic`, cropped to the union of what they hold. `anchor` is
 * the rest frame's box inside the owner's frame alone; `muzzle` is the laid bolt's head in fractions of the union. Null
 * for an empty strip.
 */
export function crossbowFrames(strip, { magic = false, cut = CROSSBOW_FEEL.alphaCut, tip = CROSSBOW_FEEL.boltTip } = {}) {
  const cells = Array.from({ length: CROSSBOW_STRIP.frames }, (_, i) => cutCrossbowCell(strip, i, cut));
  const anchor = contentBox(cropImage(cells[0], { x: 0, y: 0, w: CROSSBOW_STRIP.frameW, h: CROSSBOW_STRIP.frameH }));
  if (!anchor) return null;
  const union = unionBox(cells.map((cell) => contentBox(cell)));
  return {
    union,
    anchor,
    frames: cells.map((cell) => cropImage(magic ? shimmer(cell) : cell, union)),
    muzzle: { x: (tip.x + 0.5 - union.x) / union.w, y: (tip.y + 0.5 - union.y) / union.h },
  };
}

const stripUrl = (file) => new URL(file, APP_ROOT ?? globalThis.document?.baseURI ?? 'http://localhost/').href;

/** The rig's answer for one decoded strip: records 0 the idle and 1 the cycle at the anchor's size, `anchor`, `unionBox`,
 *  `native`, `muzzle` and `pose`, the textures uploaded under `key`; null for an empty strip. */
function crossbowArtOf(renderer, strip, { magic, tip, key }) {
  if (!strip?.width) return null;
  const { union, anchor, frames, muzzle } = crossbowFrames(strip, { magic, tip }) ?? {};
  if (!union) return null;
  const scale = CROSSBOW_FEEL.scale;
  const type = magic ? WEAPON_TYPES.Crossbow_Magic : WEAPON_TYPES.Crossbow;
  const textures = frames.map((rgba, i) => renderer.uploadTexture('img', `${key}:${i}`, toScreenOrder(rgba)));
  const anchorW = anchor.w * scale,
    anchorH = anchor.h * scale;
  return {
    weaponType: type,
    anims: getWeaponAnims(type),
    records: [
      { width: anchorW, height: anchorH, frames: [textures[0]] },
      { width: anchorW, height: anchorH, frames: textures },
    ],
    anchor: { x: (anchor.x - union.x) * scale, y: (anchor.y - union.y) * scale, w: anchorW, h: anchorH },
    unionBox: { x: 0, y: 0, w: union.w * scale, h: union.h * scale },
    native: { w: union.w, h: union.h },
    muzzle,
    pose: { widthPct: anchorW / 320, raise: CROSSBOW_FEEL.raise, offset: CROSSBOW_FEEL.offset, designScale: true },
  };
}

/**
 * Load one metal's crossbow: the Pistolet's answer (crossbowArtOf), with `pair` the same answer for a hand of a pair,
 * or null. A pair strip that will not load leaves `pair` null, and a pair draws the one crossbow's art. With the
 * forge's art on (`forge`), one crossbow also carries its `sprint` (crossbowSprint.js), the hands in the gauntlets
 * worn (`hand`, `handDye`, `palette`, as a gun's are).
 */
export async function loadCrossbowArt(
  renderer,
  {
    material = 1,
    magic = false,
    fetch: fetchStrip = null,
    decode = decodePng,
    forge = forgeArtOn(),
    hand = null,
    handDye = null,
    palette = null,
    ask = undefined,
  } = {},
) {
  const load = async (file) => {
    const bytes = fetchStrip
      ? await fetchStrip(file)
      : await (async () => {
          const response = await fetch(stripUrl(file));
          if (!response.ok) throw new Error(`${file}: ${response.status}`);
          return new Uint8Array(await response.arrayBuffer());
        })();
    return decode(bytes);
  };
  const file = crossbowStripFile(material),
    pairFile = crossbowStripFile(material, true);
  const [strip, pairStrip] = await Promise.all([load(file), load(pairFile).catch(() => null)]);
  const one = crossbowArtOf(renderer, strip, { magic, tip: CROSSBOW_FEEL.boltTip, key: `crossbow:${file}${magic ? ':magic' : ''}` });
  if (!one) return null;
  const look = `${magic ? ':magic' : ''}${hand ? `:hand${hand}` : ''}`;
  one.sprint = forge
    ? await loadCrossbowSprint(renderer, {
        material,
        tint: magic ? shimmer : null,
        key: look,
        hand,
        handDye,
        palette,
        ask,
        fetch: fetchStrip,
        decode,
      })
    : null;
  const pair = crossbowArtOf(renderer, pairStrip, { magic, tip: CROSSBOW_FEEL.pairBoltTip, key: `crossbow:${pairFile}${magic ? ':magic' : ''}` });
  return { ...one, pair };
}
