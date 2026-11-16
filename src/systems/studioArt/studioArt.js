// @ts-check
// STUDIO1 (2026-10-17, Mac, of trashBattery on the dev chat - "what Latty is working to build right now, and what I'm
// waiting for, is a centralized location for you and I to put 2d art assets": "We need to build what trash is talking
// about"): THE STUDIO - ONE FOLDER WHERE THE GAME'S ARTISTS PUT THEIR PICTURES, AND THE GAME WEARS THEM.
//
// Until now every picture the game drew was a mod's it was handed, a record of the player's own ARENA2, or one the port
// painted from numbers (the wagons, the ships, the yards - bible/01-Overview/DF-Art.md; the wagons' recoloured for each
// paint). The studio is the fourth: `public/art/studio/<artist>/`, each artist's own drawings, named the way every
// Daggerfall texture pack names its pictures (systems/textureReplacement.js textureName - `38181_1-0.png`), with a label
// for the eye after `--` if the artist likes (`38181_1-0--cart-side.png`). An artist drops a PNG in their folder and it
// is worn: the dev server and the build list the folder themselves (scripts/studioArtIndex.mjs), so there is no list
// to keep and no tool to run.
//
// WHERE IT STANDS. On the texture door's vendor tier - the port's own art - and above every other picture there
// (addVendorTextures, STUDIO1): over the shipped packs and every attached texture mod (the bundle tier), over the
// port's painted ships and hangings, worn with Replace Game Artwork off and on Classic, because it is the game's own
// art, not a pack. A player's own loose texture pack (a folder of pictures, behind Replace Game Artwork) still answers
// first, as it does over every picture of the port's (liveEntry). The ground's tile sets are built apart from this door
// and lay the studio's records in themselves (systems/dfmodTextures.js dfmodGroundLayers). The port's own models that
// upload their pictures themselves (the wagons and the caravan, the yards, the port, the monument) wear them through
// `wearPainted`. A studio picture is worn as drawn: DF-LOOK's grain and palette are for pictures painted from numbers,
// and an artist's picture is already the look they meant.
//
// Not a DFU member: DFU's loose folder (TextureReplacement.TryImportTexture) is the player's; this is the game's own.
// Ledger A (STUDIO1).
import { setForgePeopleDoor } from './forgePeopleIds.js';
import {
  textureEntry, textureKey, addVendorTextures, hasTextureReplacement, decodedTexture, decodedTextureTopDown, preloadTextureRecord, decodePng,
  holdTextureTiers, PRELOAD_CONCURRENCY,
} from '../textureReplacement.js';
import { LAST_CLASSIC_TEXTURE_ARCHIVE } from '../../formats/textureFile.js';
import { pngBox, pngOffset } from '../../formats/pngOffset.js';
import { DYE_COLORS, DYE_TARGETS, dyeToken, getDyeColorTable } from '../../characters/dyes.js';
import { dfLookPaletteRgb } from '../../world/dfLook.js';
import { APP_ROOT } from '../appRoot.js';
import { GUILD_SETS } from '../guildSets.js';
import { forgeMovesScale, isForgeMovesArchive } from './forgeMoves.js';
import { forgeLookEntries, forgeStripsOf, forgeLayersListed } from './forgeLayers.js';
import { servedStudioPath, setStripCopies } from './forgeWebp.js';
import { DOLL_SETS, dollDyeEntries, holdDollSets, isClothingArchive, isForgeDollPath } from './forgeDollAsk.js';
import { FIRST_FEMALE_ARCHIVE, FIRST_MALE_ARCHIVE } from '../armorMaterials.js';
import { forgeMonstersWorn, isMadeMonsterArchive, isMonsterArchive } from './forgeMonsters.js';
import { SHORT_SWORD_METALS, SHORT_MAKE } from './forgeShortSwords.js';
import { getPref } from '../uiPrefs.js';
import { STUDIO_DIR } from './forgeRender.js';

export { STUDIO_DIR } from './forgeRender.js';
/** The folder's listing, written by the dev server and the build (scripts/studioArtIndex.mjs) - never a file in the
 *  tree: `{ studio: 1, files: ["<artist>/<name>.png", ...], layers? }`, the forge's strips in `layers`
 *  (forgeLayers.js forgeLayerListing), and on a built site the strips shipped as another's file in `layers.copies`
 *  (forgeWebp.js). */
export const STUDIO_INDEX = 'index.json';
/** What parts a picture's name from its label (`38181_1-0--cart-side.png`): a DFU name never holds it - its record and
 *  frame are digits on either side of ONE dash. */
export const STUDIO_LABEL = '--';
/** A picture's file name: what it replaces, then its label after STUDIO_LABEL if it has one. */
const STUDIO_FILE = new RegExp(`^(.+?)(?:${STUDIO_LABEL}(.+))?\\.png$`, 'i');
/** How long an archive's first load waits for the studio's listing (textureReplacement.js holdTextureTiers), ms: one
 *  small fetch, and past this the world loads without it - its pictures then land as each area loads again. */
export const STUDIO_HOLD_MS = 3000;

/** A dye a picture's name may carry: one the game asks a picture by. GetName prints the dye of an item that is not
 *  Unchanged (characters/dyes.js dyeToken), so `_Iron` is asked and `_Silver`, `_iron` and `_Unchanged` never are. */
