// The sprite forge's own animations of a class archive (tools/sprite-forge/poses.py `OWN`), which
// Daggerfall's records have none of: a death, the body fallen, a parry, a war cry, a breathing idle and the attacks. They are an
// archive of their own beside the class archive's (FORGE_MOVES_ARCHIVE plus its number, TEXTURE.39482 for 482), so
// no classic record moves: five records an animation, one a view, front to back. The studio's listing says which
// archives the forge has made them for (public/art/studio/forge/<archive>/). A leaf, not a DFU member.

/** The base of the forge's own archives: class archive `a`'s own are this plus `a`. */
export const FORGE_MOVES_ARCHIVE = 39000;
/** Each animation's first record (its front view) in its archive, in poses.py's `OWN` order; five records each. The
 *  three attacks are the forge's own (tools/sprite-forge/attacks.py). The three strokes (`blowover`, `blowside`,
 *  `blowthrust`) hold the owner's blows (blows.py): a look's own hold's once drawn, else the thrust's records standing
 *  in (`stands`). The run, the body's own (agility.py), is last, where every layer the look wears is drawn in it
 *  (layers.py class_looks). */
export const FORGE_MOVES = Object.freeze({ death: 0, fallen: 5, parry: 10, warcry: 15, breathe: 20, thrust: 25, chop: 30,
  swing2h: 35, blowover: 40, blowside: 45, blowthrust: 50, run: 55 });
/** A beast's own moves' first records, as the beast forge numbers them (tools/sprite-forge/beasts/specs, `own`): it
 *  draws no attack or stroke of the forge's, so its run follows its war cry and breathing. */
export const BEAST_MOVES = Object.freeze({ warcry: 15, breathe: 20, run: 40 });
/** The forge's own records of `archive`'s moves: a beast's (`monster` says whether an archive is one), else a class
 *  look's. @param {number} archive @param {(base: number) => boolean} [monster] */
export const ownMovesOf = (archive, monster = () => false) => (!isDressedArchive(archive) && monster(archive) ? BEAST_MOVES : FORGE_MOVES);
/** The owner's blows (tools/sprite-forge/blows.py): a stroke for each way a weapon is held, nine frames each, the weapon
 *  landing on the fifth. The stroke is the swing's: down the overhead, up the thrust, any other the side cut. */
export const BLOW_STROKES = Object.freeze(['over', 'side', 'thrust']);
/** The holds: one hand, both on a haft, both on a long sword's hilt as a claymore, a pair, and a staff in both hands. */
export const BLOW_HOLDS = Object.freeze(['1h', 'haft', 'hilt', 'pair', 'staff']);
export const FORGE_BLOW = Object.freeze({ frames: 9, at: 4 });
/** A blow's move, as the forge names it: its stroke and its hold (`side1h`). @param {string} stroke @param {string} hold */
export const blowMove = (stroke, hold) => `${stroke}${hold}`;
/** A stroke's own records' move (FORGE_MOVES): `blowover`, `blowside`, `blowthrust`. @param {string} stroke */
export const blowSlot = (stroke) => `blow${stroke}`;
/** The swing states (DFU WeaponStates) a melee blow is struck in. */
const STRIKE_STATES = new Set(['StrikeDown', 'StrikeDownLeft', 'StrikeLeft', 'StrikeRight', 'StrikeDownRight', 'StrikeUp']);
/** The stroke a swing in weapon state `state` plays: StrikeDown the overhead, StrikeUp the thrust, any other the side
 *  cut. Null for no swing. @param {string | null | undefined} state */
export const strokeOfState = (state) => (state === 'StrikeDown' ? 'over' : state === 'StrikeUp' ? 'thrust' : STRIKE_STATES.has(state ?? '') ? 'side' : null);
/** The hold each melee weapon strikes in, by its template (DFU ItemTemplates, equipRules.js WEAPON_HANDS): a one-handed
 *  weapon in one hand; a claymore or a dai-katana on its hilt; a flail, a warhammer or a war axe on its haft; a staff in
 *  both hands. A bow none. */
export const HOLD_OF_TEMPLATE = Object.freeze({ 113: '1h', 114: '1h', 115: 'staff', 116: '1h', 117: '1h', 118: '1h',
  119: '1h', 120: '1h', 121: '1h', 122: 'hilt', 123: 'hilt', 124: '1h', 125: 'haft', 126: 'haft', 127: '1h', 128: 'haft' });
