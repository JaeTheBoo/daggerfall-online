// The forge's layers (tools/sprite-forge/layers.py): every animation rendered once on the bare male body and once on
// the bare female body, and each piece of gear and each weapon alone over the same frames, with each pixel's depth.
// A look (forgeLooks.json `looks`) names a class archive's body, gear and weapon. Its records are composed from those
// layers, the nearest surface at each pixel, over the class archive's own records and the forge's own archive beside
// it (forgeMoves.js), so any outfit plays any animation. A look that draws a bow is composed again with each bow the
// forge made, and one that carries a staff with each staff, in archives of their own (forgeBows.js, forgeStaffs.js).
// Composed once a record is asked, as a picture is decoded.
import LOOKS from './forgeLooks.json' with { type: 'json' };
import { dfLook, dfLookPaletteRgb } from '../../world/dfLook.js';
import { getDyeColorTable, DYE_TARGETS } from '../../characters/dyes.js';
import { forgeMovesArchive, FORGE_MOVES_SCALE } from './forgeMoves.js';
import { FORGE_BOW_LAYERS, forgeBowArchive, forgeBowDye } from './forgeBows.js';
import { FORGE_STAFF_LAYERS, forgeStaffArchive, forgeStaffDye } from './forgeStaffs.js';
import { FORGE_CROSSBOW_LAYERS, forgeCrossbowArchive, forgeCrossbowDye } from './forgeCrossbows.js';
import { raceSkinOf } from './forgeRaces.js';
import { hairRampOf } from './forgeHair.js';
import { keepHeld, setFrameMaker } from './forgeHeld.js';   // each built frame's weapon, for the weapon glow
import { CROSSBOW_RUN } from './forgeGuns.js';
import { ownArtCovers } from './forgeYields.js';   // the player's own art and a mod's outrank the forge's
import { keepDepth, forgeDepthByte } from './forgeDepth.js';   // and its body's depth, for what is worn on it
import { forgePlayingArchive, playingAnim, playingLayerOf, lookPlays, PLAYING_VIEWS } from './forgePlaying.js';
import { INSTRUMENT_KINDS } from '../instruments/instrumentIds.js';
import { recolorHorse, horseLookOfCode, HORSE_MOUNTS } from '../horse/horseCoats.js';   // a rider's horse in its coat
import { lookTexelsOf, dyeHorsePixel, dissolves } from '../horse/horseTexelDye.js';   // ...dyed on the 3D horse's texels
import { mirroredLook } from './forgeMirror.js';

/** Where the layers lie under the studio: `forge/layers/<body>/<layer>_<anim>.png` and its depth, `..._z.png`. */
export const LAYER_DIR = 'forge/layers';
/** How many decoded strips stay at hand: an archive's records draw on a few dozen, and the next archive's on others. */
const STRIPS_KEPT = 48;

/** A layer strip of the forge's, read off its studio path against the index (`looks`): its body, layer, animation and
 *  whether it holds the depth, or null. @param {string} path @param {any} [looks] */
export function forgeLayerFile(path, looks = LOOKS) {
  const match = /^forge\/layers\/([a-z]+)\/([a-z0-9_]+?)(_z|_t)?\.png$/.exec(String(path ?? ''));
  const body = match && looks?.bodies?.[match[1]];
  if (!body) return null;
  const [, who, name, depth] = match;
  // the longest animation the name ends in: `body_walk_bow` is the body in the walk at rest, not `body_walk` in the bow's
  const anim = Object.keys(body.anims ?? {}).filter((a) => name.endsWith(`_${a}`)).sort((a, b) => b.length - a.length)[0];
  const layer = anim && name.slice(0, -anim.length - 1);
  if (!layer || !body.layers?.[layer]?.includes(anim)) return null;
  if (depth === '_t' && layer !== HORSE_LAYER) return null;   // only the horse has a texel strip
  return { path, body: who, layer, anim, depth: depth === '_z', ...(depth === '_t' ? { texel: true } : {}), key: `forge-layer:${who}/${layer}_${anim}${depth ?? ''}` };
}

/** A layer strip's path. */
export const layerPath = (body, layer, anim, depth = false) => `${LAYER_DIR}/${body}/${layer}_${anim}${depth ? '_z' : ''}.png`;
/** The horse's texel strip in `anim` (tools/sprite-forge/layers.py): each pixel the texel of the 3D horse's body
 *  picture it shows, its column in red and its row in green, and what it shows in blue (horseTexelDye.js HORSE_KIND). */
export const texelPath = (body, anim) => `${LAYER_DIR}/${body}/${HORSE_LAYER}_${anim}_t.png`;

/** Every strip the index names: each body's layers in each animation it draws them, the colour and the depth. */
export function forgeLayerPaths(looks = LOOKS) {
  const out = [];
  for (const [body, own] of Object.entries(looks.bodies ?? {})) {
    for (const [layer, anims] of Object.entries(own.layers ?? {})) {
      for (const anim of anims) {
        out.push(layerPath(body, layer, anim), layerPath(body, layer, anim, true));
        if (layer === HORSE_LAYER) out.push(texelPath(body, anim));
      }
    }
  }
  return out.sort();
}

/**
 * The studio's listing says its strips by what the index names, not one path each (13,406 of them, most of its
 * bytes): `only` the strips shipped, or `missing` the named strips not shipped, whichever is shorter
 * (scripts/studioArtIndex.mjs). A strip not shipped is never listed, so no look is drawn without it.
 * @param {ReadonlyArray<string>} shipped the strips the folder holds @returns {{ only?: string[], missing?: string[] }}
 */