export const askedDye = (token) => Object.hasOwn(DYE_COLORS, token) && dyeToken(DYE_COLORS[token]) === token;

/**
 * One picture of the studio's, read off its path under the studio (`trashBattery/wagons/38181_1-0--cart-side.png`), or
 * null when the path names no picture the game can wear: its artist (the path's first folder), what it replaces (the
 * DFU name before any label - textureEntry's, with a dye the game asks by), and its label.
 * @param {string} path
 */
export function studioFile(path) {
  const parts = String(path ?? '').split('/');
  if (parts.length < 2 || parts.some((p) => !p || p === '.' || p === '..')) return null;
  const m = STUDIO_FILE.exec(parts[parts.length - 1]);
  const e = m && textureEntry(`${m[1]}.png`);
  const named = e?.dye != null && isForgeDollPath(path) && DOLL_SETS.includes(e.dye);   // a set's own (forgeDollAsk.js)
  if (!e || (e.dye != null && !askedDye(e.dye) && !named)) return null;
  return {
    path, artist: parts[0], label: m[2] ?? null,
    archive: e.archive, record: e.record, frame: e.frame, map: e.map, dye: e.dye,
    key: textureKey(e.archive, e.record, e.frame, e.map, e.dye),
  };
}

/** The pictures a listing names, one a key: the first path in order keeps a key two pictures name (the folder's check -
 *  tools/studioArt.mjs - refuses that before it ships). */
export function studioEntries(files) {
  const byKey = new Map();
  for (const path of [...(Array.isArray(files) ? files : [])].filter((f) => typeof f === 'string').sort()) {
    const e = studioFile(path);
    if (e && !byKey.has(e.key)) byKey.set(e.key, e);
  }
  return [...byKey.values()];
}

/** The sprite forge's folder (tools/sprite-forge): its pictures are renders, snapped to the player's palette as worn. */
export const FORGE_FOLDER = 'forge';
/** Whether a studio path is one of the forge's renders. */
export const isForgeRender = (path) => String(path).split('/')[0] === FORGE_FOLDER;
/** Whether the forge's weapons, people and tools are worn (the `forgeArt` pref, systems/features.js `forge-art`: on
 *  unless the player turns it off). Off, each draws its mod's or Daggerfall's picture, or the port's own painted one. */
export const forgeArtOn = () => getPref('forgeArt') !== false;
/** The forge's folders the switch takes: first-person frames and their layers, held pictures, bows, the bodies' layer
 *  strips, the doll's pictures, the torches, the cart's horse, the hip lantern and the quiver (`own`). A monster's
 *  renders have a switch of their own (forgeMonsters.js). */
const FORGE_CHARACTER_FOLDERS = /^(WEAPON\d\d|bows|held|layers|doll|torches|horse|lantern|own)$/;
/** Whether a studio path is the forge's art of weapons, people and tools (FORGE_CHARACTER_FOLDERS). */
export const isForgeCharacterArt = (path) => {
  const [top, sub] = String(path).split('/');
  return top === FORGE_FOLDER && FORGE_CHARACTER_FOLDERS.test(sub ?? '');
};
/** A first-person frame's name: TryImportCifRci's spelling of a weapon file's frame, with a metal after it or none. */
const FORGE_CIF = /^(WEAPON\d\d\.CIF)_(\d+)-(\d+)(?:_([a-z]+))?\.png$/i;
/** What a left-hand picture's look is named with after it (fpleft.py; combat/forgeFrames.js `LEFT_HAND`). */
const LEFT_HAND = 'Left';
/** The metals a first-person frame may be its own for, spelled as the game asks (`_Daedric`, never `_daedric`), the
 *  armour sets past them the fists' frames may be (combat/fistArmour.js), the bow types, the bow's layers: each
 *  type in each metal (`_LongIron`) and the hands over it, bare or in a set (`_Hands`, `_HandsDaedric`;
 *  combat/bowLook.js), a metal's short sword's make (`_OrcishShort`, forgeShortSwords.js), and the left hand's of any
 *  of them (`_Left`, `_DaedricLeft`). */
const METALS = ['Iron', 'Steel', 'Silver', 'Elven', 'Dwarven', 'Mithril', 'Adamantium', 'Ebony', 'Orcish', 'Daedric'];
const SHORT_MAKES = [...SHORT_SWORD_METALS].map((metal) => `${metal}${SHORT_MAKE}`);
const FORGE_METALS = [...METALS, ...SHORT_MAKES, 'Leather', 'Chain', 'Short', ...GUILD_SETS,
  ...['Long', 'Short'].flatMap((type) => METALS.map((metal) => `${type}${metal}`)),
  ...['', 'Leather', 'Chain', ...METALS, ...GUILD_SETS].map((set) => `Hands${set}`),
  ...['', 'Leather', 'Chain', ...METALS, ...SHORT_MAKES, ...GUILD_SETS].map((set) => `${set}Left`)];   // the left hand's (fpleft.py)
/** A bow's held picture for the layered bodies (tools/sprite-forge/bowpics.py), named by its weapon code (`lb9`: the
 *  daedric long bow; player/eyeOfTheBeholder/layeredWeapon.js). */
