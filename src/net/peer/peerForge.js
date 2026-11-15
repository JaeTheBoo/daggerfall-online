// @ts-check
// A CLASS SPRITE THE FORGE DREW: its weapon's glow and its body's points. A peer seen as its class sprite
// (remotePlayers.js _syncMobilePeer) stands in a forge picture when its class archive is one the forge draws. The forge
// knows which of the picture's pixels its weapon is (forgeHeld.js), so the weapon glow outlines that weapon alone, as
// a worn-armour walker's does (eotbGlow.js heldGlowRecord). It knows where each body point stands (forgePoints.js), so
// the Aura Armory's pieces and the cape sit on the picture in every view (armoryPose.js poseFromForge), not at the
// rest pose. remotePlayers wires it: one call a peer drawn, one a frame.
import { isForgeArchive, forgeFramePoints } from '../../systems/studioArt/forgePoints.js';
import { heldKept } from '../../systems/studioArt/forgeHeld.js';
import { peerWeaponGlow, createSpriteGlow, setSpriteGlow, heldGlowPx, heldGlowRecord, HELD_SUFFIX } from '../../player/eyeOfTheBeholder/eotbGlow.js';
import { peerWeaponOf } from './peerBodies.js';
import { gatherActOf } from './peerGather.js';
import { onForgeRecycled } from '../../systems/studioArt/forgeRecycle.js';

/** The record suffix of a mirrored frame's weapon picture: the glow's quad has no mirror, so its mask is mirrored. */
export const HELD_MIRROR_SUFFIX = '#wm';
const WORLD_UP = Object.freeze([0, 1, 0]);

/** The billboard's right as `eye` sees `at` (a camera-facing card's: the view's right, level), into `o`. Pure but for `o`. */
export function cardRight(/** @type {ArrayLike<number>} */ at, /** @type {ArrayLike<number>} */ eye, /** @type {number[]} */ out) {
  const aheadX = at[0] - eye[0], aheadZ = at[2] - eye[2], reach = Math.hypot(aheadX, aheadZ);
  if (!(reach > 1e-6)) { out[0] = 1; out[1] = 0; out[2] = 0; return out; }
  out[0] = -aheadZ / reach; out[1] = 0; out[2] = aheadX / reach;
  return out;
}

/**
 * A class sprite's forge layer: `frame(id, entry, peer, eye, veil)` once a peer is placed, with its billboard entry
 * (`archive`, its frame's `frameKeys` { record, frame, rkey, textureKey }, `batch.origin`, `batch.size` - negative wide where
 * mirrored) and its concealed draw, if any (a concealed peer's weapon glows for nobody); `glowsDrawn()`
 * the frame's glows; `poseOf(id)` the forge's points for poseFromForge, at the picture's feet, for a peer placed this
 * frame alone; `frameStart()` once a frame, before them, which lets go of a peer not placed in the last.
 * @param {any} renderer
 */
export function createPeerForge(renderer) {
  /** @type {any[]} */
  const glows = [];
  /** @type {Map<any, any>} each peer's own: its glow, its mask's pictures, its pose's source */
  const peers = new Map();
  /** @type {Map<string, any>} each frame's weapon pixels, mirrored or not (heldGlowPx's), once */
  const masks = new Map();
  let opaque = new Uint32Array(0), tick = 0;
  // an archive given to another look: its old frames' masks are not the new look's
  const stopRecycled = onForgeRecycled((archive) => { for (const key of [...masks.keys()]) if (key.startsWith(`${archive}_`)) masks.delete(key); });

  /** A frame's weapon as the glow outlines it - its pixels, mirrored where it draws mirrored - or null with none. */
  function maskOf(/** @type {number} */ archive, /** @type {number} */ record, /** @type {number} */ frame, /** @type {boolean} */ flip) {
    const key = `${archive}_${record}#${frame}${flip ? 'm' : ''}`;
    if (masks.has(key)) return masks.get(key);
    const kept = heldKept(archive, record, frame);
    if (!kept) return null;   // not built yet: asked again next frame
    const n = kept.width * kept.height;
    if (opaque.length < n) opaque = new Uint32Array(n).fill(0xff808080);   // only its alpha is read (weaponGlowGlsl.js)
    const px = heldGlowPx(opaque, kept.held, kept.width, kept.height, flip, 1);
    const got = px ? { px, w: kept.width, h: kept.height } : null;
    if (masks.size > 512) masks.delete(/** @type {string} */ (masks.keys().next().value));
    masks.set(key, got);
    return got;
  }

  return {
    frameStart() {
      glows.length = 0;
      tick++;
      for (const [id, own] of peers) if (own.tick < tick - 1) peers.delete(id);   // gone, or drawn some other way
    },
    /** One drawn peer this frame: its glow listed where its weapon is drawn and glows, its pose's source kept. */
    frame(/** @type {any} */ id, /** @type {any} */ entry, /** @type {any} */ peer, /** @type {ArrayLike<number>|null} */ eye, veil = null) {
      const archive = entry?.archive, k = entry?.frameKeys;
      if (!isForgeArchive(archive) || !k) { peers.delete(id); return; }
      const own = peers.get(id) ?? { glow: null, right: [1, 0, 0], pose: null, src: null, at: null, tick };
      peers.set(id, own);
      own.tick = tick;
      const size = entry.batch?.size, flip = (size?.w ?? 0) < 0, origin = entry.batch?.origin;
      const quad = renderer?.drawnQuad?.(k.textureKey) ?? null;   // the picture as big as it is drawn, past its record
      const wide = (size?.w ?? 0) * (quad ? quad[0] : 1), high = (size?.h ?? 0) * (quad ? quad[1] : 1);
      own.at = origin;
      const points = forgeFramePoints(archive, k.record, k.frame, wide, flip);   // the frame's, shared: each peer its own copy
      own.pose = points ? Object.assign((own.src ??= {}), points) : null;
      const shown = peer?.shown;
      if (!shown?.wd || gatherActOf(shown) || veil || !origin || !size || !eye) return;   // drawn, in a hand that strikes, seen
      const look = peerWeaponGlow(peerWeaponOf(peer.look, shown), peer.ak ?? null);
      if (!look) return;
      const mask = maskOf(archive, k.record, k.frame, flip);
      if (!mask) return;
      const rec = heldGlowRecord(renderer, archive, k.rkey, mask.px, mask.w, mask.h, flip ? HELD_MIRROR_SUFFIX : HELD_SUFFIX);
      if (!rec) return;   // this frame shows none of it
      cardRight(origin, eye, own.right);
      glows.push(setSpriteGlow(own.glow ??= createSpriteGlow(id), archive, rec, look, origin, own.right, WORLD_UP, Math.abs(wide), high, mask.w, mask.h));
    },
    glowsDrawn: () => glows,
    /** The forge's points of a peer's picture this frame (forgeFramePoints'), its feet `at` - or null. */
    poseOf(/** @type {any} */ id) {
      const own = peers.get(id);
      return own?.pose && own.tick === tick ? { src: own.pose, at: own.at } : null;
    },
    destroy() { glows.length = 0; peers.clear(); masks.clear(); stopRecycled(); },
  };
}
