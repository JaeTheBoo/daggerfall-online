// @ts-check
// A forged foe's own moves in play (systems/studioArt/forgeMoves.js): it breathes standing, gives a war cry the first
// time it moves on its target (still while it cries), runs while it pursues, parries a blow of the player's that misses
// it, and swings every second blow with the owner's blow for its hold, the strokes in turn, where its look draws it,
// else the older attack. Daggerfall Unity's foes have none of these; this is the port's own. A move stands in for the
// class records' frames only where the studio draws it and its pictures are loaded, never where the player's own art
// or a mod draws the class archive (forgeYields.js). An attack keeps the swing's timing, its strike frame on the blow;
// a blow runs on the swing's clock. A swing of two blows stays the class's. A hurt or a cast cuts a move.
import { BLOW_STROKES, CLASS_HOLD, FORGE_MOVES, blowDrawn, blowFrameAt, blowSlot, forgeMovesArchive, forgeMoveView, hasForgeMove, ownMovesOf } from '../../systems/studioArt/forgeMoves.js';
import { registerAttackResolutionListener } from '../../combat/formulas.js';
import { vendorTextureStandIn } from '../../systems/textureReplacement.js';
import { dressedLookOf } from '../../systems/studioArt/forgeDressed.js';
import { ownArtCovers } from '../../systems/studioArt/forgeYields.js';
import { onForgeRecycled } from '../../systems/studioArt/forgeRecycle.js';
import LOOKS from '../../systems/studioArt/forgeLooks.json' with { type: 'json' };

/** Each own move's frames (tools/sprite-forge/poses.py OWN) and its pace, frames a second. */
export const OWN_MOVES = Object.freeze({
  parry: Object.freeze({ frames: 3, fps: 8 }),
  warcry: Object.freeze({ frames: 4, fps: 5 }),
  breathe: Object.freeze({ frames: 4, fps: 3 }),
  run: Object.freeze({ frames: 4, fps: 8 }),   // the walk's frame time halved, as a running player's (speedMod)
});

/** Whether a drawn foe pursues its target: moving with its give-up timer running (enemyMotor.js), the law the
 *  Morrowind bodies run by (characters/foeBodies.js). @param {any} foe */
export const foePursues = (foe) => !!foe?.ai?.moving && foe.ai.giveUpTimer > 0;
/** Each attack's frames (tools/sprite-forge/attacks.py ATTACKS), laid over the class swing's own timing. */
export const OWN_ATTACKS = Object.freeze({ thrust: 6, chop: 6, swing2h: 6 });
/** The frame of each attack where the weapon meets its target: the lunge's reach, the chop's fall, the sweep's pass. */
export const OWN_STRIKE = Object.freeze({ thrust: 3, chop: 3, swing2h: 3 });

/**
 * The own attack's frame while a class swing plays `seq` (its frames, -1 the blow) up to `iter`. The frames before the
 * blow run up to the strike frame and the rest run out after it, so the weapon meets the target as the blow lands.
 * Null for a swing with no blow or more than one: one stroke cannot land two.
 * @param {ReadonlyArray<number> | null | undefined} seq @param {number} iter @param {keyof typeof OWN_ATTACKS} attack
 */
export function ownAttackFrame(seq, iter, attack) {
  const all = seq ?? [];
  const marks = all.reduce((n, step) => n + (step === -1 ? 1 : 0), 0);
  if (marks !== 1) return null;
  const shown = all.filter((step) => step !== -1).length;
  const blow = all.indexOf(-1);   // the frames shown before the blow; the next one is shown as it lands
  const seen = Math.max(0, all.slice(0, Math.max(1, iter)).filter((step) => step !== -1).length - 1);
  const strike = OWN_STRIKE[attack], last = OWN_ATTACKS[attack] - 1;
  if (seen <= blow) return blow > 0 ? Math.round((seen / blow) * strike) : strike;
  const after = Math.max(1, shown - 1 - blow);
  return Math.min(last, strike + Math.round(((seen - blow) / after) * (last - strike)));
}

/**
 * A blow's frame while a class swing plays `seq` (its frames, -1 the blow) up to `iter`, `share` of its next step run:
 * on the swing's own clock, its frames before the landing one up to the blow, the landing frame as the blow lands, the
 * rest over the swing's steps after it, so all its frames play in the swing's time. Null for a swing with no blow or
 * more than one. @param {ReadonlyArray<number> | null | undefined} seq @param {number} iter @param {number} share
 */
export function blowSwingFrame(seq, iter, share) {
  const all = seq ?? [];
  if (all.reduce((n, step) => n + (step === -1 ? 1 : 0), 0) !== 1) return null;
  const shown = all.filter((step) => step !== -1).length;
  const blow = all.indexOf(-1);
  const seen = Math.max(0, all.slice(0, Math.max(1, iter)).filter((step) => step !== -1).length - 1);
  return blowFrameAt(seen + Math.min(1, Math.max(0, share)), blow, Math.max(1, shown - blow));
}