const FORGE_BOW = /^forge\/bows\/((?:lb|sb)\d)\.png$/;
/** A held bow picture of the forge's, read off its path under the studio (`forge/bows/lb9.png`), or null. */
export function forgeBowFile(path) {
  const match = FORGE_BOW.exec(String(path ?? ''));
  return match ? { path, code: match[1], key: `bow:${match[1]}` } : null;
}

/** The hip lantern's sheet (tools/sprite-forge/lanternpics.py): every view and swing of it in one picture, its `oFFs`
 *  a cell's corner from the ring it hangs by (player/eyeOfTheBeholder/eotbLantern.js). */
const FORGE_LANTERN = 'forge/lantern/lantern.png';
/** The hip lantern's sheet, read off its path under the studio, or null. */
export function forgeLanternFile(path) {
  return String(path ?? '') === FORGE_LANTERN ? { path: FORGE_LANTERN, key: 'lantern' } : null;
}

/** What the left hand holds in first person (tools/sprite-forge/fpheldforge.py, fplantern.py): a layer of a mod's sprite
 *  archive, the held thing's own (`_Torch`, `_Lantern`, a shield's `_Shield`, a metal's make of it `_ShieldDaedric`) or
 *  the hands over it, bare or in a set (`_Hands`, `_HandsDaedric`; combat/heldForge.js). The archives are Handheld
 *  Torches' (112359) and Shield Widget's (112360-3), the guns' own (`THUNDERLOCK`, `PISTOLET`: `_Gun`, `_GunGilded`;
 *  gun/gunForge.js) and the crossbow's carry (`CROSSBOW`: a metal's `_CrossbowIron`; crossbowSprint.js). */
const FORGE_HELD = new RegExp('^forge/held/(1123(?:59|6[0-3])|THUNDERLOCK|PISTOLET|CROSSBOW)_(\\d+)-(\\d+)_(Torch|Lantern|Gun(?:Gilded)?'
  + '|Crossbow(?:Iron|Steel|Silver|Elven|Dwarven|Mithril)|Shield(?:Iron|Steel|Silver|Elven|Dwarven|'
  + `Mithril|Adamantium|Ebony|Orcish|Daedric)?|Hands(?:Leather|Chain|Iron|Steel|Silver|Elven|Dwarven|Mithril|Adamantium|`
  + `Ebony|Orcish|Daedric${GUILD_SETS.map((set) => `|${set}`).join('')})?)\\.png$`);   // and the guilds' own hands
/** A held layer of the forge's, read off its path under the studio (`forge/held/112359_0-2_Torch.png`), or null. */
export function forgeHeldFile(path) {
  const match = FORGE_HELD.exec(String(path ?? ''));
  if (!match) return null;
  const archive = /^\d+$/.test(match[1]) ? Number(match[1]) : match[1];   // a mod's archive, or a gun's (gunForge.js)
  const record = Number(match[2]), frame = Number(match[3]), layer = match[4];
  return { path, archive, record, frame, layer, key: `${archive}_${record}-${frame}_${layer}` };
}

/**
 * A first-person frame of the forge's (tools/sprite-forge/fpforge.py), read off its path under the studio
 * (`forge/WEAPON04/WEAPON04.CIF_1-2.png`): the weapon file, record and frame it stands in for, and the metal it is
 * that metal's own frame for (`_Daedric`, tools/sprite-forge/fpmetals.py), or null. Only the forge's folder carries
 * them. Either way the forge renders the metal grey, and the game dyes it as it dyes the classic frame
 * (combat/forgeFrames.js): a metal's own frame gives it its own shape, its dye its colour.
 * @param {string} path
 */
export function forgeCifFile(path) {
  const parts = String(path ?? '').split('/');
  if (parts[0] !== FORGE_FOLDER || parts.length < 2 || parts.some((part) => !part || part === '.' || part === '..')) return null;
  const match = FORGE_CIF.exec(parts[parts.length - 1]);
  if (!match || (match[4] && !FORGE_METALS.includes(match[4]))) return null;
  const file = match[1].toUpperCase(), record = Number(match[2]), frame = Number(match[3]), metal = match[4] ?? null;
  return { path, file, record, frame, metal, key: `${file}_${record}-${frame}${metal ? `_${metal}` : ''}` };
}

/** What a forge frame's wear map carries after the frame's own name, before `.png` (combat/weaponWear.js). */
export const FORGE_WEAR = '_wear';

/**
 * A forge frame's wear map, read off its path under the studio (`forge/WEAPON04/WEAPON04.CIF_1-2_Daedric_wear.png`), or
 * a weapon layer's (`forge/WEAPON02/layers/WEAPON02.CIF_1-2_weapon_Daedric_wear.png`): the frame or layer it is the
 * map of, as forgeCifFile or forgeCifLayerFile reads its name, keyed apart from it, or null. A left hand's frame has no
 * map of its own: it is drawn in its right-hand twin's grid, so it wears the twin's. A hand is never worn.
 * @param {string} path
 */
