// @ts-check
// The fleet a character had before the server held it, carried into the server's record once
// (src/systems/fleetCarried.js). A home that holds the fleet asks the judge's boot to carry it, on the whole save it
// checked out, and marks it carried on the held clock (`fx`), which only the home writes. The mark goes on once the
// boot has counted the fleet, even at none, so a ship the page writes into its save after is never carried. A boot
// asked again on the server's fields alone has no fleet to read, carries none and marks none.
import { heldGroupsOf } from '../../src/net/realm/ownedFields.js';

/**
 * What a checkout's boot is asked of the fleet: `{ fx: 1 }` to carry it in, where the relay's `ownMode` holds the
 * fleet and held clock `held` has no mark of it yet; else nothing. @param {unknown} ownMode @param {any} held
 */
export const fleetCarryAsk = (ownMode, held) => (heldGroupsOf(ownMode).includes('fleet') && held?.fx !== 1 ? { fx: 1 } : {});

/** Whether boot answer `answer` to ask `ask` carried the fleet: asked for it, and counted it. @param {any} ask @param {any} answer */
export const fleetCarriedBy = (ask, answer) => ask?.fx === 1 && answer?.ok === true && Number.isSafeInteger(answer.report?.fleet);
