// @ts-check
// The Black Pearl's picture: DFU's Pearl (TEXTURE.254 record 6) read from the player's own ARENA2 and recoloured black,
// on an archive that exists only as this picture (`standIn`), as the guns' archives do. A picture made of game data is
// game data, so none ships: the recolour does, and the picture is built through formats/derivedTexture.js's door when a
// slot first draws it. The archive is the template's own number (net/professionLaw.js ICON_BLACK_PEARL), so DFU's Pearl
// keeps its picture and the two never look alike. systems/worldTick.js installs it with the guns' pictures; the game
// server runs that boot too, and there nothing draws it.
import { addVendorTextures, vendorTextureCount } from '../textureReplacement.js';
import { buildDerivedPicture } from '../../formats/derivedTexture.js';
import { ICON_BLACK_PEARL } from '../../net/professionLaw.js';

/** The classic record the picture is made from: DFU's Pearl, TEXTURE.254 record 6. */
export const BLACK_PEARL_FROM = Object.freeze([254, 6]);

/**
 * Each colour DFU's Pearl is drawn in (ART_PAL.COL, 'rrggbb') and the grey it becomes: the body goes near black, the
 * dark rim goes light, and the shine stays the brightest.
 * @type {Readonly<Record<string, number>>}
 */
export const BLACK_PEARL_RECOLOUR = Object.freeze({
  'a76743': 0x24,
  'af6f4b': 0x24,
  '636363': 0x39,
  'ab6b47': 0x24,
  '444450': 0x5f,
  '777777': 0x11,
  '939393': 0x17,
  'b9b9b9': 0x55,
  'c5c5c5': 0x79,
  'aeaeae': 0x41,
  'a2a2a2': 0x2d,
  '848484': 0x05,
  '3a3a3a': 0x8b,
  'dcdcdc': 0xc1,
  'feffc7': 0xd9,
  '333333': 0x99,
  '9b5f3b': 0x24,
  'cc92aa': 0x24,
  'b3734f': 0x24,
  'e8bcc8': 0x8b,
  'dca6bc': 0x42,
  '323737': 0x91,
  'feebaa': 0xa2,
  'fee19c': 0x85,
  'd8e3a2': 0xa8,
  'fef5b9': 0xbd,
  'ffd78d': 0x64,
  'caddc4': 0xbd,
  '8f5477': 0x14,
  '3d3626': 0x95,
});

const hex2 = (/** @type {number} */ value) => value.toString(16).padStart(2, '0');

/**
 * DFU's Pearl recoloured: each colour the recolour names becomes its grey, and any other colour a dark grey of a third
 * of its brightness, so a palette other than ART_PAL.COL still draws a black pearl. Clear pixels stay clear.
 * @param {{ width: number, height: number, data: Uint8Array }} picture top-down RGBA
 * @returns {{ width: number, height: number, data: Uint8Array }}
 */
export function recolourBlackPearl(picture) {
  const data = new Uint8Array(picture.data);
  for (let at = 0; at < data.length; at += 4) {
    if (data[at + 3] === 0) continue;
    const named = BLACK_PEARL_RECOLOUR[hex2(data[at]) + hex2(data[at + 1]) + hex2(data[at + 2])];
    const grey = named ?? Math.round((0.299 * data[at] + 0.587 * data[at + 1] + 0.114 * data[at + 2]) / 3);
    data[at] = grey;
    data[at + 1] = grey;
    data[at + 2] = grey;
  }
  return { width: picture.width, height: picture.height, data };
}

let installed = false;

/**
 * Registers the picture with the texture door, once: again only after a test clears the door. It is built from the
 * player's record the first time a slot draws the pearl, never at boot, and stands as big as DFU's Pearl does.
 * @returns {number} the entries registered (0 when already done)
 */
export function installBlackPearlArt() {
  if (installed && vendorTextureCount() > 0) return 0;
  installed = true;
  const [archive, record] = ICON_BLACK_PEARL;
  const [fromArchive, fromRecord] = BLACK_PEARL_FROM;
  return addVendorTextures([
    {
      archive,
      record,
      frame: 0,
      fileName: 'black-pearl',
      standIn: true,
      build: async (/** @type {any} */ context) => ({
        ...recolourBlackPearl(await buildDerivedPicture({ from: BLACK_PEARL_FROM }, context.classicRgba)),
        scale: (await context.classicScale?.(fromArchive, fromRecord)) ?? null,
      }),
    },
  ]);
}