export function forgeWearFile(path) {
  const name = String(path ?? '');
  if (!name.endsWith(`${FORGE_WEAR}.png`)) return null;
  const drawn = `${name.slice(0, -`${FORGE_WEAR}.png`.length)}.png`;
  const frame = forgeCifFile(drawn);
  if (frame) return frame.metal?.endsWith('Left') ? null : { ...frame, path, key: `${frame.key}${FORGE_WEAR}` };
  const layer = forgeCifLayerFile(drawn);
  if (layer?.layer !== 'weapon' || layer.depth) return null;
  return { ...layer, path, key: `${layer.slot}${FORGE_WEAR}` };
}

/** A first-person frame's layer (tools/sprite-forge/fplayers.py): the hand or the weapon alone, an armour set's hand or
 *  a metal's weapon or neither, and its depth (`_z`). */
const FORGE_CIF_LAYER = /^(WEAPON\d\d\.CIF)_(\d+)-(\d+)_(hand|weapon)(?:_([A-Z][A-Za-z]*))?(_z)?\.png$/;

/**
 * A layer of a first-person frame of the forge's, read off its path under the studio
 * (`forge/WEAPON02/layers/WEAPON02.CIF_1-2_hand_Daedric.png`): the weapon file, record, frame, layer, the set or
 * metal it is that one's own for (or null), and whether it is the depth. Only the forge's folder carries them.
 * @param {string} path
 */
export function forgeCifLayerFile(path) {
  const parts = String(path ?? '').split('/');
  if (!isForgeRender(path) || parts.length < 2 || parts.some((part) => !part || part === '.' || part === '..')) return null;
  const match = FORGE_CIF_LAYER.exec(parts[parts.length - 1]);
  if (!match || (match[5] && !FORGE_METALS.includes(match[5]))) return null;
  const [, file, record, frame, layer, look = null, depth] = match;
  const slot = `${file}_${record}-${frame}:${layer}${look ? `_${look}` : ''}`;   // the picture and its depth, a pair
  return { path, file, record: Number(record), frame: Number(frame), layer, look, depth: !!depth, slot, key: `${slot}${depth ?? ''}` };
}

/** A studio path's served URL; a forge layer strip's is its kept twin's where the build left it out as a copy, and its
 *  WebP where the build ships the strips as WebP (forgeWebp.js). */
export const studioUrl = (path, root = APP_ROOT ?? globalThis.document?.baseURI ?? 'http://localhost/') =>
  new URL(`${STUDIO_DIR}/${servedStudioPath(path).split('/').map(encodeURIComponent).join('/')}`, root).href;

/** @type {Promise<number> | null} */
let _install = null;
/** @type {Promise<void>} */
let _decoded = Promise.resolve();
/** @type {(bytes: Uint8Array) => Promise<any>} */
let _decode = decodePng;
let _generation = 0;
/** @type {ReturnType<typeof studioEntries>} */
let _worn = [];
/** The records the forge's looks compose (forgeLayers.js), each `{ archive, record, frame }`. */
let _composed = [];
/** studioPaints' list, made once each time _worn or _composed changes: every forged foe reads it every frame. @type {ReadonlyArray<any> | null} */
let _paints = null;
/** The archives the studio composes pictures for. @type {Set<number>} */
let _composedArchives = new Set();
/** The forge's first-person frames the listing names, by key (forgeCifFile's). @type {Map<string, NonNullable<ReturnType<typeof forgeCifFile>>>} */
let _forgeCif = new Map();
/** Each first-person frame's decode, asked once. @type {Map<string, Promise<any>>} */
let _cifPictures = new Map();
/** The forge's held bow pictures the listing names, by weapon code. @type {Map<string, string>} */
let _forgeBows = new Map();
/** @type {{ listed: Set<string>, strip: (path: string) => Promise<any> } | null} the forge's layer strips, once installed */
let _forgeStrips = null;
/** @type {any} the placed people's rules (forgeStanding.js), once the studio has installed */
let _standing = null;
/** @type {Map<string, Promise<any>>} */
let _bowPictures = new Map();
/** The forge's first-person layers the listing names, by slot (forgeCifLayerFile's): each its picture's path and its
 *  depth's. @type {Map<string, { colour?: string, depth?: string }>} */
let _forgeLayers = new Map();
/** The forge's held layers the listing names, by key (forgeHeldFile's). @type {Map<string, string>} */
let _forgeHeld = new Map();
/** The forge frames' wear maps the listing names, by key (forgeWearFile's): a map is asked only when it is listed. @type {Map<string, string>} */
let _forgeWear = new Map();
/** @type {Map<string, Promise<any>>} */
let _heldPictures = new Map();
/** The hip lantern's sheet, asked once: null until the listing names it. @type {Promise<any> | null | string} */
let _lantern = null;
/** The listing's loader: a studio path's bytes, or null. @type {(path: string) => Promise<Uint8Array | null>} */
let _bytes = async () => null;

/**
 * Once: the studio's listing read and every picture in it on the texture door. Answers how many registered, once they
 * are - the boot waits for that alone (scenes/shared.js ensureAudio), and an archive's first load a bounded while
 * (STUDIO_HOLD_MS). The port's own archives' pictures (past TEXTURE.511) are then decoded a few at a time, for the
 * doors that paint without an archive load (`wearPainted`). No listing served is 0, the game as it was; a listing, or
 * the people's rules (`standing`, forgeStanding.js), that would not read is 0, asked again next boot. Never throws.
 * @param {{ fetch?: (url: string) => Promise<any>, root?: string, decode?: (bytes: Uint8Array) => Promise<any>,
 *   standing?: () => Promise<any> }} [io]
 */
