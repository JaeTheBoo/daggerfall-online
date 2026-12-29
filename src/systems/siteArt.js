// @ts-check
// A picture the site serves beside the game, under its `art/` folder: where it is, and its bytes. Read against the
// site's root and never the document, as the game's document is `/play/index.html`.
import { APP_ROOT } from './appRoot.js';

/** Where a picture is served. @param {string} path under the site's root, `art/gems/plain-ruby.png` @returns {string} */
export const siteArtUrl = (path) =>
  new URL(path, APP_ROOT ?? globalThis.document?.baseURI ?? 'http://localhost/').href;

/** A picture's bytes. Throws when the site does not serve it. @param {string} path @returns {Promise<Uint8Array>} */
export async function fetchSiteArt(path) {
  const response = await fetch(siteArtUrl(path));
  if (!response.ok) throw new Error(`${path}: ${response.status}`);
  return new Uint8Array(await response.arrayBuffer());
}
