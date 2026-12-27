// Where a thing the servers placed stands on the staff's map. The map is drawn on the picture grid of all Tamriel
// (world/tamriel/tamrielFrame.js: 320 by 256 map squares), and a server's pixel is a pixel of the world's map: the
// Bay's own 1000 by 500, and the same grid carried on past it. The frame's own conversion turns one into the other.
import { setTamrielFit, bayToPicture, pictureToBay, inBay, PICTURE_W, PICTURE_H, BAY_W, BAY_H, BAY_ORIGIN, PIXELS_PER_PICTURE_UNIT } from '../../src/world/tamriel/tamrielFrame.js';
import { PROVINCES, BORDERS, CITIES, SEAS, pts, seaAt, provinceByKey } from '../../src/world/tamriel/tamrielGeography.js';
import { provinceKeyAt } from '../../src/world/tamriel/tamrielLand.js';

/**
 * Where the Bay stands on the picture, as the servers lay the lore land: the picture's point under the Bay's corner,
 * and the map pixels a picture unit spans. The servers place everything past the Bay under this fit, so the page
 * reads their pixels under the same one.
 */
export const SERVERS_FIT = Object.freeze({
  px: BAY_ORIGIN.x / PIXELS_PER_PICTURE_UNIT,
  py: BAY_ORIGIN.y / PIXELS_PER_PICTURE_UNIT,
  ppu: PIXELS_PER_PICTURE_UNIT,
});
setTamrielFit({ ox: SERVERS_FIT.px * SERVERS_FIT.ppu, oy: SERVERS_FIT.py * SERVERS_FIT.ppu, ppu: SERVERS_FIT.ppu });

export const PICTURE = Object.freeze({ w: PICTURE_W, h: PICTURE_H });

/** A world-map pixel's centre on the picture grid: `[x, y]` in picture units. Any pixel, in the Bay or past it. */
export const worldToPicture = (x, y) => bayToPicture(x + 0.5, y + 0.5);

/** The world-map pixel a picture point stands in. */
export function pictureToWorld(px, py) {
  const [x, y] = pictureToBay(px, py);
  return [Math.floor(x), Math.floor(y)];
}

/** The Bay's own map on the picture grid: `{ x0, y0, x1, y1 }`. */
export function bayRect() {
  const [x0, y0] = bayToPicture(0, 0);
  const [x1, y1] = bayToPicture(BAY_W, BAY_H);
  return { x0, y0, x1, y1 };
}

/**
 * A few words for where a pixel lies: the Bay, a province past it, or a sea. The province is the game's own answer
 * (provinceKeyAt): the player's trace where the map installed one, the authored shape until then.
 */
export function placeWords(x, y) {
  if (!Number.isFinite(x) || !Number.isFinite(y)) return 'No place';
  if (inBay(x, y)) return 'Iliac Bay';
  const [px, py] = worldToPicture(x, y);
  const key = provinceKeyAt(px, py);
  if (key) return provinceByKey(key)?.name ?? key;
  return seaAt(px, py)?.name ?? 'Open sea';
}

/** The land past the Bay: each province's rings as picture points. */
export const landRings = () => PROVINCES.map((p) => ({ key: p.key, name: p.name, label: p.label, rings: p.rings.map((r) => pts(r).map((q) => [q.x, q.y])) }));

/** The borders between provinces, each a run of picture points. */
export const borderRuns = () => Object.values(BORDERS).map((b) => pts(b.run).map((q) => [q.x, q.y]));

/** The cities past the Bay and the seas' names, each at its picture point. A city inside the Bay's map is left out. */
export function mapNames() {
  const r = bayRect();
  const outside = ([x, y]) => x < r.x0 || x > r.x1 || y < r.y0 || y > r.y1;
  return {
    cities: CITIES.filter((c) => outside(c.at)).map((c) => ({ name: c.name, at: c.at, capital: !!c.capital })),
    seas: SEAS.filter((s) => outside(s.at)).map((s) => ({ name: s.name, at: s.at })),
  };
}
