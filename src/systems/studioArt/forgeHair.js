// @ts-check
// Hair on the forge's bodies. Daggerfall draws a player's hair as part of the head: each race and gender has ten
// faces (FACE<gender><race>I0.CIF), and the face picks the hair. The forge renders a few styles on each body
// (tools/sprite-forge/hair.py), each a layer in a grey, and colours it as a frame is composed: the grey's step on the
// race's own hair colour, read off those faces (forgeHairColours.json, tools/sprite-forge/haircolours.mjs). A face
// picks its style and its colour. No hair is drawn under a helm or a hood, as Daggerfall's helmed women (TEXTURE.487,
// 481) show none, and the Argonian has none. Hair that hangs is hung clear of armour where armour is worn, and on a
// cloak's own surface where a cloak is. A Khajiit's is drawn on its own head.
import COLOURS from './forgeHairColours.json' with { type: 'json' };
import FACES_MEASURED from './forgeHairFaces.json' with { type: 'json' };

/** Each body's styles: his cropped, to the shoulders, or tied back; hers long, short, in a braid or in two tails. */
export const HAIR_STYLES = Object.freeze({
  male: Object.freeze(['crop', 'shoulder', 'tied']),
  female: Object.freeze(['long', 'short', 'braid', 'tails']),
});
/** The colours hair is drawn in, as the faces show them. */
export const HAIR_COLOURS = Object.freeze(['black', 'grey', 'white', 'brown', 'auburn', 'red', 'blond', 'teal', 'green']);
/** A style's layer. @param {string} style */
export const hairLayerOf = (style) => `hair_${style}`;
/** The styles that hang (tools/sprite-forge/hair.py HANGING): each drawn over the body or over armour (`_plated`).
 *  A crop has nothing to hang. */
export const HANGING = Object.freeze(['braid', 'long', 'short', 'shoulder', 'tails', 'tied']);
/** The styles long enough to reach a cloak's collar (hair.py CLOAKED): each also drawn lying over a casual cloak
 *  (`_cloaked`) or a formal one's fur (`_furred`), as it hangs over the body or over armour (`_plated_`). */
export const CLOAKED = Object.freeze(['braid', 'long', 'shoulder', 'tails', 'tied']);
/** Each way a style that reaches a cloak is drawn (hair.py WAYS); one that hangs short of it the first two. */
export const WAYS = Object.freeze(['', '_plated', '_cloaked', '_plated_cloaked', '_furred', '_plated_furred']);
/** The beast race with hair, drawn on its own head (`<layer>_khajiit`); the Argonian has none. */
export const BEAST = 'khajiit';
const waysOf = (style) => (CLOAKED.includes(style) ? WAYS : HANGING.includes(style) ? WAYS.slice(0, 2) : ['']);
/** The faces each race and gender has: FACE<gender><race>I0.CIF's records. */
export const FACES = 10;

/**
 * Each race's ten faces on each body, in Daggerfall's order (records 0..9): the style and the colour of the hair each
 * shows, measured off the pictures by tools/sprite-forge/hairfaces.mjs; '' a bald head. The Argonian's faces have no
 * hair. A Khajiit's do.
 */
export const FACE_HAIR = /** @type {Readonly<Record<string, Readonly<Record<string, string[]>>>>} */ (FACES_MEASURED);

/** The styles a Khajiit's faces show on a body, drawn on its own head (hair.py `beast_styles`). @param {string} body */
export const beastStyles = (body) => HAIR_STYLES[body]?.filter((style) =>
  (FACE_HAIR[body]?.[BEAST] ?? []).some((f) => f.split(' ')[0] === style)) ?? [];

/** Every hair layer of either body (hair.py LAYERS): each style's ways, and the Khajiit's own for its styles. */
export const HAIR_LAYERS = Object.freeze([...new Set(Object.keys(HAIR_STYLES).flatMap((body) =>
  [['', HAIR_STYLES[body]], [`_${BEAST}`, beastStyles(body)]].flatMap(([race, styles]) =>
    styles.flatMap((style) => waysOf(style).map((way) => `${hairLayerOf(style)}${way}${race}`)))))].sort());