export function forgeLayerListing(shipped, looks = LOOKS) {
  const held = new Set(shipped.filter((path) => forgeLayerFile(path, looks)));
  const named = forgeLayerPaths(looks), missing = named.filter((path) => !held.has(path));
  return missing.length <= held.size ? { missing } : { only: [...held].sort() };
}

/** The strips a listing's `layers` says are shipped (forgeLayerListing), or none. @param {any} layers */
export function forgeLayersListed(layers, looks = LOOKS) {
  if (Array.isArray(layers?.only)) return layers.only.filter((path) => typeof path === 'string');
  if (!Array.isArray(layers?.missing)) return [];
  const missing = new Set(layers.missing);
  return forgeLayerPaths(looks).filter((path) => !missing.has(path));
}

/** The horse a rider sits (the forge's riding.py): a layer of its own, drawn in the mounted animations alone. */
export const HORSE_LAYER = 'horse';
/** The torch lit in a person's fist (tools/sprite-forge/torch3p.py): a layer worn as gear, never on the wall. */
export const TORCH_LAYER = 'torch_l';
/** A player's own cast (tools/sprite-forge/casting.py), and the light in its hand: the spell's spark, Daggerfall's mage's. */
export const CAST_MOVE = 'cast';
export const SPARK_LAYER = 'spark';

/** A face painted in a helm's shade (`face_<set>`) or a raised hood's (`face_hooded`): the head is covered. */
const SHADED_FACE = /^face_/;

/**
 * The beast race a look wears its own body in, in `anim`, or null; and its head under a helm or a raised hood: its
 * body drawn helmed (`body_<race>_helmed`: no ear stands through the helm, no frill through its back) where the body
 * draws it, and its own face in the shade (`face_<race>`, `face_hooded_<race>`) in place of a man's.
 * @returns {{ race: string, body: string, face: (layer: string) => string } | null}
 */
export function beastOf(look, anim, looks = LOOKS) {
  const drawn = looks.bodies?.[look.body]?.layers ?? {};
  const race = look.race && drawn[`body_${look.race}`]?.includes(anim) ? look.race : null;
  if (!race) return null;
  const covered = look.gear.some((layer) => SHADED_FACE.test(layer)) && drawn[`body_${race}_helmed`]?.includes(anim);
  return { race, body: covered ? `body_${race}_helmed` : `body_${race}`,
    face: (layer) => (layer === 'face_hooded' ? `face_hooded_${race}` : SHADED_FACE.test(layer) ? `face_${race}` : layer) };
}

/** A look's own bare body whatever the animation: beastOf's, its helmed body where the body draws one. @param {any} look
 *  @param {Record<string, string[]>} drawn the body's layers */
export function beastBodyOf(look, drawn) {
  if (!look.race || !drawn[`body_${look.race}`]) return 'body';
  const helmed = `body_${look.race}_helmed`;
  return drawn[helmed] && (look.gear ?? []).some((/** @type {string} */ gear) => SHADED_FACE.test(gear)) ? helmed : `body_${look.race}`;
}

/** The layers a look stacks in `anim`: the bare body (a beast race's own, `beastOf`, where the body draws it), its hair
 *  (`look.hair`, forgeHair.js), its gear, its weapon (the bow in the bow's own frames: the look's `bow` where it names
 *  the one in hand and the body draws it, else the class's; a staff, the look's `staff` where it names one the body
 *  draws there, else the class's), the left fist's gun of a brace (`off`, forgeGuns.js), and the horse under it in a
 *  mounted animation - those its body draws in that animation. A beast's face under a helm or a hood is its own. */
export function layersOf(look, anim, looks = LOOKS) {
  const drawn = looks.bodies?.[look.body]?.layers ?? {};
  const beast = beastOf(look, anim, looks);
  const gear = beast ? look.gear.map(beast.face) : look.gear;
  const hair = look.hair?.layer ? [look.hair.layer] : [];
  return [beast?.body ?? 'body', ...hair, ...gear, heldLayerOf(look, anim, looks), look.off, HORSE_LAYER, mountLayerOf(look)].filter((n) => drawn[n]?.includes(anim));
}

/** The layer of the shop's mount look a rider's horse wears (`look.coat`'s mount, horseCoats.js): its own pieces
 *  (tools/sprite-forge/barding.py), drawn over the horse in a mounted animation; null for none. @param {any} look */
export function mountLayerOf(look) {
  const mount = HORSE_MOUNTS[horseLookOfCode(look?.coat ?? 0).mount];
  return mount && mount !== 'none' ? `${HORSE_LAYER}_${mount}` : null;
}

/** The mounted animations a body draws: those it draws the horse in, each with its frames. @returns {Record<string, number>} */
export function mountedAnims(body, looks = LOOKS) {
  const own = looks.bodies?.[body];
  return Object.fromEntries((own?.layers?.[HORSE_LAYER] ?? []).map((a) => [a, own.anims[a].frames]));
}

/** The bow at rest (layers.py BOW_REST): each animation a carried weapon shows in, and its twin a look with a bow or a
 *  crossbow in hand plays instead - the bow in the left fist, the right hand empty (forgeDressed.js dressedLook). */
export const AT_REST = Object.freeze({ walk: 'walk_bow', idle: 'idle_bow', hurt: 'hurt_bow', walk_staff: 'walk_bow',
  idle_staff: 'idle_bow', hurt_staff: 'hurt_bow', parry: 'parry_bow', warcry: 'warcry_bow', breathe: 'breathe_bow' });
/** A bow's own holds (tools/sprite-forge/bowhold.py), a bow's alone: its combat hold and its walk, both hands on the
 *  bow and the string drawn part way, played where the bow at rest would be once the bow is drawn in them. A crossbow
 *  and a torch keep the bow at rest (AT_REST). */
