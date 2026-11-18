// Actions on the move (tools/sprite-forge/onthemove.py): each blow, the bow's shot, a gun's shot and reload and the
// cast drawn again with the legs walking under the action's chest and arms. A person's look gains each one its art
// draws whole, and the dress plays it while the body moves (eotbDressed.js personRecord); standing, the action's own.
import LOOKS from './forgeLooks.json' with { type: 'json' };
import { CAST_MOVE, layerPath, layersOf, lookAs } from './forgeLayers.js';
import { GUN_MOVES } from './forgeGuns.js';
import { BLOW_STROKES, FORGE_MOVES, blowSlot } from './forgeMoves.js';

const VIEWS = 5;

/** An action's own on the move, as the forge names it: a blow's `over1hwalk`, a gun's `gunshotwalk`, the cast's
 *  `castwalk`; the bow's shot (its `bow` frames) `bowshotwalk`. @param {string} act */
export const onTheMove = (act) => (act === 'bow' ? 'bowshotwalk' : `${act}walk`);

/**
 * Whether `look` plays action `act` on the move, its weapon put away (`worn`, the cast) or held: every layer it stacks in
 * the action drawn on the move and both its strips listed. Never in the saddle or on the bench.
 * @param {any} look @param {string} act @param {boolean} worn @param {Set<string> | null | undefined} listed
 */
export function playsOnTheMove(look, act, worn, listed, looks = LOOKS) {
  const own = looks.bodies?.[look?.body];
  const anim = onTheMove(act);
  if (!listed || !own?.anims?.[anim] || look.mounted || look.seated) return false;
  const stacked = worn ? lookAs(look, { worn: 'sheath' }, looks) : look;
  const layers = layersOf(stacked, act, looks);
  return layers.length > 0 && layers.every((layer) => !!own.layers?.[layer]?.includes(anim) &&
    listed.has(layerPath(look.body, layer, anim)) && listed.has(layerPath(look.body, layer, anim, true)));
}

/**
 * The own records a person's look gains for its actions on the move, five views each: the strokes its blows strike in
 * (not one the thrust stands in for), its gun's shot and reload, its bow's or crossbow's shot, and the cast, worn.
 * @param {any} look @param {Set<string> | null | undefined} listed
 */
export function onTheMoveEntries(look, listed, looks = LOOKS) {
  /** @type {[string, boolean][]} */
  const acts = [];
  for (const stroke of BLOW_STROKES) {
    const rec = look.own?.[FORGE_MOVES[/** @type {'blowover'} */ (blowSlot(stroke))]];
    if (rec && !rec.stands) acts.push([rec.anim, false]);
  }
  const gun = look.gun ? GUN_MOVES[/** @type {'rifle'} */ (look.gun)] : null;
  if (gun) acts.push([gun.attack, false], ...(gun.reload ? /** @type {[string, boolean][]} */ ([[gun.reload, false]]) : []));
  if (look.bow) acts.push(['bow', false]);
  acts.push([CAST_MOVE, true]);
  /** @type {any[]} */
  const out = [];
  for (const [act, worn] of acts) {
    if (!playsOnTheMove(look, act, worn, listed, looks)) continue;
    const anim = onTheMove(act), frames = looks.bodies[look.body].anims[anim].frames;
    for (let view = 0; view < VIEWS; view++) out.push({ anim, view, frames, ...(worn ? { worn: 'sheath' } : {}) });
  }
  return out;
}
