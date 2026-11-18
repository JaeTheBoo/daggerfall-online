// EOTB5: THE SPRITE ON SCREEN - the loading and the sizing that turn
// EOTB3's table into a body the world can draw.
//
// The logic lives in `eotbBillboard.js` (which table, which record,
// which way round, how long a frame lasts). This file is the part that
// touches the art: the mod's own sprites, uploaded once each and drawn
// as one billboard at the player's feet, plus `UpdateBillboard`'s
// sizing and offset arithmetic (EOTB-IL, off the IL).
//
// ═══ WHY THE URLs ARE EAGER AND THE PIXELS ARE NOT ════════════════
//
// The bundle ships 3035 sprites. A non-eager glob would make each one
// its own module, which is 3035 chunks in the build; an eager glob of
// the IMAGES would decode all of them at boot. Neither is a thing to
// do to a browser.
//
// `{ eager: true, query: '?url' }` is the middle: Vite resolves every
// path to a URL STRING at build time - one object, no chunks - and
// emits the PNGs as plain assets that are fetched only when the body
// asks for one. The mod loads every texture of its 21 tables up front
// (`InitializeTextures`), and the body does the same in the background
// the moment it attaches - see `eotbBody.preload`.
//
// IN NODE the glob is not taken at all (the same door `dynamicSkies
// Assets.js` uses): `import.meta.glob` is a Vite macro, and the pins
// drive this module through its seams rather than through the bundle.

import { ORIENTATIONS, stateFor, tableArchive, spriteKey, STATE_TABLES, frameCount } from './eotbBillboard.js';
import { layeredSprite, isLayeredKey, decodeLayered } from './layeredArmor.js';   // WORN-ARMOUR: the on-foot body in the armour it wears
import { dressedSprite, isDressedSpriteKey, decodeDressedSprite } from './eotbDressed.js';   // a person in the forge's dress of their kit
import { wereSprite, wereArtScale, isWereSpriteKey, wereSpriteUrl } from './eotbWere.js';   // a beast drawn as the forge's own
import { studioUrl } from '../../systems/studioArt/studioArt.js';
import { classSkinOf, classRecord, classFrame, classRecordScale } from '../classSkins.js';   // SKIN2: Daggerfall's classes, past the mod's sixteen
import { toColor32, toColor32OrderInPlace } from '../../formats/color32Order.js';   // EOTB-FLIP: the ONE row-order door a PNG crosses on its way to a world billboard
import { horseLookCode, horseLookOfCode, lookSuffix, recolorHorse, wearsMountLook } from '../../systems/horse/horseCoats.js';   // COATS1: the mount's look
import { decodePng, hasPlayerReplacement, playerReplacementBox, textureReplacementBytes } from '../../systems/textureReplacement.js';   // EOTB-FLIP: the one PNG decoder the world's other PNG billboards take
import { decodeServedPng } from '../../systems/vanillaEnhanced/vanillaEnhancedPack.js';   // FIRST-VISIT: and its decode workers
import { resampleRgba } from '../../formats/resample.js';
import spriteInfo from '../../../vendor/eye-of-the-beholder/spriteInfo.json' with { type: 'json' };

const IN_BROWSER = typeof window !== 'undefined';
const URLS = IN_BROWSER
  ? {
    ...import.meta.glob('../../../vendor/eye-of-the-beholder/Textures/*/*.png', { eager: true, query: '?url', import: 'default' }),
    // SKIN2: the class skins, keyed the same way (`<archive>_<record>-<frame>`) - their archives (1504-1541) are not the mod's (112364-112386)
    ...import.meta.glob('../../../vendor/class-skins/Textures/*/*.png', { eager: true, query: '?url', import: 'default' }),
  }
  : {};

/** `<archive>_<record>-<frame>` -> the built asset's URL. */
const BY_KEY = Object.fromEntries(
  Object.entries(URLS).map(([p, u]) => [p.split('/').pop().replace(/\.png$/, ''), u]),
);
/** Every body sprite's key the build carries: what the Replacements pane lists on its Player tab. */
export const eotbSpriteKeys = () => Object.keys(BY_KEY);
/** A sprite's key by its built URL, which the decode asks the player's replacements by. */
const KEY_BY_URL = new Map(Object.entries(BY_KEY).map(([key, url]) => [url, key]));
// NAMED `eotbSpriteUrl`, not `spriteUrl`: `systems/handheldTorches.js`
// already exports a `spriteUrl` and it answers a different question
// (which torch sprite, out of the mod's own sheet). audit24's
// duplicate-declaration ratchet caught the collision - ONE DFU
// MEMBER, ONE EXPORT - and these two are genuinely different things,
// so the answer is a distinct name rather than a shared home.
export const eotbSpriteUrl = (key) => (isLayeredKey(key) || isDressedSpriteKey(key) ? key
  : isWereSpriteKey(key) ? wereSpriteUrl(key, studioUrl) : BY_KEY[key] ?? null);   // WORN-ARMOUR: a worn-armour key is its own "URL" - the decoders compose it (layeredArmor.js decodeLayered)
