// @ts-check
// A chart of Tamriel for the site, drawn as SVG from the authored geography alone: the provinces' outlines, their
// names and their capitals. No picture of the game's is read. The build lays it into a page, and the page's own
// module marks what is happening on it.
import { provinceRings, PROVINCES, CITIES, SEAS, landBounds } from '../world/tamriel/tamrielGeography.js';

/** The cities of the Iliac Bay the chart names, set by hand on the picture grid: the geography keeps none inside the Bay. */
export const BAY_CITIES = Object.freeze([
  Object.freeze({ name: 'Daggerfall', province: 'HighRock', at: [63.5, 55.5] }),
  Object.freeze({ name: 'Wayrest', province: 'HighRock', at: [90, 58] }),
  Object.freeze({ name: 'Sentinel', province: 'Hammerfell', at: [64, 73] }),
]);

/** The room left round the land, in picture units. */
const CHART_PAD = 12;
/** A sea's name is kept this far inside the frame, so it is never cut. */
const SEA_INSET = 16;

const fixed = (/** @type {number} */ value) => String(Math.round(value * 10) / 10);
const escapeXml = (/** @type {string} */ text) => text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');

/** The cities the chart names: each province's capital, and the Bay's three crowns. */
export function chartCities() {
  return [...BAY_CITIES, ...CITIES.filter((city) => city.capital)].map((city) => ({ name: city.name, province: city.province, x: city.at[0], y: city.at[1] }));
}

/** The chart's frame on the picture grid: `[x, y, width, height]`. */
export function chartBox() {
  const land = landBounds();
  return [land.x0 - CHART_PAD, land.y0 - CHART_PAD, land.x1 - land.x0 + 2 * CHART_PAD, land.y1 - land.y0 + 2 * CHART_PAD];
}

/** One element of the chart's markup: its tag, its attributes and what it holds. */
const mark = (/** @type {string} */ tag, /** @type {Record<string, string>} */ attrs, inner = '') =>
  `<${tag}${Object.entries(attrs).map(([name, value]) => ` ${name}="${value}"`).join('')}>${inner}</${tag}>`;

/**
 * The chart as an SVG. `names` gives a province's shown name by its key (the page's words); a key it lacks keeps
 * the geography's own. Each city is a group named by `data-city`, so a page can mark one.
 * @param {{ names?: Record<string, string>, label?: string }} [opts]
 */
export function chartSvg({ names = {}, label = '' } = {}) {
  const [x0, y0, width, height] = chartBox();
  const inside = (/** @type {number} */ value, /** @type {number} */ from, /** @type {number} */ span) => Math.min(from + span - SEA_INSET, Math.max(from + SEA_INSET, value));
  const lands = provinceRings().flatMap((province) =>
    province.rings.map((ring) => mark('polygon', { class: 'chart-land', 'data-province': province.key, points: ring.map((point) => [fixed(point.x), fixed(point.y)].join(',')).join(' ') })),
  );
  const seas = SEAS.map((sea) => mark('text', { class: 'chart-sea', x: fixed(inside(sea.at[0], x0, width)), y: fixed(Math.max(y0 + 6, sea.at[1])) }, escapeXml(sea.name)));
  const provinces = PROVINCES.map((province) =>
    mark('text', { class: 'chart-name', 'data-province': province.key, x: fixed(province.label[0]), y: fixed(province.label[1]) }, escapeXml(names[province.key] ?? province.name)),
  );
  const cities = chartCities().map((city) =>
    mark(
      'g',
      { class: 'chart-city', 'data-city': escapeXml(city.name), transform: ['translate(', fixed(city.x), ' ', fixed(city.y), ')'].join('') },
      mark('rect', { x: '-1', y: '-1', width: '2', height: '2' }) + mark('text', { x: '2.6', y: '1.2' }, escapeXml(city.name)),
    ),
  );
  const water = mark('rect', { class: 'chart-water', x: fixed(x0), y: fixed(y0), width: fixed(width), height: fixed(height) });
  const title = label ? mark('title', {}, escapeXml(label)) : '';
  return mark(
    'svg',
    { class: 'chart', viewBox: [x0, y0, width, height].map(fixed).join(' '), role: 'img', xmlns: 'http://www.w3.org/2000/svg' },
    [title, water, ...lands, ...seas, ...provinces, ...cities].join(''),
  );
}
