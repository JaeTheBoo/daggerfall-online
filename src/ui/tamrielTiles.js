// @ts-check
// ═══════════════════════════════════════════════════════════════════
// TESA15 (2026-10-24, bible/03-World/Arena-Provinces.md TESA15) - THE LAND PAST THE BAY'S PAINT, KEPT A TILE AT A TIME.
//
// The held map paints its static ink again on every frame its view moves (heldMap.js: the kept layer's key is the view).
// Past the Bay that ink is the whole network TESA14 lays - 37,000 road chains and 115,000 track chains on the freeware's
// continent, and every place the regions laid - and stroked whole it is a quarter of a second a frame out on the
// continent. So it is painted once onto TILES of TILE_PX device pixels at the view's LEVEL (its scale, LEVEL_STEPS levels
// a doubling) and the kept tiles are drawn: a pan is a drawImage a tile. A tile is painted again when what it shows moves
// - its word (`stamp`: the roads' installs and the places' adds over its pixels, ui/tamrielInk.js pastBayStamp) or the
// paint's own key (the band, the filters, the hues) - and TILES_KEPT are kept, the one drawn longest ago let go first.
// A frame paints the tiles nearest the view's middle first until TILE_BUDGET_MS is spent (one at the least); a tile still
// owed meanwhile shows what is kept of it - its last paint, else the nearest level's within STAND_IN - and the window paints
// again next frame (takePending). ZOOM-FAST (2026-10-24, the owner: "The map also is slow to load when zooming in and
// out"): a draw told not to `force` paints none while the view still moves (the window's zoom settling), and a stand-in is
// sought under the last key too, so crossing a band or the continent's line keeps the roads up while they are painted
// again. Where a canvas gives no 2D context the view is painted straight onto the sheet, as the
// window's own kept layer is (heldMap.js: `layer.getContext?.('2d')`).
// ═══════════════════════════════════════════════════════════════════

import { createCoverage } from './inkRaster.js'; // MAP-WHOLE: a job's coverage mask, the far passes rasterised by hand

/** A painter off the page's thread (ink/tilePool.js): while it is open it paints every tile. `paint` answers a promise of
 *  the picture, or null where it is busy; a tile it could not paint is the page's.
 *  @typedef {{ readonly isOpen: boolean, paint: (view: { ox: number, oy: number, scale: number }, dpr: number,
 *    opts: any) => ?Promise<any> }} AwayPainter */
/** A tile's side, device pixels. */
export const TILE_PX = 256;
/** Levels a doubling of the scale - a tile is drawn at most a twelfth larger or smaller than it was painted. */
export const LEVEL_STEPS = 4;
/** How many tiles are kept: three screens at a 1280 x 800 paper and twice the pixels. */
export const TILES_KEPT = 160;
/** A frame's share of painting, milliseconds. */
export const TILE_BUDGET_MS = 8;

/** MAP-WHOLE: THE BASE - the whole continent's frame painted once at one coarse level, the stand-in of last resort under
 *  any tile still owed, so the sheet past the Bay has no hole from the first frames of an open, whatever the zoom. Its
 *  scale in paper pixels a Bay pixel at one device pixel a point (the freeware's 6,000-pixel frame 1,500 device pixels
 *  across: 24 tiles, 6 MB); at two device pixels a point half of it, the same pixels. */
export const BASE_SCALE = 0.25;
/** The base's level at a device-pixel ratio. */
export const baseLevelIndex = (dpr = 1) => tileLevelIndex(BASE_SCALE / dpr);

/** How many levels either side a tile owed looks for a stand-in - two doublings. */
export const STAND_IN = 2 * LEVEL_STEPS;
const STAND_IN_ORDER = Array.from({ length: STAND_IN }, (_, i) => [-(i + 1), i + 1]).flat();
/** AUDIT TESA II M3: a scale's level as its whole number of quarter-doublings - the id a tile is kept under. A stand-in's
 *  level was `level * 2 ** (k / LEVEL_STEPS)`, a float an ulp off the one levelOf mints for a quarter of the levels it
 *  sought (0.25 -> 2^-1.5: 0.12499999999999997 against 0.125), so no tile was found there; both are this integer now. */
