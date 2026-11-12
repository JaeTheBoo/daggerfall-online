// @ts-check
// Hair on the forge's bodies. Daggerfall draws a player's hair as part of the head: each race and gender has ten
// faces (FACE<gender><race>I0.CIF), and the face picks the hair. The forge renders a few styles on each body
// (tools/sprite-forge/hair.py), each a layer in a grey, and colours it as a frame is composed: the grey's step on the
// race's own hair colour, read off those faces (forgeHairColours.json, tools/sprite-forge/haircolours.mjs). A face
// picks its style and its colour. No hair is drawn under a helm or a hood, as Daggerfall's helmed women (TEXTURE.487,
// 481) show none, and the Argonian has none. Hair that hangs is hung clear of armour where armour is worn, and over a
// cloak's back where a cloak is.
import COLOURS from './forgeHairColours.json' with { type: 'json' };

/** Each body's styles: his cropped, to the shoulders, or tied back; hers long, short, in a braid or in two tails. */
export const HAIR_STYLES = Object.freeze({
  male: Object.freeze(['crop', 'shoulder', 'tied']),
  female: Object.freeze(['long', 'short', 'braid', 'tails']),
});
/** The colours hair is drawn in, as the faces show them. */
export const HAIR_COLOURS = Object.freeze(['black', 'grey', 'white', 'brown', 'auburn', 'red', 'blond', 'teal', 'green']);
/** A style's layer. @param {string} style */
export const hairLayerOf = (style) => `hair_${style}`;
/** The styles that hang (tools/sprite-forge/hair.py HANGING): each drawn hung clear of the body or of the armour
 *  (`_plated`), and over a cloak or not (`_cloaked`). A crop has nothing to hang. */
export const HANGING = Object.freeze(['braid', 'long', 'short', 'shoulder', 'tails', 'tied']);
const HUNG = Object.freeze(['', '_plated', '_cloaked', '_plated_cloaked']);
/** Every hair layer of either body. */
export const HAIR_LAYERS = Object.freeze([...new Set(Object.values(HAIR_STYLES).flat()
  .flatMap((style) => (HANGING.includes(style) ? HUNG : ['']).map((way) => `${hairLayerOf(style)}${way}`)))].sort());
/** The faces each race and gender has: FACE<gender><race>I0.CIF's records. */
export const FACES = 10;

/**
 * Each race's ten faces on each body, in Daggerfall's order (records 0..9): the style and the colour of the hair each
 * shows, read by eye off the pictures; '' a bald head. The Argonian's faces have no hair. A Khajiit's do.
 */
export const FACE_HAIR = Object.freeze({
  male: Object.freeze({
    breton: ['crop grey', 'shoulder black', 'crop grey', 'shoulder black', 'shoulder red', 'crop black', 'crop black',
      'shoulder red', 'tied brown', 'shoulder black'],
    redguard: ['crop black', 'crop black', 'shoulder black', 'shoulder black', 'shoulder black', 'shoulder black',
      'crop black', 'shoulder black', 'shoulder black', 'shoulder black'],
    nord: ['shoulder blond', 'shoulder blond', '', 'shoulder blond', 'tied blond', 'shoulder blond', 'shoulder blond',
      'shoulder red', 'shoulder brown', 'shoulder brown'],
    darkelf: ['shoulder brown', 'shoulder black', 'crop brown', 'crop red', 'shoulder white', 'shoulder black',
      'shoulder blond', 'shoulder white', 'crop black', 'shoulder brown'],
    highelf: ['shoulder red', 'shoulder black', 'crop grey', 'shoulder white', 'shoulder black', 'crop black',
      'shoulder white', 'shoulder grey', 'crop brown', 'shoulder black'],
    woodelf: ['shoulder black', 'shoulder black', 'shoulder black', 'shoulder brown', 'shoulder black', 'tied blond',
      'shoulder brown', 'crop black', 'tied brown', 'shoulder auburn'],
    khajiit: ['crop brown', 'shoulder black', 'shoulder red', 'crop brown', 'shoulder red', 'shoulder white',
      'shoulder black', 'crop black', 'tied brown', 'shoulder black'],
  }),
  female: Object.freeze({
    breton: ['long red', 'long red', 'long teal', 'long auburn', 'tails brown', 'short black', 'long brown',
      'long brown', 'short auburn', 'long white'],
    redguard: ['braid brown', 'short black', 'short black', 'short auburn', 'long black', 'long black', 'short black',
      'short brown', 'long black', 'short black'],
    nord: ['long white', 'long white', 'braid blond', 'long grey', 'long black', 'short black', 'long black',
      'long auburn', 'long white', 'long white'],
    darkelf: ['tails brown', 'short black', 'long black', 'long red', 'long black', 'long red', 'long black',
      'long black', 'long black', 'long auburn'],
    highelf: ['long brown', 'tails brown', 'long black', 'long white', 'long white', 'long red', 'long black',
      'braid white', 'long black', 'long black'],
    woodelf: ['long red', 'short green', 'long blond', 'long grey', 'long black', 'short grey', 'long white',
      'short blond', 'long red', 'long auburn'],
    khajiit: ['long white', 'long red', 'long brown', 'long black', 'long red', 'short auburn', 'long brown',
      'long auburn', 'long red', 'short red'],
  }),
});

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

/** Whether a cloak is worn: its layers (a hooded one up covers the hair). @param {ReadonlyArray<string>} gear */
export const hairCloaked = (gear) => gear.some((layer) => /(^|_)cloak(_|$)/.test(layer));

/**
 * The layer a style's hair is drawn as with what is worn: hung clear of the armour where `plated` (wornLook's: a
 * cuirass, greaves or boots, or pauldrons), and over a cloak's back where `cloaked`. A crop is its own layer always.
 * @param {string} layer a style's layer (hairLayerOf) @param {{ plated?: boolean, cloaked?: boolean }} worn
 */
export function hairHung(layer, { plated = false, cloaked = false } = {}) {
  if (!HANGING.includes(layer.replace(/^hair_/, ''))) return layer;
  return `${layer}${plated ? '_plated' : ''}${cloaked ? '_cloaked' : ''}`;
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