export function installStudioArt(io = {}) {
  if (_install) return _install;
  const asked = register(io).catch((e) => {   // never a rejected install: every picture door waits on it
    console.warn('[studio] the studio would not install:', e?.message ?? e);
    return null;
  }).then((n) => {
    if (n !== null) return n;
    if (_install === asked) _install = null;   // a read that failed is no answer: the next boot asks again
    return 0;
  });
  _install = asked;
  holdTextureTiers(asked, STUDIO_HOLD_MS);
  return asked;
}
/** The registration: its count, or null when the listing or the people's rules would not read (a network that failed). */
async function register({ fetch = (u) => globalThis.fetch(u), root = undefined, decode = decodePng, standing = () => import('./forgeStanding.js') }) {
  let files, rules;
  try {
    const r = await fetch(studioUrl(STUDIO_INDEX, root));
    if (!r?.ok) return 0;
    const listing = await r.json();
    setStripCopies(listing?.layers?.copies);   // a built site's strips shipped as another's file, before any is asked
    files = listing?.files;
    if (listing?.layers) files = [...(Array.isArray(files) ? files : []), ...forgeLayersListed(listing.layers)];   // the forge's strips, by the index's names
    if (!forgeArtOn() && Array.isArray(files)) files = files.filter((path) => !isForgeCharacterArt(path));
    // each placed person's rules, read here so their imports never sit under this module's; a chunk that will not load
    // (one a deploy has replaced) is a read that failed, before anything is registered
    rules = await standing();
  } catch { return null; }
  _standing = rules;
  // a monster keeps Daggerfall's own sprite unless the forge's monster pictures are switched on, or a made model's
  // they are (forgeMonsters.js)
  const monsters = forgeMonstersWorn();
  _worn = studioEntries(files).filter((e) => monsters || !isForgeRender(e.path) || !isMonsterArchive(e.archive)
    || isMadeMonsterArchive(e.archive));
  _paints = null;
  _decode = decode;
  const bytes = async (path) => { const r = await fetch(studioUrl(path, root)); return r?.ok ? new Uint8Array(await r.arrayBuffer()) : null; };
  _bytes = bytes;
  _forgeCif = new Map();
  _cifPictures = new Map();
  _forgeBows = new Map();
  _bowPictures = new Map();
  _forgeLayers = new Map();
  _forgeHeld = new Map();
  _heldPictures = new Map();
  _forgeWear = new Map();
  _lantern = null;
  for (const path of [...(Array.isArray(files) ? files : [])].filter((name) => typeof name === 'string').sort()) {
    const e = forgeCifFile(path);
    if (e && !_forgeCif.has(e.key)) _forgeCif.set(e.key, e);
    const bow = forgeBowFile(path);
    if (bow) _forgeBows.set(bow.code, path);
    const layer = forgeCifLayerFile(path);
    if (layer) {
      const entry = _forgeLayers.get(layer.slot) ?? {};
      entry[layer.depth ? 'depth' : 'colour'] ??= path;
      _forgeLayers.set(layer.slot, entry);
    }
    const held = forgeHeldFile(path);
    if (held) _forgeHeld.set(held.key, path);
    const wear = forgeWearFile(path);
    if (wear && !_forgeWear.has(wear.key)) _forgeWear.set(wear.key, path);
    if (forgeLanternFile(path)) _lantern = path;
  }
  // the forge's looks: a class archive's records composed from the bodies' and the gear's layers (forgeLayers.js)
  _forgeStrips = forgeStripsOf(files, { bytes, decode });   // a dressed look composes from the same strips (forgeDressed.js)
  const composed = forgeLookEntries(files, { bytes, decode }, undefined, _forgeStrips);
  // each placed person, by rule, where the listing holds strips to draw them from
  setForgePeopleDoor(_forgeStrips.listed.size ? _standing.standingDoor({ strips: _forgeStrips, register: addVendorTextures }) : null);
  _composed = composed.map(({ archive, record, frame }) => ({ archive, record, frame }));
  _paints = null;
  _composedArchives = new Set(_composed.map((e) => e.archive));
  holdDollSets(_worn.filter((e) => isForgeDollPath(e.path)));
  const n = addVendorTextures([...composed, ...dollDyeEntries(_worn).map((e) => ({
    archive: e.archive, record: e.record, frame: e.frame, map: e.map, dye: e.dye,
    studio: true, fileName: `studio:${e.path}`, load: () => bytes(e.path), look: isForgeRender(e.path),
    tint: isForgeDollPath(e.path) && e.map === 'Albedo' && (isArmourArchive(e.archive) || isClothingArchive(e.archive))
      ? (/** @type {any} */ pic) => dyeForgeDoll(pic, e.dye, isClothingArchive(e.archive) ? DYE_TARGETS.Clothing : DYE_TARGETS.WeaponsAndArmor) : null,
    placed: isForgeDollPath(e.path),   // a forge doll picture is the whole piece, at the place its PNG names
    // the forge's own archives have no TEXTURE file - their pictures are the archive - and stand as big
    // as the class records do
    standIn: isForgeMovesArchive(e.archive), scale: forgeMovesScale(e.archive, isMonsterArchive),
  }))]);
  if (n) _generation++;
  // the forge's own archives are decoded with their class archive (scenes/dataPipeline.js), never all at the boot
  const own = _worn.filter((e) => e.archive > LAST_CLASSIC_TEXTURE_ARCHIVE && !isForgeMovesArchive(e.archive));
  let next = 0;
  const lane = async () => { while (next < own.length) { const e = own[next++]; await preloadTextureRecord(e.archive, e.record, e.frame, e.map, e.dye, { decode }); } };
  _decoded = Promise.all(Array.from({ length: Math.min(PRELOAD_CONCURRENCY, own.length) }, lane)).then(() => {});
  return n;
}
/** An armour archive of the doll's (a woman's four bodies, then a man's): its forge pictures are grey for the dye. The
 *  weapons' (233, 234) are drawn in their metals' own colours, as the forge's held weapons are. @param {number} archive */
