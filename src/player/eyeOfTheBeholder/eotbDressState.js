// @ts-check
// THE PLAYER IN THE FORGE'S DRESS, FRAME BY FRAME (eotbDressed.js). Who the forge dresses: the body chosen for the
// Layered Gearing Skin, the hand in use, a pair, the saddle and the horse's coat. What the sprite shows of them: the
// weapon worn or drawn, the death, a gun's reload, and a moment's flinch when struck, as another player's dress
// flinches (net/peer/peerRiders.js). A leaf the body wires.
import { EQUIP_SLOTS } from '../../systems/equip.js';
import { layeredGenderOf } from './layeredArmor.js';

/** How long a blow shows the flinch, seconds: as long as another player's (scenes/world.js PEER_FLINCH_S). */
export const FLINCH_S = 0.25;

/**
 * The person the forge dresses for the player: their body (the Layered Gearing Skin's choice, else their own), race,
 * face and kit, the hand in use (`last.handItem`, the left's only when it is not also the right's; a pair's the hand
 * that struck last), whether two weapons are held as a pair, and in the saddle the horse's coat. Null where the kit
 * cannot be read.
 * @param {any} entity @param {any} slots @param {any} last the body's state (eotbBody.js bodyState) @param {number} choice
 */
export function playerDressPerson(entity, slots, last, choice) {
  if (!entity || !slots) return null;
  const left = slots[EQUIP_SLOTS.LeftHand] ?? null, right = slots[EQUIP_SLOTS.RightHand] ?? null;
  const paired = !!(last?.pairRight && last?.pairLeft);
  // a pair follows the hand that struck last (a blade-and-Pistolet pair's shot is the Pistolet's); else the hand in use
  const struck = last?.pairStrike ?? last?.pairLast ?? null;
  const lead = paired && struck ? struck : last?.handItem && last.handItem === left && last.handItem !== right ? 'L' : 'R';
  return { gender: layeredGenderOf(choice, entity.gender) ?? entity.gender, race: entity.race, face: entity.faceIndex,
    slots, lead, paired,
    ...(last?.riding ? { mounted: true, coat: last.horseLook ?? 0 } : {}) };
}

/**
 * The dress's state as the frames go: `step(last)` once a frame, a blow found as the health falling while alive;
 * `state(last)` what the dress shows of the body (`sheathed`, `dead` and how long, `reload`); `shown(shown, can)` the frame drawn,
 * the Death table's first frame for a flinch's while `can` (a dress, or a class skin, whose Death is the hurt).
 * @param {() => number} [clock] seconds
 */
export function createDressState(clock = () => (globalThis.performance?.now?.() ?? Date.now()) / 1000) {
  let health = /** @type {number | null} */ (null), struckAt = -Infinity, diedAt = /** @type {number | null} */ (null);
  return {
    step(/** @type {any} */ last) {
      const now = Number.isFinite(last?.health) ? last.health : null;
      if (now != null && health != null && now < health && !last.died) struckAt = clock();
      health = now;
      if (!last?.died) diedAt = null;
      else diedAt ??= clock();
    },
    state(/** @type {any} */ last) {
      return { sheathed: !!last?.sheathed, dead: !!last?.died, reload: Number.isFinite(last?.gunReload) ? last.gunReload : null,
        deadFor: diedAt == null ? null : clock() - diedAt };
    },
    flinching: () => clock() - struckAt < FLINCH_S,
    shown(/** @type {any} */ shown, /** @type {boolean} */ can) {
      if (!shown || !can || shown.table === 'Death' || !(clock() - struckAt < FLINCH_S)) return shown;
      return { ...shown, table: 'Death', frame: 0 };
    },
  };
}
