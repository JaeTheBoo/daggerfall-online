// The sprite forge's own animations of a class archive (tools/sprite-forge/poses.py `OWN`), which
// Daggerfall's records have none of: a death, the body fallen, a parry, a war cry and a breathing idle. They are an
// archive of their own beside the class archive's (FORGE_MOVES_ARCHIVE plus its number, TEXTURE.39482 for 482), so
// no classic record moves: five records an animation, one a view, front to back. The studio's listing says which
// archives the forge has made them for (public/art/studio/forge/<archive>/). A leaf, not a DFU member.

/** The base of the forge's own archives: class archive `a`'s own are this plus `a`. */
export const FORGE_MOVES_ARCHIVE = 39000;
/** Each animation's first record (its front view) in its archive, in poses.py's `OWN` order; five records each. The
 *  three attacks are the forge's own (tools/sprite-forge/attacks.py); the run, the body's own (agility.py), last, where
 *  every layer the look wears is drawn in it (layers.py class_looks). */
export const FORGE_MOVES = Object.freeze({ death: 0, fallen: 5, parry: 10, warcry: 15, breathe: 20, thrust: 25, chop: 30,
  swing2h: 35, run: 40 });
/** The death's speed, frames a second: six frames, from the blow to the body still on the ground. */
export const FORGE_DEATH_FPS = 6;
/** The record scale the forge's own pictures stand by (TextureFile.getScale's shape): every class archive's records
 *  carry this one, and the forge draws its own at their pixels a metre, so a body falls as big as it stood. */
export const FORGE_MOVES_SCALE = Object.freeze({ width: -70, height: -70 });
/** The base of the dressed looks' archives (forgeDressed.js): a look's class records at an even number from here, the
 *  forge's own moves beside them, at the odd number after. */
export const DRESSED_ARCHIVE = 70000;
/** How many dressed looks there can be: archives DRESSED_ARCHIVE up to twice this past it. */
export const DRESSED_KEPT = 4096;
/** Whether `archive` is a dressed look's class records (forgeDressed.js), not its own moves. */
export const isDressedArchive = (archive) =>
  Number.isInteger(archive) && archive >= DRESSED_ARCHIVE && archive < DRESSED_ARCHIVE + 2 * DRESSED_KEPT && (archive - DRESSED_ARCHIVE) % 2 === 0;
/** The dressed look a picture of `archive` is drawn from: its class records' archive, whether `archive` is that or its
 *  own moves' beside it; null for any other. */
export const dressedLookArchive = (archive) =>
  isDressedArchive(archive) ? archive : isDressedArchive(archive - 1) ? archive - 1 : null;
/** The view each of MobileUnit's eight orientations is drawn from (MOVE_ANIMS' records: 5-7 are 3-1 mirrored). */
const VIEW_OF = Object.freeze([0, 1, 2, 3, 4, 3, 2, 1]);

/** The forge's own archive for class archive `archive` (a dressed look's: the one beside it), or null for an archive it
 *  cannot hold (past TEXTURE.511). */
export function forgeMovesArchive(archive) {
  if (isDressedArchive(archive)) return archive + 1;
  return Number.isInteger(archive) && archive > 0 && archive <= 511 ? FORGE_MOVES_ARCHIVE + archive : null;
}

/** Whether `archive` is one of the forge's own (a dressed look's too): no TEXTURE file, so its studio pictures stand in
 *  for one. */
export const isForgeMovesArchive = (archive) =>
  (archive > FORGE_MOVES_ARCHIVE && archive <= FORGE_MOVES_ARCHIVE + 511) || isDressedArchive(archive - 1);

/** The record scale a monster's own pictures stand by: the beast forge draws a creature's own moves at header scale 0,
 *  forty pixels a metre, as it draws the creature's records (tools/sprite-forge/beasts/beastforge.py `own`). */
export const MONSTER_MOVES_SCALE = Object.freeze({ width: 0, height: 0 });

/** The record scale a studio picture of archive `archive` stands by, for the forge's own: a monster's (`monster` says
 *  whether an archive is one), else the class records'; null for any other archive. */
/** @param {number} archive @param {(base: number) => boolean} [monster] */
export function forgeMovesScale(archive, monster = () => false) {
  if (!isForgeMovesArchive(archive)) return null;
  return !isDressedArchive(archive - 1) && monster(archive - FORGE_MOVES_ARCHIVE) ? MONSTER_MOVES_SCALE : FORGE_MOVES_SCALE;
}

/** Each list of pictures asked of, its records by archive: the studio's holds tens of thousands, and every forged foe
 *  asks it every frame. Read again when a list's length moves (a test's list grown in place).
 *  @type {WeakMap<ReadonlyArray<any>, { n: number, records: Map<number, Set<number>> }>} */
const _byArchive = new WeakMap();

/** Whether `worn` holds a picture of `archive` `record`, any frame. @param {ReadonlyArray<{archive: number, record: number}> | null | undefined} worn
 *  @param {number} archive @param {number} record */
export function wornHas(worn, archive, record) {
  if (!worn) return false;
  let held = _byArchive.get(worn);
  if (!held || held.n !== worn.length) {
    const records = new Map();
    for (const e of worn) {
      let of = records.get(e.archive);
      if (!of) records.set(e.archive, (of = new Set()));
      of.add(e.record);
    }
    _byArchive.set(worn, (held = { n: worn.length, records }));
  }
  return !!held.records.get(archive)?.has(record);
}

/** Whether `worn` (the studio's pictures - studioArt.js studioPaints) holds the forge's `move` for class archive
 *  `archive`: its front view's first frame. A dressed look always does.
 *  @param {number} archive @param {string} move @param {ReadonlyArray<{archive: number, record: number}>} worn */
export function hasForgeMove(archive, move, worn) {
  const own = forgeMovesArchive(archive);
  if (own == null || !Object.hasOwn(FORGE_MOVES, move)) return false;
  if (isDressedArchive(archive)) return true;   // a dressed look is made only whole, its own moves with it
  return wornHas(worn, own, FORGE_MOVES[move]);
}

/** The view MobileUnit's `orientation` (0 the front, 4 the back) is drawn from: the nearest of the five, and whether it
 *  is drawn mirrored, as the classic tables draw orientations 5-7. */
export function forgeView(orientation = 0) {
  const turn = ((Math.round(Number(orientation) || 0) % 8) + 8) % 8;
  return { view: VIEW_OF[turn], flip: turn > 4 };
}

/** The record of `move` seen from MobileUnit's `orientation`, and whether it is drawn mirrored (forgeView). */
export function forgeMoveView(move, orientation = 0) {
  const { view, flip } = forgeView(orientation);
  return { record: FORGE_MOVES[move] + view, flip };
}
