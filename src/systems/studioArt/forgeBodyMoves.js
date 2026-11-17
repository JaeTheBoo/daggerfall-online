// @ts-check
// THE BODY'S MOVES IN A PERSON'S DRESS: the run, crouched still and walking, the jump, the climb - hanging from a
// lip, shimmying along it, climbing a face, a mantle and a vault - and the dodge roll (tools/sprite-forge). Each is
// five views on a cell of its own. The run, the crouch and the jump are drawn with the weapon held and with it put
// away; the climb and the roll with it put away alone, as the hands are on the wall or the ground. A look plays a move, held or worn, only where every layer it stacks there
// is drawn and both its strips are listed. A move half drawn is left out, so the look keeps its whole archive and shows
// the picture it shows without the move. DFU draws no player in the world, so these are the game's own.
import LOOKS from './forgeLooks.json' with { type: 'json' };
import { layerPath, lookAs, beastOf, heldLayerOf, TORCH_LAYER, SPARK_LAYER, BOW_RUN } from './forgeLayers.js';
import { GUN_RUNS, CROSSBOW_RUN } from './forgeGuns.js';

/** The views a move is drawn from, front to back. */
const VIEWS = 5;
/** Drawn with the weapon held and with it put away; played over the idle and the walk alone. */
const HELD_AND_WORN = Object.freeze(['run', 'crouch_idle', 'crouch_walk', 'jump']);
/** Drawn with the weapon put away alone; played over any table, as the hands are on the wall or the ground. */
const WORN_ONLY = Object.freeze(['hang', 'shimmy', 'climb', 'mantle', 'vault', 'roll']);
/** Every body move, in the order a look's own records list them. */
export const BODY_MOVES = Object.freeze([...HELD_AND_WORN, ...WORN_ONLY]);

/** Whether `anim` is one of the body's moves. @param {any} anim */
export const isBodyMove = (anim) => BODY_MOVES.includes(anim);
/** Whether body move `anim` is drawn with the weapon held too: the run, the crouch and the jump. @param {any} anim */
export const bodyMoveHeld = (anim) => HELD_AND_WORN.includes(anim);

/** Whether a look holds a crossbow (forgeDressed.js lays it in `bow`). @param {any} look */
const holdsCrossbow = (look) => /^crossbow_/.test(look?.bow ?? '');
/** Whether a look holds a bow of the forge's own, a metal's (the class layer `bow` is Daggerfall's). @param {any} look */
const holdsBow = (look) => /^bow_/.test(look?.bow ?? '');

/**
 * The animation a look draws for body move `anim`: held, a gun's run is its sprint, a crossbow's its own and a bow's
 * its own (forgeGuns.js GUN_RUNS, CROSSBOW_RUN; forgeLayers.js BOW_RUN), as a blade's run would swing either about;
 * else the move itself.
 * @param {any} look @param {string} anim @param {boolean} worn
 */
export function bodyMoveDrawn(look, anim, worn) {
  if (worn || anim !== 'run') return anim;
  if (look?.gun) return GUN_RUNS[/** @type {'rifle'} */ (look.gun)] ?? anim;
  if (holdsBow(look)) return BOW_RUN;
  return holdsCrossbow(look) ? CROSSBOW_RUN : anim;
}

/**
 * Whether a person's look plays body move `move`, with the weapon put away (`worn`) or held. Every layer the look
 * stacks there must be drawn in the move and both its strips listed: its body (a beast race's own too), its hair, each
 * piece worn (a weapon worn on the body as well), the weapon in hand and the left fist's. A bow or a crossbow is held
 * in its own sprint alone, so a look holding one plays the other moves worn alone. A beast's face the index never draws is none, as
 * forgeDressed.js dressedWhole reads it. On the wall a torch is not drawn, so it never keeps a look off the climb.
 * @param {any} look @param {string} move @param {boolean} worn @param {Set<string> | null | undefined} listed
 */
export function bodyMovePlays(look, move, worn, listed, looks = LOOKS) {
  const own = looks.bodies?.[look?.body];
  const anim = bodyMoveDrawn(look, move, worn);
  const bow = look?.bow && !(anim !== move && (holdsCrossbow(look) || holdsBow(look)));   // held in its own sprint alone
  if (!listed || !own?.anims?.[anim] || look.mounted || (!worn && (bow || !bodyMoveHeld(move)))) return false;
  const drawn = own.layers ?? {};
  const has = (/** @type {string} */ layer) => !!drawn[layer]?.includes(anim) &&
    listed.has(layerPath(look.body, layer, anim)) && listed.has(layerPath(look.body, layer, anim, true));
  const stacked = lookAs(look, worn ? { worn: 'sheath' } : {});
  const beast = beastOf(stacked, anim, looks);
  const race = stacked.race && drawn[`body_${stacked.race}`] ? `body_${stacked.race}` : null;
  // the cast's spark rides the worn look for the cast alone; a torch is out on the wall
  const gear = (stacked.gear ?? []).filter((/** @type {string} */ layer) => layer !== SPARK_LAYER && !(layer === TORCH_LAYER && WORN_ONLY.includes(anim)))
    .filter((/** @type {string} */ layer) => !beast || beast.face(layer) === layer || drawn[beast.face(layer)])
    .map((/** @type {string} */ layer) => (beast ? beast.face(layer) : layer));
  const held = worn ? [] : [stacked.staff ?? heldLayerOf(stacked, anim, looks), stacked.off];
  return [race, beast?.body ?? 'body', stacked.hair?.layer, ...gear, ...held]
    .filter((layer) => layer != null).every((layer) => has(/** @type {string} */ (layer)));
}

/**
 * The own records a person's look gains for the body moves it plays (`bodyMovePlays`), five views each, its keyed
 * frames the index's; a worn one marked `worn: 'sheath'`, as the weapon worn's are. None in the saddle, or before the
 * studio lists its strips.
 * @param {any} look @param {Set<string> | null | undefined} listed
 */
export function bodyMoveEntries(look, listed, looks = LOOKS) {
  /** @type {any[]} */
  const out = [];
  for (const move of BODY_MOVES) {
    for (const worn of [false, true]) {
      if (!bodyMovePlays(look, move, worn, listed, looks)) continue;
      const anim = bodyMoveDrawn(look, move, worn), frames = looks.bodies[look.body].anims[anim].frames;
      const playedAs = anim !== move ? { as: move } : {};   // a gun's sprint plays as the run (forgePersonLook.js personMove)
      for (let view = 0; view < VIEWS; view++) out.push({ anim, view, frames, ...playedAs, ...(worn ? { worn: 'sheath' } : {}) });
    }
  }
  return out;
}