export const BOW_HOLD = Object.freeze({ walk: 'bowwalk', idle: 'bowready', walk_staff: 'bowwalk', idle_staff: 'bowready' });
/** A bow's own sprint: the bow level in the left fist, an arrow in the right (bowhold.py). */
export const BOW_RUN = 'bowrun';
/** Where a look's own bow is in hand outside the bow's frames: at rest, in its own holds, and let fall as any weapon
 *  is; a crossbow's sprint and a bow's too. */
const BOW_HELD = new Set([...Object.values(AT_REST), ...Object.values(BOW_HOLD), 'death', 'fallen', CROSSBOW_RUN, BOW_RUN]);

/** The layer a look holds in its hand in `anim`: the instrument in its playing, the bow in the bow's frames (a look's
 *  own bow at rest, in its fall and a crossbow in its sprint, where the body draws it there), else its staff or its
 *  weapon. */
export function heldLayerOf(look, anim, looks = LOOKS) {
  const instrument = playingLayerOf(anim);
  if (instrument) return instrument;
  const drawn = looks.bodies?.[look.body]?.layers ?? {};
  const bow = look.bow && drawn[look.bow]?.includes('bow') ? look.bow : 'bow';
  if (anim === 'bow') return bow;
  if (look.bow && BOW_HELD.has(anim) && drawn[look.bow]?.includes(anim)) return look.bow;
  return look.staff && drawn[look.staff]?.includes(anim) ? look.staff : look.weapon;
}

/** A layer's cell and root in `anim`: its own where the index gives it one (a beast's body, drawn past the bare
 *  body's cell), else the animation's. */
export function layerCellOf(looks, body, layer, anim) {
  const own = looks.bodies[body];
  return own.cells?.[layer]?.[anim] ?? own.anims[anim];
}

/** The look a record is drawn in: a record of the weapon worn (`worn: 'sheath'`, forgePersonLook.js) wears what its look
 *  wears with every weapon put away, nothing in either fist; any other record the look itself. A mirrored view's twin
 *  (`mirror`, forgeMirror.js) wears each hip piece at the other hip, so the mirror lays it back at its own.
 *  @param {any} look @param {{ worn?: string, mirror?: boolean, anim?: string }} rec */
export function lookAs(look, rec, looks = LOOKS) {
  const worn = rec?.worn !== 'sheath' || !look.sheath ? look : { ...look, gear: look.sheath.gear, dyes: look.sheath.dyes,
    weapon: null, off: undefined, bow: undefined, staff: undefined, gun: undefined, shield: undefined };
  return rec?.mirror ? mirroredLook(worn, /** @type {string} */ (rec.anim), looks) ?? worn : worn;
}

/** A person's own record drawn on a class record's canvas (forgePersonLook.js: the weapon worn in the idle, the walk
 *  and the hurt), as that class record with its move; null for any other. @param {any} look @param {any} rec */
export function ownOnRecord(look, rec, looks = LOOKS) {
  return rec?.record == null ? null : { ...looks.looks[look.base].records[rec.record], anim: rec.anim, keys: rec.keys, grow: rec.grow };
}

/** The box every layer a look stacks in `anim` fills, about the body's root: its canvas, and the root's place on it. */
export function lookCell(look, anim, looks = LOOKS) {
  let left = 0, top = 0, right = 0, low = 0;
  const stacked = layersOf(look, anim, looks);
  // a beast's own body stands in for the bare one, whose cell may reach past it
  for (const layer of stacked.length ? stacked : ['body']) {
    const { cell, root } = layerCellOf(looks, look.body, layer, anim);
    left = Math.max(left, root[0]);
    top = Math.max(top, root[1]);
    right = Math.max(right, cell[0] - root[0]);
    low = Math.max(low, cell[1] - root[1]);
  }
  return { cell: [left + right, top + low], root: [left, top] };
}

/** Whether a look is drawn in the bow's frames, where a bow or a crossbow is held. @param {any} look */
const drawsBow = (look) => look.records.some((rec) => rec.anim === 'bow');

/** What a look may be drawn holding instead of its class's: each bow and each crossbow in the bow's frames, each staff
 *  in place of the class staff. Each kind: its layers, the look's key naming the one in hand, the animation its strips
 *  must hold, its archives and dyes, and whether a look carries one. A crossbow keeps its own colours. */
const WIELDED = Object.freeze([
  { layers: FORGE_BOW_LAYERS, key: 'bow', anim: () => 'bow', archive: forgeBowArchive, dye: forgeBowDye,
    carries: drawsBow },
  { layers: FORGE_STAFF_LAYERS, key: 'staff', anim: (look) => look.records[0]?.anim, archive: forgeStaffArchive,
    dye: forgeStaffDye, carries: (look) => look.weapon === 'staff' },
  { layers: FORGE_CROSSBOW_LAYERS, key: 'bow', anim: () => 'bow', archive: forgeCrossbowArchive,
    dye: forgeCrossbowDye, carries: drawsBow },
]);

/** How much nearer than it lies each layer is drawn, in depth's units: armour over the clothes it lies on, what hangs
 *  over the armour (forgeLooks.json `order`, metres). @param {string} layer */
const biasOf = (layer, looks = LOOKS) => Math.round((looks.order?.[layer] ?? 0) * (looks.depth?.scale ?? 10000));
/** How much nearer an armour piece is drawn over a layer of lower order on the torso (forgeLooks.json `cover`): a
 *  belt or a sash stands well out from the body, and the cuirass's own belt lies over it. */
const coverOf = (layer, looks = LOOKS) => Math.round((looks.cover?.[layer] ?? 0) * (looks.depth?.scale ?? 10000));
/** A weapon worn on the body (forgeLooks.json `under`, its reach) and a drape, the outer of them by order over the
 *  other. A worn weapon over a cloak or a skirt is drawn over it wherever the weapon lies over the body, however far
 *  out the drape hangs; past the body's outline within its reach; behind the body, as they lie. A drape over a worn
 *  weapon covers it seen from the side round to the back, or from ahead where it lies over the body. */
