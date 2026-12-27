// @ts-check
// The free fonts the game ships beside its own, each in a folder of public/fonts/ with its license. A page fetches one
// only when words are in it.
import { APP_ROOT } from '../systems/appRoot.js';
import FONTS from './shippedFonts.json' with { type: 'json' };

/** Where the fonts' folders stand, under the game's own address. */
export const SHIPPED_FONTS_DIR = 'fonts';

/**
 * @typedef {object} ShippedFont
 * @property {string} family its name @property {number[]} weights
 * @property {string | null} author who made it as its license says, or null for "the font's Project Authors"
 */
/** Every font by its folder. @type {Readonly<Record<string, ShippedFont>>} */
export const SHIPPED_FONTS = Object.freeze(FONTS);

/** The file of one weight of a font, under public/. @param {string} folder @param {number} weight */
export const shippedFontFile = (folder, weight) =>
  `${SHIPPED_FONTS_DIR}/${folder}/${folder}-latin-${weight}-normal.woff2`;

/** A font as a sheet declares it, one face a weight. @param {string} folder a key of SHIPPED_FONTS */
export function shippedFaceCss(folder) {
  const { family, weights } = SHIPPED_FONTS[folder];
  const root = APP_ROOT ?? globalThis.document?.baseURI ?? 'http://localhost/';
  return weights
    .map((weight) => {
      const url = new URL(shippedFontFile(folder, weight), root).href;
      return `@font-face { font-family: '${family}'; font-weight: ${weight}; font-display: swap; src: url("${url}") format('woff2'); }\n`;
    })
    .join('');
}

/** Have a font ready on a page, once. @param {string} folder a key of SHIPPED_FONTS @param {any} [page] */
export function injectShippedFace(folder, page = globalThis.document) {
  const id = `daggerfall-online-face-${folder}`;
  if (!page?.head || page.getElementById(id)) return;
  const sheet = page.createElement('style');
  sheet.id = id;
  sheet.textContent = shippedFaceCss(folder);
  page.head.append(sheet);
}
