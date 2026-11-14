// The lantern at the waist of an Eye of the Beholder sprite: the local body's (eotbBody.js) and every other player's
// drawn as the set they chose (net/peer/peerRiders.js). Both hang it through this one module, so they never differ:
// which views show it (`lanternSeen`), its picture (`loadLanternArt`, `createLanternArt`), where it hangs and which
// picture of it is drawn (`hangSpriteLantern`), its swing (`stepSpriteLantern`) and its batch (`mintSpriteLantern`).
// Whether it hangs at all and its light are each owner's: only the local player's lantern lights the scene.
//
// Allocation-free once minted: every function writes into the state object it is handed, and takes numbers, not
// option bags, so the per-frame paths build nothing.

import { ORIENTATIONS, RECORD_OFFSETS } from './eotbBillboard.js';
import {
  createLanternSwing,
  stepLanternSwing,
  lanternSwingDown,
  HIP_LANTERN_HEIGHT,
} from '../../systems/lanternSwing.js';
import { LANTERN_TEMPLATE } from '../../systems/playerTorch.js';
import { templateByIndex } from '../../systems/item/itemTemplates.js';
import { wrapAngle } from '../../world/mat4.js'; // the one angle wrap

/** The forge's sheet of the lantern (tools/sprite-forge/lanternpics.py): a row a view the lantern shows from (the
 *  sprite's views 0 to 4, round its right side), a column a swing of its foot toward the eye in degrees, drawn at
 *  `pxPerMetre`. */
export const LANTERN_SHEET = Object.freeze({
  views: 5,
  tilts: Object.freeze([-30, -15, 0, 15, 30]),
  pxPerMetre: 128,
});

/** The sheet's row for the sprite drawn from `orientation`: the view itself, from the eye before the body round its
 *  right side to behind it (0 to 4), where the right hip faces the eye or stands beside the body. -1 from its left
 *  (5, 6, 7), where the body hides that hip, or for anything that is not an orientation. */
export function lanternView(orientation) {
  if (!Number.isInteger(orientation)) return -1;
  const view = ((orientation % ORIENTATIONS) + ORIENTATIONS) % ORIENTATIONS;
  return view < LANTERN_SHEET.views ? view : -1;
}

/** The record of the wheel that shows the sprite's back, straight on (+4; +3 is the back three-quarter). */
export const BACK_RECORD = 4;
/** Whether `orientation` is the view from straight behind the sprite: 4 on the wheel, the one drawing record +4. The
 *  back diagonals (3, 5) are not, nor is anything else, nor anything that is not an orientation. */
export function isRearView(orientation) {
  if (!Number.isInteger(orientation)) return false;
  return RECORD_OFFSETS[((orientation % ORIENTATIONS) + ORIENTATIONS) % ORIENTATIONS] === BACK_RECORD;
}

/** The view the lantern is drawn from, or -1 where it is not. The forge's sheet, drawn from each side, shows it from
 *  every view its hip shows in (`lanternView`). Daggerfall's one picture, the same from every side, shows it from
 *  straight behind alone (`isRearView`). @param {any} art createLanternArt's */
export function lanternSeen(orientation, art) {
  if (art?.forged) return lanternView(orientation);
  return isRearView(orientation) ? 0 : -1;
}

/** The hook, off the sprite: a fraction of the quad's height above its base, the hip's side out along the
 *  facing's right (scaled with the sprite), and a nudge toward the eye so it never shares the body's depth; the
 *  lantern's height the one both bodies hang (systems/lanternSwing.js HIP_LANTERN_HEIGHT). Daggerfall's own
 *  picture, which has no swing toward the eye drawn, is shortened by it down to `minLength`. */
export const HIP_LANTERN_SPRITE = Object.freeze({
  heightFraction: 0.5,
  side: 0.2,
  towardEye: 0.06,
  height: HIP_LANTERN_HEIGHT,
  minLength: 0.6,
});
/** The right hip's place among a forge frame's points (render/armoryPose.js POSE_POINTS, four floats each). */
export const FORGE_HIP_POINT = 12;
/** The hook's height over the quad's base (m) on a forge picture: its right hip as the forge posed this frame
 *  (forgePoints.js). A dressed picture's canvas grows over a raised weapon, so half its height is not the hip. Null
 *  where the frame has no points. @param {any} forge a frame's points ({ src: { pts, h, mpp } }) */