const underOf = (layer, looks = LOOKS) => Math.round((looks.under?.[layer] ?? 0) * (looks.depth?.scale ?? 10000));

/** The parts of the body a depth strip's blue names (the forge's fit.py `PIECE_OF`): none, the arms, the head, the
 *  feet, a weapon, what hangs free, the horse under a rider, hair. Every other number is one of the body's own parts. */
export const PART = Object.freeze({ none: 0, torso: 1, armL: 2, armR: 3, head: 6, footL: 7, footR: 8, weapon: 9, drape: 10, horse: 11, hair: 12 });
const NO_HANG = new Set([PART.armL, PART.armR, PART.footL, PART.footR, PART.weapon]);

/**
 * Whether two layers' orders weigh where their texels meet, by the parts of the body they show there: on one part (a
 * shirt and the cuirass over it), or a drape over what it hangs over (a robe over the legs, a cloak over another
 * drape), but never a drape over an arm, a foot or a weapon, nor anything over a weapon. A strip naming no part weighs as
 * before. The horse is no part of the rider, so where it meets one, depth alone decides. @param {number} a @param {number} b
 */
export function ordersMeet(a, b) {
  if (a === PART.horse || b === PART.horse) return false;
  if (a === PART.none || b === PART.none) return true;
  if (a === PART.weapon || b === PART.weapon) return false;
  if (a === b) return true;
  if (a === PART.drape) return !NO_HANG.has(b);
  if (b === PART.drape) return !NO_HANG.has(a);
  return false;
}

/**
 * A dye's ramp: its 16 palette colours darkest first (Daggerfall's clothing band for the dye, or with `target`
 * WeaponsAndArmor its metal's table), or null with no palette laid on. @param {number} dye
 */
export function dyeRamp(dye, rgb = dfLookPaletteRgb(), target = DYE_TARGETS.Clothing) {
  const run = getDyeColorTable(dye, target);
  if (!rgb || !run) return null;
  return run.map((i) => [rgb[i * 3], rgb[i * 3 + 1], rgb[i * 3 + 2]]).sort((a, b) => a[0] + a[1] + a[2] - (b[0] + b[1] + b[2]));
}

/** Every animation a look's records play. */
/** The animations a look plays: its class records' and its own. @param {any} look */
export const forgeLookAnims = (look) => [...new Set([...look.records, ...look.own].map((rec) => rec.anim))];

/**
 * One frame of a look composed: each layer's cell (a row a view, a column a keyed frame) on the record's canvas, its
 * root on the record's place, the nearest surface at each pixel, each layer drawn nearer by its order where it meets
 * another on one part (`ordersMeet`; on the torso, armour by its `cover`). A dyeable layer's grey is laid on its
 * dye's ramp by brightness (`dyes`; `metal`, an armour's table), `shade` steps down (negative, up), the hair's on its
 * colour's (forgeHair.js); the skin takes the look's `race` (forgeRaces.js). Snapped to the palette (dfLook, grain 0).
 * @param {(path: string) => Promise<{width: number, height: number, data: Uint8Array} | null>} strip
 */
