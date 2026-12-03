// @ts-check
// The rolls a game server gave a foe's blow at this player, while the player's damage door runs on it
// (scenes/gsVitalsHost.js). A power that rolls at the blow (an evasion, Stendarr's mercy) rolls the server's number
// for it here, so the server can check what the report claims the power did. With no served blow, each power rolls
// its own. A leaf, so the powers read it without the net.
let rolls = /** @type {((name: string) => number)|null} */ (null);

/** Gives the blow's rolls, by a power's name, or takes them away with null. @param {((name: string) => number)|null} next */
export function setDoorRolls(next) {
  rolls = typeof next === 'function' ? next : null;
}

/** The roll in [0, 1) for the power `name` at this blow: the server's, else `own()`. @param {string} name @param {() => number} own */
export const doorRoll = (name, own) => (rolls ? rolls(name) : own());