export function forgeHipUp(forge) {
  const src = forge?.src;
  if (!src?.pts || !(src.mpp > 0) || !(src.h > 0)) return null;
  const y = src.pts[FORGE_HIP_POINT * 4 + 1];
  return Number.isFinite(y) ? (src.h - y) * src.mpp : null;
}

/** The renderer's key for the picture: its own, so no world flat of the same record is ever replaced by it. */
export const LANTERN_ART_KEY = 'htwaist-lantern';

/** The forge's sheet cut into its cells, each color32 (row 0 the bottom), record `row * tilts + column`, and the ring
 *  each hangs by: the sheet's `place` is a cell's top-left from it. Null for a sheet of another shape. Pure. */
export function lanternSheetCells(sheet) {
  const cols = LANTERN_SHEET.tilts.length,
    rows = LANTERN_SHEET.views;
  if (!sheet?.data || !sheet.place || sheet.width % cols || sheet.height % rows) return null;
  const cellW = sheet.width / cols,
    cellH = sheet.height / rows;
  const cells = [];
  for (let row = 0; row < rows; row++) {
    for (let col = 0; col < cols; col++) {
      const colors = new Uint8ClampedArray(cellW * cellH * 4);
      for (let y = 0; y < cellH; y++) {
        const from = ((row * cellH + y) * sheet.width + col * cellW) * 4;
        colors.set(sheet.data.subarray(from, from + cellW * 4), (cellH - 1 - y) * cellW * 4);
      }
      cells.push({ width: cellW, height: cellH, colors });
    }
  }
  return { width: cellW, height: cellH, cells, hook: [0 - sheet.place[0], 0 - sheet.place[1]] };
}

/** Daggerfall's picture: the Lantern template's world texture from the player's own ARENA2, palette-mapped and its
 *  0xFF mask cut out (ItemHelper's GetInventoryImage), color32. Null when the data is not there; never throws. */
async function loadDaggerfallLantern() {
  const t = templateByIndex(LANTERN_TEMPLATE);
  const archive = t?.worldTextureArchive,
    record = t?.worldTextureRecord;
  if (!Number.isInteger(archive) || !Number.isInteger(record)) return null;
  try {
    const [{ TextureFile, texName }, { DFPalette }, { changeMask }, { getBytes }] = await Promise.all([
      import('../../formats/textureFile.js'),
      import('../../formats/dfPalette.js'),
      import('../../formats/baseImageFile.js'),
      import('../../scenes/dataSource.js'),
    ]);
    const pal = new DFPalette();
    pal.load(await getBytes('ART_PAL.COL'), 'ART_PAL.COL');
    const file = new TextureFile();
    file.load(await getBytes(texName(archive)), texName(archive), pal);
    return file.getColor32(changeMask(file.getDFBitmap(record, 0)), 0);
  } catch (e) {
    console.warn('[eotb] the lantern picture is unavailable; the lantern at the waist lights without being drawn', e);
    return null;
  }
}

/** The default art door: the forge's sheet of every view and swing (`lanternSheetCells`) where the studio holds it and
 *  its art is on, else Daggerfall's one picture (`{ width, height, colors }`). Null when neither is there; never throws. */
export async function loadLanternArt() {
  try {
    const { forgeArtOn, forgeLanternPicture } = await import('../../systems/studioArt/studioArt.js');
    const sheet = forgeArtOn() ? lanternSheetCells(await forgeLanternPicture()) : null;
    if (sheet) return sheet;
  } catch (e) {
    console.warn("[eotb] the forged lantern would not load; Daggerfall's picture stands in", e);
  }
  return loadDaggerfallLantern();
}

/**
 * One layer's store of the picture: `ensure()` answers `{ w, h, hook, forged }` (a picture's size and the pixel its
 * ring hangs by) once uploaded under LANTERN_ART_KEY, else null - not asked yet (the ask starts it), in flight (asked
 * once, never twice), or failed (not asked again). A forged sheet goes up a record a cell. `getRenderer` is read at
 * the ask and at the landing, so a layer whose renderer arrives later asks then.
 * @param {() => any} getRenderer
 * @param {() => Promise<any>} [load]
 */