/**
 * The hair a face has on a body: its style's layer and its colour, or null (a bald face, an Argonian, a race or body
 * the table does not name). A face past the ten wraps round. @param {string} body @param {string | null | undefined}
 * race the forge's race (forgeRaces.js) @param {number | null | undefined} face its face (0..9)
 * @returns {{ layer: string, colour: string } | null}
 */
export function forgeHairOf(body, race, face) {
  const faces = race ? /** @type {Record<string, Record<string, string[]>>} */ (FACE_HAIR)[body]?.[race] : null;
  if (!faces) return null;
  const at = ((Math.trunc(Number(face) || 0) % FACES) + FACES) % FACES;
  const [style, colour] = (faces[at] ?? '').split(' ');
  return style && colour ? { layer: hairLayerOf(style), colour } : null;
}

/**
 * Whether what is worn covers the hair: a helm (it paints the face under it, `face_<set>`, and wears `helm_<set>`), a
 * class's helm or hood, or a hood up (a hooded garment, its hood not laid down).
 * @param {ReadonlyArray<string>} gear a look's gear layers
 */
export const hairCovered = (gear) => gear.some((layer) => /^(face|helm|hood)(_|$)/.test(layer) || /_hooded(_|$)/.test(layer));

/**
 * The cloak worn over hair (forgeWardrobe.js wornLook's hang): a formal one's fur or not, and whether it hangs over
 * armour; null with none (a hooded one up covers the hair). @param {ReadonlyArray<string>} gear
 * @returns {{ fur: boolean, plated: boolean } | null}
 */
export function hairCloakOf(gear) {
  for (const layer of gear) {
    const got = /^(casual|formal)_cloak(_short)?_(drape|skirted|plated|plated_skirted)$/.exec(layer);
    if (got) return { fur: got[1] === 'formal', plated: got[3].startsWith('plated') };
  }
  return null;
}

/**
 * The layer a style's hair is drawn as with what is worn: over a cloak's own surface as the cloak hangs (`cloak`,
 * hairCloakOf), where the style reaches it; else clear of the armour where `plated` (a cuirass, greaves, boots or
 * pauldrons). On a Khajiit, its own head's. A crop is its cap alone.
 * @param {string} layer a style's layer (hairLayerOf)
 * @param {{ plated?: boolean, cloak?: { fur: boolean, plated: boolean } | null, race?: string | null }} worn
 */
export function hairHung(layer, { plated = false, cloak = null, race = null } = {}) {
  const style = layer.replace(/^hair_/, '');
  const beast = race === BEAST ? `_${BEAST}` : '';
  if (!HANGING.includes(style)) return `${layer}${beast}`;
  if (cloak && CLOAKED.includes(style)) {
    return `${layer}${cloak.plated ? '_plated' : ''}${cloak.fur ? '_furred' : '_cloaked'}${beast}`;
  }
  return `${layer}${plated ? '_plated' : ''}${beast}`;
}

/**
 * A hair colour's ramp on a body, for a race: 16 colours darkest first, at even shares of the hair Daggerfall draws
 * in it on that race's faces; else the body's own across its races; else null.
 * @param {string} body @param {string | null | undefined} race @param {string} colour
 * @returns {number[][] | null}
 */
export function hairRamp(body, race, colour, colours = COLOURS) {
  const own = /** @type {any} */ (colours).bodies?.[body];
  return (race && own?.[race]?.[colour]) || own?.['*']?.[colour] || null;
}

/**
 * The ramp a look's layer is coloured by when it is the look's hair (`look.hair`): its grey's step on the race's hair
 * colour, as a dye's grey is laid on its ramp (forgeLayers.js). Null for any other layer.
 * @param {any} look @param {string} layer
 */
export function hairRampOf(look, layer, colours = COLOURS) {
  const hair = look?.hair;
  return hair && hair.layer === layer ? hairRamp(look.body, look.race, hair.colour, colours) : null;
}
