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
import { keepHeld } from './forgeHeld.js';   // each built frame's weapon, for the weapon glow
import { forgePlayingArchive, playingAnim, playingLayerOf, lookPlays, PLAYING_VIEWS } from './forgePlaying.js';
import { INSTRUMENT_KINDS } from '../instruments/instrumentIds.js';

/** Where the layers lie under the studio: `forge/layers/<body>/<layer>_<anim>.png` and its depth, `..._z.png`. */
export const LAYER_DIR = 'forge/layers';
/** How many decoded strips stay at hand: an archive's records draw on a few dozen, and the next archive's on others. */
const STRIPS_KEPT = 48;

/** A layer strip of the forge's, read off its studio path against the index (`looks`): its body, layer, animation and
 *  whether it holds the depth, or null. @param {string} path @param {any} [looks] */
export function forgeLayerFile(path, looks = LOOKS) {
  const match = /^forge\/layers\/([a-z]+)\/([a-z0-9_]+?)(_z)?\.png$/.exec(String(path ?? ''));
  const body = match && looks?.bodies?.[match[1]];
  if (!body) return null;
  const [, who, name, depth] = match;
  // the longest animation the name ends in: `body_walk_bow` is the body in the walk at rest, not `body_walk` in the bow's
  const anim = Object.keys(body.anims ?? {}).filter((a) => name.endsWith(`_${a}`)).sort((a, b) => b.length - a.length)[0];
  const layer = anim && name.slice(0, -anim.length - 1);
  if (!layer || !body.layers?.[layer]?.includes(anim)) return null;
  return { path, body: who, layer, anim, depth: !!depth, key: `forge-layer:${who}/${layer}_${anim}${depth ?? ''}` };
}

/** A layer strip's path. */
export const layerPath = (body, layer, anim, depth = false) => `${LAYER_DIR}/${body}/${layer}_${anim}${depth ? '_z' : ''}.png`;