const isArmourArchive = (archive) => archive >= FIRST_FEMALE_ARCHIVE && archive < FIRST_MALE_ARCHIVE + 4;

/**
 * A forge doll picture (dollarmour.py, dollclothes.py) with its grey dyed as ChangeDye dyes the classic band, the
 * metal's or with `target` Clothing the cloth's: the forge lays it grey on the band's steps (`(grey * 16) >> 8`,
 * darkest 0), and step `k` takes the dye table's place 15 - k. A set named for itself (`Leather`, `Chain`) and the bare
 * name take Unchanged's dye, as their items do. Every other colour (a strap, elven gold) is never grey, and stays as
 * drawn. With no palette laid on yet, the picture as it is.
 * @param {{ width: number, height: number, data: Uint8Array }} pic @param {string | null} token @param {number} [target]
 */
export function dyeForgeDoll(pic, token, target = DYE_TARGETS.WeaponsAndArmor) {
  const dye = token && Object.hasOwn(DYE_COLORS, token) ? DYE_COLORS[token] : DYE_COLORS.Unchanged;
  const run = getDyeColorTable(dye, target), rgb = dfLookPaletteRgb();
  if (!run || !rgb || !pic?.data) return pic;
  const data = new Uint8Array(pic.data);
  for (let i = 0; i < data.length; i += 4) {
    if (!data[i + 3] || data[i] !== data[i + 1] || data[i + 1] !== data[i + 2]) continue;
    const at = run[15 - ((data[i] * 16) >> 8)] * 3;
    data[i] = rgb[at]; data[i + 1] = rgb[at + 1]; data[i + 2] = rgb[at + 2];
  }
  return { ...pic, data };
}

/** The install asked, and landed: registered, and the port's own archives' pictures decoded. Answers the count. */
export async function studioLanded() {
  const n = await installStudioArt();
  await _decoded;
  return n;
}
/** The pictures the studio wears, as its listing named them (studioFile's). */
export const studioWorn = () => _worn;
/** Every picture the studio paints, its listing's and the ones it composes from the forge's layers: each `{ archive,
 *  record, frame }`. */
export const studioPaints = () => (_paints ??= Object.freeze([..._worn, ..._composed]));
/** Whether the studio composes archive `archive`'s pictures from the forge's layers (a forged bow's or staff's: forgeBows.js, forgeStaffs.js). */
export const studioComposes = (archive) => _composedArchives.has(archive);
/** The forge's layer strips as the install listed them (forgeLayers.js forgeStripsOf), or null before it. */
export const studioForgeStrips = () => _forgeStrips;
/** Moves each time the studio registers pictures - what a cache of pictures drawn before it keys on (ui/textureCanvas.js). */
export const studioGeneration = () => _generation;
/** A first-person picture decoded with its own place on the 320 x 200 screen (`place`, [x, y]), where its PNG names
 *  one: a frame the forge drew on a canvas of its own (fpforge.py, a spec's `placed`), or grown past Daggerfall's box
 *  (a spec's `grown`), and then where that box lies in it (`box`, [x, y, width, height]). @param {Uint8Array} bytes */
async function decodePlaced(bytes) {
  const picture = await _decode(bytes);
  const at = pngOffset(bytes);
  if (!picture || !at) return picture;
  const box = pngBox(bytes);   // grown past Daggerfall's box: where the box lies in it
  return { ...picture, place: [at.x, at.y], ...(box ? { box: [box.x, box.y, box.width, box.height] } : {}) };
}

/**
 * The forge's picture of one first-person frame (`WEAPON04.CIF`, record, frame): `metal`'s own if the forge made one for
 * it, else the frame every metal shares - or, `exact`, its own alone (a layer laid over another); decoded, rows top
 * first, or null when the forge has none. Waits for the studio's listing a bounded while (STUDIO_HOLD_MS), as an
 * archive's first load does, but never asks for it: the boot does (scenes/shared.js). Never throws.
 * @param {string} file @param {number} record @param {number} frame @param {string | null} [metal]
 * @param {{ exact?: boolean }} [how]
 */