/** How many sprites the build actually carries - for the probes, and
 *  so "the art is wired" is a number rather than a hope. AUDIT 68
 *  S15-eotb-spritecount-hot: counted once - the table never changes, and
 *  `eotbBody.ready()` asks about eleven times a frame. */
const SPRITE_COUNT = Object.keys(BY_KEY).length;
export const spriteCount = () => SPRITE_COUNT;

/**
 * `get_sizeMod`: METRES PER TEXTURE PIXEL. The mod keeps two, and the
 * larger one covers both the saddle and the werewolf - a rider is a
 * taller thing than a man and the transformed forms are drawn at the
 * same reach, which is why one constant serves both.
 */
export const SIZE_ON_FOOT = 0.019;
export const SIZE_RIDING_OR_TRANSFORMED = 0.029;
export const sizeMod = ({ riding = false, transformed = false, scale = 1 } = {}) =>
  (riding || transformed ? SIZE_RIDING_OR_TRANSFORMED : SIZE_ON_FOOT) * scale;

/**
 * [IL] `PlayerBillboardState.InitializeTextures`'s XML (IL_5ae7-IL_5b81):
 * the per-sprite `scale`, `X` and `Y` beside a record's FIRST frame,
 * folded to `spriteInfo.json` at EOTB0 (1035 files, six distinct
 * triples). The rect is `(X / scale, Y / scale, width / scale, height
 * / scale)`; a record with no XML is `(0, 0, width, height)`. So the
 * offset is in METRES, in the billboard's parent frame - X along the
 * view's right, Y up - and `UpdateBillboard` NEGATES X for a mirrored
 * state (IL_4ba7-IL_4bd1). `GlobalOffsetScale` never touches it:
 * `get_scaleOffset` has no caller in the assembly.
 */
export function spriteOffset(archive, record) {
  const o = spriteInfo.offsets[`${archive}_${record}-0`];
  const d = spriteInfo.default;
  const xml = o ? { scale: o.scale ?? 1, x: o.x ?? 0, y: o.y ?? 0 } : { scale: d.scale ?? 1, x: d.x ?? 0, y: d.y ?? 0 };
  const s = spriteArtScale(archive, record);
  return s === 1 ? xml : { ...xml, scale: xml.scale * s };
}

/** A RECORD'S ART SCALE: its pixels a set's pixel - 1 for the sets. What spriteOffset scales a record by, and the rows a
 *  picture's marks are read at (render/armoryPose.js spriteMarks' `art`). Pure. */
export function spriteArtScale(/** @type {number} */ archive, /** @type {number} */ record) {
  // ACRO-SHORT: a class sheet's record drawn at another scale carries its own (player/classSkins.js classRecordScale)
  const k = classRecordScale(archive, record);
  const s = k * eotbRecordScale(archive, record) * wereArtScale(archive);   // RPT1026-MISC SPELL-SHORT: and a set of the mod's own drawn so; a forge beast at its own pixels
  return s;
}

/**
 * RPT1026-MISC SPELL-SHORT (a private report: the Fighter Mage (female) skin shrank in third person while casting, and no
 * other skin tried did). THE MOD'S OWN ART, DRAWN SMALL. Set 10's spell sheets
 * (archive 112374, records 45-59: the readied spell, its walk and its cast) draw the woman 80 pixels from hood to boot,
 * where every other sheet of hers draws her 107-112 (the idle 110) - and the mod's XML gives those records scale 1.0, so
 * she shrank by a quarter as the spell came up, in Daggerfall Unity with the mod as here. Every other set's spell sheets
 * stand as tall as its idle or taller (the raised arm). The records are given the scale they were drawn at (80/110, the
 * spell sheets' figure over the idle's), ACRO-SHORT's door for a class sheet: the XML scale `spriteOffset` hands every
 * caller that sizes a sprite - the body, its placement, the peers. A DEPARTURE from the mod's XML (Ledger A).
 */
