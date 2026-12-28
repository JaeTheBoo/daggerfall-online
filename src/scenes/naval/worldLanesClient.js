// @ts-check
// The lanes past the Bay and across its edge, made on a worker (worldLanesWorker.js) and kept by the page's own book
// (worldLanes.js keepPastBay). The page posts what the worker's readers are made from, each part again when it moves,
// and asks for the lanes with the ways in reach of the player, or with every way. Until an answer is kept each reader
// waits for the part it reads and makes none of it. With no worker (`?lanesthread=off`, none to be made, or one that
// died too often) the page makes it. `?lanesthread=verify` makes every answer on both threads and counts the
// differences.
import { createJobClient, defaultSameAnswer } from '../../systems/threads/jobClient.js';
import { tamrielTrace } from '../../world/tamriel/tamrielLand.js';
import { tamrielFit } from '../../world/tamriel/tamrielFrame.js';

/** The feed's lane books the worker makes: the ones past the Bay and across its edge. The Bay's are the page's. */
export const WORKER_LANE_NETS = Object.freeze(['beyond', 'cross']);
/**
 * @typedef {{ ready: (here: { x: number, y: number }) => boolean, makes: (net: string) => boolean }} LanesAhead the
 *   ship feed's worker (laneShips.js `ahead`): the books it `makes` wait until it is `ready` at the player's pixel
 */

/** The lanes' worker, as Vite bundles it - `new Worker(new URL(...))` in exactly that spelling; none where the page
 *  has no Worker. */
export function defaultLanesWorker() {
  if (typeof Worker === 'undefined') return null;
  return new Worker(new URL('./worldLanesWorker.js', import.meta.url), { type: 'module' });
}

/**
 * The verify mode's comparison: the same books, and every way the worker made the page's own. The page's book may hold
 * more ways than the worker's (the page's other readers ask for ways too), never other ones.
 * @param {any} pageMade @param {any} workerMade
 */
export function samePastBay(pageMade, workerMade) {
  const sameWays = (/** @type {[string, any][]} */ pageWays, /** @type {[string, any][]} */ workerWays) => {
    const byKey = new Map(pageWays);
    return workerWays.every(([key, way]) => byKey.has(key) && defaultSameAnswer(byKey.get(key), way));
  };
  return (
    defaultSameAnswer(pageMade.beyond, workerMade.beyond) &&
    defaultSameAnswer(pageMade.cross, workerMade.cross) &&
    sameWays(pageMade.beyondWays, workerMade.beyondWays) &&
    sameWays(pageMade.crossWays, workerMade.crossWays)
  );
}

/**
 * @typedef {{ woodsBytes: Uint8Array, climatePak: { buffer: Uint8Array, undilated?: Uint8Array }, tamriel: boolean,
 *   ether: boolean }} LanesWorldSource what the host hands for the worker's readers: WOODS.WLD's bytes with the boot's
 *   smoothing written in, the maps' CLIMATE.PAK after its coastal dilation, whether the land past the Bay and the
 *   Eltheric Ocean stand
 */
/** The picture's cells as the worker installs them (world/tamriel/tamrielLand.js setTamrielTrace), or null.
 *  @param {any} trace */
const pictureOf = (trace) =>
  trace && {
    w: trace.w,
    h: trace.h,
    land: trace.land,
    province: trace.province,
    dist: trace.dist,
    relief: trace.relief ?? null,
  };

/**
 * The page's worker for the lanes past the Bay and across its edge, the ship feed's and every other reader's: asked only
 * once the map's directory stands, since `world` is read once. An ask for the lanes alone brings the ways at `playerAt`.
 * @param {{ lanes: ReturnType<typeof import('./worldLanes.js').createWorldLanes>, world: () => LanesWorldSource,
 *   ports: { list: () => any[], version: () => string }, playerAt: () => { x: number, y: number },
 *   makeWorker?: () => any, search?: string, log?: { warn: Function }, timer?: any }} o `ports` the ones past the Bay
 */