/** How far the class swing's next step has run, 0 to 1 (MobileUnit's fps clock): a held swing's raised arm stands just
 *  short of its blow (TELL2), and its follow-through where it stands (TELL4). @param {any} mobile */
export function swingShare(mobile) {
  if (mobile._underHold && mobile._hold === true) return 0.999;
  if (mobile._heldSwing && mobile._struck && mobile._hold === 'spent') return 0;
  return mobile._stepEvery > 0 ? Math.min(1, Math.max(0, (mobile._timer ?? 0) / mobile._stepEvery)) : 0;
}

/** The forge's own attack a held weapon swings with: a blade thrusts, a haft chops, a long haft swings two-handed.
 *  @param {string | null | undefined} weapon a look's (a class's `axe`/`sword`/`staff`, a dressed look's layer) */
export function attackOfWeapon(weapon) {
  const kind = String(weapon ?? '').split('_')[0];
  if (kind === 'sword' || kind === 'dagger') return 'thrust';
  if (kind === 'axe' || kind === 'mace' || kind === 'flail' || kind === 'warhammer') return 'chop';
  if (kind === 'battleaxe' || kind === 'staff' || kind === 'greatsword') return 'swing2h';
  return null;
}

/** The weapon a look drawn from `archive` holds: a dressed look's own, else its class look's. @param {number} archive */
const weaponOf = (archive) => dressedLookOf(archive)?.weapon ?? /** @type {any} */ (LOOKS).looks?.[archive]?.weapon ?? null;
/** The look drawn from `archive`: a dressed look, else its class look. @param {number} archive */
const lookOf = (archive) => dressedLookOf(archive) ?? /** @type {any} */ (LOOKS).looks?.[archive] ?? null;
/** The own records' move of stroke `stroke` a look drawn from `archive` swings where its own records draw the blow of
 *  its hold: a dressed look's own, a class look's class weapon's. Null where the thrust stands in for it.
 *  @param {number} archive @param {string} stroke */
export function foeBlowOf(archive, stroke) {
  const look = lookOf(archive);
  const hold = dressedLookOf(archive) ? look?.hold : CLASS_HOLD[/** @type {'sword'} */ (look?.weapon)];
  return hold && blowDrawn({ ...look, hold }, stroke) ? blowSlot(stroke) : null;
}
/** The strokes' own records' moves. */
const BLOW_SLOTS = new Set(BLOW_STROKES.map(blowSlot));
/** The own records `archive`'s pictures number: a beast's (no class look) its own. @param {number} archive */
const movesOf = (archive) => ownMovesOf(archive, (base) => !(/** @type {any} */ (LOOKS).looks?.[base]));

const nowMs = () => globalThis.performance?.now?.() ?? Date.now();

/** @type {WeakMap<object, any>} each drawn foe's mobile, by its entity (a missed blow names the entity) */
const _mobileOf = new WeakMap();
/** @type {Map<number, any>} each own archive's stand-in, read once */
const _standIns = new Map();
onForgeRecycled((archive) => _standIns.delete(archive));   // a dressed look's own archive given to another look is measured again

/** An own archive's pictures, once measured: their sizes stand in for a TextureFile's. @param {number} archive */
function ownTexture(archive) {
  let standIn = _standIns.get(archive);
  if (!standIn) _standIns.set(archive, (standIn = vendorTextureStandIn(archive)));
  return standIn.recordCount > FORGE_MOVES.breathe && standIn.getSize(FORGE_MOVES.breathe).width > 1 ? standIn : null;
}

/** Whether an own archive's pictures hold `move` (an attack past the first own moves), and a dressed look's run is a
 *  run: a gun's reload follows its class moves where a class look's run stands. @param {any} tex @param {string} move
 *  @param {number} base */
const holds = (tex, move, base) => {
  const moves = movesOf(base);
  return tex.recordCount > moves[/** @type {'run'} */ (move)] + 4 &&
    (move !== 'run' || ((rec) => rec?.as ?? rec?.anim ?? 'run')(dressedLookOf(base)?.own?.[moves.run]) === 'run');
};

/** Starts `move` once on `mobile` at `now` (ms); a war cry holds the foe still while it plays (MobileUnit ownHoldUntil).
 *  @param {any} mobile @param {'parry' | 'warcry'} move */
export function playOwnMove(mobile, move, now = nowMs()) {
  const clip = OWN_MOVES[move];
  if (!mobile || !clip) return;
  const until = now + (clip.frames / clip.fps) * 1000;
  mobile.ownMove = { move, at: now, until };
  if (move === 'warcry') mobile.ownHoldUntil = until;
}