export const EOTB_RECORD_SCALE = Object.freeze({ 112374: Object.freeze({ from: 45, to: 59, scale: 80 / 110 }) });
/** The scale a record of the mod's own sets was drawn at against its set (SPELL-SHORT); 1 for every other. */
export function eotbRecordScale(archive, record) {
  const r = EOTB_RECORD_SCALE[archive];
  return r && record >= r.from && record <= r.to ? r.scale : 1;
}

/** [IL] The billboard's world size (IL_49dd-IL_4a15): the XML rect's
 *  size - the pixels over the XML scale - times `sizeMod`. */
export function spriteSize(w, h, state, xmlScale = 1) {
  const m = sizeMod(state);
  return { w: (w / xmlScale) * m, h: (h / xmlScale) * m };
}

/**
 * The sprite one state wants this frame: the archive, the record, the
 * frame index, and whether it is drawn flipped.
 *
 * `mirror` is answered rather than applied because a flipped sprite is
 * a DIFFERENT upload - the renderer's billboard batch has no flip - so
 * the caller uploads the mirrored pixels under their own key. `flip` is
 * `UpdateBillboard`'s own second flip - the Mirror string's (IL_49b5)
 * and the first-person rider's (IL_4b56) - laid OVER the wheel's: two
 * flips cancel, and the cache key follows the pixels, not the state.
 * `stringFlip` is the Mirror string's part of `flip`: no mod moves the
 * forge's dress, so it takes none.
 */
export function spriteFor(table, orientation, frame, look = {}, { flip = false, stringFlip = false } = {}) {
  const st = stateFor(table, orientation);
  if (!st) return null;
  const mirror = st.mirror !== !!flip;
  // a person in the forge's dress of their kit (eotbDressed.js) draws it over any skin or worn armour, once composed;
  // in the saddle, the dress of their kit mounted (`dressedRide`) over the mounted set. A picture the player chose on
  // the Replacements pane for the body the look draws without it outranks the dress (not one a bought mount look
  // passes over: that look is dyed over the game's own picture). On a bench wagon's bench the seated look
  // (`dressedBench`) draws the bench's own table (`dressBench`) whatever the on-foot table is.
  const ride = table.endsWith('Horse');
  const bench = !ride && !table.endsWith('Lycan') && look.dressBench != null && look.dressedBench != null;
  const dressedAs = ride ? look.dressedRide : bench ? look.dressedBench : look.dressed;
  const own = undressedSprite(table, st, frame, look, mirror);
  if (dressedAs == null || table.endsWith('Lycan') || (!wearsMountLook(own.horse) && hasPlayerReplacement(own.archive, own.record, own.frame))) return own;
  const base = ride ? look.dressedRideBase : bench ? look.dressedBenchBase : look.dressedBase;
  const dressed = dressedSprite(bench ? look.dressBench : table, st.record - STATE_TABLES[table].base, frame, bench ? 1 : frameCount(table), dressedAs, base, mirror !== !!stringFlip,
    { sheathed: !!look.dressSheathed, dead: !!look.dressDead, deadFor: look.dressDeadFor ?? null, reload: look.dressReload ?? null,
      move: look.dressMove ?? null, moveAt: look.dressMoveAt ?? null, cast: look.dressCast ?? null, benchAt: look.dressBenchAt ?? null,
      swing: look.dressSwing ?? null, stroke: look.dressStroke ?? null, moving: !!look.dressMoving });
  return dressed ?? own;
}

