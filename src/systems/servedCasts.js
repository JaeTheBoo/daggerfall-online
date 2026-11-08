// @ts-check
// The door a game server's spells open on the player's cast engine (scenes/hostMagic.js). While a server runs the
// dungeon's foes, the player's spells land on them there, and each release is sent to it. Null while none runs them,
// so the engine casts as it always has. A leaf, so the engine reads it without the net.
let door = /** @type {ServedCasts|null} */ (null);

/**
 * @typedef {{ holds: (foe: any, isPuppet: ((foe: any) => boolean)|null) => boolean,
 *   cast: (spell: any, eye: number[]|null, dir: number[]|null, free: boolean, elsewhere?: boolean, token?: any, item?: any) => boolean,
 *   ally?: (spell: any, eye: number[]|null, dir: number[]|null, id: string) => boolean,
 *   gift?: (token: any, ids: string[]) => boolean }} ServedCasts
 * `holds`: a spell of the player's on `foe` lands on the server. `cast` tells it of a release (`elsewhere`: a touch
 * met a body it does not run) and numbers `token`. `item` is the piece a free cast came from, which the server lands
 * only from a piece it knows. `ally`: a gift to the mate `id`. `gift`: the mates it reached. */

/** Opens the door, or closes it with null. @param {ServedCasts|null} next */
export function setServedCasts(next) {
  door = next ?? null;
}

/** The open door, or null. */
export const servedCasts = () => door;
