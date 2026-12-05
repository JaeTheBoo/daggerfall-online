// @ts-check
// npm run bestiary - THE BESTIARY ON A DEVELOPER'S OWN MACHINE: the staff site's Bestiary view (staff/app/bestiaryTab.js)
// served locally with no sign-in, reading the build's file (server-account/src/staffBestiaryData.json) and the sprites
// straight from ARENA2_PATH. Run npm run bestiary:build first for numbers newer than the file's.
//
//     ARENA2_PATH=/path/to/arena2 npm run bestiary    (then open the address it prints)
import { createServer } from 'vite';
import { readFile } from 'node:fs/promises';
import { existsSync } from 'node:fs';
import { join } from 'node:path';

const PORT = Number(process.env.BESTIARY_PORT ?? 5260);
const DATA_FILE = 'server-account/src/staffBestiaryData.json';
const arena2Path = process.env.ARENA2_PATH ?? null;
/** The game files the page may ask for: the sprites' palette and TEXTURE files, nothing else of ARENA2. */
const SPRITE_FILE = /^(TEXTURE\.\d{3}|ART_PAL\.COL)$/;

const bestiaryFiles = {
  name: 'bestiary-files',
  configureServer(/** @type {import('vite').ViteDevServer} */ server) {
    server.middlewares.use('/bestiary-dev/data.json', async (_request, response) => {
      if (!existsSync(DATA_FILE)) {
        response.statusCode = 404;
        response.end();
        return;
      }
      response.setHeader('content-type', 'application/json');
      response.end(await readFile(DATA_FILE));
    });
    server.middlewares.use('/bestiary-dev/arena2/', async (request, response) => {
      const name = decodeURIComponent(String(request.url ?? '').replace(/^\//, '')).toUpperCase();
      if (!arena2Path || !SPRITE_FILE.test(name) || !existsSync(join(arena2Path, name))) {
        response.statusCode = 404;
        response.end();
        return;
      }
      response.setHeader('content-type', 'application/octet-stream');
      response.end(await readFile(join(arena2Path, name)));
    });
  },
};

const server = await createServer({
  configFile: false, root: process.cwd(), publicDir: 'public', logLevel: 'warn',
  server: { port: PORT, strictPort: true }, plugins: [bestiaryFiles],
});
await server.listen();
console.log(`bestiary: http://localhost:${PORT}/tools/bestiary/bestiaryPage.html${arena2Path ? '' : ' (set ARENA2_PATH to see the sprites)'}`);