/** spriteFor's answer without the forge's dress: worn armour, a class skin, or the set's own record. */
function undressedSprite(table, state, frame, look, mirror) {
  // a beast table answered by the forge's own beast where the studio wears it (eotbWere.js)
  const were = table.endsWith('Lycan') ? wereSprite(table, state.record - STATE_TABLES[table].base, frame, mirror, look) : null;
  if (were) return were;
  // SKIN2: an on-foot table of a CLASS skin reads the class sheet's own record and frame (player/classSkins.js); the
  // mounted and the beast tables are the mod's whatever is worn on foot
  // WORN-ARMOUR (player/eyeOfTheBeholder/layeredArmor.js): with the option on, an on-foot table draws the armour the
  // body wears - its helmet, chest and legs pieces in their families and metals - over whatever skin is chosen; an
  // outfit with no art falls through to that skin
  if (look.wornArmour && !table.endsWith('Horse') && !table.endsWith('Lycan')) {
    const worn = layeredSprite(table, state.record - STATE_TABLES[table].base, frame, frameCount(table), look, mirror);
    if (worn) return { ...worn, view: state.record - STATE_TABLES[table].base };
  }
  const skin = !table.endsWith('Horse') && !table.endsWith('Lycan') ? classSkinOf(look.onFoot) : null;
  if (skin) {
    const record = classRecord(skin, table, state.record - STATE_TABLES[table].base);
    const f = classFrame(skin, record, frame, frameCount(table));
    return { archive: skin.archive, record, frame: f, mirror, key: spriteKey(skin.archive, record, f), rec: `${record}-${f}${mirror ? 'm' : ''}`, view: state.record - STATE_TABLES[table].base };
  }
  const archive = tableArchive(table, look);
  // COATS1: a mounted table's horse wears the rider's horse's look (`look.horse`, its code - systems/horse/horseCoats.js) -
  // the same picture dyed (lookedPixels), under its own record; the bay as drawn keeps the record it always had
  const horse = table.endsWith('Horse') ? horseLookCode(horseLookOfCode(look.horse ?? 0)) : 0;
  return {
    archive,
    record: state.record,
    frame,
    mirror,
    key: spriteKey(archive, state.record, frame),
    /** what the renderer caches it under - the mirrored copy is its
     *  own record, because it is its own pixels */
    rec: `${state.record}-${frame}${mirror ? 'm' : ''}${lookSuffix(horse)}`,
    horse,
    /** ARMORY: which of the five views it is (eotbBillboard.js RECORD_OFFSETS: 0 the front, 2 the side, 4 the back) */
    view: state.record - STATE_TABLES[table].base,
  };
}

/** COATS1: a sprite's pixels as its state draws them - its horse's look dyed in (systems/horse/horseCoats.js recolorHorse;
 *  none but a mounted table's ever has one), on the world's rows (bottom first, worldOrderColors) - before the mirror,
 *  so a mirrored view is the other flank. AUDIT-STOREFRONT: its rider spared (`riders`, ridersReady's answer), its view said. */
export const lookedPixels = (s, image, riders = null) => (s?.horse ? recolorHorse(image, s.horse, { spare: riderSpareOf(riders, s.key, image.width, image.height), view: s.view }) : image);

/** AUDIT-STOREFRONT: THE MOUNTED PICTURES' RIDERS (eotbRiderMasks.js, baked by tools/bakeEotbRiders.mjs from the five
 *  sets), loaded once, on the first dye of a mounted picture - never at boot. `load` the import (a test hands its own). */
let _riders = /** @type {Promise<Readonly<Record<string, string>>|null>|null} */ (null);
const loadRiders = () => import('./eotbRiderMasks.js');
// AUDIT-STOREFRONT II (lane C 3): a load that fails answers none - that picture dyed with no rider spared, as before the
// masks - and is forgotten, so the next mounted picture asks again. Kept, it failed every mounted sprite for the session.
export const ridersReady = (load = loadRiders) => (_riders ??= load().then((m) => m.RIDER_MASKS, () => { _riders = null; return null; }));
/** A picture's rider as the dye's `spare`, on the world's rows (bottom first): 1 a pixel of his. None for a picture the
 *  masks do not hold, or hold at another size (art replaced since the bake). */
export function riderSpareOf(riders, key, width, height) {
  const m = riders?.[key];
  if (!m) return null;
  const at = m.indexOf(':'), [w, h] = m.slice(0, at).split('x').map(Number);
  if (w !== width || h !== height) return null;
  const bin = globalThis.atob(m.slice(at + 1)), out = new Uint8Array(w * h);
  let i = 0, his = 0;
  for (let b = 0; b < bin.length;) {
    let run = 0, shift = 0, c;
    do { c = bin.charCodeAt(b++); run += (c & 127) * 2 ** shift; shift += 7; } while (c & 128);
    if (his) for (let k = i; k < i + run; k++) { const x = k % w; out[(h - 1 - (k - x) / w) * w + x] = 1; }   // the bake's rows top first
    i += run; his ^= 1;
  }
  return out;
}

/** Every sprite key one table needs at a given frame - what the
 *  preload fetches, and what the probes count. */
export function tableKeys(table, frame, look = {}) {
  const out = [];
  for (let o = 0; o < ORIENTATIONS; o++) out.push(spriteFor(table, o, frame, look).key);
  return [...new Set(out)];
}

