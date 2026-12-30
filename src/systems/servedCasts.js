// @ts-check
// The door a game server's spells open on the player's cast engine (scenes/hostMagic.js). While a server runs the
// dungeon's foes, the player's spells land on them there, and each release is sent to it. Null while none runs them,
// so the engine casts as it always has. A leaf, so the engine reads it without the net.
let door = /** @type {ServedCasts|null} */ (null);

/**
 * @typedef {{ holds: (foe: any, isPuppet: ((foe: any) => boolean)|null, spell?: any) => boolean,
 *   cast: (spell: any, eye: number[]|null, dir: number[]|null, free: boolean, elsewhere?: boolean, token?: any, item?: any) => boolean,
 *   ally?: (spell: any, eye: number[]|null, dir: number[]|null, id: string) => boolean, gift?: (token: any, ids: string[]) => boolean,
 *   raise?: (spell: any, eye: number[]|null, dir: number[]|null) => boolean, land?: (spell: any, foe: any, token?: any) => boolean, body?: (spell: any, foe: any, token?: any) => boolean }} ServedCasts
 * `holds`: a spell on `foe` lands on the server. `cast`: a release (`elsewhere`: a touch met a body it does not run;
 * `token` numbered, `item` a free cast's piece). `ally`, `gift`: mates healed. `raise`: a Resurrect. `land`, `body`: a missile met a held foe, or a body that may yet get up. */

/** Opens the door, or closes it with null. @param {ServedCasts|null} next */
export function setServedCasts(next) {
  door = next ?? null;
}

/** The open door, or null. */
export const servedCasts = () => door;

/** The door a game server that holds foes opens on the foe casts the engine lands (scenes/gsFoeCasts.js): a held
 *  foe's area on held foes, one turned back off this player, a companion's spell, a held foe's spell on itself. Null while none holds foes. */
let foeDoor = /** @type {{ spell: (caster: any, target: any, spell: any) => boolean, turned: (caster: any, spell: any, whole?: boolean) => boolean, absorbed?: (caster: any, spell: any) => boolean, leads: (f: any) => boolean, self?: (f: any, spell: any) => boolean }|null} */ (null);

/** Opens the foe casts' door, or closes it with null. @param {typeof foeDoor} next */
export function setServedFoeCasts(next) {
  foeDoor = next ?? null;
}

/** The foe casts' open door, or null. */
export const servedFoeCasts = () => foeDoor;
