// @ts-check
// The gems' pictures, under the site's `art/gems/` folder: a photograph's stone for each grade, recoloured for each kind,
// a geode for each Unknown Gem, and a jeweler's case for each Socket Kit. gemPictures.json names each photograph, its author, its licence and the edits.
// systems/worldTick.js installs them. The game server runs that boot too: there they are registered and never fetched.
//
// A Perfect gem has a small star on it, cut from Daggerfall's own spell stars. Those are the player's data and never
// ship, so the star is laid on here as the picture loads.
import { addVendorTextures, decodePng, vendorTextureCount } from './textureReplacement.js';
import { composeDerivedPicture } from '../formats/derivedTexture.js';
import { fetchSiteArt, siteArtUrl } from './siteArt.js';
import { ALL_GEM_IDS, gemGrade, gemKind } from './loot/gemGrades.js';
import { GEM_PICTURE_ARCHIVE, gemPictureRecord, socketKitPictureRecord, unknownGemPictureRecord } from './loot/gemPicture.js';
import { UNKNOWN_GEM_TYPES } from '../net/gemVeins.js';

/** The folder under the site's root the pictures are served from. */
export const GEM_ART_DIR = 'art/gems';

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

/** A picture's bytes off the site. @param {string} file */
const fetchPicture = (file) => fetchSiteArt(`${GEM_ART_DIR}/${file}`);

let installed = false;
/**
 * Registers the pictures with the texture door, once: again only after a test clears the door. A picture's bytes are
 * fetched when a slot first draws it, never at boot. A player whose data has no star sees a Perfect gem without one.
 * @param {{ fetchBytes?: (file: string) => Promise<Uint8Array> }} [options] `fetchBytes` a test's door
 * @returns {number} the entries registered (0 when already done)
 */
export function installGemArt({ fetchBytes = fetchPicture } = {}) {
  if (installed && vendorTextureCount() > 0) return 0;
  installed = true;
  return addVendorTextures(
    GEM_ART.map(({ file, record, grade }) => {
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
  );
}