export async function forgeWeaponPicture(file, record, frame, metal = null, { exact = false } = {}) {
  if (_install) {
    let timer;
    await Promise.race([_install, new Promise((resolve) => { timer = setTimeout(resolve, STUDIO_HOLD_MS); })]);
    clearTimeout(timer);
  }
  const key = `${String(file).toUpperCase()}_${record}-${frame}`;
  const e = (metal && _forgeCif.get(`${key}_${metal}`)) || (exact ? null : _forgeCif.get(key));
  if (!e) return null;
  if (!_cifPictures.has(e.key)) {
    _cifPictures.set(e.key, _bytes(e.path).then((b) => (b ? decodePlaced(b) : null)).catch((err) => {
      console.warn(`[studio] ${e.path} would not load:`, err?.message ?? err);
      return null;
    }));
  }
  return _cifPictures.get(e.key);
}

/**
 * A held layer of the forge's (archive 112359's torch, a shield's), decoded, rows top first, or null when the forge
 * made none. Waits for the studio's listing as forgeWeaponPicture does. Never throws.
 * @param {number} archive @param {number} record @param {number} frame @param {string} layer
 */
export async function forgeHeldPicture(archive, record, frame, layer) {
  if (_install) {
    let timer;
    await Promise.race([_install, new Promise((resolve) => { timer = setTimeout(resolve, STUDIO_HOLD_MS); })]);
    clearTimeout(timer);
  }
  const path = _forgeHeld.get(`${archive}_${record}-${frame}_${layer}`);
  if (!path) return null;
  if (!_heldPictures.has(path)) {
    _heldPictures.set(path, _bytes(path).then((b) => (b ? _decode(b) : null)).catch((err) => {
      console.warn(`[studio] ${path} would not load:`, err?.message ?? err);
      return null;
    }));
  }
  return _heldPictures.get(path);
}

/**
 * The forge's held bow picture for weapon code `code` (`lb9`), decoded, rows top first, or null when the forge made
 * none. Waits for the studio's listing as forgeWeaponPicture does. Never throws.
 * @param {string} code
 */
export async function forgeBowPicture(code) {
  if (_install) {
    let timer;
    await Promise.race([_install, new Promise((resolve) => { timer = setTimeout(resolve, STUDIO_HOLD_MS); })]);
    clearTimeout(timer);
  }
  const path = _forgeBows.get(String(code));
  if (!path) return null;
  if (!_bowPictures.has(path)) {
    _bowPictures.set(path, _bytes(path).then((b) => (b ? _decode(b) : null)).catch((err) => {
      console.warn(`[studio] ${path} would not load:`, err?.message ?? err);
      return null;
    }));
  }
  return _bowPictures.get(path);
}

/**
 * The hip lantern's sheet, decoded, rows top first, with its `place` (a cell's corner from the ring), or null when the
 * forge made none. Waits for the studio's listing as forgeWeaponPicture does. Never throws.
 */
export async function forgeLanternPicture() {
  if (_install) {
    let timer;
    await Promise.race([_install, new Promise((resolve) => { timer = setTimeout(resolve, STUDIO_HOLD_MS); })]);
    clearTimeout(timer);
  }
  if (typeof _lantern === 'string') {
    const path = _lantern;
    _lantern = _bytes(path).then((b) => (b ? decodePlaced(b) : null)).catch((err) => {
      console.warn(`[studio] ${path} would not load:`, err?.message ?? err);
      return null;
    });
  }
  return _lantern;
}

/**
 * One layer of a first-person frame of the forge's (fplayers.py): `look`'s own (a set's hand, a metal's weapon) where
 * the forge made one, else the shared one; its picture and its depth decoded, or null. With `left`, the left hand's twin
 * of exactly that layer (`_IronLeft` of `_Iron`, `_Left` of the shared), or null. Waits as forgeWeaponPicture does.
 * @param {string} file @param {number} record @param {number} frame @param {'hand' | 'weapon'} layer
 * @param {string | null} [look] @param {{ left?: boolean }} [how]
 */
export async function forgeLayerPicture(file, record, frame, layer, look = null, { left = false } = {}) {
  if (_install) {
    let timer;
    await Promise.race([_install, new Promise((resolve) => { timer = setTimeout(resolve, STUDIO_HOLD_MS); })]);
    clearTimeout(timer);
  }
  const key = `${String(file).toUpperCase()}_${record}-${frame}:${layer}`;
  const whole = (/** @type {any} */ e) => e?.colour && e?.depth;
  const own = look && whole(_forgeLayers.get(`${key}_${look}`)) ? `${key}_${look}` : null;
  const e = left ? _forgeLayers.get(own ? `${own}${LEFT_HAND}` : `${key}_${LEFT_HAND}`) : _forgeLayers.get(own ?? key);
  if (!whole(e)) return null;
  const read = (/** @type {string} */ path) => {
    if (!_cifPictures.has(path)) {
      _cifPictures.set(path, _bytes(path).then((b) => (b ? decodePlaced(b) : null)).catch((err) => {
        console.warn(`[studio] ${path} would not load:`, err?.message ?? err);
        return null;
      }));
    }
    return _cifPictures.get(path);
  };
  const [colour, depth] = await Promise.all([read(e.colour), read(e.depth)]);
  return colour && depth ? { colour, depth } : null;
}

/**
 * The wear map of the frame the same ask draws: forgeWeaponPicture's answer (`metal`'s own frame where the forge made
 * one, else the shared one, none with `exact`), or with `layer` the weapon layer forgeLayerPicture answers. A map must
 * lie on its own frame's texels, so it is never another frame's. Decoded, rows top first, or null where that frame has
 * none. Only a listed map is fetched. Waits for the listing as forgeWeaponPicture does. Never throws.
 * @param {string} file @param {number} record @param {number} frame @param {string | null} [metal]
 * @param {{ exact?: boolean, layer?: boolean }} [how]
 */