export function createLanternArt(getRenderer, load = loadLanternArt) {
  let art; // undefined: not asked; a Promise in flight; { w, h, hook, forged } uploaded; null: none
  return {
    ensure() {
      if (art !== undefined || !getRenderer()) return art && !(art instanceof Promise) ? art : null;
      const p = Promise.resolve()
        .then(() => load())
        .then(
          (img) => {
            const renderer = getRenderer();
            if (!img || !renderer) {
              art = null;
              return;
            }
            const cells = img.cells ?? [img];
            cells.forEach((cell, record) =>
              renderer.uploadTexture(LANTERN_ART_KEY, record, {
                width: cell.width,
                height: cell.height,
                colors: cell.colors,
              }),
            );
            const forged = !!img.cells;
            art = { w: img.width, h: img.height, hook: forged ? img.hook : [img.width / 2, 0], forged };
          },
          () => {
            art = null;
          },
        );
      art = p;
      return null;
    },
  };
}

const REST = Object.freeze(createLanternSwing());

/** One sprite's lantern: its swing, last frame's facing, its batch, and the scratch its placement is written to. */
export function createSpriteLantern() {
  return {
    swing: createLanternSwing(),
    yaw: null, // last frame's facing, for the turn's pull
    motion: { forward: 0, side: 0, yawRate: 0, stride: null }, // what stepLanternSwing is handed
    batch: null,
    batchH: 0, // the billboard, and the full height it was minted at
    list: [], // [batch]: the one-element list drawBillboards takes, kept rather than built
    d: [0, 0, -1],
    hook: [0, 0, 0],
    right: [0, 0, 0],
    up: [0, 0, 0],
    origin: [0, 0, 0],
    mid: [0, 0, 0],
    w: 0,
    h: 0,
    fullH: 0, // the quad as drawn this frame, and at full length
    tilt: 0, // degrees the foot swings toward the eye
    record: 0, // the picture drawn: the forged sheet's cell for the view and the nearest tilt, else Daggerfall's 0
  };
}

/** Plumb and still, the turn forgotten - in place. */
export function restSpriteLantern(l) {
  Object.assign(l.swing, REST);
  l.yaw = null;
  return l;
}

/** The walk clip's phase (0..1) while a walk plays: the frame, plus how far the frame's clock has run. Null when
 *  the sprite is not walking - standing, a one-frame table, or no speed. */
export function spriteStride(moving, speed, frame, timer, tick, frames) {
  if (!moving || !(frames > 1) || !(speed > 0)) return null;
  return (frame + Math.min(1, tick > 0 ? timer / tick : 0)) / frames;
}

/**
 * One frame of the swing off the sprite's own walk: `speed` along its facing (`fx`, `fz` - the facing's unit
 * [x, z]), the facing's turn since last frame, and the walk clip's phase (`spriteStride`).
 */
export function stepSpriteLantern(l, dt, fx, fz, speed, stride) {
  const yaw = Math.atan2(fx, fz);
  const m = l.motion;
  m.yawRate = l.yaw != null && dt > 0 ? wrapAngle(yaw - l.yaw) / dt : 0;
  l.yaw = yaw;
  m.forward = speed || 0;
  m.side = 0;
  m.stride = stride;
  stepLanternSwing(l.swing, dt, m);
  return l;
}

/** The sheet's column nearest a swing of `degrees` toward the eye. */
function nearestTilt(degrees) {
  const tilts = LANTERN_SHEET.tilts;
  let best = 0;
  for (let i = 1; i < tilts.length; i++) if (Math.abs(tilts[i] - degrees) < Math.abs(tilts[best] - degrees)) best = i;
  return best;
}

/**
 * Where the lantern hangs this frame, written into `l`: the hook (up the sprite's quad from its `base` by its height
 * `spriteH`, out along the facing's right, a nudge from the `feet` toward the `eye`), the view plane's right and up
 * tilted by the swing (the camera's right is [cos camYaw, 0, -sin camYaw]), the quad at `scale`, the origin that keeps
 * the picture's ring on the hook, and the lantern's middle. A forged `art` draws the swing toward the eye itself: the
 * picture is its sheet's cell for `view` (lanternView) and the nearest tilt. Daggerfall's is shortened instead.
 */