export async function composeFrame(look, anim, view, key, canvas, place, strip, looks = LOOKS) {
  const [width, height] = canvas;
  const out = new Uint8Array(width * height * 4);
  const best = new Int32Array(width * height).fill(0x7fffffff);   // the nearest texel's depth as it lies
  const bestBias = new Int32Array(width * height), bestCover = new Int32Array(width * height);
  const bestUnder = new Int32Array(width * height);
  const worn = new Int32Array(width * height).fill(0x7fffffff);   // the nearest of the body and what is worn on it
  const outside = view >= 2;   // from the side round to the back a drape shows only its outside
  const onBody = (at, texelDepth) => worn[at] !== 0x7fffffff && texelDepth < worn[at];   // in front of the body there
  const over = (at, texelDepth) => outside || onBody(at, texelDepth);   // a drape there lies over the body
  const bestPart = new Uint8Array(width * height);
  const held = new Uint8Array(width * height), hand = heldLayerOf(look, anim, looks);   // the weapon in hand's
  const light = new Uint8Array(width * height);   // the cast's spark's, dyed in its element when drawn
  let lit = false;
  const dyeable = new Set(looks.dye ?? []), metal = new Set(looks.metal ?? []);
  let horseDyed = false;   // the horse dyed on its texels: no dye after the frame is composed
  for (const layer of layersOf(look, anim, looks)) {
    const inHand = layer === hand || layer === look.off ? 1 : 0;   // the left fist's gun of a brace glows as the right's
    const spark = layer === SPARK_LAYER ? 1 : 0;
    const [colour, depth] = await Promise.all([strip(layerPath(look.body, layer, anim)), strip(layerPath(look.body, layer, anim, true))]);
    if (!colour || !depth) continue;
    // the horse's pixels each the texel of the 3D horse they show: dyed in the rider's horse's look as the 3D horse is
    const [texels, horseLook] = layer === HORSE_LAYER
      ? await Promise.all([Promise.resolve().then(() => strip(texelPath(look.body, anim))).catch(() => null), lookTexelsOf(look.coat ?? 0)]) : [null, null];
    const byTexel = texels?.width === colour.width && texels?.height === colour.height && horseLook ? texels.data : null;
    if (byTexel) horseDyed = true;
    const { cell: [cellW, cellH], root } = layerCellOf(looks, look.body, layer, anim);
    const dx = root[0] - place[0], dy = root[1] - place[1];   // a canvas pixel's place in the layer's cell
    const bias = biasOf(layer, looks), cover = coverOf(layer, looks), under = underOf(layer, looks);
    const target = metal.has(layer) ? DYE_TARGETS.WeaponsAndArmor : DYE_TARGETS.Clothing;
    const ramp = hairRampOf(look, layer) ??
      (dyeable.has(layer) && look.dyes?.[layer] != null ? dyeRamp(look.dyes[layer], undefined, target) : null);
    const shade = look.shade?.[layer] ?? 0;   // steps down its ramp (up, negative): a class's cloth as Daggerfall draws it
    const skin = raceSkinOf(layer, look.body, look.race, view);
    const rgb = [0, 0, 0];
    for (let y = 0; y < height; y++) {
      const cellY = y + dy;
      if (cellY < 0 || cellY >= cellH) continue;
      const row = (view * cellH + cellY) * colour.width + key * cellW;
      for (let x = 0; x < width; x++) {
        const cellX = x + dx;
        if (cellX < 0 || cellX >= cellW) continue;
        const src = (row + cellX) * 4;
        if (!colour.data[src + 3]) continue;
        if (byTexel && dissolves(horseLook, byTexel[src + 2], byTexel[src], byTexel[src + 1], x, y)) continue;   // a ghost's legs fade
        const at = y * width + x, lies = depth.data[src] * 256 + depth.data[src + 1], part = depth.data[src + 2];
        if (part !== PART.drape && part !== PART.horse && !under && lies < worn[at]) worn[at] = lies;
        if (best[at] !== 0x7fffffff) {
          const meet = ordersMeet(part, bestPart[at]);
          let mine = meet ? bias : 0, theirs = meet ? bestBias[at] : 0;
          if (part === PART.torso && bestPart[at] === PART.torso) {   // armour over the clothes under it
            if (cover && bestBias[at] < bias) mine = cover;
            else if (bestCover[at] && bias < bestBias[at]) theirs = bestCover[at];
          }
          let wins = null;   // a drape and a worn weapon: whether this texel is drawn, whatever the depths
          const bare = worn[at] === 0x7fffffff;   // no body here: the weapon past its outline, as a skirt's flare is
          if (part === PART.drape && bestUnder[at]) {   // the drape after the worn weapon
            if (bias <= bestBias[at]) {
              if (onBody(at, best[at])) wins = false;
              else if (bare) theirs += bestUnder[at];
            } else if (over(at, lies)) wins = true;
          }
          if (bestPart[at] === PART.drape && under) {   // the worn weapon after the drape
            if (bias >= bestBias[at]) {
              if (onBody(at, lies)) wins = true;
              else if (bare) mine += under;
            } else if (over(at, best[at])) wins = false;
          }
          if (wins === false || (wins === null && lies - mine >= best[at] - theirs)) continue;
        }
        best[at] = lies;
        bestBias[at] = bias;
        bestCover[at] = cover;
        bestUnder[at] = under;
        bestPart[at] = part;
        held[at] = inHand;
        light[at] = spark;
        rgb[0] = colour.data[src]; rgb[1] = colour.data[src + 1]; rgb[2] = colour.data[src + 2];
        if (skin) skin(rgb);
        if (byTexel) {
          dyeHorsePixel(out, at * 4, colour.data, src, horseLook, byTexel[src + 2], byTexel[src], byTexel[src + 1]);
          out[at * 4 + 3] = 255;
          continue;
        }
        const [red, green, blue] = rgb;
        const dyed = ramp && red === green && green === blue ? ramp[Math.max(0, Math.min(15, ((red * 16) >> 8) - shade))] : null;
        out[at * 4] = dyed ? dyed[0] : red;
        out[at * 4 + 1] = dyed ? dyed[1] : green;
        out[at * 4 + 2] = dyed ? dyed[2] : blue;
        out[at * 4 + 3] = 255;
        if (spark) lit = true;
      }
    }
  }
  if (look.coat && !horseDyed) {   // no texel strip or no 3D coat: the horse dyed on the picture, the rider spared
    const spare = new Uint8Array(width * height);
    for (let at = 0; at < spare.length; at++) spare[at] = bestPart[at] === PART.horse ? 0 : 1;
    out.set(recolorHorse({ width, height, colors: out }, look.coat, { bottomFirst: false, spare, view }).colors);
  }
  const pic = /** @type {any} */ (dfLook({ width, height, data: out }, 0, 0));
  pic.held = held;   // 1 where the weapon in hand shows (forgeHeld.js), top row first
  if (lit) pic.light = light;   // 1 where the spark shows, top row first: its yellow is dyed by the cast (eotbDressed.js)
  pic.depth = depthBytes(best, looks);   // how deep the drawn texel stands at each pixel (forgeDepth.js), top row first
  return pic;
}

/** The composed frame's depth a byte a pixel (forgeDepth.js forgeDepthByte), 0 where nothing is drawn: each layer's
 *  depth is `(depth - base) * scale` along the forge eye's line (layers.py), the feet at 0. */
function depthBytes(/** @type {Int32Array} */ best, /** @type {any} */ looks) {
  const base = looks.depth?.base ?? -3, scale = looks.depth?.scale ?? 10000;
  const bytes = new Uint8Array(best.length);
  for (let i = 0; i < best.length; i++) if (best[i] !== 0x7fffffff) bytes[i] = forgeDepthByte(best[i] / scale + base);
  return bytes;
}

