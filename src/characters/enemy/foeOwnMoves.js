// @ts-check
// A forged foe's own moves in play (systems/studioArt/forgeMoves.js): it breathes while it stands, gives a war cry the
// first time it moves on its target (standing still while it cries), and parries a blow of the player's that misses
// it. Daggerfall Unity's foes have none of these; this is the port's own. A move stands in for the frames the class
// records would draw, only where the studio draws the foe's own moves and their pictures are loaded, and an attack, a
// hurt or a cast cuts it. The fall is the corpse's (scenes/corpseMarker.js).
import { FORGE_MOVES, forgeMovesArchive, forgeMoveView, hasForgeMove } from '../../systems/studioArt/forgeMoves.js';
import { registerAttackResolutionListener } from '../../combat/formulas.js';
import { vendorTextureStandIn } from '../../systems/textureReplacement.js';

/** Each own move's frames (tools/sprite-forge/poses.py OWN) and its pace, frames a second. */
export const OWN_MOVES = Object.freeze({
  parry: Object.freeze({ frames: 3, fps: 8 }),
  warcry: Object.freeze({ frames: 4, fps: 5 }),
  breathe: Object.freeze({ frames: 4, fps: 3 }),
});

const nowMs = () => globalThis.performance?.now?.() ?? Date.now();

/** @type {WeakMap<object, any>} each drawn foe's mobile, by its entity (a missed blow names the entity) */
const _mobileOf = new WeakMap();
/** @type {Map<number, any>} each own archive's stand-in, read once */
const _standIns = new Map();

/** An own archive's pictures, once measured: their sizes stand in for a TextureFile's. @param {number} archive */
function ownTexture(archive) {
  let t = _standIns.get(archive);
  if (!t) _standIns.set(archive, (t = vendorTextureStandIn(archive)));
  return t.recordCount > FORGE_MOVES.breathe && t.getSize(FORGE_MOVES.breathe).width > 1 ? t : null;
}

/** Starts `move` once on `mobile` at `now` (ms); a war cry holds the foe still while it plays (MobileUnit ownHoldUntil).
 *  @param {any} mobile @param {'parry' | 'warcry'} move */
export function playOwnMove(mobile, move, now = nowMs()) {
  const m = OWN_MOVES[move];
  if (!mobile || !m) return;
  const until = now + (m.frames / m.fps) * 1000;
  mobile.ownMove = { move, at: now, until };
  if (move === 'warcry') mobile.ownHoldUntil = until;
}

/**
 * The frame a forged foe draws this update: its own move where one plays, its breathing while it stands, else the
 * class records' (`out`, MobileUnit.update's), unchanged. Lays the batch's archive on the own archive while a move
 * plays and back after; a move's frame carries its own pictures' sizes (`tex`).
 * @param {any} f a drawn foe ({ mobile, batch, entity }) @param {any} out @param {ReadonlyArray<any>} worn the studio's
 * pictures (studioArt.js studioPaints) @param {number} [now] ms @param {(archive: number) => any} [texOf] an own
 * archive's pictures once measured, else null
 */
export function ownMoveFrame(f, out, worn, now = nowMs(), texOf = ownTexture) {
  const mobile = f?.mobile, batch = f?.batch;
  if (!mobile || !batch || !out) return out;
  const base = f._ownArchive != null && batch.archive === f._ownArchive ? f._ownBase : batch.archive;
  f._ownBase = base;
  batch.archive = base;
  if (f.entity) _mobileOf.set(f.entity, mobile);
  const own = forgeMovesArchive(base);
  const tex = own == null || !hasForgeMove(base, 'breathe', worn) ? null : texOf(own);
  if (!tex) return out;
  const state = mobile.state;
  if (state !== 'idle' && state !== 'move') {
    mobile.ownMove = null;
    return out;
  }
  if (!mobile.ownEngaged && state === 'move') {   // the first move on its target: the war cry
    mobile.ownEngaged = true;
    if (hasForgeMove(base, 'warcry', worn)) playOwnMove(mobile, 'warcry', now);
  }
  let move = null, frame = 0;
  const playing = mobile.ownMove;
  if (playing && now < playing.until && hasForgeMove(base, playing.move, worn)) {
    move = playing.move;
    frame = Math.floor(((now - playing.at) / 1000) * OWN_MOVES[/** @type {'parry'} */ (move)].fps);
  } else {
    mobile.ownMove = null;
    if (state !== 'idle') return out;
    move = 'breathe';
    frame = Math.floor((now / 1000) * OWN_MOVES.breathe.fps);
  }
  const n = OWN_MOVES[/** @type {'parry'} */ (move)].frames;
  const { record, flip } = forgeMoveView(/** @type {string} */ (move), mobile.orientation ?? 0);
  batch.archive = f._ownArchive = own;
  return { record, frame: move === 'breathe' ? frame % n : Math.min(frame, n - 1), flip, tex };
}

/** A missed blow of the player's at a drawn foe standing or moving: it parries. */
registerAttackResolutionListener('foeOwnMoves', (r) => {
  if (!r?.attacker?.isPlayer || r.attacker.peer || r.hit || !r.target) return;
  const mobile = _mobileOf.get(r.target);
  if (mobile && (mobile.state === 'idle' || mobile.state === 'move')) playOwnMove(mobile, 'parry');
});

/** Forget the stand-ins read (tests, and a studio installed again). */
export function _resetOwnMoves() {
  _standIns.clear();
}
