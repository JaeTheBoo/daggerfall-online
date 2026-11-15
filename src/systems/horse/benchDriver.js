// @ts-check
// WHO SITS A BENCH AS THE FORGE'S DRIVER. A body drawn on a bench wagon's bench in the forge's seated look holds the
// reins where the forge put its fists (world/wagonModels.js FORGE_REINS), not where the Morrowind body's hands are solved
// (player/seatPose.js seatRigInput), so the world's reins end at those fists (scenes/horseCartPool.js driverDrawn). My
// sprite says so of me each frame (player/eyeOfTheBeholder/eotbBody.js); the peers' walkers say so of the peers they draw
// seated (net/peer/peerRiders.js).

let mine = false;
/** @type {ReadonlySet<string>} */
let peers = new Set();

/** Whether my own body is drawn as the forge's seated driver this frame. @param {boolean} drawn */
export function noteForgeDriver(drawn) {
  mine = !!drawn;
}
/** The peers drawn as the forge's seated driver this frame, by id: the teller's own set, read as it stands.
 *  @param {ReadonlySet<string>} ids */
export function noteForgePeerDrivers(ids) {
  peers = ids;
}
/** Whether an owner ('' mine, else a peer's id) is drawn as the forge's seated driver. @param {string} owner */
export const forgeDriver = (owner) => (owner === '' ? mine : peers.has(owner));
