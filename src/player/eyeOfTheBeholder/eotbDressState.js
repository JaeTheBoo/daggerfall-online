// @ts-check
// THE PLAYER IN THE FORGE'S DRESS, FRAME BY FRAME (eotbDressed.js). Who the forge dresses: the body chosen for the
// Layered Gearing Skin, the hand in use, a pair, the saddle and the horse's coat, the bench. What the sprite shows: the
// weapon worn or drawn, the death, a gun's reload, the body's move (eotbMoves.js), and a moment's flinch when struck,
// as another player's dress flinches (net/peer/peerRiders.js). A leaf the body wires.
import { layeredGenderOf } from './layeredArmor.js';
import { dressLead } from '../../systems/studioArt/forgePersonLook.js';
import { spriteMoveOf } from './eotbMoves.js';
import { torchInHand } from '../../systems/playerTorch.js';
import { forgeArtOn } from '../../systems/studioArt/studioArt.js';

/** How long a blow shows the flinch, seconds: as long as another player's (scenes/world.js PEER_FLINCH_S). */
export const FLINCH_S = 0.25;

/**
 * The person the forge dresses for the player: their body (the Layered Gearing Skin's choice, else their own), race,
 * face and kit, the hand in use (`dressLead`, as the others see it), whether two weapons are held as a pair, in the
 * saddle the horse's coat, and on a bench wagon's bench (`last.bench`) the seat. In the saddle and on the bench both
 * hands hold the reins, so the weapons are worn as the others' riders wear them. Null where the kit cannot be read.
 * @param {any} entity @param {any} slots @param {any} last the body's state (eotbBody.js bodyState) @param {number} choice
 */
export function playerDressPerson(entity, slots, last, choice) {
  if (!entity || !slots) return null;
  const riding = !!last?.riding;
  const seated = !riding && !!last?.bench;
  const reins = riding || seated;
  const paired = !reins && !!(last?.pairRight && last?.pairLeft);
  // a pair follows the hand that struck last (a blade-and-Pistolet pair's shot is the Pistolet's); else the hand in use
  const lead = reins ? 'R' : dressLead(paired, last?.leadHand, last?.pairStrike ?? last?.pairLast ?? null);
  return { gender: layeredGenderOf(choice, entity.gender) ?? entity.gender, race: entity.race, face: entity.faceIndex,
    slots, lead, paired,
    ...(riding ? { mounted: true, coat: last.horseLook ?? 0 } : seated ? { seated: true } : torchInHand(entity) ? { torch: true } : {}) };
}

/** Whether the sprite drawn flinches when struck: the forge's dress, or a class skin (whose Death is the hurt) while the
 *  forge's art is on. With the art off a class skin draws as it always has, with no flinch.
 *  @param {boolean} dressed @param {boolean} classSkin */
export const flinches = (dressed, classSkin, artOn = forgeArtOn()) => dressed || (classSkin && artOn);

/** A composed look the sprite may draw this frame: none of mine in a beast's form, and no saddle look on a dragon (a
 *  dragon's rider is the dragon's art), whatever an earlier ride left composed.
 *  @param {any} look @param {{ transformed?: boolean, dragon?: boolean }} now @param {boolean} [saddle] */
export const lookShown = (look, { transformed = false, dragon = false }, saddle = false) => (transformed || (saddle && dragon) ? null : look ?? null);

/**
 * The dress's state as the frames go: `step(last)` once a frame, a blow found as the health falling while alive;
 * `state(last)` what the dress shows of the body (`sheathed`, `dead` and how long, `reload`, the body's `move`, its
 * loops on this clock, the last cast's element `cast`: the body's cast plays on after the hands' is done, so it keeps
 * its colours to its end); `shown(shown, can)` the frame drawn,
 * the Death table's first frame for a flinch's while `can` (a dress, or a class skin, whose Death is the hurt).
 * @param {() => number} [clock] seconds
 */
export function createDressState(clock = () => (globalThis.performance?.now?.() ?? Date.now()) / 1000) {
  let health = /** @type {number | null} */ (null), struckAt = -Infinity, diedAt = /** @type {number | null} */ (null);
  let cast = /** @type {number | null} */ (null);
  return {
    step(/** @type {any} */ last) {
      if (Number.isInteger(last?.castElement)) cast = last.castElement;
      const now = Number.isFinite(last?.health) ? last.health : null;
      if (now != null && health != null && now < health && !last.died) struckAt = clock();
      health = now;
      if (!last?.died) diedAt = null;
      else diedAt ??= clock();
    },
    state(/** @type {any} */ last) {
      return { sheathed: !!last?.sheathed, dead: !!last?.died, reload: Number.isFinite(last?.gunReload) ? last.gunReload : null,
        deadFor: diedAt == null ? null : clock() - diedAt, move: spriteMoveOf({ ...last, moving: !last?.stopped, clock: clock() }), cast };
    },
    flinching: () => clock() - struckAt < FLINCH_S,
    shown(/** @type {any} */ shown, /** @type {boolean} */ can) {
      if (!shown || !can || shown.table === 'Death' || !(clock() - struckAt < FLINCH_S)) return shown;
      return { ...shown, table: 'Death', frame: 0 };
    },
  };
}
