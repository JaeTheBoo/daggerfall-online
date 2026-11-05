// WG2 CLIMATE: the air over a region - its mean temperature, its rain and
// snow, how damp it is, how the wind and the sun find each slope, and how far summer is from winter. The lore sets each
// province's numbers (data/provinces.json) and the land shapes them: the air cools 6.5 C a kilometre up, a slope that
// faces the wet wind takes more rain, and the land behind a high ridge takes less - the rain shadow.
import { Field } from './field.js';
import { blur, prominence } from './gridOps.js';
import { canonTheatre, canonRelief, worldToPicture } from './canon.js';
import { regionGrid, byteMetres } from './geology.js';
import { clampExact } from './exact.js';
import { provinceProfile } from './tables.js';

/** C lost a metre up. */
export const LAPSE = 0.0065;
/** C gained a picture unit south of a province's middle (its latitude within it). */
export const LATITUDE = 0.045;
/** The wet wind's fetch: how many steps upwind, and a step in world pixels. */
export const FETCH_STEPS = 24;
export const FETCH_PX = 2;
/** Rain gained a kilometre of rise into the wind, and the rain shadow's strength a kilometre of ridge upwind. */
export const OROGRAPHIC = 2.4;
export const RAIN_SHADOW = 1.1;

/** Each province's middle row on the picture (for the latitude terms). */
const _mid = new Map();
function provinceMidY(fit, theatreId) {
  if (!_mid.has(theatreId)) {
    let sum = 0, n = 0;
    for (let py = 0; py < 200; py += 2) for (let px = 0; px < 320; px += 2) if (canonTheatre(px, py) === theatreId) { sum += py; n++; }
    _mid.set(theatreId, n ? sum / n : 100);
  }
  return _mid.get(theatreId);
}

/**
 * THE AIR. `temp` mean C, `precip` mm a year, `humidity` 0..1, `exposure` (to the wind) 0..1, `solar` (the sun on the
 * slope, 1 for flat ground) and `season` (C between the warmest and coldest month).
 * @param {import('./geology.js').RegionSpec} spec @param {ReturnType<import('./geology.js').canonGrid>} canon @param {Field} elev metres
 */
export function climate(spec, canon, elev) {
  const grid = regionGrid(spec), n = grid.w * grid.h;
  // the provinces' own numbers, blended across their borders over some 10 km
  const baseTemp = new Field(grid.w, grid.h, grid.frame), basePrecip = new Field(grid.w, grid.h, grid.frame), baseSeason = new Field(grid.w, grid.h, grid.frame);
  const windX = new Field(grid.w, grid.h, grid.frame), windY = new Field(grid.w, grid.h, grid.frame);
  for (let k = 0; k < n; k++) {
    const i = k % grid.w, j = (k / grid.w) | 0, theatreId = canon.theatre.data[k] || nearestLand(canon, i, j), prof = provinceProfile(theatreId);
    const [, py] = worldToPicture(spec.fit, ...grid.centre(i, j)), dy = py - provinceMidY(spec.fit, theatreId);
    baseTemp.data[k] = prof.temp + LATITUDE * dy;
    basePrecip.data[k] = Math.max(40, prof.precip + prof.southWet * dy);
    baseSeason.data[k] = prof.season;
    windX.data[k] = prof.wind[0]; windY.data[k] = prof.wind[1];
  }
  const radius = Math.max(1, Math.round(6 * spec.res));
  const blurredTemp = blur(baseTemp, radius), blurredPrecip = blur(basePrecip, radius), blurredSeason = blur(baseSeason, radius), blurredWindX = blur(windX, radius), blurredWindY = blur(windY, radius);
  // the land the wind crosses: the region's own, the canon's relief past its edge
  const ground = (x, y) => (elev.covers(x, y) ? elev.at(x, y) : byteMetres(canonRelief(...worldToPicture(spec.fit, x, y))));
  const temp = elev.like(), precip = elev.like(), humidity = elev.like(), season = elev.like();
  const sea = (x, y) => canonTheatre(...worldToPicture(spec.fit, x, y)) === 0;
  for (let k = 0; k < n; k++) {
    const i = k % grid.w, j = (k / grid.w) | 0, [x, y] = grid.centre(i, j), e = Math.max(0, elev.data[k]);
    let unitWindX = blurredWindX.data[k], unitWindY = blurredWindY.data[k];
    const windLength = Math.sqrt(unitWindX * unitWindX + unitWindY * unitWindY) || 1;
    unitWindX /= windLength; unitWindY /= windLength;
    // upwind: the rise into the wind over the last few pixels, the highest ridge the air crossed, and the sea's nearness
    const back = ground(x - unitWindX * 3, y - unitWindY * 3);
    const rise = Math.max(0, e - Math.max(0, back));
    let ridge = 0, seaNear = 0;
    for (let step = 1; step <= FETCH_STEPS; step++) {
      const upwindX = x - unitWindX * step * FETCH_PX, upwindY = y - unitWindY * step * FETCH_PX, upwindGround = ground(upwindX, upwindY);
      if (upwindGround > ridge) ridge = upwindGround;
      if (!seaNear && sea(upwindX, upwindY)) seaNear = 1 - (step - 1) / FETCH_STEPS;
    }
    const shadow = Math.max(0, ridge - e) / 1000;
    const rain = blurredPrecip.data[k] * (1 + OROGRAPHIC * rise / 1000 + 0.25 * seaNear) / (1 + RAIN_SHADOW * shadow);
    precip.data[k] = clampExact(rain, 20, 5000);
    temp.data[k] = blurredTemp.data[k] - LAPSE * e + 1.5 * seaNear;
    season.data[k] = blurredSeason.data[k] * (1 - 0.35 * seaNear);
    humidity.data[k] = clampExact(precip.data[k] / 2200 + 0.25 * seaNear, 0, 1);
  }
  // the wind on a slope: how a cell stands over its neighbourhood, and its height
  const prom = prominence(elev, Math.max(2, 3 * spec.res)), exposure = elev.like(), solar = elev.like();
  const cell = grid.cellM;
  for (let k = 0; k < n; k++) {
    const i = k % grid.w, j = (k / grid.w) | 0;
    exposure.data[k] = clampExact(0.5 + prom.data[k] / 400 + Math.max(0, elev.data[k]) / 6000, 0, 1);
    // the sun from the south, 45 degrees up (y runs south): a normal's share of it, 1 on flat ground, more facing south
    const slopeX = (elev.get(i + 1, j) - elev.get(i - 1, j)) / (2 * cell), slopeY = (elev.get(i, j + 1) - elev.get(i, j - 1)) / (2 * cell);
    const normalLength = Math.sqrt(slopeX * slopeX + slopeY * slopeY + 1);
    solar.data[k] = clampExact((1 - slopeY) / normalLength, 0, 1.5);
  }
  return { temp, precip, humidity, exposure, solar, season };
}

/** The theatre of the nearest land cell in the row (a sea cell takes its coast's numbers). */
function nearestLand(canon, i, j) {
  const theatres = canon.theatre;
  for (let offset = 1; offset < theatres.w; offset++) {
    const a = theatres.get(i - offset, j), b = theatres.get(i + offset, j);
    if (a) return a;
    if (b) return b;
  }
  return 0;
}