export function createWorldLanesAhead({
  lanes,
  ports,
  world,
  playerAt,
  makeWorker = defaultLanesWorker,
  search,
  log = console,
  timer,
}) {
  const client = createJobClient({
    name: 'lanes',
    makeWorker,
    runHere: (_, input) => lanes.makePastBay(input.here),
    sameAnswer: samePastBay,
    search,
    log,
    ...(timer === undefined ? {} : { timer }),
  });
  const posted = {
    world: false,
    trace: /** @type {any} */ (undefined),
    fit: /** @type {any} */ (undefined),
    version: '',
  };
  let asking = false;
  let refused = false;
  /** The state the worker's readers read, each part posted again only where it moved. */
  const postState = () => {
    if (!posted.world) {
      const { woodsBytes, climatePak, tamriel, ether } = world();
      const climateOwn = climatePak.undilated ?? null;
      client.setState('world', {
        woodsBytes,
        climate: climatePak.buffer,
        climateOwn,
        tamriel,
        ether,
        bayPorts: lanes.bayPorts(),
      });
      posted.world = true;
    }
    const trace = tamrielTrace(),
      fit = tamrielFit();
    if (trace !== posted.trace || fit !== posted.fit) {
      client.setState('tamriel', { trace: pictureOf(trace), fit: { ox: fit.ox, oy: fit.oy, ppu: fit.ppu } });
      posted.trace = trace;
      posted.fit = fit;
    }
    const version = ports.version();
    if (version !== posted.version) {
      client.setState('ports', { version, list: ports.list() });
      posted.version = version;
    }
  };
  /** One ask at a time; its answer kept where the picture and the ports still stand as they stood when it was asked.
   *  @param {{ x: number, y: number }|null} here a list's place, or null: every lane and its way */
  const ask = (here) => {
    postState();
    const madeFor = { trace: tamrielTrace(), version: ports.version() };
    asking = true;
    client.run('lanes', { here: here && { x: here.x, y: here.y } }).then(
      (made) => {
        asking = false;
        lanes.keepPastBay(made, madeFor);
      },
      (error) => {
        asking = false;
        refused = true;
        log.warn('[lanes] the lanes past the Bay could not be made off the page; the page makes them', error);
      },
    );
  };
  /** Whether a reader goes on: what it reads stands, or the page makes it itself (no worker). Not yet: the worker is
   *  asked for `askFor()`'s part, and the reader waits and asks again.
   *  @param {boolean} stands @param {() => { x: number, y: number }|null} askFor */
  const standsOrAsks = (stands, askFor) => {
    if (refused || stands || !client.onWorker) return true;
    if (!asking) ask(askFor());
    return false;
  };
  return {
    /** Whether the feed waits for `net` (a LANE_NETS book) while this is at work. @param {string} net */
    makes: (net) => WORKER_LANE_NETS.includes(net),
    /**
     * Whether a list in reach of `here` (map pixels) finds everything past the Bay made - or the page makes it itself
     * (no worker). Not yet: the worker is asked, and the feed waits.
     * @param {{ x: number, y: number }} here
     */
    ready: (here) => standsOrAsks(!lanes.pastBayUnmade(here), () => here),
    /** Whether a reader of the world's lanes (`all()`) finds them made, their ways aside. */
    lanesReady: () => standsOrAsks(lanes.pastBayStands(), playerAt),
    /** Whether a reader of one lane's `way` finds it made. @param {any} lane one of the lanes that stand now */
    wayReady: (lane) => standsOrAsks(lanes.wayStands(lane), () => null),
    /** Whether a reader of any lane's `way` finds every one made. */
    everyWayReady: () => standsOrAsks(!lanes.pastBayUnmade(null), () => null),
    /** The job client, for the probes: its counts, and whether a worker takes the jobs. */
    client,
  };
}
