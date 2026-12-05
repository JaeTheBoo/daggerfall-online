// @ts-check
// An enemy's sprite frames for the Bestiary tab, as RGBA: a base-game archive read from the player's own TEXTURE files
// on ART_PAL.COL with the game's reader (formats/textureFile.js), an Enemy Expansion picture from the art the site
// serves (enemyExpansion/dexArt.js names its folder and frames), or the base-game record derived.json says it is.
import { TextureFile, texName, LAST_CLASSIC_TEXTURE_ARCHIVE } from '../../src/formats/textureFile.js';
import { DFPalette } from '../../src/formats/dfPalette.js';
import { DEX_ART } from '../../src/systems/enemyExpansion/dexArt.js';
import derivedPictures from '../../vendor/daggerfall-enemy-expansion/derived.json' with { type: 'json' };

// the two folders under public/art the game draws Enemy Expansion's pictures from, as enemyExpansion/dexSprites.js
// names them (that module brings the game's texture registry, which the page has no use for)
const EXPANSION_OWN_ART = 'art/daggerfall-enemy-expansion/';
const EXPANSION_REPAINTED_ART = 'art/daggerfall-enemy-expansion-repainted/';

/** The palette every sprite is drawn on. */
export const SPRITE_PALETTE = 'ART_PAL.COL';

/** The base-game TEXTURE files the bestiary draws: each enemy's own archives, and those Enemy Expansion's pictures
 *  are rebuilt from. @param {{ sprite: { male: number | null, female: number | null } }[]} rows */
export function spriteFileNames(rows) {
  const archives = new Set();
  for (const row of rows) {
    for (const archive of [row.sprite.male, row.sprite.female]) if (archive != null && archive <= LAST_CLASSIC_TEXTURE_ARCHIVE) archives.add(archive);
  }
  for (const picture of Object.values(derivedPictures)) archives.add(picture.from[0]);
  return [SPRITE_PALETTE, ...[...archives].sort((a, b) => a - b).map((archive) => texName(archive))];
}

/** Whether an archive's pictures come from Enemy Expansion's art rather than the player's own files. */
export const isExpansionArchive = (archive) => archive > LAST_CLASSIC_TEXTURE_ARCHIVE;

/** A frame's palette indices as RGBA, index 0 the sprite's transparent colour. */
function rgbaOf(bitmap, palette) {
  const rgba = new Uint8ClampedArray(bitmap.width * bitmap.height * 4);
  for (let i = 0; i < bitmap.data.length; i++) {
    const index = bitmap.data[i];
    if (!index) continue;
    const colour = palette.get(index);
    rgba[i * 4] = colour.r;
    rgba[i * 4 + 1] = colour.g;
    rgba[i * 4 + 2] = colour.b;
    rgba[i * 4 + 3] = 255;
  }
  return { width: bitmap.width, height: bitmap.height, rgba };
}

/**
 * The page's frames. `readFile(name)` answers a game file's bytes from where the page keeps ARENA2, or null;
 * `loadImage(url)` answers an image's RGBA frame, or null; `artBase` is where the site serves public/art.
 * @param {{ readFile: (name: string) => Promise<ArrayBuffer | Uint8Array | null>, loadImage: (url: string) => Promise<{ width: number, height: number, rgba: Uint8ClampedArray } | null>, artBase?: string }} deps
 */
export function createSpriteSource({ readFile, loadImage, artBase = '/' }) {
  /** @type {Promise<DFPalette | null> | null} */
  let palettePromise = null;
  /** @type {Map<string, Promise<TextureFile | null>>} */
  const textures = new Map();
  /** @type {Map<string, Promise<any[]>>} */
  const records = new Map();

  function palette() {
    palettePromise ??= readFile(SPRITE_PALETTE).then((bytes) => {
      if (!bytes) return null;
      const loaded = new DFPalette();
      loaded.load(new Uint8Array(bytes), SPRITE_PALETTE);
      return loaded;
    }).catch(() => null);
    return palettePromise;
  }
  function texture(archive) {
    const name = texName(archive);
    if (!textures.has(name)) {
      textures.set(name, Promise.all([readFile(name), palette()]).then(([bytes, loadedPalette]) => {
        if (!bytes || !loadedPalette) return null;
        const file = new TextureFile();
        return file.load(new Uint8Array(bytes), name, loadedPalette) ? file : null;
      }).catch(() => null));
    }
    return /** @type {Promise<TextureFile | null>} */ (textures.get(name));
  }
  async function classicFrame(archive, record, frame) {
    const file = await texture(archive);
    if (!file || record >= file.recordCount || frame >= file.getFrameCount(record)) return null;
    const bitmap = file.getDFBitmap(record, frame);
    return bitmap.width ? rgbaOf(bitmap, await palette()) : null;
  }
  async function expansionFrame(archive, record, frame) {
    const key = `${archive}_${record}-${frame}`;
    const from = /** @type {Record<string, { from: number[] }>} */ (derivedPictures)[key]?.from;
    if (from) return classicFrame(from[0], from[1], from[2]);
    const art = /** @type {Record<number, any>} */ (DEX_ART)[archive];
    if (!art) return null;
    const folder = art.from === 'repainted' ? EXPANSION_REPAINTED_ART : EXPANSION_OWN_ART;
    return loadImage(`${artBase}${folder}${key}.png`);
  }

  return {
    /** Whether the player's palette is kept, without which no base-game frame draws. */
    ready: async () => !!(await palette()),
    /** Every frame of an archive's record, in order, or none. */
    recordFrames(archive, record) {
      const key = `${archive}:${record}`;
      if (!records.has(key)) {
        records.set(key, (async () => {
          const frames = [];
          const count = isExpansionArchive(archive)
            ? (/** @type {Record<number, any>} */ (DEX_ART)[archive]?.frames?.[record] ?? 0)
            : ((await texture(archive))?.getFrameCount(record) ?? 0);
          for (let frame = 0; frame < count; frame++) {
            const picture = isExpansionArchive(archive) ? await expansionFrame(archive, record, frame) : await classicFrame(archive, record, frame);
            if (!picture) break;
            frames.push(picture);
          }
          return frames;
        })());
      }
      return /** @type {Promise<any[]>} */ (records.get(key));
    },
  };
}
