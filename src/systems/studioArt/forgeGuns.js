// @ts-check
// The guns in the forge's looks (tools/sprite-forge/guns3p.py, gunplay.py). A dressed look holding a gun plays the
// gun's own moves in place of its class records' walk, idle and attack: the Thunderlock's in both fists, a Pistolet's
// in the right, a brace's with a Pistolet in each. Its records grow to hold them, and its own moves gain the reload.
// A leaf of forgeDressed.js, which builds the look.
import { THUNDERLOCK_TEMPLATE, PISTOLET_TEMPLATE } from '../../characters/thunderlockIds.js';

/** Each gun template's kind, as the forge names its layers. */
export const GUN_KIND_OF_TEMPLATE = Object.freeze({ [THUNDERLOCK_TEMPLATE]: 'thunderlock', [PISTOLET_TEMPLATE]: 'pistolet' });

/** Each way guns are held and the moves it plays in place of a class record's walk, idle and attack, and the reload
 *  it adds to the forge's own moves (gunplay.py). A brace has no reload of its own. */
export const GUN_MOVES = Object.freeze({
  rifle: Object.freeze({ walk: 'gunwalk', idle: 'gunready', attack: 'gunshot', reload: 'gunreload' }),
  pistol: Object.freeze({ walk: 'pistolwalk', idle: 'pistolready', attack: 'pistolshot', reload: 'pistolreload' }),
  brace: Object.freeze({ walk: 'bracewalk', idle: 'braceready', attack: 'braceshot', reload: null }),
});

/** Each move's keyed frames (gunplay.py `GUNPLAY`). */
export const GUN_MOVE_FRAMES = Object.freeze({ gunready: 1, gunwalk: 4, gunshot: 6, gunreload: 4, gunrun: 4,
  pistolready: 1, pistolwalk: 4, pistolshot: 6, pistolreload: 4, pistolrun: 4, braceready: 1, bracewalk: 4, braceshot: 6,
  bracerun: 4, xbowrun: 4 });
/** The sprint each hold draws for the body's run, the gun carried as it is held ready (gunplay.py `RUNS`). */
export const GUN_RUNS = Object.freeze({ rifle: 'gunrun', pistol: 'pistolrun', brace: 'bracerun' });
/** A crossbow's sprint: at port arms, its butt by the right hip, its prod up by the left shoulder. */
export const CROSSBOW_RUN = 'xbowrun';

/** The views a forge move is drawn from, front to back. */
const VIEWS = 5;


/**
 * The layer a gun is held as: its kind in its finish (`_gilded` for a Gilded piece), `_l` in the left fist. The left
 * fist holds a Pistolet alone. Null for anything else. @param {any} item @param {boolean} [left]
 */
export function forgeGunLayerOf(item, left = false) {
  const kind = GUN_KIND_OF_TEMPLATE[/** @type {number} */ (item?.templateIndex)];
  if (!kind || (left && kind !== 'pistolet')) return null;
  return `${kind}${item?.rarity === 'gilded' ? '_gilded' : ''}${left ? '_l' : ''}`;
}

/** How the hands hold guns: the Thunderlock as a rifle, a Pistolet alone, or a Pistolet in each fist as a brace; null
 *  when the right hand holds no gun. @param {any} right @param {any} left */
export function forgeGunHoldOf(right, left) {
  const kind = GUN_KIND_OF_TEMPLATE[/** @type {number} */ (right?.templateIndex)];
  if (kind === 'thunderlock') return 'rifle';
  if (kind !== 'pistolet') return null;
  return GUN_KIND_OF_TEMPLATE[/** @type {number} */ (left?.templateIndex)] === 'pistolet' ? 'brace' : 'pistol';
}

/** The move a class record plays when its look holds guns `hold`: its walk, idle or attack (a staff's too) as the
 *  gun's, a staff's hurt as the hurt; anything else its own. @param {string} anim @param {string} hold */
export function gunMoveOf(anim, hold) {
  const root = anim.split('_')[0];
  const move = GUN_MOVES[/** @type {'rifle'} */ (hold)]?.[/** @type {'walk'} */ (root)];
  return move ?? (root === 'hurt' ? 'hurt' : anim);
}

/**
 * How far a record's canvas must grow, `[side, top]`, to hold a move's cell with its root on the record's place: the
 * class record's own growth (forgeLooks.json `grow`) or more. A gun aimed reaches far past Daggerfall's frames.
 * @param {any} rec a class record @param {{ cell: number[], root: number[] }} cell @param {number[]} base its growth
 */
export function gunGrow(rec, { cell, root }, base = [0, 0]) {
  const [width] = rec.canvas, [px, py] = rec.place;
  const side = Math.max(base[0], root[0] - px, cell[0] - root[0] - (width - px));
  const top = Math.max(base[1], root[1] - py);
  return [side, top];
}

/**
 * A dressed look (forgeDressed.js) holding guns `hold`: the gun in the right fist as its weapon, the left fist's in a
 * brace (`off`); each class record's walk, idle and attack the gun's moves, their keyed frames kept within the move's,
 * each grown to hold the move's cell; the reload after its own moves, five views.
 * @param {any} look @param {string} hold @param {any} right @param {any} left @param {any} looks the index
 * @param {(look: any, anim: string, looks: any) => { cell: number[], root: number[] }} cellOf forgeLayers.js lookCell
 */
export function gunLook(look, hold, right, left, looks, cellOf) {
  const moves = GUN_MOVES[/** @type {'rifle'} */ (hold)];
  /** @type {any} */
  const out = { ...look, weapon: forgeGunLayerOf(right), gun: hold };
  if (hold === 'brace') out.off = forgeGunLayerOf(left, true);
  if (moves.reload) {
    out.own = [...look.own, ...Array.from({ length: VIEWS }, (_, view) => ({ anim: moves.reload, view, frames: GUN_MOVE_FRAMES[/** @type {'gunreload'} */ (moves.reload)] }))];
  }
  out.records = look.records.map((/** @type {any} */ rec, /** @type {number} */ record) => {
    const anim = gunMoveOf(rec.anim, hold);
    if (anim === rec.anim) return rec;
    const frames = GUN_MOVE_FRAMES[/** @type {'gunready'} */ (anim)] ?? looks.bodies?.[look.body]?.anims?.[anim]?.frames ?? rec.frames;
    /** @type {any} */
    const moved = { ...rec, anim };
    if (rec.frames !== frames || rec.keys) moved.keys = Array.from({ length: rec.frames }, (_, frame) => Math.min(rec.keys?.[frame] ?? frame, frames - 1));
    if (looks.bodies?.[look.body]?.anims?.[anim]) moved.grow = gunGrow(rec, cellOf(out, anim, looks), looks.grow?.[look.base]?.[record]);
    return moved;
  });
  return out;
}

/** The moves a left fist holds its own in: a brace's Pistolet, a pair's second blade (forgePersonLook.js). */
const OFF_MOVES = new Set([...Object.values(GUN_MOVES.brace), 'twinguard', 'twinmarch', 'twinslash']);
/** The moves a look's left fist holds its weapon in, of those its records play. @param {any} look */
export const offAnims = (look) => (look.off ? [...new Set(look.records.map((/** @type {any} */ rec) => rec.anim))].filter((anim) => OFF_MOVES.has(anim)) : []);