/** A frame built for the texture door, its weapon kept (forgeHeld.js) under its archive's record's frame. */
/**
 * A class record's canvas as the forge draws it: Daggerfall's, grown by the record's `grow` (its own for a gun's move,
 * forgeGuns.js; else forgeLooks.json's, by tools/forgeCanvas.mjs) - `side` each side, its middle Daggerfall's, `top`
 * over the head, the feet on its bottom - so no layer is cut. `quad` is how much bigger than the record its picture
 * stands, across and up (render/renderer.js draws the billboard so); null where the canvas is the record's own.
 * @param {any} looks @param {number | string} base the class archive whose records these are @param {number} record
 */
export function recordCanvas(looks, base, record, rec = looks.looks[base].records[record]) {
  const [side, top] = rec.grow ?? looks.grow?.[base]?.[record] ?? [0, 0];
  const [width, height] = rec.canvas;
  return { canvas: [width + 2 * side, height + top], place: [rec.place[0] + side, rec.place[1] + top],
    quad: side || top ? [(width + 2 * side) / width, (height + top) / height] : null };
}

/** Frame `key` of class archive `base`'s record `record` (`rec`, a dressed look's swing renamed), composed on its
 *  forge canvas, its soles on the canvas's bottom row (recordLift); the picture carries its `quad`. */
export async function composeRecord(look, base, record, rec, key, strip, looks = LOOKS) {
  const { canvas, place, quad } = recordCanvas(looks, base, record, rec);
  const lift = await liftOf(look, rec, key, strip, looks);
  const pic = await composeFrame(look, rec.anim, rec.view, key, canvas, [place[0], place[1] + lift], strip, looks);
  if (pic && quad) pic.quad = quad;
  return pic;
}

/** The forge's own moves that lie on the ground: the corpse marker stands their picture's bottom row on the floor. */
const LAID = new Set(['death', 'fallen']);

/** The layer a look's feet are read off in `anim`: its bare body (a beast race's own, where the body draws it). */
export function groundLayerOf(look, anim, looks = LOOKS) {
  const drawn = looks.bodies?.[look.body]?.layers ?? {};
  const own = beastOf(look, anim, looks)?.body ?? 'body';
  return drawn[own]?.includes(anim) ? own : null;
}

/**
 * A bare body strip's soles: for each view and keyed frame, the lowest row of its cell the depth names a foot
 * (PART.footL, PART.footR), else its lowest opaque row, else -1. A beast's tail can hang under its soles, so the
 * feet are read by their part. @param {any} colour @param {any} depth @param {number} cellW @param {number} cellH
 */
export function solesOf(colour, depth, cellW, cellH) {
  const frames = Math.max(1, Math.round(colour.width / cellW));
  const feet = new Int16Array(5 * frames).fill(-1), low = new Int16Array(5 * frames).fill(-1);
  for (let y = Math.min(colour.height, 5 * cellH) - 1; y >= 0; y--) {
    const view = Math.floor(y / cellH), row = y - view * cellH;
    for (let x = 0; x < Math.min(colour.width, frames * cellW); x++) {
      const at = (y * colour.width + x) * 4;
      if (!colour.data[at + 3]) continue;
      const cell = view * frames + Math.floor(x / cellW), part = depth?.data?.[at + 2];
      if (low[cell] < 0) low[cell] = row;
      if (feet[cell] < 0 && (part === PART.footL || part === PART.footR)) feet[cell] = row;
    }
  }
  return feet.map((row, cell) => (row >= 0 ? row : low[cell]));
}

/** Each bare body strip's soles (solesOf): the newest read by its path, for the points laid on a frame
 *  (forgePoints.js), and by the decoded strip, read once. */
const SOLES = new Map();
const SOLES_OF = new WeakMap();

/**
 * How far a class record's frame is moved down its canvas (up, negative) so its bare body's soles stand on the
 * canvas's bottom row, where Daggerfall's ground line is. The forge fits a record's root once a record, and the soles
 * drift a few rows either side of it frame by frame: a foe floated and bobbed, or sank under the ground. `soles` is
 * the soles' row in the body's cell, `root` the cell's root. A lying frame stays: laidOnGround lays it.
 * @param {any} rec @param {number[]} root @param {number | null | undefined} soles
 */
export function groundLift(rec, root, soles) {
  if (soles == null || soles < 0 || LAID.has(rec.anim)) return 0;
  return rec.canvas[1] - 1 - (soles - root[1] + rec.place[1]);
}

/** The lift of a look's record's keyed frame (groundLift) once its body's soles have been read, else null. */
export function recordLift(look, rec, key, looks = LOOKS) {
  const layer = groundLayerOf(look, rec.anim, looks);
  if (!layer) return 0;
  const soles = SOLES.get(layerPath(look.body, layer, rec.anim));
  if (!soles) return null;
  const frames = Math.max(1, soles.length / 5);
  return key < frames ? groundLift(rec, layerCellOf(looks, look.body, layer, rec.anim).root, soles[rec.view * frames + key]) : 0;
}

/** recordLift, its body's strips read through `strip`. */
async function liftOf(look, rec, key, strip, looks) {
  const layer = groundLayerOf(look, rec.anim, looks);
  if (!layer || LAID.has(rec.anim)) return 0;
  const path = layerPath(look.body, layer, rec.anim);
  const [colour, depth] = await Promise.all([strip(path), strip(layerPath(look.body, layer, rec.anim, true))]);
  if (!colour?.data) return 0;
  let soles = SOLES_OF.get(colour);
  if (!soles) {
    const { cell } = layerCellOf(looks, look.body, layer, rec.anim);
    soles = solesOf(colour, depth, cell[0], cell[1]);
    SOLES_OF.set(colour, soles);
  }
  SOLES.set(path, soles);
  return recordLift(look, rec, key, looks) ?? 0;
}

/**
 * A death or fallen frame moved down its canvas until its lowest opaque row is the last: its cell keeps rows under the
 * root for a body falling toward the eye, so the picture otherwise floats over the floor the marker stands it on.
 * Its weapon, its spark and its depth move with it, and `gap` says how far, for the points the forge wrote of the cell
 * (forgePoints.js). Other animations pass unchanged. @param {string} anim @param {any} pic
 */
