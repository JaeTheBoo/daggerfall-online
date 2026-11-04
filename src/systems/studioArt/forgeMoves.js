// The sprite forge's own animations of a class archive (tools/sprite-forge/poses.py `OWN`), which
// Daggerfall's records have none of: a death, the body fallen, a parry, a war cry and a breathing idle. They are an
// archive of their own beside the class archive's (FORGE_MOVES_ARCHIVE plus its number, TEXTURE.39482 for 482), so
// no classic record moves: five records an animation, one a view, front to back. The studio's listing says which
// archives the forge has made them for (public/art/studio/forge/<archive>/). A leaf, not a DFU member.

/** The base of the forge's own archives: class archive `a`'s own are this plus `a`. */
export const FORGE_MOVES_ARCHIVE = 39000;
/** Each animation's first record (its front view) in its archive, in poses.py's `OWN` order; five records each. */
export const FORGE_MOVES = Object.freeze({ death: 0, fallen: 5, parry: 10, warcry: 15, breathe: 20 });
/** The death's speed, frames a second: six frames, from the blow to the body still on the ground. */
export const FORGE_DEATH_FPS = 6;
/** The record scale the forge's own pictures stand by (TextureFile.getScale's shape): every class archive's records
 *  carry this one, and the forge draws its own at their pixels a metre, so a body falls as big as it stood. */
export const FORGE_MOVES_SCALE = Object.freeze({ width: -70, height: -70 });
/** The view each of MobileUnit's eight orientations is drawn from (MOVE_ANIMS' records: 5-7 are 3-1 mirrored). */
const VIEW_OF = Object.freeze([0, 1, 2, 3, 4, 3, 2, 1]);

/** The forge's own archive for class archive `archive`, or null for an archive it cannot hold (past TEXTURE.511). */
export function forgeMovesArchive(archive) {
  return Number.isInteger(archive) && archive > 0 && archive <= 511 ? FORGE_MOVES_ARCHIVE + archive : null;
}

/** Whether `archive` is one of the forge's own: no TEXTURE file, so its studio pictures stand in for one. */
export const isForgeMovesArchive = (archive) => archive > FORGE_MOVES_ARCHIVE && archive <= FORGE_MOVES_ARCHIVE + 511;

/** The record scale a studio picture of archive `archive` stands by: the class records' for the forge's own, else null. */
export function forgeMovesScale(archive) {
  return isForgeMovesArchive(archive) ? FORGE_MOVES_SCALE : null;
}

/** Whether `worn` (the studio's pictures - studioArt.js studioWorn) holds the forge's `move` for class archive
 *  `archive`: its front view's first frame.
 *  @param {number} archive @param {string} move @param {ReadonlyArray<{archive: number, record: number}>} worn */
export function hasForgeMove(archive, move, worn) {
  const own = forgeMovesArchive(archive);
  if (own == null || !Object.hasOwn(FORGE_MOVES, move)) return false;
  return (worn ?? []).some((e) => e.archive === own && e.record === FORGE_MOVES[move]);
}

/** The record of `move` seen from MobileUnit's `orientation` (0 the front, 4 the back): the nearest of its five views,
 *  and whether that view is drawn mirrored, as the classic tables draw orientations 5-7. */
export function forgeMoveView(move, orientation = 0) {
  const turn = ((Math.round(Number(orientation) || 0) % 8) + 8) % 8;
  return { record: FORGE_MOVES[move] + VIEW_OF[turn], flip: turn > 4 };
}