export const tileLevelIndex = (scale) => Math.round(Math.log2(scale) * LEVEL_STEPS);
/** The level a scale is painted at: the nearest of LEVEL_STEPS a doubling. */
export const levelOf = (scale) => 2 ** (tileLevelIndex(scale) / LEVEL_STEPS);

/**
 * The tiles over a painter. `paint(ctx, view, paperW, paperH, opts, job)` paints a view (ui/tamrielInk.js paintPastBay)
 * whole, or answers an iterator: the tile is then painted a step at a time under the frame's budget, and owed until it is
 * done (`job.scratch()` a cleared canvas of its size and transform, to lay a translucent pass on and lay down whole).
 * `stamp` answers the word for a rectangle of Bay pixels; `now` is the clock a budget is spent on.
 * @param {{ away?: ?AwayPainter, paint: (ctx: any, view: { ox: number, oy: number, scale: number }, paperW: number, paperH: number, opts: any, job?: { scratch: () => any, coverage?: () => any, pixels?: () => Uint8ClampedArray }) => any,
 *   stamp: (x0: number, y0: number, x1: number, y1: number) => string, make?: () => any, now?: () => number, kept?: number }} o
 */
export function createTamrielTiles({
  paint,
  stamp,
  make = () => document.createElement('canvas'),
  now = () => performance.now(),
  kept = TILES_KEPT,
  away = null,
}) {
  /**
   * A tile: `canvas` its last whole paint (null before the first), `word` that paint's word, `job` a paint under way.
   * `seen` its word as last read and `readAt` the version it was read at; `level` the level it is kept under;
   * `isAsked` while a painter off the page has it, `isRefused` once one could not paint it, `isGone` when it is let go.
   * @typedef {{ canvas: any, word: ?string, job: any, x0: number, y0: number, span: number, seen?: string, readAt?: any,
   *   level?: string, isAsked?: boolean, isRefused?: boolean, isGone?: boolean }} Tile
   */
  /** @type {Map<string, Tile>} */
  const tiles = new Map();
  /** How many tiles each level holds: a stand-in is sought at the levels that hold any. @type {Map<string, number>} */
  const heldAt = new Map();
  /** Each key asked, as a short number: a key's words are long, and every tile's id begins with it.
   *  @type {Map<string, number>} */
  const keyNumbers = new Map();
  /** MAP-WHOLE: the base's tiles (BASE_SCALE), its own map - never let go while the window is open (clear lets it go),
   *  never counted against TILES_KEPT; `baseFor` the base's key, level and frame it was asked for. */
  const baseTiles = new Map();
  let baseFor = '',
    baseWordsAt = null;
  const spare = [],
    SPARE = 16; // a let-go tile's canvas, painted over by the next new one
  const covSpare = [],
    COV_SPARE = 4; // MAP-WHOLE: a finished job's coverage mask (a megabyte), the next job's
  let pixels = null; // MAP-WHOLE: one tile's RGBA, filled and put at once (a pass's lay), shared by every job
  const releaseCov = (job) => {
    if (job?.cov && covSpare.length < COV_SPARE) covSpare.push(job.cov);
    if (job) job.cov = null;
  };
  let pending = false,
    usable = null,
    curKey = null,
    prevKey = null;
  /** MAP-WHOLE (the probe's read, tools/heldMapLoadProbe.mjs): the last draw's tiles - wanted, painted whole in it, shown
   *  by a stand-in, and HOLES (owed with nothing kept to show) - and whether it left one owed. */
  let last = { want: 0, painted: 0, stood: 0, holes: 0, owed: false };
  /** Moved when the tiles are let go: a picture asked for before then is no one's. */
  let life = 0;
  /** How many tiles are out with the painter off the page. */
  let asked = 0;
  /** The base asked for ahead of any view of it, and the ratio; null once a view draws. @type {?{ base: any, dpr: number }} */
  let ahead = null;
  const isAway = () => !!away?.isOpen;
  const idOf = (key, n, dpr, tx, ty) => `${key}|${n}|${dpr}|${tx}|${ty}`;
  const levelId = (key, n, dpr) => `${key}|${n}|${dpr}`;
  const release = (canvas) => {
    if (typeof canvas?.close === 'function')
      canvas.close(); // a picture off a worker: nothing paints on it again
    else if (canvas && spare.length < SPARE) spare.push(canvas);
  };
  /** A tile let go, with what it holds. */
  const letGo = (/** @type {Tile} */ t) => {
    t.isGone = true;
    release(t.canvas);
    if (t.job) {
      release(t.job.canvas);
      release(t.job.scratch);
      releaseCov(t.job);
    }
  };
  /** A tile's word, read again only where `version` says that something words are made of has moved. */
  const wordOf = (/** @type {Tile | undefined} */ t, version, x0, y0, span) => {
    if (t && version !== null && t.readAt === version) return /** @type {string} */ (t.seen);
    const word = stamp(x0, y0, x0 + span, y0 + span);
    if (t) {
      t.readAt = version;
      t.seen = word;
    }
    return word;
  };
  const newTile = (x0, y0, span) => /** @type {Tile} */ ({ canvas: null, word: null, job: null, x0, y0, span });
  /**
   * A tile asked of the painter off the page. Its picture is taken as it lands, under the word it was asked at: a word
   * that moved meanwhile leaves it stale, shown until it is painted again.
   */
  function askAway(/** @type {Tile} */ t, level, dpr, word, opts) {
    if (t.isAsked) return;
    const picture = away?.paint({ ox: t.x0, oy: t.y0, scale: level }, dpr, opts);
    if (!picture) {
      // busy: a tile landing asks again, or the next frame where none of these is out
      if (!asked && !ahead) pending = true;
      return;
    }
    const from = life;
    asked++;
    t.isAsked = true;
    picture
      .catch(() => null)
      .then((landed) => {
        if (life !== from) return landed?.close?.();
        asked--;
        t.isAsked = false;
        if (t.isGone) landed?.close?.();
        else if (landed) {
          release(t.canvas);
          t.canvas = landed;
          t.word = word;
        } else t.isRefused = true;
        if (ahead) askBaseAhead();
        else pending = true;
      });
  }
  function askBaseAhead() {
    if (!ahead || !isAway()) return;
    const { base, dpr } = ahead;
    layBase(base, dpr, (t, x0, y0, span, level, word, opts) => {
      t ??= newTile(x0, y0, span);
      if (!t.isRefused) askAway(t, level, dpr, word, opts);
      return t;
    });
  }
  /** The base's tiles that are owed given their `turn`; its words read again only when the caller's version of what they
   *  read moves. */
  function layBase(base, dpr, turn) {
    const bn = baseLevelIndex(dpr),
      bl = 2 ** (bn / LEVEL_STEPS),
      bspan = TILE_PX / (bl * dpr),
      f = base.frame;
    const wanted = `${base.key}|${bn}|${dpr}|${f.x0}|${f.y0}|${f.w}|${f.h}`;
    if (wanted !== baseFor) {
      for (const t of baseTiles.values()) letGo(t);
      baseTiles.clear();
      baseFor = wanted;
      baseWordsAt = null;
    }
    const settled =
      baseWordsAt !== null && baseWordsAt === base.version && [...baseTiles.values()].every((t) => t.canvas && !t.job);
    if (settled) return;
    let whole = true;
    for (let ty = Math.floor(f.y0 / bspan); ty <= Math.floor((f.y0 + f.h - 1e-9) / bspan); ty++) {
      for (let tx = Math.floor(f.x0 / bspan); tx <= Math.floor((f.x0 + f.w - 1e-9) / bspan); tx++) {
        const x0 = tx * bspan,
          y0 = ty * bspan,
          id = `${tx}|${ty}`;
        let t = baseTiles.get(id);
        const word = wordOf(t, base.version ?? null, x0, y0, bspan);
        if (!t || t.word !== word || t.job) t = turn(t, x0, y0, bspan, bl, word, base.paint);
        if (t) baseTiles.set(id, t);
        if (!t?.canvas || t.job || t.word !== word) whole = false;
      }
    }
    if (whole) baseWordsAt = base.version ?? null;
  }
  /** A canvas of the tile's size, cleared, its context at the tile's transform. */
  const blank = (canvas, dpr) => {
    if (canvas.width !== TILE_PX) canvas.width = TILE_PX;
    if (canvas.height !== TILE_PX) canvas.height = TILE_PX;
    const c = canvas.getContext('2d');
    c.setTransform(1, 0, 0, 1, 0, 0);
    c.clearRect(0, 0, TILE_PX, TILE_PX);
    c.setTransform(dpr, 0, 0, dpr, 0, 0);
    return c;
  };
  /** A kept tile onto the sheet at its own rectangle - its edges on whole device pixels, so tiles meet without a seam. */
  function place(ctx, view, dpr, t) {
    const s = view.scale,
      snap = (v) => Math.round(v * dpr) / dpr;
    const x0 = snap((t.x0 - view.ox) * s),
      y0 = snap((t.y0 - view.oy) * s);
    const x1 = snap((t.x0 + t.span - view.ox) * s),
      y1 = snap((t.y0 + t.span - view.oy) * s);
    ctx.drawImage(t.canvas, x0, y0, x1 - x0, y1 - y0);
  }
  /** A tile's paint begun: its own canvas (the last whole paint keeps showing until this one is done) and the painter's
   *  steps, or none where it painted whole. */
  function begin(x0, y0, span, level, dpr, word, opts) {
    const canvas = spare.pop() ?? make();
    const c = blank(canvas, dpr);
    const job = { canvas, scratch: null, cov: null, word, it: null, done: false };
    const it = paint(c, { ox: x0, oy: y0, scale: level }, TILE_PX / dpr, TILE_PX / dpr, opts, {
      scratch: () => blank((job.scratch ??= spare.pop() ?? make()), dpr),
      coverage: () => (job.cov ??= covSpare.pop() ?? createCoverage(TILE_PX, TILE_PX)), // MAP-WHOLE
      pixels: () => (pixels ??= new Uint8ClampedArray(TILE_PX * TILE_PX * 4)),
    });
    if (it && typeof it.next === 'function') job.it = it;
    else job.done = true;
    return job;
  }
  /** What is kept of a tile not yet painted at this level: the nearest level's tiles over it, up to STAND_IN levels either
   *  side (two doublings: a zoom's jump), clipped to it - MAP-WHOLE: and past them the base's. */
  function stand(ctx, view, dpr, key, n, x0, y0, span) {
    if (standUnder(ctx, view, dpr, key, n, x0, y0, span)) return true;
    if (prevKey !== null && prevKey !== key && standUnder(ctx, view, dpr, prevKey, n, x0, y0, span, true)) return true; // ZOOM-FAST: the last key's
    return standBase(ctx, view, dpr, x0, y0, span);
  }
  /** MAP-WHOLE: the base's tiles over a rectangle, clipped to it - whatever level and key the view is at. */
  function standBase(ctx, view, dpr, x0, y0, span) {
    if (!baseTiles.size) return false;
    let clipped = false;
    for (const t of baseTiles.values()) {
      if (!t.canvas || t.x0 >= x0 + span || t.x0 + t.span <= x0 || t.y0 >= y0 + span || t.y0 + t.span <= y0) continue;
      if (!clipped) {
        const s = view.scale;
        ctx.save();
        ctx.beginPath();
        ctx.rect((x0 - view.ox) * s, (y0 - view.oy) * s, span * s, span * s);
        ctx.clip();
        clipped = true;
      }
      place(ctx, view, dpr, t);
    }
    if (clipped) ctx.restore();
    return clipped;
  }
  /** A stand-in under one key - its own level too where the key is another's (a band crossed, the level unmoved). */
  function standUnder(ctx, view, dpr, key, n, x0, y0, span, same = false) {
    for (const k of same ? [0, ...STAND_IN_ORDER] : STAND_IN_ORDER) {
      if (!heldAt.get(levelId(key, n + k, dpr))) continue;
      const other = 2 ** ((n + k) / LEVEL_STEPS),
        os = TILE_PX / (other * dpr);
      const found = [];
      for (let ty = Math.floor(y0 / os); ty <= Math.floor((y0 + span) / os); ty++) {
        for (let tx = Math.floor(x0 / os); tx <= Math.floor((x0 + span) / os); tx++) {
          const t = tiles.get(idOf(key, n + k, dpr, tx, ty));
          if (t?.canvas) found.push(t);
        }
      }
      if (!found.length) continue;
      const s = view.scale;
      ctx.save();
      ctx.beginPath();
      ctx.rect((x0 - view.ox) * s, (y0 - view.oy) * s, span * s, span * s);
      ctx.clip();
      for (const t of found) place(ctx, view, dpr, t);
      ctx.restore();
      return true;
    }
    return false;
  }
  return {
    /**
     * The view's tiles onto the sheet: kept ones drawn, owed ones painted nearest the middle first under the budget.
     * Answers whether any is still owed. `force` (default) paints one step at the least, false none past the budget;
     * `base` is the base's key and its paint over the continent's `frame`. Words are read again when their `version` moves.
     * @param {any} ctx @param {{ ox: number, oy: number, scale: number }} view
     * @param {{ paperW: number, paperH: number, dpr?: number, key?: string, paint?: any, budgetMs?: number, force?: boolean,
     *   base?: ?{ key: string, paint: any, frame: { x0: number, y0: number, w: number, h: number }, version?: string },
     *   version?: ?string }} o a null `version`: every draw
     */
    draw(
      ctx,
      view,
      {
        paperW,
        paperH,
        dpr = 1,
        key: keyWords = '',
        paint: opts = {},
        budgetMs = TILE_BUDGET_MS,
        force = true,
        base = null,
        version = null,
      },
    ) {
      ahead = null;
      if (!keyNumbers.has(keyWords)) keyNumbers.set(keyWords, keyNumbers.size);
      const key = keyNumbers.get(keyWords);
      if (key !== curKey) {
        prevKey = curKey;
        curKey = key;
      }
      if (usable === null) {
        const c = make();
        usable = !!c?.getContext?.('2d');
        if (usable) spare.push(c);
      }
      if (!usable) {
        const it = paint(ctx, view, paperW, paperH, opts);
        if (it && typeof it.next === 'function')
          for (const _ of it) {
            /* whole */
          }
        return false;
      }
      const n = tileLevelIndex(view.scale),
        level = 2 ** (n / LEVEL_STEPS),
        span = TILE_PX / (level * dpr);
      const x1 = view.ox + paperW / view.scale,
        y1 = view.oy + paperH / view.scale;
      const mx = (view.ox + x1) / 2,
        my = (view.oy + y1) / 2;
      const want = [];
      for (let ty = Math.floor(view.oy / span); ty <= Math.floor((y1 - 1e-9) / span); ty++) {
        for (let tx = Math.floor(view.ox / span); tx <= Math.floor((x1 - 1e-9) / span); tx++) want.push([tx, ty]);
      }
      want.sort(
        (a, b) =>
          Math.hypot((a[0] + 0.5) * span - mx, (a[1] + 0.5) * span - my) -
          Math.hypot((b[0] + 0.5) * span - mx, (b[1] + 0.5) * span - my),
      );
      const start = now();
      let worked = 0,
        owed = false,
        owedAway = false,
        painted = 0,
        stood = 0,
        holes = 0;
      const may = () => (force && worked === 0) || now() - start < budgetMs;
      /** A tile's turn: its word read, and its paint begun or carried on a step at a time while the budget lasts. */
      const turn = (t, x0, y0, span, level, word, o) => {
        if (isAway() && !t?.isRefused) {
          t ??= newTile(x0, y0, span);
          askAway(t, level, dpr, word, o);
          owedAway = true;
          return t;
        }
        if (t?.job && t.job.word !== word) {
          release(t.job.canvas);
          release(t.job.scratch);
          releaseCov(t.job);
          t.job = null;
        } // the word moved under a paint: begun again
        if (may()) {
          t ??= newTile(x0, y0, span);
          if (!t.job) {
            t.job = begin(x0, y0, span, level, dpr, word, o);
            if (t.job.done) worked++;
          } // a whole paint is a step
          while (!t.job.done && may()) {
            if (t.job.it.next().done) t.job.done = true;
            worked++;
          }
          if (t.job.done) {
            release(t.canvas);
            release(t.job.scratch);
            releaseCov(t.job);
            t.canvas = t.job.canvas;
            t.word = word;
            t.job = null;
            painted++;
          }
        }
        if (!t || t.job || t.word !== word) owed = true;
        return t;
      };
      // MAP-WHOLE: THE BASE FIRST - its tiles painted (a dots pass a tile, rasterised: ui/inkRaster.js) before any of the
      // view's, so a tile owed has a stand-in from the base's first frames; its words read again only when the caller's
      // version of what they read moves (base.version)
      if (base) layBase(base, dpr, turn);
      for (const [tx, ty] of want) {
        const x0 = tx * span,
          y0 = ty * span,
          id = idOf(key, n, dpr, tx, ty);
        let t = tiles.get(id);
        const word = wordOf(t, version, x0, y0, span);
        if (!t || t.word !== word || t.job) t = turn(t, x0, y0, span, level, word, opts);
        // AUDIT TESA II M1: every tile the frame draws to the back of the line - a fresh one, a stale one showing its last
        // paint, a partial one - so the let-go below never takes one the view is still drawing
        if (t) {
          if (!tiles.delete(id)) {
            t.level = levelId(key, n, dpr);
            heldAt.set(t.level, (heldAt.get(t.level) ?? 0) + 1);
          }
          tiles.set(id, t);
        }
        if (t?.canvas) place(ctx, view, dpr, t);
        else if (stand(ctx, view, dpr, key, n, x0, y0, span)) stood++;
        else holes++;
      }
      // AUDIT TESA II M1: kept to TILES_KEPT, or to the view's own count where it wants more - a still view whose tiles
      // outnumbered the count let go of the ones it had just drawn and painted them again every frame, never settling
      while (tiles.size > Math.max(kept, want.length)) {
        const [oldest, t] = /** @type {[string, any]} */ (tiles.entries().next().value);
        tiles.delete(oldest);
        heldAt.set(t.level, (heldAt.get(t.level) ?? 1) - 1);
        letGo(t);
      }
      // a tile out with the painter off the page is owed too, and says so as it lands
      if (owed) pending = true;
      last = { want: want.length, painted, stood, holes, owed: owed || owedAway };
      return last.owed;
    },
    /**
     * The base asked for before any view needs it, where a painter off the page takes it: a map that opens on the Bay has
     * its stand-ins by the first zoom out. Nothing is drawn, and no frame is asked for.
     * @param {any} base draw's own @param {number} [dpr]
     */
    prepare(base, dpr = 1) {
      if (!base || !isAway()) return;
      ahead = { base, dpr };
      askBaseAhead();
    },
    /** Did a draw since the last call leave a tile owed? Answered once: the flag goes with the answer. */
    takePending() {
      const p = pending;
      pending = false;
      return p;
    },
    /** The last draw's tiles (MAP-WHOLE's read): wanted, painted, stood in for, holes, and whether one is owed. */
    stats: () => ({ ...last }),
    /** How many tiles are kept now. */
    kept: () => tiles.size,
    /** MAP-WHOLE: the base's tiles kept, and how many of them are painted whole. */
    baseKept: () => ({
      tiles: baseTiles.size,
      whole: [...baseTiles.values()].filter((t) => t.canvas && !t.job).length,
    }),
    /** None kept - the window shut. */
    clear() {
      for (const t of [...tiles.values(), ...baseTiles.values()])
        if (typeof t.canvas?.close === 'function') t.canvas.close();
      life++;
      asked = 0;
      ahead = null;
      heldAt.clear();
      keyNumbers.clear();
      curKey = null;
      prevKey = null;
      tiles.clear();
      baseTiles.clear();
      baseFor = '';
      baseWordsAt = null;
      spare.length = 0;
      covSpare.length = 0;
      pixels = null;
      pending = false;
    },
  };
}
