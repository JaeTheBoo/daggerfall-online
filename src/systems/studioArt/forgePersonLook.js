// @ts-check
// A PLAYER IN THE FORGE'S DRESS (forgePeople.js): a class foe's dressed look (forgeDressed.js) grown with what a person
// does that a foe does not. The weapon in use is the right fist's. A bare hand holds nothing and jabs. A one-handed
// blade with a shield plays the shield's guard, march and slash, and blocks when struck; beside any other weapon the
// shield is slung on the back. Two blades held as a pair play the twin moves. A torch lit in an empty left hand is held
// up where a shield is. A blow plays the owner's stroke for its hold (one hand, a haft, a hilt, a pair) where drawn.
// Every look adds the weapon worn: a sheathed idle, walk and hurt on the class records' canvases, a sheathed cast,
// death and fall. A mounted look rides and a seated look drives a bench wagon. DFU draws no player in the world.
import LOOKS from './forgeLooks.json' with { type: 'json' };
import { EQUIP_SLOTS } from '../equip.js';
import { WEAPON_HANDS } from '../../characters/equipRules.js';
import { MATERIAL_NAMES } from '../item/itemInfo.js';
import { isShieldTemplate, plateMetal } from '../armorMaterials.js';
import { wornLook, metalDye, SHEATH_OF_TEMPLATE } from './forgeWardrobe.js';
import { dressedLook, heldWeaponLayer, withHold } from './forgeDressed.js';
import { lookCell, lookAs, AT_REST, TORCH_LAYER, CAST_MOVE, SPARK_LAYER } from './forgeLayers.js';
import { gunGrow } from './forgeGuns.js';
import { forgeBowLayerOf } from './forgeBows.js';
import { forgeCrossbowLayerOf } from './forgeCrossbows.js';
import { forgeStaffLayerOf } from './forgeStaffs.js';
import { bodyMoveEntries } from './forgeBodyMoves.js';
import { onTheMoveEntries } from './forgeOnTheMove.js';
import { withMirrorTwins } from './forgeMirror.js';

/** The views a move is drawn from, front to back. */
const VIEWS = 5;
/** Each move's keyed frames where the index has none (tools/sprite-forge/layers.py ANIMS). */
const FRAMES = Object.freeze({ idle: 1, walk: 4, hurt: 1, spell: 4, death: 6, fallen: 1, block: 1, thrust: 6, guard: 1,
  march: 4, slash: 6, twinguard: 1, twinmarch: 4, twinslash: 6, horseidle: 1, horsewalk: 8, horsegallop: 8, idle_bow: 1,
  walk_bow: 4, hurt_bow: 1, bowready: 1, bowwalk: 4, cast: 4, benchidle: 1, benchdrive: 4 });
/** A class record's moves as the weapon worn plays them: a staff's, a bow's at rest and a bow's own hold are the body's
 *  own. */
const WORN_MOVE = Object.freeze({ walk: 'walk', idle: 'idle', hurt: 'hurt', walk_staff: 'walk', idle_staff: 'idle',
  hurt_staff: 'hurt', walk_bow: 'walk', idle_bow: 'idle', hurt_bow: 'hurt', bowwalk: 'walk', bowready: 'idle' });
/** The shield's moves for a class record's, and the twin blades'. */
const SHIELD_MOVES = Object.freeze({ walk: 'march', idle: 'guard', attack_sword: 'slash' });
const TWIN_MOVES = Object.freeze({ walk: 'twinmarch', idle: 'twinguard', attack_sword: 'twinslash' });
/** A torch's: held up where a shield is, its cut one-handed whatever the class swings. */
const TORCH_MOVES = Object.freeze({ ...SHIELD_MOVES, attack_axe: 'slash' });
/** A one-handed blade or mace alone: the shield's one-handed cut, not the class's two-handed long sword. */
const ONE_HAND_MOVES = Object.freeze({ attack_sword: 'slash' });
/** The mounted moves, by the table each plays under. */
export const RIDE_MOVES = Object.freeze({ IdleHorse: 'horseidle', MoveHorse: 'horsewalk', GallopHorse: 'horsegallop' });
/** The driver's moves on a bench wagon's bench (tools/sprite-forge/driving.py), by the table each plays under: the wagon
 *  stopped, and rolling. */
export const DRIVE_MOVES = Object.freeze({ IdleBench: 'benchidle', MoveBench: 'benchdrive' });
/** Each shield template's kind, as the forge names its layers (tools/sprite-forge/shields3p.py KINDS). */
const SHIELD_KIND = Object.freeze({ 109: 'buckler', 110: 'round', 111: 'kite', 112: 'tower' });