export async function forgeWearPicture(file, record, frame, metal = null, { exact = false, layer = false } = {}) {
  if (_install) {
    let timer;
    await Promise.race([_install, new Promise((resolve) => { timer = setTimeout(resolve, STUDIO_HOLD_MS); })]);
    clearTimeout(timer);
  }
  const key = `${String(file).toUpperCase()}_${record}-${frame}`;
  const weapon = _forgeLayers.get(`${key}:weapon_${metal}`);
  const own = !!metal && (layer ? !!(weapon?.colour && weapon?.depth) : _forgeCif.has(`${key}_${metal}`));
  if (metal && exact && !own) return null;
  const drawn = layer ? `${key}:weapon${own ? `_${metal}` : ''}` : `${key}${own ? `_${metal}` : ''}`;
  const path = _forgeWear.get(`${drawn}${FORGE_WEAR}`);
  if (!path) return null;
  if (!_cifPictures.has(path)) {
    _cifPictures.set(path, _bytes(path).then((b) => (b ? _decode(b) : null)).catch((err) => {
      console.warn(`[studio] ${path} would not load:`, err?.message ?? err);
      return null;
    }));
  }
  return _cifPictures.get(path);
}

/** Test seam: not installed. */
export function _resetStudioArt() {
  _install = null; _decoded = Promise.resolve(); _decode = decodePng; _worn = []; _composed = []; _paints = null; _composedArchives = new Set(); _slots.clear();
  _forgeCif = new Map(); _cifPictures = new Map(); _forgeBows = new Map(); _bowPictures = new Map(); _forgeLayers = new Map();
  _forgeStrips = null; setForgePeopleDoor(null); _standing?._resetStanding(); setStripCopies(null);
  _forgeHeld = new Map(); _heldPictures = new Map(); _forgeWear = new Map(); _lantern = null;
  _bytes = async () => null;
}

/**
 * THE DOOR OF A PICTURE THE PORT PAINTS ITSELF (STUDIO1): what replaces it - the studio's picture, or a player's own
 * loose pack's - ready for renderer.uploadTexture, or null to wear the painted one (null too while it is not decoded:
 * `wearPainted` waits for it). `topDown` for a host whose pictures go up with row 0 their top (the yards', the port's,
 * the monument's: their faces are laid that way); otherwise the port's color32 order (row 0 the bottom -
 * formats/color32Order.js), which the wagons' go up in.
 * @param {number} archive @param {number} record
 * @param {{ topDown?: boolean }} [how]
 * @returns {{ width: number, height: number, colors: Uint8ClampedArray } | null}
 */
export function paintedReplacement(archive, record, { topDown = false } = {}) {
  if (!hasTextureReplacement(archive, record)) return null;
  if (!topDown) return decodedTexture(archive, record);
  const d = decodedTextureTopDown(archive, record);
  return d ? { width: d.width, height: d.height, colors: d.rgba } : null;
}

/** A put's slot -> the newest wear asked of it: a late picture lands only on the wear still current (ASYNC NEVER DROPS -
 *  the newest ask wins, never a superseded one). */
const _slots = new Map();

/**
 * A painted record WORN: `put(picture, { replaced, late })` is handed the picture it wears now - its replacement
 * (paintedReplacement) or `paint()`. When the replacement is on its way - the studio's listing still read (a host that
 * streams before the boot's install lands: the world's does), or a picture registered and not decoded yet - `put` is
 * handed it again when it lands (`late`: the painted one is up under the key, and the renderer keeps the first picture a
 * key is given, so the host lets it go first). Only the newest wear of a `slot` (by default the record's own key) takes
 * a late picture: a room repainted while one was on its way keeps its new paint.
 * @template P
 * @param {number} archive @param {number} record - the record whose replacement is worn
 * @param {() => P} paint
 * @param {(picture: P | NonNullable<ReturnType<typeof paintedReplacement>>, how: { replaced: boolean, late: boolean }) => void} put
 * @param {{ topDown?: boolean, slot?: string }} [how]
 */
export function wearPainted(archive, record, paint, put, how = {}) {
  const slot = how.slot ?? `${archive}_${record}`;
  const wear = {};
  _slots.set(slot, wear);
  const own = paintedReplacement(archive, record, how);
  if (own) { _slots.delete(slot); put(own, { replaced: true, late: false }); return; }
  put(paint(), { replaced: false, late: false });
  Promise.resolve(_install)
    .then(() => (hasTextureReplacement(archive, record) ? preloadTextureRecord(archive, record, 0, 'Albedo', null, { decode: _decode }) : null))
    .then((got) => {
      if (!got || _slots.get(slot) !== wear) return;
      const late = paintedReplacement(archive, record, how);
      if (late) put(late, { replaced: true, late: true });
    })
    .catch((e) => console.warn(`[studio] ${archive}_${record}: the picture that landed would not go up`, e?.message ?? e))
    .finally(() => { if (_slots.get(slot) === wear) _slots.delete(slot); });
}