/**
 * EOTB-FLIP (2026-09-16, Mac: "The character is upside down (classic
 * sprite)"): THE ROWS, THE RIGHT WAY UP.
 *
 * A decoded PNG hands back its raster TOP row first; the port's
 * billboard batch samples a texture in getColor32 order, row 0 the
 * picture's BOTTOM (formats/color32Order.js, the whole law in one
 * place). The body decoded the mod's art through a canvas and uploaded
 * the raster as it came, so every sprite stood on its head - the exact
 * class color32Order.js records three times over (AUDIT 62 F26's
 * seasonal flats, ROAD-H H4's texture pack, HT3's held torch) and this
 * arc walked into a fourth time, because its decode was its own door
 * rather than the one the dropped torch already takes
 * (`toColor32(decodePng(bytes))`).
 *
 * This is that door, in the pixel shape the mirror below reads: a
 * Uint32 a pixel over the bytes toColor32 answered. ONE converter; a
 * second flip anywhere on this path is how a picture ends up flipped
 * twice.
 *
 * @param {{width:number,height:number,data:Uint8Array}} image a decoded PNG, top row first
 * @returns {{width:number,height:number,colors:Uint32Array}} the world billboard's order, bottom row first
 */
export function worldOrderColors(image, { owned = false } = {}) {
  // PERF-PEERS5: a raster the caller owns (a PNG it has just decoded) is turned in its own bytes - the same answer
  if (owned) { const { width, height, data } = toColor32OrderInPlace(image); return { width, height, colors: new Uint32Array(data.buffer, data.byteOffset, data.byteLength / 4) }; }
  const { width, height, colors } = toColor32(image);
  return { width, height, colors: new Uint32Array(colors.buffer, colors.byteOffset, colors.byteLength / 4) };
}

/** LAYERED-GLOW: a composed worn-armour picture in the world's row order, with its weapon's own px (`held`, top row
 *  first - eotbGlow.js heldGlowPx). */
export function worldOrderLayered(image) {
  const held = image.held ?? null;
  return { ...worldOrderColors(image, { owned: true }), held, ...(image.shield ? { shield: image.shield } : {}), ...(image.provisional ? { provisional: true } : {}) };   // AUDIT: drawn before its weapon's picture came; LAYERED-SHIELD: its shield's px
}

/**
 * THE BROWSER DECODE, lifted out so it can be replaced (eotbBody.js takes it as its `decode`; PROFILE-SLOTS: the
 * profile's stage too, without the body's own module). EOTB-FLIP: the dropped torch's door - `decodePng`, then the one
 * row-order converter - never a canvas of its own. A decode that fails answers a rejection. FIRST-VISIT: decodeServedPng
 * fetches and decodes.
 */
export async function decodeSprite(url, { own = true } = {}) {
  if (isLayeredKey(url)) return worldOrderLayered(await decodeLayered(url, decodePng, { picture: decodeServedPng }));   // WORN-ARMOUR: composed from its strip
  if (isDressedSpriteKey(url)) return decodeDressedSprite(url);   // a person in the forge's dress, composed
  // `own: false` - a horse that wears a mount look bought with Aurum - takes the game's picture, never the player's
  return worldOrderColors((own ? await replacedSprite(url) : null) ?? (await decodeServedPng(url)), { owned: true });   // PERF-PEERS5: the decode is this door's alone - turned in its own bytes
}
/** The picture the player chose on the Replacements pane for a sprite's frame, top row first, or null. The body is
 *  sized and anchored by its picture's pixels, so a bigger picture is box-filtered down to the original's size. */
async function replacedSprite(url) {
  const match = /^(\d+)_(\d+)-(\d+)$/.exec(KEY_BY_URL.get(url) ?? '');
  if (!match) return null;
  const [archive, record, frame] = [Number(match[1]), Number(match[2]), Number(match[3])];
  if (!hasPlayerReplacement(archive, record, frame)) return null;
  const bytes = await textureReplacementBytes(archive, record, frame);
  const picture = bytes ? await decodePng(bytes).catch(() => null) : null;
  const box = playerReplacementBox(archive, record, frame);
  if (!picture || !box || (picture.width === box.width && picture.height === box.height)) return picture;
  const fitted = resampleRgba(picture, box.width, box.height);
  return { width: fitted.width, height: fitted.height, data: new Uint8Array(fitted.data.buffer, fitted.data.byteOffset, fitted.data.byteLength) };
}

/**
 * Mirror one sprite's pixels row by row, for a state that draws
 * flipped. Order-agnostic: a row is a row whichever way up the picture
 * is stored. Browser-free - the pins drive it directly.
 */
export function flipRows(colors, w, h) {
  const out = new Uint32Array(colors.length);
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) out[y * w + (w - 1 - x)] = colors[y * w + x];
  }
  return out;
}
