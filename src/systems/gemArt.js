// @ts-check
// The gems' pictures, under the site's `art/gems/` folder: a photograph's stone for each grade, recoloured for each kind,
// a geode for each Unknown Gem, and a jeweler's case for each Socket Kit. gemPictures.json names each photograph, its author, its licence and the edits.
// systems/worldTick.js installs them. The game server runs that boot too: there they are registered and never fetched.
//
// Two pictures use Daggerfall's own art, which is the player's data and never ships, so they are made as they load: the
// small star on a Perfect gem, cut from its spell stars, and an imprint gem, its cut stone in the colour of a power.
import { addVendorTextures, decodePng, vendorTextureCount } from './textureReplacement.js';
import { composeDerivedPicture } from '../formats/derivedTexture.js';
import { fetchSiteArt, siteArtUrl } from './siteArt.js';
import { ALL_GEM_IDS, gemGrade, gemKind } from './loot/gemGrades.js';
import {
  GEM_PICTURE_ARCHIVE,
  IMPRINT_GEM_TINTS,
  gemPictureRecord,
  imprintGemPictureRecord,
  socketKitPictureRecord,
  specialGemPictureRecord,
  unknownGemPictureRecord,
} from './loot/gemPicture.js';
import { UNKNOWN_GEM_TYPES } from '../net/gemVeins.js';
import { SPECIAL_GEMS } from '../net/specialGemLaw.js';

/** The folder under the site's root the pictures are served from. */
export const GEM_ART_DIR = 'art/gems';
/** The folder of the special gems' own pictures, listed in specialGemPictures.json as the others are in gemPictures.json. */
export const SPECIAL_GEM_ART_DIR = 'art/special-gems';

/** Where a picture is served: the site's root, never the document's. @param {string} file */
export const gemArtUrl = (file) => siteArtUrl(`${GEM_ART_DIR}/${file}`);

/** The Socket Kits' files, by the socket each kit is for. */
const KIT_FILES = Object.freeze(['socket-kit-first.png', 'socket-kit-second.png', 'socket-kit-third.png']);

/** Every gem's picture and every Socket Kit's: its file, its record and its grade (null for what has none). */
export const GEM_ART = Object.freeze([
  ...ALL_GEM_IDS.map((id) =>
    Object.freeze({ file: `${gemGrade(id)}-${gemKind(id)}.png`, record: gemPictureRecord(id), grade: gemGrade(id) }),
  ),
  ...UNKNOWN_GEM_TYPES.map((type) =>
    Object.freeze({ file: `unknown-${type}.png`, record: unknownGemPictureRecord(type), grade: null }),
  ),
  ...KIT_FILES.map((file, at) => Object.freeze({ file, record: socketKitPictureRecord(at + 1), grade: null })),
]);

/** Every special gem's picture: its file and its record. */
export const SPECIAL_GEM_ART = Object.freeze(
  SPECIAL_GEMS.map(({ id }, at) => Object.freeze({ file: `${id}.png`, record: specialGemPictureRecord(at) })),
);

/** The star: where it is in the player's data (a texture's archive, record and frame, and its corner there), its side,
 *  and its corner on a Perfect gem's picture. */
export const PERFECT_STAR = Object.freeze({
  from: Object.freeze(/** @type {[number, number, number]} */ ([380, 3, 4])),
  corner: Object.freeze([8, 11]),
  side: 9,
  at: Object.freeze([15, 0]),
});

/**
 * A Perfect gem's picture with its star on. A pixel the star does not cover stays the gem's.
 * @param {{ width: number, height: number, data: Uint8Array | Uint8ClampedArray }} gem top-down RGBA
 * @param {{ width: number, height: number, data: Uint8Array | Uint8ClampedArray }} stars the player's record, top-down RGBA
 */
export function withPerfectStar(gem, stars) {
  const { corner, side, at } = PERFECT_STAR;
  // the record cut to the star alone, then laid where it goes
  const star = composeDerivedPicture({ size: [side, side], at: [-corner[0], -corner[1]] }, stars);
  const data = new Uint8Array(gem.data);
  for (let y = 0; y < side; y++) {
    for (let x = 0; x < side; x++) {
      const source = (y * side + x) * 4;
      if (star.data[source + 3] === 0) continue;
      data.set(star.data.subarray(source, source + 4), ((y + at[1]) * gem.width + x + at[0]) * 4);
    }
  }
  return { width: gem.width, height: gem.height, data };
}

/** The stone every imprint gem is drawn as, in the player's data: a clear cut stone (a texture's archive, record and
 *  frame). */
