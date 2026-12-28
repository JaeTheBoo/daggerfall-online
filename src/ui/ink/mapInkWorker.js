// @ts-check
// The held map's worker: its lines, its hands and its tiles of the land past the Bay, made off the game's thread. One
// script serves the lines' worker (mapInkClient.js) and the tiles' (tilePool.js). The handlers are exported for the
// tests, which serve them in-process; they are served here only inside a worker.
import { serveJobs, movedAnswer } from '../../systems/threads/jobServer.js';
import { setTamrielTrace } from '../../world/tamriel/tamrielLand.js';
import { setTamrielFit } from '../../world/tamriel/tamrielFrame.js';
import { setWatersInk } from '../../world/tamriel/watersInk.js';
import { setArenaRoads, takeRoadTiles } from '../../world/arenaRoads.js';
import { cutHands } from '../map/heldSprite.js';
import { bayChainsJob, tracedLinesJob } from './mapInkJobs.js';
import { createTilePainter } from './tilePaintJob.js';

/** A canvas off the page. @param {number} width @param {number} height */
const canvasOff = (width, height) => new OffscreenCanvas(width, height);
/** @param {{ answer: any, transfer: Transferable[] }} packed */
const moved = ({ answer, transfer }) => movedAnswer(answer, transfer);
/** Made at the first tile: the lines' worker paints none. @type {?ReturnType<typeof createTilePainter>} */
let _paintTile = null;

/** The worker's jobs by kind; every answer's buffers and pictures are moved to the page. */
export const MAP_INK_JOBS = Object.freeze({
  bayChains: (/** @type {import('./bayChains.js').BayGrids} */ grids) => moved(bayChainsJob(grids)),
  tracedLines: (/** @type {{ trace: any, fit: any }} */ { trace, fit }) => {
    setTamrielTrace(trace);
    setTamrielFit(fit);
    return moved(tracedLinesJob());
  },
  hands: async (/** @type {{ href: string }} */ { href }) => {
    const file = await fetch(href);
    if (!file.ok) throw new Error(`the painting would not load (${file.status})`);
    const picture = await createImageBitmap(await file.blob());
    const parts = cutHands(picture, picture.width, picture.height, canvasOff);
    picture.close();
    if (!parts) throw new Error('no canvas to cut the painting on');
    const sheet = /** @type {OffscreenCanvas} */ (parts.sheet).transferToImageBitmap();
    return movedAnswer({ sheet, thumbs: parts.thumbs }, [sheet, ...parts.thumbs.map(({ pixels }) => pixels.buffer)]);
  },
  tile: (/** @type {import('./tilePaintJob.js').TileRequest & { roads: any }} */ { roads, ...request }) => {
    if (roads) takeRoadTiles(roads);
    _paintTile ??= createTilePainter((side) => canvasOff(side, side));
    const picture = _paintTile(request).transferToImageBitmap();
    return movedAnswer(picture, [picture]);
  },
});
/** What the tiles are painted off, as the page's changes: the waters, and the roads let go before another layer's. */
export const MAP_INK_STATES = Object.freeze({
  waters: setWatersInk,
  dropRoads: () => setArenaRoads(null),
});

const scope = /** @type {any} */ (globalThis);
if (typeof scope.WorkerGlobalScope !== 'undefined' && scope instanceof scope.WorkerGlobalScope)
  serveJobs({ jobs: MAP_INK_JOBS, states: MAP_INK_STATES });