export function laidOnGround(anim, pic) {
  if (!LAID.has(anim) || !pic?.data) return pic;
  const { width, height, data } = pic;
  let low = -1;
  for (let y = height - 1; y >= 0 && low < 0; y--) for (let x = 0; x < width; x++) if (data[(y * width + x) * 4 + 3]) { low = y; break; }
  const gap = low < 0 ? 0 : height - 1 - low;
  if (!gap) return pic;
  data.copyWithin(gap * width * 4, 0, (height - gap) * width * 4);
  data.fill(0, 0, gap * width * 4);
  for (const mask of [pic.held, pic.light, pic.depth]) {   // a byte a pixel each, top row first
    if (!mask) continue;
    mask.copyWithin(gap * width, 0, (height - gap) * width);
    mask.fill(0, 0, gap * width);
  }
  pic.gap = gap;
  return pic;
}

/** How many of the forge's archives compose at once. A hall of foes asks for dozens together, and frames of many
 *  archives composed side by side push each other's strips out of the few kept, so a strip is decoded again and
 *  again; each lane keeps STRIPS_KEPT of its own. */
let lanes = 1, running = 0;
/** @type {{ run: () => Promise<any>, done: (out: any) => void, fail: (e: any) => void }[]} */
const waiting = [];
const inLane = (/** @type {() => Promise<any>} */ run) => new Promise((done, fail) => { waiting.push({ run, done, fail }); pump(); });
function pump() {
  while (running < lanes && waiting.length) {
    const job = /** @type {any} */ (waiting.shift());
    running++;
    job.run().then(job.done, job.fail).finally(() => { running--; pump(); });
  }
}
/** Set how many archives compose at once (the bench's seam, and a test's). @param {number} n */
export function setForgeLanes(n) { lanes = Math.max(1, Math.floor(n) || 1); pump(); }
/** How many decoded strips a listing keeps at hand: each lane's. */
const stripsKept = () => STRIPS_KEPT * lanes;
/**
 * One archive's frames composed together, an animation at a time, when the first is asked: each strip is decoded once
 * an archive, and only one animation's strips are held. `add(anim, run)` names a frame and answers its `build`; a frame
 * asked again after it was handed over is composed again on its own. A frame that failed hands over its failure.
 */
export function composeGroup() {
  /** @type {{ anim: string, run: () => Promise<any>, taken: boolean }[]} */
  const jobs = [];
  /** @type {Promise<any[]> | null} */
  let all = null;
  /** @type {any[]} each frame's failure, handed over in its place */
  const failed = [];
  const start = () => (all ??= inLane(async () => {
    const out = new Array(jobs.length).fill(null);
    for (const anim of new Set(jobs.map((job) => job.anim))) {   // an animation's frames side by side: they share its strips
      await Promise.all(jobs.map(async (job, at) => { if (job.anim === anim) out[at] = await job.run().catch((e) => { failed[at] = e; return null; }); }));
    }
    return out;
  }));
  return {
    /** @param {string} anim @param {() => Promise<any>} run */
    add(anim, run) {
      const at = jobs.push({ anim, run, taken: false }) - 1;
      return () => start().then((out) => {
        if (jobs[at].taken) return jobs[at].run();
        jobs[at].taken = true;
        const pic = out[at], error = failed[at];
        out[at] = failed[at] = null;
        if (error) throw error;   // the door keeps nothing of it, and asks again
        return pic;
      });
    },
  };
}

/**
 * An archive's frames' builds, by record and frame, handed to forgeHeld.js as the archive's maker: a frame still drawn
 * whose masks were let go is built again for them. Answers `made(record, frame, build)`, which files a build and
 * answers it. @param {number} archive
 */
export function frameMaker(archive) {
  /** @type {Array<Array<() => Promise<any>>>} */
  const builds = [];
  setFrameMaker(archive, (record, frame) => builds[record]?.[frame]?.() ?? null);
  return (/** @type {number} */ record, /** @type {number} */ frame, /** @type {() => Promise<any>} */ build) => {
    (builds[record] ??= [])[frame] = build;
    return build;
  };
}

export async function buildKeptHeld(archive, record, frame, pending) {
  const pic = await pending;
  if (pic?.held) keepHeld(archive, record, frame, pic.held, pic.width, pic.height, pic.light);
  if (pic?.depth) keepDepth(archive, record, frame, pic.depth, pic.width, pic.height, pic.gap ?? 0);   // and its body's depth
  return pic;
}

/**
 * The studio's layer strips: `listed` the strips its listing names, `strip(path)` one decoded, the last few kept, shared
 * by the class looks and the dressed ones. A strip not listed is null; a listed one that will not load rejects, so the
 * frame that stacks it fails whole and the texture door builds it again when it is asked again.
 * @param {ReadonlyArray<string>} files the studio's listing
 * @param {{ bytes: (path: string) => Promise<Uint8Array | null>, decode: (bytes: Uint8Array) => Promise<any> }} reader
 * @returns {{ listed: Set<string>, strip: (path: string) => Promise<any> }}
 */
export function forgeStripsOf(files, reader, looks = LOOKS) {
  const listed = new Set((files ?? []).filter((file) => forgeLayerFile(file, looks)));
  const kept = new Map();
  const strip = (/** @type {string} */ path) => {
    if (!listed.has(path)) return Promise.resolve(null);   // never shipped: nothing to fetch
    if (!kept.has(path)) {
      if (kept.size >= stripsKept()) kept.delete(kept.keys().next().value);
      const asked = Promise.resolve().then(() => reader.bytes(path)).then((b) => (b ? reader.decode(b) : null)).then((pic) => {
        if (!pic) throw new Error(`${path} would not load`);
        return pic;
      });
      // a strip that would not load is asked again by the next frame that needs it: a blip costs no frame for good
      asked.catch(() => { if (kept.get(path) === asked) kept.delete(path); });
      kept.set(path, asked);
    }
    return kept.get(path);
  };
  return { listed, strip };
}