export function hangSpriteLantern(l, base, spriteH, fx, fz, eye, feet, camYaw, scale, art, view = 0, hipUp = null) {
  const L = HIP_LANTERN_SPRITE;
  const metresPerPx = art.forged ? scale / LANTERN_SHEET.pxPerMetre : (L.height * scale) / art.h;
  const h = art.h * metresPerPx,
    w = art.w * metresPerPx;
  const rx = fz,
    rz = -fx; // right = [cos y, 0, -sin y] for forward [sin y, 0, cos y]
  const ex = eye[0] - feet[0],
    ez = eye[2] - feet[2];
  const el = Math.hypot(ex, ez) || 1;
  const side = L.side * scale;
  const hook = l.hook;
  hook[0] = base[0] + rx * side + (ex / el) * L.towardEye;
  hook[1] = base[1] + (hipUp ?? spriteH * L.heightFraction); // a forge picture's own hip, else the quad's share
  hook[2] = base[2] + rz * side + (ez / el) * L.towardEye;
  // the swing, from the facing frame into the view plane: the tilt in it, and how far it swings toward the eye
  const d = lanternSwingDown(l.swing, l.d);
  const wx = rx * d[0] + fx * d[1],
    wy = d[2],
    wz = rz * d[0] + fz * d[1];
  const crx = Math.cos(camYaw),
    crz = -Math.sin(camYaw);
  const dx = wx * crx + wz * crz;
  const len = Math.hypot(dx, wy);
  const sin = len > 1e-6 ? dx / len : 0,
    cos = len > 1e-6 ? -wy / len : 1;
  const right = l.right,
    up = l.up;
  right[0] = crx * cos;
  right[1] = sin;
  right[2] = crz * cos;
  up[0] = -crx * sin;
  up[1] = cos;
  up[2] = -crz * sin;
  l.tilt = (Math.atan2((wx * ex + wz * ez) / el, len) * 180) / Math.PI;
  const shown = art.forged ? 1 : Math.max(L.minLength, Math.min(1, len));
  l.record = art.forged ? Math.max(0, view) * LANTERN_SHEET.tilts.length + nearestTilt(l.tilt) : 0;
  const drawnH = h * shown;
  l.w = w;
  l.h = drawnH;
  l.fullH = h;
  // the ring's pixel on the hook: the quad's foot is that far below it, and its middle that far across
  const above = (art.hook?.[1] ?? 0) * metresPerPx * shown,
    across = (art.w / 2 - (art.hook?.[0] ?? art.w / 2)) * metresPerPx;
  const hang = L.height * scale * (art.forged ? len : shown) * 0.5;
  for (let i = 0; i < 3; i++) {
    l.origin[i] = hook[i] + up[i] * (above - drawnH) + right[i] * across;
    l.mid[i] = hook[i] - up[i] * hang;
  }
  return l;
}

/** The batch, placed where `hangSpriteLantern` put it and drawing the picture it chose: minted at the full height the
 *  first time it is drawn, and again (the old one freed) when the scale moves that height. Answers the batch;
 *  `l.list` is `[batch]`. */
export function mintSpriteLantern(l, renderer) {
  if (l.batch && l.batchH !== l.fullH) dropSpriteLantern(l, renderer);
  if (!l.batch) {
    l.batch = renderer.createBillboardBatch(LANTERN_ART_KEY, l.record, { w: l.w, h: l.fullH }, [[0, 0, 0]]);
    l.batch.origin = [0, 0, 0];
    l.batchH = l.fullH;
    l.list[0] = l.batch;
  }
  const b = l.batch;
  b.record = l.record;
  b.size.w = l.w;
  b.size.h = l.h;
  b.origin[0] = l.origin[0];
  b.origin[1] = l.origin[1];
  b.origin[2] = l.origin[2];
  return b;
}

/** The batch freed; the picture stays in the renderer's cache under its key, as every EOTB sprite's does. Safe on
 *  a lantern never drawn. */
export function dropSpriteLantern(l, renderer) {
  if (!l?.batch) return;
  renderer?.destroyBillboardBatch?.(l.batch);
  l.batch = null;
  l.list.length = 0;
}
