// The mods that decide which foes stand in a dungeon and how they fight, installed on the server as every online
// client installs them at its boot: Daggerfall Enemy Expansion, at the switches the online lane forces. Meaner
// Monsters is on there too, so MUDEX loads beside it. The rows, careers, tables, combat hooks and kits are the
// client's own. The mod's enemies are drawn from the port's own art, which the server reads only for its size.
import { readFile } from 'node:fs/promises';
import { DEX_VENDOR, installEnemyExpansion } from '../../src/systems/enemyExpansion/dexInstall.js';
import { installDexSprites } from '../../src/systems/enemyExpansion/dexSprites.js';
import { MEANER_MONSTERS_VENDOR } from '../../src/characters/meanerMonsters.js';
import { onlineForcedModSetting } from '../../src/systems/online/onlineLane.js';
import { isVendorArchive, preloadTextureRecord, setTextureDeriveContext, textureDeriveContext, vendorTextureStandIn } from '../../src/systems/textureReplacement.js';
import { classicRecordRgba } from '../../src/formats/derivedTexture.js';

/** The page an online client plays on: the lane's switches read as they read there. */
const ONLINE_PAGE = '?online';
const PUBLIC = new URL('../../public/', import.meta.url);
const PNG_IHDR = 0x49484452;

/** A shipped picture off the disk, where the client fetches it from the site's `art/`. */
async function artBytes(url) {
  const path = new URL(url).pathname;
  return new Uint8Array(await readFile(new URL(path.slice(path.lastIndexOf('/art/') + 1), PUBLIC)));
}

/** A PNG's size from its header, its pixels left clear: the server stands a foe by its picture's size alone. */
export function pngSize(bytes) {
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  if (bytes.byteLength < 24 || view.getUint32(12) !== PNG_IHDR) throw new Error('not a PNG');
  const width = view.getUint32(16);
  const height = view.getUint32(20);
  return { width, height, data: new Uint8Array(width * height * 4) };
}

/** Colours a picture rebuilt from a classic record never needs here. */
const NO_COLOURS = { getRed: () => 0, getGreen: () => 0, getBlue: () => 0 };

/**
 * Installs the mods once a thread, at the online lane's switches. Answers what loaded.
 * @param {{ log?: (line: string) => void }} [opts]
 */
export function installRoomMods({ log = () => {} } = {}) {
  installDexSprites({ fetchBytes: artBytes });
  return installEnemyExpansion({
    on: onlineForcedModSetting(DEX_VENDOR, 'Enabled', ONLINE_PAGE) === true,
    meaner: onlineForcedModSetting(MEANER_MONSTERS_VENDOR, 'Enabled', ONLINE_PAGE) === true,
    log: (_level, line) => log(line),
  });
}

const standIns = new Map();

/**
 * The picture header a foe of `archive` is sized from: its TEXTURE file, read by `classic`, or for one of a mod's
 * own archives the stand-in the client draws it with. The client measures a stand-in by its decoded pictures; the
 * capsule reads record 0 alone, so that is the one measured here.
 * @param {number} archive @param {(archive: number) => any} classic a TEXTURE file by its archive, or a throw
 */
export function foeTexture(archive, classic) {
  if (!isVendorArchive(archive)) return classic(archive);
  if (!textureDeriveContext()) {
    // Every room of a thread reads the one set of game files, so the first room's reader serves them all.
    setTextureDeriveContext({
      classicRgba: async (from, record, frame = 0) => {
        const bitmap = classic(from).getDFBitmap(record, frame);
        return bitmap?.width ? classicRecordRgba(bitmap, NO_COLOURS) : null;
      },
    });
  }
  if (!standIns.has(archive)) standIns.set(archive, preloadTextureRecord(archive, 0, 0, 'Albedo', null, { decode: pngSize }).then(() => vendorTextureStandIn(archive)));
  return standIns.get(archive);
}
