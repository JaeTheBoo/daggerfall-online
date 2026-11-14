// @ts-check
// A forged foe's own moves in play (systems/studioArt/forgeMoves.js): it breathes while it stands, gives a war cry the
// first time it moves on its target (standing still while it cries), runs while it pursues, parries a blow of the
// player's that misses it, and swings every second blow with the forge's own attack for its weapon. Daggerfall Unity's
// foes have none of these; this is the port's own. A move stands in for the frames the class records would draw, only
// where the studio draws it and its pictures are loaded, and never where the player's own art or a mod draws the class
// archive (forgeYields.js). An attack's timing stays the class swing's, so its blow lands as before; a hurt or a cast
// cuts a move. The fall is the corpse's (scenes/corpseMarker.js).
import { FORGE_MOVES, forgeMovesArchive, forgeMoveView, hasForgeMove } from '../../systems/studioArt/forgeMoves.js';
import { registerAttackResolutionListener } from '../../combat/formulas.js';
import { vendorTextureStandIn } from '../../systems/textureReplacement.js';
import { dressedLookOf } from '../../systems/studioArt/forgeDressed.js';
import { ownArtCovers } from '../../systems/studioArt/forgeYields.js';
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

const nowMs = () => globalThis.performance?.now?.() ?? Date.now();

/** @type {WeakMap<object, any>} each drawn foe's mobile, by its entity (a missed blow names the entity) */
const _mobileOf = new WeakMap();
/** @type {Map<number, any>} each own archive's stand-in, read once */
const _standIns = new Map();

/** An own archive's pictures, once measured: their sizes stand in for a TextureFile's. @param {number} archive */
function ownTexture(archive) {
  let standIn = _standIns.get(archive);
  if (!standIn) _standIns.set(archive, (standIn = vendorTextureStandIn(archive)));
  return standIn.recordCount > FORGE_MOVES.breathe && standIn.getSize(FORGE_MOVES.breathe).width > 1 ? standIn : null;
}

/** Whether an own archive's pictures hold `move` (an attack past the first own moves), and a dressed look's run is a
 *  run: a gun's reload follows its class moves where a class look's run stands. @param {any} tex @param {string} move
 *  @param {number} base */
const holds = (tex, move, base) => tex.recordCount > FORGE_MOVES[/** @type {'death'} */ (move)] + 4 &&
  (move !== 'run' || (dressedLookOf(base)?.own?.[FORGE_MOVES.run]?.anim ?? 'run') === 'run');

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
  const own = forgeMovesArchive(base);
  const tex = own == null || ownArtCovers(base) || !hasForgeMove(base, 'breathe', worn) ? null : texOf(own);
  if (!tex) return out;
  const state = mobile.state;
  const swingBegins = state === 'attack' && mobile.ownLastState !== 'attack';
  mobile.ownLastState = state;
  if (state === 'attack') {   // every second swing the forge's own attack, over the class swing's own timing
    mobile.ownMove = null;
    if (swingBegins) {
      mobile.ownSwings = (mobile.ownSwings ?? 0) + 1;
      const attack = attackOfWeapon(weaponOf(base));
      mobile.ownSwing = mobile.ownSwings % 2 === 0 && attack && hasForgeMove(base, attack, worn) && holds(tex, attack, base) ? attack : null;
    }
    const attack = mobile.ownSwing;
    if (!attack) return out;
    const steps = mobile._attackFrames?.length ?? 1;
    const done = steps > 1 ? Math.min(1, Math.max(0, ((mobile._iter ?? 1) - 1) / (steps - 1))) : 0;
    const { record, flip } = forgeMoveView(attack, mobile.orientation ?? 0);
    batch.archive = foe._ownArchive = own;
    return { record, frame: Math.round(done * (OWN_ATTACKS[/** @type {'thrust'} */ (attack)] - 1)), flip, tex };
  }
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
    const runs = state === 'move' && foePursues(foe) && hasForgeMove(base, 'run', worn) && holds(tex, 'run', base);
    if (state !== 'idle' && !runs) return out;
    move = runs ? 'run' : 'breathe';
    frame = Math.floor((now / 1000) * OWN_MOVES[move].fps);
  }
  const n = OWN_MOVES[/** @type {'parry'} */ (move)].frames;
  const { record, flip } = forgeMoveView(/** @type {string} */ (move), mobile.orientation ?? 0);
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