/**
 * The frame a forged foe draws this update: its own move where one plays, its breathing while it stands, its run while
 * it pursues, else the class records' (`out`, MobileUnit.update's), unchanged. Lays the batch's archive on the own
 * archive while a move plays and back after; a move's frame carries its own pictures' sizes (`tex`).
 * @param {any} foe a drawn foe ({ mobile, batch, entity }) @param {any} out @param {ReadonlyArray<any>} worn the studio's
 * pictures (studioArt.js studioPaints) @param {number} [now] ms @param {(archive: number) => any} [texOf] an own
 * archive's pictures once measured, else null
 */
export function ownMoveFrame(foe, out, worn, now = nowMs(), texOf = ownTexture) {
  const mobile = foe?.mobile, batch = foe?.batch;
  if (!mobile || !batch || !out) return out;
  const base = foe._ownArchive != null && batch.archive === foe._ownArchive ? foe._ownBase : batch.archive;
  foe._ownBase = base;
  batch.archive = base;
  if (foe.entity) _mobileOf.set(foe.entity, mobile);
  const own = forgeMovesArchive(base), moves = movesOf(base);
  const tex = own == null || ownArtCovers(base) || !hasForgeMove(base, 'breathe', worn, moves) ? null : texOf(own);
  if (!tex) return out;
  const state = mobile.state;
  const swingBegins = state === 'attack' && mobile.ownLastState !== 'attack';
  mobile.ownLastState = state;
  if (state === 'attack') {   // every second swing the forge's own attack, over the class swing's own timing
    mobile.ownMove = null;
    if (swingBegins) {
      mobile.ownSwings = (mobile.ownSwings ?? 0) + 1;
      const forge = mobile.ownSwings % 2 === 0;   // every second swing the forge's own, its strokes in turn
      const stroke = forge ? BLOW_STROKES[(mobile.ownSwings / 2 - 1) % BLOW_STROKES.length] : null;
      const blow = stroke && foeBlowOf(base, stroke);   // the blow where its look draws it, else the older attack
      const attack = blow && hasForgeMove(base, blow, worn, moves) && holds(tex, blow, base) ? blow : attackOfWeapon(weaponOf(base));
      const lands = attack != null && ownAttackFrame(mobile._attackFrames, 1, 'thrust') != null;
      mobile.ownSwing = forge && lands && hasForgeMove(base, attack, worn, moves) && holds(tex, attack, base) ? attack : null;
    }
    const attack = mobile.ownSwing;
    if (!attack) return out;
    const frame = BLOW_SLOTS.has(attack)
      ? blowSwingFrame(mobile._attackFrames, mobile._iter ?? 1, swingShare(mobile))
      : ownAttackFrame(mobile._attackFrames, mobile._iter ?? 1, attack);
    if (frame == null) return out;
    const { record, flip } = forgeMoveView(attack, mobile.orientation ?? 0, moves);
    batch.archive = foe._ownArchive = own;
    return { record, frame, flip, tex };
  }
  if (state !== 'idle' && state !== 'move') {
    mobile.ownMove = null;
    return out;
  }
  if (!mobile.ownEngaged && state === 'move') {   // the first move on its target: the war cry
    mobile.ownEngaged = true;
    if (hasForgeMove(base, 'warcry', worn, moves)) playOwnMove(mobile, 'warcry', now);
  }
  let move = null, frame = 0;
  const playing = mobile.ownMove;
  if (playing && now < playing.until && hasForgeMove(base, playing.move, worn, moves)) {
    move = playing.move;
    frame = Math.floor(((now - playing.at) / 1000) * OWN_MOVES[/** @type {'parry'} */ (move)].fps);
  } else {
    mobile.ownMove = null;
    const runs = state === 'move' && foePursues(foe) && hasForgeMove(base, 'run', worn, moves) && holds(tex, 'run', base);
    if (state !== 'idle' && !runs) return out;
    move = runs ? 'run' : 'breathe';
    frame = Math.floor((now / 1000) * OWN_MOVES[move].fps);
  }
  const { record, flip } = forgeMoveView(/** @type {string} */ (move), mobile.orientation ?? 0, moves);
  // a record's own frames where its pictures say (a were-creature's gallop has six), else the move's own count
  const n = tex.getFrameCount?.(record) > 0 ? tex.getFrameCount(record) : OWN_MOVES[/** @type {'parry'} */ (move)].frames;
  batch.archive = foe._ownArchive = own;
  return { record, frame: move === 'breathe' || move === 'run' ? frame % n : Math.min(frame, n - 1), flip, tex };
}

/** A missed blow of the player's at a drawn foe standing or moving: it parries. */
registerAttackResolutionListener('foeOwnMoves', (resolution) => {
  if (!resolution?.attacker?.isPlayer || resolution.attacker.peer || resolution.hit || !resolution.target) return;
  const mobile = _mobileOf.get(resolution.target);
  if (mobile && (mobile.state === 'idle' || mobile.state === 'move')) playOwnMove(mobile, 'parry');
});

/** Forget the stand-ins read (tests, and a studio installed again). */
export function _resetOwnMoves() {
  _standIns.clear();
}