/** A layer held as the sword is, in one fist: the shield's and the twin moves hold only these. */
const ONE_HANDED = /^(sword|dagger|mace)(_|$)/;
export { TORCH_LAYER };

/**
 * A shield's layers: in hand (`shield_<kind>_<metal>`) and slung on the back (`slung_shield_...`), a plate metal's own
 * or `plain` for leather and chain, and its metal's dye. Null for no shield. @param {any} item
 */
export function forgeShieldOf(item) {
  const kind = SHIELD_KIND[/** @type {keyof typeof SHIELD_KIND} */ (item?.templateIndex)];
  if (!kind || !isShieldTemplate(item.templateIndex)) return null;
  const metal = plateMetal(item.material ?? 0);
  const name = (metal == null ? '' : (MATERIAL_NAMES[metal] ?? '').toLowerCase()) || 'plain';
  return { held: `shield_${kind}_${name}`, slung: `slung_shield_${kind}_${name}`, dye: metalDye(name === 'plain' ? 'leather' : name) };
}

/** The hand the dress draws in use, from what the wire sends of it (net/wire.js poseHandsOf), so the player and those
 *  who see them agree: a pair's the hand that struck last, the right before its first blow; else the hand H leads with.
 *  @param {boolean} paired @param {string | null | undefined} leadHand 'L' or 'R' @param {string | null | undefined} struck */
export const dressLead = (paired, leadHand, struck) => ((paired ? struck : leadHand) === 'L' ? 'L' : 'R');

/** The slots with the hand in use (`lead`, 'L' or 'R') as the right: the dress draws the weapon in use in the right
 *  fist and wears the other. A shield never moves. @param {any} slots @param {string | undefined} lead */
export function leadSlots(slots, lead) {
  const left = slots?.[EQUIP_SLOTS.LeftHand];
  if (lead !== 'L' || !left || isShieldTemplate(left.templateIndex)) return slots;
  const out = [...slots];
  out[EQUIP_SLOTS.LeftHand] = slots[EQUIP_SLOTS.RightHand] ?? null;
  out[EQUIP_SLOTS.RightHand] = left;
  return out;
}

/** Whether both fists hold a one-handed blade or a mace: a pair of them plays the twin moves, whichever struck last. */
export function pairedBlades(/** @type {any} */ slots) {
  const oneHanded = (/** @type {any} */ item) => item?.templateIndex === 124 || ['dagger', 'sword'].includes(SHEATH_OF_TEMPLATE[/** @type {keyof typeof SHEATH_OF_TEMPLATE} */ (item?.templateIndex)]);
  return oneHanded(slots?.[EQUIP_SLOTS.RightHand]) && oneHanded(slots?.[EQUIP_SLOTS.LeftHand]);
}

/** A move's keyed frames: the index's, else the forge's own count. */
const framesOf = (/** @type {any} */ look, /** @type {string} */ anim, /** @type {any} */ looks) =>
  looks.bodies?.[look.body]?.anims?.[anim]?.frames ?? FRAMES[/** @type {keyof typeof FRAMES} */ (anim)] ?? 1;

/** Five views of a forge move, each its own record. */
const viewsOf = (/** @type {string} */ anim, /** @type {number} */ frames, extra = {}) =>
  Array.from({ length: VIEWS }, (_, view) => ({ anim, view, frames, ...extra }));

/** A class record played as forge move `anim`: its keyed frames kept within the move's, its canvas grown to hold the
 *  move's cell (forgeGuns.js gunGrow). */
function playedAs(/** @type {any} */ look, /** @type {any} */ rec, /** @type {number} */ record, /** @type {string} */ anim, /** @type {any} */ looks) {
  if (anim === rec.anim) return rec;
  const frames = framesOf(look, anim, looks);
  /** @type {any} */
  const out = { ...rec, anim };
  if (rec.frames !== frames || rec.keys) out.keys = Array.from({ length: rec.frames }, (_, key) => Math.min(rec.keys?.[key] ?? key, frames - 1));
  if (looks.bodies?.[look.body]?.anims?.[anim]) out.grow = gunGrow(rec, lookCell(look, anim, looks), looks.grow?.[look.base]?.[record]);
  return out;
}

