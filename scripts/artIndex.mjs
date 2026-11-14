// The site's own pictures outside the studio (public/art: the crossbow's and the guns' frames, dolls and icons, the
// hands that cast, climb, ride and run, the dragon, the tools), listed for the forge viewer (forge-viewer.html): every
// picture's path under art/. The studio keeps its own listing (studioArtIndex.mjs) and is left out. The dev server
// answers the listing as the folder stands at each ask, and the build writes it beside the pictures.
import { readdirSync } from 'node:fs';
import { join } from 'node:path';

/** What a picture is: a PNG, a WebP or a JPEG. */
const PICTURE = /\.(png|webp|jpe?g)$/i;
/** The served path of the listing. */
export const ART_INDEX_PATH = '/art/index.json';

/** Every picture under `public/art` but the studio's, as paths under art/, sorted. */
export function artListing(root = process.cwd()) {
  const files = [];
  const walk = (dir, at) => {
    for (const entry of readdirSync(dir, { withFileTypes: true })) {
      const path = at ? `${at}/${entry.name}` : entry.name;
      if (entry.isDirectory()) {
        if (path !== 'studio') walk(join(dir, entry.name), path);
      } else if (PICTURE.test(entry.name)) {
        files.push(path);
      }
    }
  };
  walk(join(root, 'public', 'art'), '');
  return files.sort();
}

const listingJson = (root) => `${JSON.stringify({ files: artListing(root) })}\n`;

/** The Vite plugin: the dev server's answer and the build's file. */
export function artIndex(root = process.cwd()) {
  return {
    name: 'art-index',
    configureServer(server) {
      server.middlewares.use((req, res, next) => {
        if ((req.url ?? '').split('?')[0] !== ART_INDEX_PATH) return next();
        res.setHeader('Content-Type', 'application/json');
        res.setHeader('Cache-Control', 'no-store');
        res.end(listingJson(root));
      });
    },
    generateBundle() {
      this.emitFile({ type: 'asset', fileName: ART_INDEX_PATH.slice(1), source: listingJson(root) });
    },
  };
}
