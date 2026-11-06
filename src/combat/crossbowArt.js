// The crossbow's first-person art: one strip a metal (combat/crossbowFeel.js CROSSBOW_STRIP), the owner's seven frames
// cut to one bit and answered in the Pistolet's shape (combat/gun/pistoletArt.js), so the rig draws one crossbow or a
// pair through the same door (combat/gun/gunViewmodel.js gunFrameRect). Each metal is its own model and colours, so
// nothing here is dyed. Each cell runs on past the frame's own edges, so the anchor is read off the frame alone: the
// crossbow sits where the owner drew it, and what runs on hangs past the screen's corner.

import { contentBox, unionBox } from './gun/gunSheet.js';
import { cropImage, hardenAlpha } from './gun/pistolStrip.js';
import { CROSSBOW_FEEL, CROSSBOW_STRIP, crossbowStripFile } from './crossbowFeel.js';
import { shimmer } from './thunderlockArt.js';
import { decodePng } from '../systems/textureReplacement.js';
import { toScreenOrder } from '../formats/color32Order.js';
import { WEAPON_TYPES, getWeaponAnims } from './fpsWeapon.js';
import { APP_ROOT } from '../systems/appRoot.js';

/** Cell `i` of a decoded strip, copied out and cut to one bit at `cut`. */
export function cutCrossbowCell(strip, i, cut = CROSSBOW_FEEL.alphaCut) {
  const { cellW: w, cellH: h } = CROSSBOW_STRIP;
  const img = cropImage(strip, { x: i * w, y: 0, w, h });
  hardenAlpha(img, cut);
  return img;
}

/**
 * The frames as the game draws them: cut, enchanted when `magic`, cropped to the union of what they hold. `anchor` is
 * the rest frame's box inside the owner's frame alone; `muzzle` is the laid bolt's head in fractions of the union. Null
 * for an empty strip.
 */
export function crossbowFrames(strip, { magic = false, cut = CROSSBOW_FEEL.alphaCut } = {}) {
  const cells = Array.from({ length: CROSSBOW_STRIP.frames }, (_, i) => cutCrossbowCell(strip, i, cut));
  const anchor = contentBox(cropImage(cells[0], { x: 0, y: 0, w: CROSSBOW_STRIP.frameW, h: CROSSBOW_STRIP.frameH }));
  if (!anchor) return null;
  const union = unionBox(cells.map((c) => contentBox(c)));
  const tip = CROSSBOW_FEEL.boltTip;
  return {
    union,
    anchor,
    frames: cells.map((c) => cropImage(magic ? shimmer(c) : c, union)),
    muzzle: { x: (tip.x + 0.5 - union.x) / union.w, y: (tip.y + 0.5 - union.y) / union.h },
  };
}

const stripUrl = (file) => new URL(file, APP_ROOT ?? globalThis.document?.baseURI ?? 'http://localhost/').href;

/**
 * Load one metal's crossbow: the Pistolet's answer (records 0 the idle and 1 the cycle at the anchor's size, `anchor`,
 * `unionBox`, `native`, `muzzle`, `pose`), or null.
 */
export async function loadCrossbowArt(
  renderer,
  { material = 1, magic = false, fetch: fetchStrip = null, decode = decodePng } = {},
) {
  const file = crossbowStripFile(material);
  const bytes = fetchStrip
    ? await fetchStrip(file)
    : await (async () => {
        const r = await fetch(stripUrl(file));
        if (!r.ok) throw new Error(`${file}: ${r.status}`);
        return new Uint8Array(await r.arrayBuffer());
      })();
  const strip = await decode(bytes);
  if (!strip?.width) return null;
  const { union, anchor, frames, muzzle } = crossbowFrames(strip, { magic }) ?? {};
  if (!union) return null;
  const scale = CROSSBOW_FEEL.scale;
  const type = magic ? WEAPON_TYPES.Crossbow_Magic : WEAPON_TYPES.Crossbow;
  const key = `crossbow:${file}${magic ? ':magic' : ''}`;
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
    pose: { widthPct: anchorW / 320, raise: CROSSBOW_FEEL.raise, offset: CROSSBOW_FEEL.offset, pairOffset: -CROSSBOW_FEEL.pairOut / 320 },
  };
}
