// @ts-check
// The map: Tamriel and the world events on it, as a PNG the service draws itself. Only our own authored geography is
// drawn - the provinces' rings, borders, islands, cities and labels of src/world/tamriel/tamrielGeography.js, laid on
// its 320 x 200 grid - never a picture or a trace of the game's files, so the map is no render of game data. The Iliac
// Bay shows as the rough inlet those rings close on, with none of its own coast or islands. An event whose place is
// known is a solid pin; one known only by its province is a ring at the province's name, and the legend says which.
import { picture, text, button, STYLE, md, divider } from './pdaUi.js';
import { frame, asOf } from './pdaFrame.js';
import { worldEvents, liveFacts, eventLists, eventLine } from './pdaEvents.js';
import { raster, copyRaster, fillRings, strokePath, disc, circle, drawText, textWidth, encodePng, rgb, fnvHex } from './pdaPng.js';
import {
  PROVINCES,
  BORDERS,
  COAST,
  ISLANDS,
  CITIES,
  pts,
  provinceAt,
  provinceByKey,
} from '../../src/world/tamriel/tamrielGeography.js';
import { PICTURE_W, PICTURE_H, bayToPicture } from '../../src/world/tamriel/tamrielFrame.js';
import { PROVINCE_OF_ID } from '../../src/world/tamriel/tamrielLand.js';
import { HERALD_FAMILIES } from '../../src/net/herald/heraldCard.js';

/** Raster pixels a picture unit. */
export const MAP_SCALE = 2;
export const IMAGE_W = PICTURE_W * MAP_SCALE;
export const IMAGE_H = PICTURE_H * MAP_SCALE;
/** Pins the map draws at most: every event live now, then the soonest. */
export const MAP_PINS_MAX = 12;
/** An event begins within this many seconds to be on the map. */
export const MAP_SOON_S = 3 * 3600;
/** The map's address on the service. */
export const MAP_PATH = '/v1/pda/map.png';

/** The palette's slots. Land is one tint a province, from LAND on. */
const P = Object.freeze({
  SEA: 0,
  SEA_LINE: 1,
  GRID: 2,
  COAST: 3,
  BORDER: 4,
  CITY: 5,
  CAPITAL: 6,
  LABEL: 7,
  TITLE: 8,
  WHITE: 9,
  BAR: 10,
  SIEGE: 11,
  PIN: 12,
  LAND: 24,
});
const FAMILY_SLOT = Object.freeze({ gate: 0, serpent: 1, abyss: 2, spire: 3, ketch: 4 });
const LAND_TINTS = [0x2a3a2a, 0x3a3422, 0x2c3640, 0x3a2a26, 0x34382a, 0x263a30, 0x3c3420, 0x24382a, 0x383628];
/** The palette: the device's dark ground and amber lines, each family's own colour, each province's tint. */
export const MAP_PALETTE = Object.freeze(
  (() => {
    const pal = Array.from({ length: P.LAND + LAND_TINTS.length }, () => rgb(0));
    pal[P.SEA] = rgb(0x0a1418);
    pal[P.SEA_LINE] = rgb(0x0c1a1f);
    pal[P.GRID] = rgb(0x132a31);
    pal[P.COAST] = rgb(0xc9a227);
    pal[P.BORDER] = rgb(0x7a6726);
    pal[P.CITY] = rgb(0xb8aa78);
    pal[P.CAPITAL] = rgb(0xfff2b0);
    pal[P.LABEL] = rgb(0x9c8a48);
    pal[P.TITLE] = rgb(0xc9a227);
    pal[P.WHITE] = rgb(0xf4f4f4);
    pal[P.BAR] = rgb(0x05090b);
    pal[P.SIEGE] = rgb(0xd03030);
    for (const [k, i] of Object.entries(FAMILY_SLOT))
      pal[P.PIN + i] = rgb(HERALD_FAMILIES[/** @type {keyof typeof HERALD_FAMILIES} */ (k)].colour);
    LAND_TINTS.forEach((c, i) => (pal[P.LAND + i] = rgb(c)));
    return pal;
  })(),
);
/** A family's pin slot. */
export const pinSlot = (/** @type {string} */ family) =>
  family in FAMILY_SLOT ? P.PIN + /** @type {Record<string, number>} */ (FAMILY_SLOT)[family] : P.SIEGE;

/** Where the Bay's two Ketch stations sit on our map: authored from the lore map, on their shores of the inlet. */
const BAY_STATIONS = Object.freeze({ Daggerfall: [64, 53], Sentinel: [62, 74] });
/** An event known only to be somewhere on the Bay is ringed here, in the inlet's water. */
const BAY_MARK = Object.freeze([78, 64]);

const toRaster = (/** @type {{ x: number, y: number }} */ p) => [p.x * MAP_SCALE, p.y * MAP_SCALE];