/** Every strip the index names: each body's layers in each animation it draws them, the colour and the depth. */
export function forgeLayerPaths(looks = LOOKS) {
  const out = [];
  for (const [body, own] of Object.entries(looks.bodies ?? {})) {
    for (const [layer, anims] of Object.entries(own.layers ?? {})) {
      for (const anim of anims) out.push(layerPath(body, layer, anim), layerPath(body, layer, anim, true));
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

/** A face painted in a helm's shade (`face_<set>`) or a raised hood's (`face_hooded`): the head is covered. */
const SHADED_FACE = /^face_/;

/**
 * The beast race a look wears its own body in, in `anim`, or null; and its head under a helm or a raised hood: its
 * body drawn helmed (`body_<race>_helmed`: no ear stands through the helm, no frill through its back) where the body
 * draws it, and its own face in the shade (`face_<race>`, `face_hooded_<race>`) in place of a man's. In what is worn
 * on its feet or down to its ankles (forgeLooks.json `shod`) it stands on the bare body's own legs and feet
 * (`body_<race>_shod`, `body_<race>_helmed_shod`), so no hock or claw stands through a boot or a cuff fitted to them.
 * @returns {{ race: string, body: string, face: (layer: string) => string } | null}
 */
export function beastOf(look, anim, looks = LOOKS) {
  const drawn = looks.bodies?.[look.body]?.layers ?? {};
  const race = look.race && drawn[`body_${look.race}`]?.includes(anim) ? look.race : null;
  if (!race) return null;
  const covered = look.gear.some((layer) => SHADED_FACE.test(layer));
  const shodIn = new Set(looks.shod ?? []);
  const shod = look.gear.some((layer) => shodIn.has(layer));
  const body = [covered && shod && '_helmed_shod', covered && '_helmed', shod && '_shod', '']
    .filter((own) => own !== false).map((own) => `body_${race}${own}`).find((name) => drawn[name]?.includes(anim));
  return { race, body: body ?? `body_${race}`,
    face: (layer) => (layer === 'face_hooded' ? `face_hooded_${race}` : SHADED_FACE.test(layer) ? `face_${race}` : layer) };
}

/** The layers a look stacks in `anim`: the bare body (a beast race's own, `beastOf`, where the body draws it), its hair
 *  (`look.hair`, forgeHair.js), its gear, its weapon (the bow in the bow's own frames: the look's `bow` where it names
 *  the one in hand and the body draws it, else the class's; a staff, the look's `staff` where it names one the body
 *  draws there, else the class's), and the horse under it in a mounted animation - those its body draws in that
 *  animation. A beast's face under a helm or a hood is its own, never a man's. */
export function layersOf(look, anim, looks = LOOKS) {
  const drawn = looks.bodies?.[look.body]?.layers ?? {};
  const beast = beastOf(look, anim, looks);
  const gear = beast ? look.gear.map(beast.face) : look.gear;
  const hair = look.hair?.layer ? [look.hair.layer] : [];
  return [beast?.body ?? 'body', ...hair, ...gear, heldLayerOf(look, anim, looks), HORSE_LAYER].filter((n) => drawn[n]?.includes(anim));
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
/** Where a look's own bow is in hand outside the bow's frames: at rest, and let fall as any weapon is. */
const BOW_HELD = new Set([...Object.values(AT_REST), 'death', 'fallen']);

/** The layer a look holds in its hand in `anim`: the instrument in its playing, the bow in the bow's frames (a look's
 *  own bow at rest and in its fall too, where the body draws it there), else its staff or its weapon. */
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

/** The box every layer a look stacks in `anim` fills, about the body's root: its canvas, and the root's place on it. */
export function lookCell(look, anim, looks = LOOKS) {
  let left = 0, top = 0, right = 0, low = 0;
  for (const layer of ['body', ...layersOf(look, anim, looks)]) {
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
/** How much nearer an armour piece is drawn over a layer of lower order where it lies over the bare body
 *  (forgeLooks.json `cover`): a belt or a sash stands well out from the body, and the cuirass's own belt lies over it. */
const coverOf = (layer, looks = LOOKS) => Math.round((looks.cover?.[layer] ?? 0) * (looks.depth?.scale ?? 10000));
/** A weapon worn on the body (forgeLooks.json `under`, its reach) and a drape, the outer of them by order over the
 *  other. A worn weapon over a cloak or a skirt is drawn over it wherever the weapon lies over the body, however far
 *  out the drape hangs; past the body's outline within its reach; behind the body, as they lie. A drape over a worn
 *  weapon covers it seen from the side round to the back, or from ahead where it lies over the body. */
const underOf = (layer, looks = LOOKS) => Math.round((looks.under?.[layer] ?? 0) * (looks.depth?.scale ?? 10000));

/** How far a beast's tail may stand out of what is worn on the body and still lie under it (metres): its root comes
 *  out of the small of the back under the cloth, so the tail is seen leaving it. */
export const TAIL_UNDER = 0.05;

/** The parts of the body a depth strip's blue names (the forge's fit.py `PIECE_OF`): none, the arms, the head, the
 *  feet, a weapon, what hangs free, the horse under a rider, hair. Every other number is one of the body's own parts. */
export const PART = Object.freeze({ none: 0, torso: 1, armL: 2, armR: 3, legL: 4, legR: 5, head: 6, footL: 7, footR: 8, weapon: 9, drape: 10, horse: 11, hair: 12 });
const NO_HANG = new Set([PART.armL, PART.armR, PART.footL, PART.footR, PART.weapon]);
/** One of the body's own parts, the torso to the feet: what a shell worn on the skin names. @param {number} part */
const ownPart = (part) => part >= PART.torso && part <= PART.footR;
/** The body's parts that meet at a seam, by part and part: the torso and each arm, leg and the head, a leg and its foot. */
const SEAM = (() => {
  const out = new Uint8Array(16 * 16);
  const join = (a, b) => { out[a * 16 + b] = 1; out[b * 16 + a] = 1; };
  for (const p of [PART.armL, PART.armR, PART.legL, PART.legR, PART.head]) join(PART.torso, p);
  join(PART.legL, PART.footL);
  join(PART.legR, PART.footR);
  return out;
})();
/** How far behind a texel of the bare body one beside it must lie for it to be a form's edge (metres), as an arm's in
 *  front of the torso; a layer's order never weighs across a seam within two texels of one. */
export const FORM_EDGE = 0.035;
/** How far a layer worn on the body lies over the bare body across a seam at the least (metres), past a shirt's
 *  order: the shoulder swells round an armhole, and sinks into the back under an arm drawn across the body. */
export const SEAM_REACH = 0.03;

/**
 * Whether two texels' orders weigh across a seam (`SEAM`): one the bare body's, one a layer's worn on the body, on
 * parts that meet there. A shell names the part it lies on, the skin under it the part it is: the shoulder under a
 * top's armhole is the arm's. Never within two texels of a form's edge (`edge`), where an arm in front stays in front.
 * @param {number} a @param {number} b @param {boolean} bare @param {boolean} edge
 */
export const seamMeets = (a, b, bare, edge) => bare && !edge && a < 16 && b < 16 && SEAM[a * 16 + b] === 1;

/**
 * Whether an armour piece's texel (`armour`, its depth) is drawn by its cover over a lower layer's: on the torso
 * always, and on any other of the body's own parts wherever the armour lies over the bare body (`bare`, its depth
 * there, or none). The two may name different parts on one spot: a shirt's sleeve at the shoulder under the
 * breastplate, breeches under a mail skirt cut from the hips. Where the bare body is nearer, as a forearm crossing a
 * breastplate, the sleeve on it is drawn as it lies.
 * @param {number} armourPart @param {number} otherPart @param {number} armour @param {number} bare
 */
export const coverWeighs = (armourPart, otherPart, armour, bare) => (armourPart === PART.torso && otherPart === PART.torso)
  || (ownPart(armourPart) && ownPart(otherPart) && armour < bare);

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
 * root on the record's place, the nearest surface at each pixel, each drawn nearer by its order where it meets another
 * on one part or across a seam (`ordersMeet`, `seamMeets`; armour by its cover, `coverWeighs`; a beast's tail, `TAIL_UNDER`). A
 * dyeable layer's grey is laid on its dye's ramp by brightness (`dyes`; `metal`, an armour's), `shade` steps down
 * (up, negative), hair's on its colour's (forgeHair.js); the skin takes the `race` (forgeRaces.js); palette snapped.
 * @param {(path: string) => Promise<{width: number, height: number, data: Uint8Array} | null>} strip
 */
export async function composeFrame(look, anim, view, key, canvas, place, strip, looks = LOOKS) {
  const [width, height] = canvas;
  const out = new Uint8Array(width * height * 4);
  const best = new Int32Array(width * height).fill(0x7fffffff);   // the nearest texel's depth as it lies
  const bestBias = new Int32Array(width * height), bestCover = new Int32Array(width * height);
  const bestUnder = new Int32Array(width * height);
  const bestTail = new Uint8Array(width * height);   // the bare body's own texel hanging free there: a beast's tail
  const tailUnder = Math.round(TAIL_UNDER * (looks.depth?.scale ?? 10000));
  const seamReach = Math.round(SEAM_REACH * (looks.depth?.scale ?? 10000));
  const worn = new Int32Array(width * height).fill(0x7fffffff);   // the nearest of the body and what is worn on it
  const bareAt = new Int32Array(width * height).fill(0x7fffffff);   // the bare body's own parts alone
  const bareLayer = beastOf(look, anim, looks)?.body ?? 'body';
  let edge = null;   // the bare body's form edges, once it is laid (`formEdges`)
  const bestBare = new Uint8Array(width * height);
  const outside = view >= 2;   // from the side round to the back a drape shows only its outside
  const onBody = (at, texelDepth) => worn[at] !== 0x7fffffff && texelDepth < worn[at];   // in front of the body there
  const over = (at, texelDepth) => outside || onBody(at, texelDepth);   // a drape there lies over the body
  const bestPart = new Uint8Array(width * height);
  const held = new Uint8Array(width * height), hand = heldLayerOf(look, anim, looks);   // the weapon in hand's
  const dyeable = new Set(looks.dye ?? []), metal = new Set(looks.metal ?? []);
  for (const layer of layersOf(look, anim, looks)) {
    const inHand = layer === hand ? 1 : 0, isBare = layer === bareLayer;
    if (!isBare && !edge) edge = formEdges(bareAt, width, height, Math.round(FORM_EDGE * (looks.depth?.scale ?? 10000)));
    const [colour, depth] = await Promise.all([strip(layerPath(look.body, layer, anim)), strip(layerPath(look.body, layer, anim, true))]);
    if (!colour || !depth) continue;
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
        const at = y * width + x, lies = depth.data[src] * 256 + depth.data[src + 1], part = depth.data[src + 2];
        if (part !== PART.drape && part !== PART.horse && !under && lies < worn[at]) worn[at] = lies;
        if (isBare && ownPart(part) && lies < bareAt[at]) bareAt[at] = lies;
        if (best[at] !== 0x7fffffff) {
          const one = ordersMeet(part, bestPart[at]);
          const seam = !one && seamMeets(part, bestPart[at], isBare !== (bestBare[at] === 1), edge?.[at] === 1);
          const meet = one || seam;
          let mine = meet ? bias : 0, theirs = meet ? bestBias[at] : 0;
          if (seam && isBare) theirs = Math.max(theirs, seamReach);   // what is worn, over the bare body at a seam
          else if (seam) mine = Math.max(mine, seamReach);
          // armour over the clothes under it (`coverWeighs`)
          if (cover && bestBias[at] < bias && coverWeighs(part, bestPart[at], lies, bareAt[at])) {
            mine = cover;
            theirs = bestBias[at];
          } else if (bestCover[at] && bias < bestBias[at] && coverWeighs(bestPart[at], part, best[at], bareAt[at])) {
            mine = bias;
            theirs = bestCover[at];
          }
          let wins = null;   // a drape and a worn weapon: whether this texel is drawn, whatever the depths
          const bare = worn[at] === 0x7fffffff;   // no body here: the weapon past its outline, as a skirt's flare is
          if (bestTail[at] && bias > 0) {   // over a beast's tail: its root under what is worn, the whole under a drape
            if (part === PART.drape) {
              if (over(at, best[at])) wins = true;
            } else if (meet) mine = Math.max(mine, tailUnder);
          }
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
        bestTail[at] = isBare && part === PART.drape ? 1 : 0;
        bestBare[at] = isBare ? 1 : 0;
        held[at] = inHand;
        rgb[0] = colour.data[src]; rgb[1] = colour.data[src + 1]; rgb[2] = colour.data[src + 2];
        if (skin) skin(rgb);
        const [red, green, blue] = rgb;
        const dyed = ramp && red === green && green === blue ? ramp[Math.max(0, Math.min(15, ((red * 16) >> 8) - shade))] : null;
        out[at * 4] = dyed ? dyed[0] : red;
        out[at * 4 + 1] = dyed ? dyed[1] : green;
        out[at * 4 + 2] = dyed ? dyed[2] : blue;
        out[at * 4 + 3] = 255;
      }
    }
  }
  const pic = /** @type {any} */ (dfLook({ width, height, data: out }, 0, 0));
  pic.held = held;   // 1 where the weapon in hand shows (forgeHeld.js), top row first
  return pic;
}

/**
 * The bare body's form edges on a canvas: each texel of it within two texels of one lying more than `jump` behind it,
 * where one part of the body passes in front of another. @param {Int32Array} bareAt its depth, 0x7fffffff where none
 * @returns {Uint8Array}
 */
export function formEdges(bareAt, width, height, jump) {
  const out = new Uint8Array(width * height);
  const step = new Uint8Array(width * height);   // a texel with one beside it lying `jump` behind
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      const d = bareAt[y * width + x];
      if (d === 0x7fffffff) continue;
      for (let v = Math.max(0, y - 1); v <= Math.min(height - 1, y + 1) && !step[y * width + x]; v++) {
        for (let u = Math.max(0, x - 1); u <= Math.min(width - 1, x + 1); u++) {
          const n = bareAt[v * width + u];
          if (n !== 0x7fffffff && n - d > jump) { step[y * width + x] = 1; break; }
        }
      }
    }
  }
  for (let y = 0; y < height; y++) {   // and the texel beside each such one
    for (let x = 0; x < width; x++) {
      if (!step[y * width + x]) continue;
      for (let v = Math.max(0, y - 1); v <= Math.min(height - 1, y + 1); v++) {
        for (let u = Math.max(0, x - 1); u <= Math.min(width - 1, x + 1); u++) out[v * width + u] = 1;
      }
    }
  }
  return out;
}

/** A frame built for the texture door, its weapon kept (forgeHeld.js) under its archive's record's frame. */
/**
 * A class record's canvas as the forge draws it: Daggerfall's, grown by the record's `grow` (forgeLooks.json, written
 * by tools/forgeCanvas.mjs) - `side` on each side, so its middle stays Daggerfall's, and `top` over the head, the feet
 * on its bottom - so no layer is cut. `quad` is how much bigger than the record its picture stands, across and up
 * (render/renderer.js draws the billboard that much bigger); null where the canvas is the record's own.
 * @param {any} looks @param {number | string} base the class archive whose records these are @param {number} record
 */
export function recordCanvas(looks, base, record, rec = looks.looks[base].records[record]) {
  const [side, top] = looks.grow?.[base]?.[record] ?? [0, 0];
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
 * Other animations pass unchanged. @param {string} anim @param {any} pic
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
  if (pic.held) { pic.held.copyWithin(gap * width, 0, (height - gap) * width); pic.held.fill(0, 0, gap * width); }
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
 * asked again after it was handed over is composed again on its own.
 */
export function composeGroup() {
  /** @type {{ anim: string, run: () => Promise<any>, taken: boolean }[]} */
  const jobs = [];
  /** @type {Promise<any[]> | null} */
  let all = null;
  const start = () => (all ??= inLane(async () => {
    const out = new Array(jobs.length).fill(null);
    for (const anim of new Set(jobs.map((job) => job.anim))) {   // an animation's frames side by side: they share its strips
      await Promise.all(jobs.map(async (job, at) => { if (job.anim === anim) out[at] = await job.run().catch(() => null); }));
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
        const pic = out[at];
        out[at] = null;
        return pic;
      });
    },
  };
}

export async function buildKeptHeld(archive, record, frame, pending) {
  const pic = await pending;
  if (pic?.held) keepHeld(archive, record, frame, pic.held, pic.width, pic.height);
  return pic;
}

/**
 * The studio's layer strips: `listed` the strips its listing names, `strip(path)` one decoded, the last few kept (a
 * look's frames are composed one after another from the same strips). Shared by the class looks and the dressed ones.
 * @param {ReadonlyArray<string>} files the studio's listing
 * @param {{ bytes: (path: string) => Promise<Uint8Array | null>, decode: (bytes: Uint8Array) => Promise<any> }} reader
 * @returns {{ listed: Set<string>, strip: (path: string) => Promise<any> }}
 */
export function forgeStripsOf(files, reader, looks = LOOKS) {
  const listed = new Set((files ?? []).filter((file) => forgeLayerFile(file, looks)));
  const kept = new Map();
  const strip = (/** @type {string} */ path) => {
    if (!kept.has(path)) {
      if (kept.size >= stripsKept()) kept.delete(kept.keys().next().value);
      kept.set(path, reader.bytes(path).then((b) => (b ? reader.decode(b) : null)).catch(() => null));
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
    look.records.forEach((rec, record) => {
      for (let frame = 0; frame < rec.frames; frame++) {
        const key = rec.keys?.[frame] ?? frame;
        out.push({
          archive, record, frame, studio: true, readOnly: true, fileName,
          build: group.add(rec.anim, () => buildKeptHeld(archive, record, frame, composeRecord(look, archive, record, rec, key, strip, looks))),
        });
      }
    });
    // each bow or staff the body has strips of: the whole archive again, drawn with it, its metal dyed
    for (const kind of WIELDED) {
      for (const layer of kind.carries(look) ? kind.layers : []) {
        const at = kind.archive(archive, layer), anim = kind.anim(look);
        if (at == null || !listed.has(layerPath(look.body, layer, anim)) || !listed.has(layerPath(look.body, layer, anim, true))) continue;
        const held = { ...look, [kind.key]: layer, dyes: { ...(look.dyes ?? {}), [layer]: kind.dye(layer) } };
        const heldGroup = composeGroup();
        look.records.forEach((rec, record) => {
          for (let frame = 0; frame < rec.frames; frame++) {
            const keyed = rec.keys?.[frame] ?? frame;   // the class record's keyed frame, as the class archive plays it
            out.push({
              archive: at, record, frame, studio: true, standIn: true, readOnly: true, fileName: `${fileName}:${layer}`,
              build: heldGroup.add(rec.anim, async () => ({ ...(await buildKeptHeld(at, record, frame, composeRecord(held, archive, record, rec, keyed, strip, looks))), scale: FORGE_MOVES_SCALE })),
            });
          }
        });
      }
    }
    const own = forgeMovesArchive(archive), ownGroup = composeGroup();
    look.own.forEach((rec, record) => {
      const { cell, root } = lookCell(look, rec.anim, looks);
      for (let frame = 0; frame < rec.frames; frame++) {
        out.push({
          archive: own, record, frame, studio: true, standIn: true, readOnly: true, fileName,
          build: ownGroup.add(rec.anim, async () => ({ ...(await buildKeptHeld(own, record, frame, composeFrame(look, rec.anim, rec.view, frame, cell, root, strip, looks).then((pic) => laidOnGround(rec.anim, pic)))), scale: FORGE_MOVES_SCALE })),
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