export const IMPRINT_STONE = Object.freeze(/** @type {[number, number, number]} */ ([216, 10, 0]));
/** How far a tint goes at the stone's darkest pixel, as a share of itself, and at its brightest, as a share of the way to
 *  white. */
const TINT_SHADE = 0.4;
const TINT_SHINE = 0.75;
/** Where the tint itself stands between the two. */
const TINT_AT = 0.6;

/** How bright a pixel is, 0 to 255. @param {Uint8Array | Uint8ClampedArray} data @param {number} at its first byte */
const brightness = (data, at) => 0.299 * data[at] + 0.587 * data[at + 1] + 0.114 * data[at + 2];

/**
 * A stone in another colour, its cut and its shine kept.
 * @param {{ width: number, height: number, data: Uint8Array | Uint8ClampedArray }} stone top-down RGBA
 * @param {readonly [number, number, number]} tint
 */
export function tintedStone(stone, tint) {
  const data = new Uint8Array(stone.data);
  let darkest = 255,
    brightest = 0;
  for (let at = 0; at < data.length; at += 4) {
    if (data[at + 3] === 0) continue;
    darkest = Math.min(darkest, brightness(data, at));
    brightest = Math.max(brightest, brightness(data, at));
  }
  for (let at = 0; at < data.length; at += 4) {
    if (data[at + 3] === 0) continue;
    const place = (brightness(data, at) - darkest) / Math.max(1, brightest - darkest);
    for (let channel = 0; channel < 3; channel++) {
      const full = tint[channel];
      const shaded =
        place < TINT_AT
          ? full * (TINT_SHADE + ((1 - TINT_SHADE) * place) / TINT_AT)
          : full + ((255 - full) * TINT_SHINE * (place - TINT_AT)) / (1 - TINT_AT);
      data[at + channel] = Math.round(shaded);
    }
  }
  return { width: stone.width, height: stone.height, data };
}

/** The imprint gems' pictures: the plain stone, and one in each power's colour. */
const IMPRINT_ART = Object.freeze([
  Object.freeze({ record: imprintGemPictureRecord(null), tint: null }),
  ...Object.entries(IMPRINT_GEM_TINTS).map(([id, tint]) =>
    Object.freeze({ record: imprintGemPictureRecord(id), tint }),
  ),
]);

/** The imprint gems' entries for the texture door. */
const imprintEntries = () =>
  IMPRINT_ART.map(({ record, tint }) => ({
    archive: GEM_PICTURE_ARCHIVE,
    record,
    frame: 0,
    fileName: `imprint-gem-${record}`,
    standIn: true,
    build: async (
      /** @type {{ classicRgba: (archive: number, record: number, frame: number) => Promise<any> }} */ player,
    ) => {
      const stone = await player.classicRgba(...IMPRINT_STONE);
      return tint && stone?.width ? tintedStone(stone, tint) : stone;
    },
  }));

/** A picture's bytes off the site. @param {string} file @param {string} [folder] */
const fetchPicture = (file, folder = GEM_ART_DIR) => fetchSiteArt(`${folder}/${file}`);

let installed = false;
/**
 * Registers the pictures with the texture door, once: again only after a test clears the door. A picture's bytes are
 * fetched when a slot first draws it, never at boot. A player whose data has no star sees a Perfect gem without one.
 * @param {{ fetchBytes?: (file: string, folder?: string) => Promise<Uint8Array> }} [options] `fetchBytes` a test's door
 * @returns {number} the entries registered (0 when already done)
 */
export function installGemArt({ fetchBytes = fetchPicture } = {}) {
  if (installed && vendorTextureCount() > 0) return 0;
  installed = true;
  return addVendorTextures([
    ...GEM_ART.map(({ file, record, grade }) => {
      const entry = { archive: GEM_PICTURE_ARCHIVE, record, frame: 0, fileName: file, standIn: true };
      if (grade !== 'perfect') return { ...entry, load: () => fetchBytes(file) };
      return {
        ...entry,
        build: async (
          /** @type {{ classicRgba: (archive: number, record: number, frame: number) => Promise<any> }} */ player,
        ) => {
          const [gem, stars] = await Promise.all([
            fetchBytes(file).then(decodePng),
            player.classicRgba(...PERFECT_STAR.from).catch(() => null),
          ]);
          return stars?.width ? withPerfectStar(gem, stars) : gem;
        },
      };
    }),
    ...imprintEntries(),
    ...SPECIAL_GEM_ART.map(({ file, record }) => ({
      archive: GEM_PICTURE_ARCHIVE,
      record,
      frame: 0,
      fileName: file,
      standIn: true,
      load: () => fetchBytes(file, SPECIAL_GEM_ART_DIR),
    })),
  ]);
}