/**
 * The texture door's entries for every look the listing holds all the strips of: each of its class archive's
 * records' frames, and each of its own archive's (39000 plus its number), built - composed - when first asked.
 * `reader.bytes` reads a studio path, `reader.decode` a PNG.
 * @param {ReadonlyArray<string>} files the studio's listing
 * @param {{ bytes: (path: string) => Promise<Uint8Array | null>, decode: (bytes: Uint8Array) => Promise<any> }} reader
 */
export function forgeLookEntries(files, reader, looks = LOOKS, strips = forgeStripsOf(files, reader, looks)) {
  const { listed, strip } = strips;
  const out = [];
  for (const [num, look] of Object.entries(looks.looks ?? {})) {
    const archive = Number(num);
    const whole = forgeLookAnims(look).every((anim) =>
      layersOf(look, anim, looks).every((layer) => listed.has(layerPath(look.body, layer, anim)) && listed.has(layerPath(look.body, layer, anim, true))));
    if (!whole) continue;
    const fileName = `studio:${LAYER_DIR}/${look.body}#${archive}`;
    const group = composeGroup();
    // the class archive's own records: a mod's picture of one answers in its place (`yields`), and none is drawn where
    // the player's own art or a mod draws any of the archive (forgeYields.js), so the class never wears half of each
    const kept = () => !ownArtCovers(archive);
    const made = frameMaker(archive);
    look.records.forEach((rec, record) => {
      for (let frame = 0; frame < rec.frames; frame++) {
        const key = rec.keys?.[frame] ?? frame;
        out.push({
          archive, record, frame, studio: true, readOnly: true, fileName, yields: true, gate: kept,
          build: made(record, frame, group.add(rec.anim, () => buildKeptHeld(archive, record, frame, composeRecord(look, archive, record, rec, key, strip, looks)))),
        });
      }
    });
    // each bow or staff the body has strips of: the whole archive again, drawn with it, its metal dyed
    for (const kind of WIELDED) {
      for (const layer of kind.carries(look) ? kind.layers : []) {
        const at = kind.archive(archive, layer), anim = kind.anim(look);
        if (at == null || !listed.has(layerPath(look.body, layer, anim)) || !listed.has(layerPath(look.body, layer, anim, true))) continue;
        const held = { ...look, [kind.key]: layer, dyes: { ...(look.dyes ?? {}), [layer]: kind.dye(layer) } };
        const heldGroup = composeGroup(), heldMade = frameMaker(at);
        look.records.forEach((rec, record) => {
          for (let frame = 0; frame < rec.frames; frame++) {
            const keyed = rec.keys?.[frame] ?? frame;   // the class record's keyed frame, as the class archive plays it
            out.push({
              archive: at, record, frame, studio: true, standIn: true, readOnly: true, fileName: `${fileName}:${layer}`,
              build: heldMade(record, frame, heldGroup.add(rec.anim, async () => ({ ...(await buildKeptHeld(at, record, frame, composeRecord(held, archive, record, rec, keyed, strip, looks))), scale: FORGE_MOVES_SCALE }))),
            });
          }
        });
      }
    }
    const own = forgeMovesArchive(archive), ownGroup = composeGroup(), ownMade = frameMaker(own);
    look.own.forEach((rec, record) => {
      const { cell, root } = lookCell(look, rec.anim, looks);
      for (let frame = 0; frame < rec.frames; frame++) {
        out.push({
          archive: own, record, frame, studio: true, standIn: true, readOnly: true, fileName,
          build: ownMade(record, frame, ownGroup.add(rec.anim, async () => ({ ...(await buildKeptHeld(own, record, frame, composeFrame(look, rec.anim, rec.view, frame, cell, root, strip, looks).then((pic) => laidOnGround(rec.anim, pic)))), scale: FORGE_MOVES_SCALE }))),
        });
      }
    });
    out.push(...playingEntries(look, archive, listed, strip, fileName, looks));
  }
  return out;
}

/** A look's playing archive (forgePlaying.js): each instrument it plays whole, five views of its frames. No weapon is
 *  kept for the glow: the hands hold the instrument. */
function playingEntries(look, archive, listed, strip, fileName, looks) {
  const at = forgePlayingArchive(archive);
  const out = [];
  INSTRUMENT_KINDS.forEach((kind, order) => {
    const anim = playingAnim(kind);
    const frames = looks.bodies?.[look.body]?.anims?.[anim]?.frames ?? 0;
    const layers = layersOf(look, anim, looks);
    const listedWhole = layers.every((layer) => listed.has(layerPath(look.body, layer, anim)) && listed.has(layerPath(look.body, layer, anim, true)));
    if (at == null || !frames || !lookPlays(look, anim, looks) || !listedWhole) return;
    const { cell, root } = lookCell(look, anim, looks);
    for (let view = 0; view < PLAYING_VIEWS; view++) {
      const record = order * PLAYING_VIEWS + view;
      for (let frame = 0; frame < frames; frame++) {
        out.push({
          archive: at, record, frame, studio: true, standIn: true, readOnly: true, fileName: `${fileName}:${anim}`,
          build: async () => ({ ...(await composeFrame(look, anim, view, frame, cell, root, strip, looks)), scale: FORGE_MOVES_SCALE }),
        });
      }
    }
  });
  return out;
}