/** The map without its pins: drawn once an isolate. @type {import('./pdaPng.js').Raster | null} */
let base = null;
function baseMap() {
  if (base) return base;
  const r = raster(IMAGE_W, IMAGE_H, P.SEA);
  for (let y = 1; y < IMAGE_H; y += 2) r.px.fill(P.SEA_LINE, y * IMAGE_W, (y + 1) * IMAGE_W);
  for (let x = 0; x < PICTURE_W; x += 20) strokePath(r, [[x * MAP_SCALE, 0], [x * MAP_SCALE, IMAGE_H - 1]], P.GRID);
  for (let y = 0; y < PICTURE_H; y += 20) strokePath(r, [[0, y * MAP_SCALE], [IMAGE_W - 1, y * MAP_SCALE]], P.GRID);
  PROVINCES.forEach((prov, i) =>
    fillRings(r, prov.rings.map((ring) => pts(ring).map(toRaster)), P.LAND + i),
  );
  for (const b of Object.values(BORDERS)) strokePath(r, pts(b.run).map(toRaster), P.BORDER, { dash: 3 });
  strokePath(r, pts(COAST).map(toRaster), P.COAST, { closed: true, width: 2 });
  for (const isle of Object.values(ISLANDS)) strokePath(r, pts(isle).map(toRaster), P.COAST, { closed: true, width: 2 });
  for (const c of CITIES) {
    const [x, y] = [c.at[0] * MAP_SCALE, c.at[1] * MAP_SCALE];
    if (c.capital) disc(r, x, y, 2, P.CAPITAL);
    else disc(r, x, y, 1, P.CITY);
  }
  for (const prov of PROVINCES) {
    const name = prov.name.toUpperCase();
    const [x, y] = [prov.label[0] * MAP_SCALE, prov.label[1] * MAP_SCALE];
    drawText(r, name, Math.round(x - textWidth(name, 1) / 2), Math.round(y - 2), P.LABEL, 1);
  }
  drawText(r, 'ILIAC BAY', BAY_MARK[0] * MAP_SCALE - 16, (BAY_MARK[1] + 4) * MAP_SCALE, P.LABEL, 1);
  for (let y = 0; y < 14; y++) r.px.fill(P.BAR, y * IMAGE_W, y * IMAGE_W + IMAGE_W);
  drawText(r, 'DFO PDA - TAMRIEL', 6, 2, P.TITLE, 2);
  strokePath(r, [[0, 0], [IMAGE_W - 1, 0], [IMAGE_W - 1, IMAGE_H - 1], [0, IMAGE_H - 1]], P.COAST, { closed: true, width: 1 });
  base = r;
  return r;
}

/**
 * Where an event goes on the map, in picture units: its own place when known and on its theatre's ground, else its
 * province's name (or the Bay's water). `exact` says which.
 * An event with no place at all (the Battlespire, a seat battle, a serpent not yet agreed on) is not pinned: null.
 * @param {import('./pdaEvents.js').WorldEvent} e
 * @returns {{ x: number, y: number, exact: boolean } | null}
 */
export function pinPlace(e) {
  if (e.family === 'spire' || e.family === 'siege') return null;
  if (Number.isFinite(e.px) && Number.isFinite(e.py)) {
    const [x, y] = bayToPicture(/** @type {number} */ (e.px), /** @type {number} */ (e.py));
    const onGrid = x >= 0 && y >= 0 && x < PICTURE_W && y < PICTURE_H;
    // a place past the Bay must stand in its own province; the serpent's sea and the Bay's own places need only the grid
    const ok = onGrid && (e.family === 'serpent' || e.lane === 0 || provinceAt(x, y)?.key === PROVINCE_OF_ID[/** @type {1} */ (e.lane)]);
    if (ok) return { x, y, exact: true };
  }
  if (e.station) {
    const city = CITIES.find((c) => c.name === e.station);
    const at = city?.at ?? /** @type {Record<string, readonly number[]>} */ (BAY_STATIONS)[e.station];
    if (at) return { x: at[0], y: at[1], exact: true };
  }
  if (e.family === 'serpent') return null;
  const prov = e.lane > 0 ? provinceByKey(PROVINCE_OF_ID[/** @type {1} */ (e.lane)]) : null;
  const at = prov?.label ?? BAY_MARK;
  return { x: at[0], y: at[1] + 6, exact: false };
}

/**
 * The events the map pins, numbered: every one live, then the soonest to begin within MAP_SOON_S.
 * @param {import('./pdaEvents.js').WorldEvent[]} list @param {number} nowS
 */
export function mapPins(list, nowS) {
  const { live, next } = eventLists(list, nowS);
  const placed = [...live, ...next.filter((e) => /** @type {number} */ (e.startAt) - nowS <= MAP_SOON_S)]
    .map((e) => ({ e, p: pinPlace(e) }))
    .filter((x) => x.p)
    .slice(0, MAP_PINS_MAX);
  const used = new Map();
  return placed.map(({ e, p: place }, i) => {
    const p = /** @type {{ x: number, y: number, exact: boolean }} */ (place);
    // rings that share a place are walked apart, so each stays readable
    const k = `${Math.round(p.x)},${Math.round(p.y)}`;
    const n = used.get(k) ?? 0;
    used.set(k, n + 1);
    return { n: i + 1, e, x: p.x + n * 6, y: p.y, exact: p.exact, live: e.live };
  });
}