/**
 * A person's dressed look on class archive `base`: forgeDressed.js dressedLook of `slots` (the hand in use the right,
 * `leadSlots`), grown with the person's own moves. `paired`: two weapons held as a pair. `mounted`: the saddle's look
 * alone, the horse in coat `coat` (systems/horse/horseCoats.js); `seated`: a bench wagon's bench's alone; either with
 * the weapon worn. `torch`: a torch lit in hand. On foot, the body's moves drawn whole in the studio's `listed` strips
 * (forgeBodyMoves.js). Null with no class look. @param {number} base @param {any} slots @param {{ race?: string | null,
 *   face?: number | null, paired?: boolean, mounted?: boolean, coat?: number, seated?: boolean, torch?: boolean,
 *   looks?: any, listed?: Set<string> | null }} [o] */
export function personDressLook(base, slots, { race = null, face = null, paired = false, mounted = false, coat = 0, seated = false, torch = false, looks = LOOKS, listed = null } = {}) {
  const look = dressedLook(base, slots, { race, face, looks });
  if (!look) return null;
  const drawn = looks.bodies?.[look.body]?.layers ?? {};
  const right = slots?.[EQUIP_SLOTS.RightHand] ?? null, left = slots?.[EQUIP_SLOTS.LeftHand] ?? null;
  const classRecs = looks.looks[base].records;
  /** @type {any} */
  const out = { ...look, person: true };
  const shield = forgeShieldOf(left);
  // what is worn with every weapon put away: each sheathed, a shield slung on the back
  const sheath = wornLook(slots, drawn, false);
  out.sheath = { gear: [...sheath.gear], dyes: { ...sheath.dyes } };
  if (shield && drawn[shield.slung]) {   // a crossbow put away with it lies over it, over its kind (`_<kind>`)
    const over = (/** @type {string} */ layer) => `${layer}_${shield.slung.split('_')[2]}`;
    out.sheath.gear = [...out.sheath.gear.map((layer) => (/^sheath_crossbow_[a-z]+$/.test(layer) && drawn[over(layer)] ? over(layer) : layer)), shield.slung];
    if (shield.dye != null) out.sheath.dyes[shield.slung] = shield.dye;
  }
  if (mounted) {   // in the saddle: the weapon worn, and only the mounted moves
    Object.assign(out, { mounted: true, records: [], own: Object.keys(RIDE_MOVES).flatMap((table) => {
      const anim = RIDE_MOVES[/** @type {keyof typeof RIDE_MOVES} */ (table)];
      return viewsOf(anim, framesOf(look, anim, looks), { worn: 'sheath' });
    }) });
    if (coat) out.coat = coat;
    return twinned(out, looks);
  }
  if (seated) {   // on a bench wagon's bench, both fists on the reins: the weapon worn, and only the bench's moves
    return twinned(Object.assign(out, { seated: true, records: [], own: Object.values(DRIVE_MOVES).flatMap((anim) =>
      viewsOf(anim, framesOf(look, anim, looks), { worn: 'sheath' })) }), looks);
  }
  const bare = !look.gun && !look.bow && !look.staff && !heldWeaponLayer(right, drawn) && !forgeBowLayerOf(right) &&
    !forgeCrossbowLayerOf(right) && !forgeStaffLayerOf(right);
  const shielded = !!shield && !!drawn[shield.held];
  const oneHanded = !look.gun && !look.bow && !look.staff && (bare || ONE_HANDED.test(out.weapon ?? ''));
  // a torch lit in the hand (Handheld Torches) where the left hand holds nothing and the right one hand's weapon or none
  const lit = torch && !left && oneHanded && !!drawn[TORCH_LAYER];
  if (bare) {   // nothing in the fist: no class weapon, and a jab for the swing (with a shield or a torch, its cut)
    out.weapon = null;
    out.records = out.records.map((/** @type {any} */ rec, /** @type {number} */ i) => (/^attack_/.test(rec.anim) ? playedAs(out, rec, i, shielded || lit ? 'slash' : 'thrust', looks) : rec));
  }
  const twin = paired && !bare && oneHanded && ONE_HANDED.test(heldWeaponLayer(left, drawn) ?? '');
  /** @type {Record<string, string> | null} */
  let moves = null;
  if (oneHanded && shield && shielded) {   // a blade (or an empty fist) and a shield: the shield on the left arm
    out.gear = [...out.gear, shield.held];
    out.dyes = { ...out.dyes, ...(shield.dye != null ? { [shield.held]: shield.dye } : {}) };
    out.shield = shield.held;
    moves = SHIELD_MOVES;
  } else if (twin) {   // a blade in each fist, the left's sheath empty: the left its own weapon where it is drawn
    const both = wornLook(slots, drawn, true, true);
    out.gear = both.gear;
    out.dyes = { ...both.dyes };
    const own = `${heldWeaponLayer(left, drawn)}_l`;
    out.off = drawn[own] ? own : 'sword_l';
    moves = TWIN_MOVES;
  } else if (shield && drawn[shield.slung]) {   // a shield beside an axe, a Pistolet or a crossbow: slung on the back
    out.gear = [...out.gear, shield.slung];
    out.dyes = { ...out.dyes, ...(shield.dye != null ? { [shield.slung]: shield.dye } : {}) };
  } else if (lit) {   // held up where a shield is, the weapon drawn or put away
    out.gear = [...out.gear, TORCH_LAYER];
    out.sheath.gear = [...out.sheath.gear, TORCH_LAYER];
    out.torch = TORCH_LAYER;
    moves = TORCH_MOVES;
  } else if (!bare && oneHanded && WEAPON_HANDS[/** @type {keyof typeof WEAPON_HANDS} */ (String(right?.templateIndex))] === 'Either') {
    moves = ONE_HAND_MOVES;
  }
  if (moves) {
    const by = /** @type {Record<string, string>} */ (moves);
    out.records = out.records.map((/** @type {any} */ rec, /** @type {number} */ i) => (by[rec.anim] ? playedAs(out, rec, i, by[rec.anim], looks) : rec));
  }
  // the hold a blow strikes in where drawn (eotbDressed.js): a pair's own, the weapon's beside nothing in the left
  // hand or a slung shield; none beside a shield or a torch, nor a bare fist, which keep their cuts
  const hold = twin ? 'pair' : bare || (moves && moves !== ONE_HAND_MOVES) ? null : out.hold ?? null;
  Object.assign(out, withHold(out, hold, looks));
  const worn = lookAs(out, { worn: 'sheath' });
  /** @type {any[]} */
  const extra = [];
  classRecs.forEach((/** @type {any} */ rec, /** @type {number} */ i) => {   // the weapon worn on the class canvases
    const wornMove = WORN_MOVE[/** @type {keyof typeof WORN_MOVE} */ (rec.anim)];
    if (!wornMove) return;
    // a torch is carried ahead in the fist the bow at rest holds out, the right arm free: played as the move it stands for
    const anim = out.torch ? AT_REST[/** @type {keyof typeof AT_REST} */ (wornMove)] ?? wornMove : wornMove;
    const played = playedAs(worn, rec, i, anim, looks);
    extra.push({ anim, ...(anim !== wornMove ? { as: wornMove } : {}), view: rec.view, frames: rec.frames,
      ...(played.keys ? { keys: played.keys } : {}), ...(played.grow ? { grow: played.grow } : {}), record: i, worn: 'sheath' });
  });
  // the cast: the player's own where the body draws it, its light in the hand, answering for the spell; else the class's
  const cast = looks.bodies?.[look.body]?.anims?.[CAST_MOVE] ? CAST_MOVE : 'spell';
  if (cast === CAST_MOVE && drawn[SPARK_LAYER] && !out.sheath.gear.includes(SPARK_LAYER)) out.sheath.gear = [...out.sheath.gear, SPARK_LAYER];
  extra.push(...viewsOf(cast, framesOf(look, cast, looks), { worn: 'sheath', ...(cast === CAST_MOVE ? { as: 'spell' } : {}) }));
  for (const anim of ['death', 'fallen']) extra.push(...viewsOf(anim, framesOf(look, anim, looks), { worn: 'sheath' }));
  if (out.shield) extra.push(...viewsOf('block', framesOf(look, 'block', looks)));
  // the body's moves and the actions on the move last: the others keep their records
  out.own = [...out.own, ...extra, ...bodyMoveEntries(out, listed, looks), ...onTheMoveEntries(out, listed, looks)];
  return twinned(out, looks);
}

/** A person's look with its mirrored views' twins (forgeMirror.js), each drawn in its record's look. */
const twinned = (/** @type {any} */ look, /** @type {any} */ looks) => withMirrorTwins(look, (person, rec) => lookAs(person, rec, looks), looks);

/** The record of a person's own move (`anim`, seen from `view`, worn or not) in its look's own archive, or -1: a record
 *  played as another move (`as`: a torch carried at rest for the idle) answers for that move. */
export function personMove(/** @type {any} */ look, /** @type {string} */ anim, /** @type {number} */ view, worn = false) {
  return look?.own?.findIndex((/** @type {any} */ rec) => (rec.as ?? rec.anim) === anim && rec.view === view && !!rec.worn === worn && !rec.mirror) ?? -1;
}