/** The hold a class look's records strike in (blows.py CLASS_HOLD): the long sword in one hand, the war axe on its haft,
 *  the staff in both hands. */
export const CLASS_HOLD = Object.freeze({ sword: '1h', axe: 'haft', staff: 'staff' });
/** The hold `item` strikes in, or null. @param {any} item */
export const holdOf = (item) => HOLD_OF_TEMPLATE[/** @type {keyof typeof HOLD_OF_TEMPLATE} */ (item?.templateIndex)] ?? null;
/** Whether `look`'s own records hold stroke `stroke`'s blow in its hold, not the thrust standing in for it.
 *  @param {any} look @param {string | null | undefined} stroke */
export const blowDrawn = (look, stroke) =>
  !!stroke && !!look?.hold && BLOW_STROKES.includes(stroke) && look.own?.[FORGE_MOVES[/** @type {'blowover'} */ (blowSlot(stroke))]]?.anim === blowMove(stroke, look.hold);
/** A look's own records with its strokes laid for `hold` (or none): each stroke's five views its hold's blow where
 *  `drawn(stroke)` says, else the thrust standing in. Records past the strokes keep their places; a list too short for
 *  them is as it was. @param {ReadonlyArray<any>} own @param {string | null} hold
 *  @param {(stroke: string) => boolean} [drawn] */
export function blowRecords(own, hold, drawn = () => true) {
  if (own.length < FORGE_MOVES.run) return [...own];
  const out = [...own];
  for (const stroke of BLOW_STROKES) {
    const slot = blowSlot(stroke), mine = !!hold && drawn(stroke);
    for (let view = 0; view < 5; view++) {
      const stood = own[FORGE_MOVES.thrust + view];
      out[FORGE_MOVES[/** @type {'blowover'} */ (slot)] + view] = mine
        ? { anim: blowMove(stroke, /** @type {string} */ (hold)), view, frames: FORGE_BLOW.frames }
        : { anim: stood?.anim ?? 'thrust', view, frames: stood?.frames ?? 6, stands: slot };
    }
  }
  return out;
}
/** Seconds a blow's frames run on after it lands, as a share of the time up to it: the follow-through and the return
 *  to the guard, quicker than the wind-up. */
export const STRIKE_RECOVER = 0.75;
/**
 * The frame of a blow `elapsed` into a swing that lands at `hit`: its frames before the landing one spread up to the
 * hit, the landing frame as it lands, the rest over `recover` after it, the last held. Any unit of time.
 * @param {number} elapsed @param {number} hit @param {number} [recover]
 */
export function blowFrameAt(elapsed, hit, recover = hit * STRIKE_RECOVER) {
  const { frames, at } = FORGE_BLOW;
  const now = Math.max(0, Number(elapsed) || 0);
  if (hit > 0 && now < hit) return Math.min(at - 1, Math.floor((now / hit) * at));
  if (!(recover > 0)) return frames - 1;
  return Math.min(frames - 1, at + Math.floor(((now - Math.max(0, hit)) / recover) * (frames - at)));
}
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
 *  `archive`: its front view's first frame, where `moves` (a beast's, BEAST_MOVES) numbers it. A dressed look always
 *  does. @param {number} archive @param {string} move @param {ReadonlyArray<{archive: number, record: number}>} worn
 *  @param {Readonly<Record<string, number>>} [moves] */
export function hasForgeMove(archive, move, worn, moves = FORGE_MOVES) {
  const own = forgeMovesArchive(archive);
  if (own == null || !Object.hasOwn(moves, move)) return false;
  if (isDressedArchive(archive)) return true;   // a dressed look is made only whole, its own moves with it
  return wornHas(worn, own, moves[move]);
}

/** The view MobileUnit's `orientation` (0 the front, 4 the back) is drawn from: the nearest of the five, and whether it
 *  is drawn mirrored, as the classic tables draw orientations 5-7. */
export function forgeView(orientation = 0) {
  const turn = ((Math.round(Number(orientation) || 0) % 8) + 8) % 8;
  return { view: VIEW_OF[turn], flip: turn > 4 };
}

/** The record of `move` seen from MobileUnit's `orientation`, and whether it is drawn mirrored (forgeView); `moves`
 *  numbers it (a beast's, BEAST_MOVES). @param {string} move @param {Readonly<Record<string, number>>} [moves] */
export function forgeMoveView(move, orientation = 0, moves = FORGE_MOVES) {
  const { view, flip } = forgeView(orientation);
  return { record: moves[/** @type {'death'} */ (move)] + view, flip };
}