/** The map's state as a short word: the same pins, the same picture, the same address. */
export const mapKey = (/** @type {ReturnType<typeof mapPins>} */ pins) =>
  fnvHex(JSON.stringify(pins.map((p) => [p.n, p.e.family, p.exact, p.live, Math.round(p.x * 10), Math.round(p.y * 10)])));

/** The map with its pins, as PNG bytes. @param {ReturnType<typeof mapPins>} pins */
export async function drawMap(pins) {
  const r = copyRaster(baseMap());
  for (const p of pins) {
    const [x, y] = [p.x * MAP_SCALE, p.y * MAP_SCALE];
    const c = pinSlot(p.e.family);
    if (p.exact) {
      if (p.live) circle(r, x, y, 10, c, 2);
      disc(r, x, y, 5, c);
      circle(r, x, y, 6, P.WHITE, 1);
    } else {
      circle(r, x, y, 8, c, 2);
      if (p.live) circle(r, x, y, 12, c, 1);
    }
    const label = String(p.n);
    disc(r, x + 12, y - 9, 6, P.BAR);
    drawText(r, label, Math.round(x + 12 - textWidth(label, 2) / 2), Math.round(y - 14), P.WHITE, 2);
  }
  return encodePng(r, MAP_PALETTE);
}

/** Maps drawn, by state, newest last: one drawing serves every viewer of the same moment. */
const drawn = new Map();
const DRAWN_MAX = 8;
/** Tests stand fresh isolates. */
export const _resetPdaMapForTests = () => {
  drawn.clear();
  base = null;
};
/** The PNG for these pins, drawn once. */
export async function mapBytes(/** @type {ReturnType<typeof mapPins>} */ pins) {
  const key = mapKey(pins);
  if (!drawn.has(key)) {
    if (drawn.size >= DRAWN_MAX) drawn.delete(drawn.keys().next().value);
    drawn.set(key, await drawMap(pins));
  }
  return { key, bytes: drawn.get(key) };
}

const familyName = (/** @type {string} */ f) =>
  /** @type {Record<string, { name: string }>} */ (HERALD_FAMILIES)[f]?.name ?? 'Seat battle';

/** @param {any} who */
async function mapScreen(who) {
  const facts = await liveFacts(who.env, Date.now());
  const pins = mapPins(await worldEvents(who.ctx, who.env, who.ctx.nowS * 1000, facts), who.ctx.nowS);
  const key = mapKey(pins);
  const legend = pins.map(
    (p) => `**${p.n}** ${p.exact ? '●' : '○'} ${eventLine(p.e).replace(/\n-# /, ' · ')}${p.exact ? '' : ' (its province)'}`,
  );
  const families = [...new Set(pins.map((p) => p.e.family))].map(familyName).join(', ');
  const parts = [
    ...(who.origin ? [picture(`${who.origin}${MAP_PATH}?v=${key}`, 'Tamriel, with the world events pinned')] : [text('-# The map cannot be drawn here.')]),
    text(legend.length ? legend.join('\n').slice(0, 2400) : '-# No events are live or coming in the next three hours.'),
    text(
      `-# ● its place · ○ its province${families ? ` · ${md(families, 200)}` : ''}${facts ? '' : ' · places not known right now'}\n${asOf(who.ctx.nowS)}`,
    ),
  ];
  return frame(who, 'map', [...parts, divider()], {
    actions: [button('Refresh', 'pda:map:refresh', { style: STYLE.PRIMARY }), button('Events', 'pda:events')],
  });
}

export const mapPda = {
  key: 'map',
  /** @param {any} who */
  screen: async (who) => mapScreen(who),
  acts: {
    /** @param {any} who */
    refresh: async (who) => mapScreen(who),
  },
  routes: {
    [MAP_PATH]: {
      method: /** @type {'GET'} */ ('GET'),
      open: true,
      /** The picture Discord fetches: the map as it stands now, whatever `v` the address carried. */
      handle: async (/** @type {any} */ ctx, /** @type {any} */ env) => {
        const nowS = Number(ctx?.nowS) || Math.floor(Date.now() / 1000);
        const pins = mapPins(await worldEvents(ctx, env, nowS * 1000), nowS);
        try {
          const { bytes } = await mapBytes(pins);
          return new Response(bytes, {
            status: 200,
            headers: {
              'content-type': 'image/png',
              'cache-control': 'public, max-age=120',
              'access-control-allow-origin': '*',
              'x-content-type-options': 'nosniff',
            },
          });
        } catch (e) {
          console.warn('[pda] the map', /** @type {any} */ (e)?.message ?? e);
          return { status: 503, json: { error: 'map-unavailable' } };
        }
      },
    },
  },
};
