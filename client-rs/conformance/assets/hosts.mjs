// What the scene hosts pick to show, through the JS (crates/dfo-hosts): the clock's street light (world/worldClock.js),
// the weather's fog, sun scale, fall and ambience (world/weather.js, systems/ambientEffects.js), the window glass
// (render/windowEmission.js), the marks on the ground (scenes/corpseMarker.js, hitEffects.js, magicCandle.js,
// lootLines.js, droppedTorches.js) and the banners' anchors (scenes/hallBanners.js, seatBanners.js). Pure JS: no
// ARENA2 read, no game bytes in the output.
import * as clock from '../../../src/world/worldClock.js';
import { scaleFogForDistance, WEATHER_TYPES, fogForWeather, weatherSunlightScale, weatherFlags, precipitationForWeather, fogFactor, FOG_SETTINGS } from '../../../src/world/weather.js';
import { presetForExterior } from '../../../src/systems/ambientEffects.js';
import { WINDOW_STYLES, windowEmissionRGB } from '../../../src/render/windowEmission.js';
import { corpseTextureOf } from '../../../src/scenes/corpseMarker.js';
import { bloodCentre, BLOOD_ARCHIVE, BLOOD_FPS, IMPACT_RECORD, SPARKLES_RECORD, FORWARD_NUDGE } from '../../../src/scenes/hitEffects.js';
import { CANDLE, candleBase, insideUnitSphere, createCandleWobble } from '../../../src/scenes/magicCandle.js';
import { pickLootLines, lootCrown } from '../../../src/scenes/lootLines.js';
import { RANDOM_TREASURE_ARCHIVE, RANDOM_TREASURE_ICONS, WILD_MINE_MARK } from '../../../src/scenes/droppedLoot.js';
import { PUFF, LIGHT_ABOVE_BILLBOARD } from '../../../src/scenes/droppedTorches.js';
import { DROPPED_RECORD } from '../../../src/systems/handheldTorches.js';
import { TEMPLATES } from '../../../src/systems/useItem.js';
import { hallBannerAnchors, doorCornersOf, doorNormalOf, wallBehind } from '../../../src/scenes/hallBanners.js';
import { gateBannerAnchor, townCentreOf, seatBannerAnchors } from '../../../src/scenes/seatBanners.js';
import { ENEMY_BASICS } from '../../../src/characters/enemy/enemyBasics.js';

// shared.js outdoorFogColor and its constants, restated: scenes/shared.js needs the generated src/firstVisitPins.js,
// which a client-rs worktree does not have (passes.mjs's note). The Rust port holds the same rule.
const RAINY_FOG_DENSITY = 0.003;
const GRAY_FOG_COLOR = [0.5, 0.5, 0.5];
const GRAY_FOG_FULL_DENSITY = FOG_SETTINGS.snowy.density;
function outdoorFogColor(fog, clear) {
  if (fog.mode !== 'exp' || !(fog.density > RAINY_FOG_DENSITY)) return clear;
  const t = Math.min(1, (fog.density - RAINY_FOG_DENSITY) / (GRAY_FOG_FULL_DENSITY - RAINY_FOG_DENSITY));
  if (t >= 1) return GRAY_FOG_COLOR;
  const k = t * t * (3 - 2 * t), out = [0, 0, 0];
  for (let c = 0; c < 3; c++) out[c] = clear[c] + (GRAY_FOG_COLOR[c] - clear[c]) * k;
  return out;
}

const arr = (a) => (a == null ? null : Array.from(a));
export const MINUTES = [0, 300, 359, 360, 361, 420, 479, 480, 600, 719, 720, 900, 1019, 1020, 1079, 1080, 1200, 1439, -30, 1500, 2890, -1e-14, 600.5];
export const CLEAR = [0.3, 0.55, 0.8];
/** A seeded stream of rolls, the same in the Rust test (a 32-bit LCG; each roll a double in [0, 1)). */
export function rolls(seed) {
  let s = seed >>> 0;
  return () => {
    s = (Math.imul(s, 1664525) + 1013904223) >>> 0;
    return s / 4294967296;
  };
}

export default function () {
  const minutes = MINUTES.map((m) => ({
    m,
    dayFraction: clock.dayFraction(m),
    daylight: clock.daylightScale(m),
    sunDir: arr(clock.sunDirection(m)),
    ambient: arr(clock.exteriorAmbient(m)),
    ambientDim: arr(clock.exteriorAmbient(m, 0.6, 0.45)),
    sunScale: clock.sunScale(m),
    indirect: clock.indirectLightScale(m),
    night: clock.isNight(m),
    cityLights: clock.isCityLightsOn(m),
    window: clock.windowStyleForTime(m),
    skyFrame: clock.skyFrameForTime(m),
    viewOut: (({ ambient, sun }) => ({ ambient: arr(ambient), sun }))(clock.viewOutLight(m, 0.8, 0.65, 0.9)),
  }));
  const weather = WEATHER_TYPES.map((w) => {
    const fog = fogForWeather(w);
    return {
      w,
      fog,
      sun: weatherSunlightScale(w, false),
      sunWinter: weatherSunlightScale(w, true),
      flags: { ...weatherFlags(w) },
      precip: precipitationForWeather(w),
      presetDay: presetForExterior(w, false),
      presetNight: presetForExterior(w, true),
      fogAt: [0, 100, 800, 3000].map((d) => fogFactor(fog, d)),
      fogColor: arr(outdoorFogColor(fog, CLEAR)),
    };
  });
  // The thinned falls between the rain's density and the snow's: the colour's ease.
  const fogEase = [0.003, 0.0035, 0.004, 0.0045, 0.005, 0.02].map((density) => ({
    density,
    color: arr(outdoorFogColor({ mode: 'exp', density }, CLEAR)),
  }));
  const fogScaled = [1, 3, 4.5, 6].map((td) => ({ td, sunny: scaleFogForDistance(FOG_SETTINGS.sunny, td), rainy: scaleFogForDistance(FOG_SETTINGS.rainy, td) }));
  const windows = Object.keys(WINDOW_STYLES).map((s) => ({ style: s, rgb: arr(windowEmissionRGB(s)) }));

  const corpses = Object.keys(ENEMY_BASICS).map((id) => ({
    id: Number(id),
    male: corpseTextureOf({ mobileType: Number(id) }) ?? null,
    female: corpseTextureOf({ mobileType: Number(id), gender: 'female' }) ?? null,
  }));
  const blood = {
    archive: BLOOD_ARCHIVE, fps: BLOOD_FPS, impact: IMPACT_RECORD, sparkles: SPARKLES_RECORD, nudge: FORWARD_NUDGE,
    centre: [[[1, 2, 3], 1.8], [[-4.5, 0, 9.25], 3.1]].map(([feet, h]) => ({ feet, h, at: bloodCentre(feet, h) })),
  };
  const r = rolls(7);
  const candle = {
    CANDLE: { ...CANDLE },
    bases: [[[1, 2, 3], 1.8, [0, 0, 1]], [[0, 0, 0], 1.6, [0.6, 0, -0.8]], [[5, 1, -2], 2.0, null]].map(
      ([feet, h, fwd]) => ({ feet, h, fwd, at: candleBase(feet, h, fwd) }),
    ),
    spheres: Array.from({ length: 6 }, () => insideUnitSphere(r)),
    wobble: (() => {
      const w = createCandleWobble(rolls(11));
      const out = [];
      for (const dt of [0.016, 0.05, 0.1, 0.033, 0.2, 0.016, 0.07, 0.12]) {
        w.tick(dt);
        out.push([...w.offset()]);
      }
      return out;
    })(),
  };
  const eye = [0, 1.6, 0];
  const finds = [
    { root: [3, 0, 4], items: [{ rarity: 'legendary' }] },
    { root: [30, 0, 30], items: [{ rarity: 'rare' }] },
    { root: [1, 0, 1], items: [{ rarity: 'magic' }] },
    { root: [0, 0, 39], items: [{ rarity: 'gilded' }] },
    { root: [0, 0, 41], items: [{ rarity: 'gilded' }] },
    { root: [2, 0, 2], items: [] },
    { root: [5, 0, 0], items: [{}], mark: { colour: [1, 0.2, 0.2], h: 9, pulse: true, reach: 60 } },
    { root: [55, 0, 0], items: [{}], mark: { colour: [0.2, 1, 0.2], h: 4 } },
    ...Array.from({ length: 9 }, (_, i) => ({ root: [10 + i, 0, -3], items: [{ rarity: 'aetheric' }, { rarity: 'common' }] })),
  ];
  const loot = {
    crown: [lootCrown([1, 2, 3], { h: 1.4 }), lootCrown([1, 2, 3], null)],
    picked: pickLootLines(finds, eye),
    pickedTight: pickLootLines(finds, eye, { max: 3, reach: 12 }),
  };
  const torches = {
    puff: { ...PUFF }, lightAbove: LIGHT_ABOVE_BILLBOARD, dropped: { ...DROPPED_RECORD },
    templates: { torch: TEMPLATES.Torch, candle: TEMPLATES.Candle, holyCandle: TEMPLATES.Holy_candle },
  };

  // The banners: a door 1.2 m wide in a 10 x 8 box, the door on its south face; the same with a turned matrix; a
  // door too narrow; a door at the box's end (one cloth); a castle's entrance with its normal; a wall built of parts.
  const box = [0, 0, 0, 10, 6, 8];
  const doorS = { a: [4.4, 0, 0], b: [5.6, 0, 0] };
  const doorEnd = { a: [8.8, 0, 0], b: [10, 0, 0] };
  const wallPart = {
    positions: [0, 0, 0, 10, 0, 0, 10, 6, 0, 0, 6, 0],
    indices: [0, 1, 2, 0, 2, 3],
  };
  const ident = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1];
  const halfWall = { positions: [0, 0, 0, 5, 0, 0, 5, 6, 0, 0, 6, 0], indices: [0, 1, 2, 0, 2, 3] };
  const frames = {
    plain: { box, door: doorS },
    reversed: { box, door: { a: doorS.b, b: doorS.a } },
    narrow: { box, door: { a: [4.9, 0, 0], b: [5.1, 0, 0] } },
    atEnd: { box, door: doorEnd },
    castle: { box, door: { a: [4.4, 0, 8], b: [5.6, 0, 8] }, normal: [0, 0, 1] },
    walled: { box, door: doorS, parts: [[wallPart, ident]] },
    halfWalled: { box, door: doorS, parts: [[halfWall, ident]] },
    raised: { box: [2, 1, 2, 12, 7, 10], door: { a: [6.4, 1.5, 2], b: [7.6, 1, 2] } },
  };
  const hall = Object.fromEntries(Object.entries(frames).map(([k, f]) => [k, hallBannerAnchors(f)]));
  const turned = [0, 0, -1, 0, 0, 1, 0, 0, 1, 0, 0, 0, 20, 0, 30, 1];
  const door = { vert0: { x: 1, y: 0, z: 2 }, vert2: { x: 3, y: 2.5, z: 2 }, normal: { x: 0, y: 0, z: 2 } };
  const doorMath = {
    corners: doorCornersOf(door, turned),
    normal: doorNormalOf(door, turned),
    behindYes: wallBehind([[wallPart, ident]], [2, 1, 0], [0, -1]),
    behindNo: wallBehind([[halfWall, ident]], [8, 1, 0], [0, -1]),
  };
  const gates = [
    { local: [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 40, 0, 0, 1], box: [36, 0, -2, 44, 8, 2] },
    { local: [0, 0, 1, 0, 0, 1, 0, 0, -1, 0, 0, 0, 0, 0, 40, 1], box: [-2, 0, 36, 2, 7, 44] },
    { local: [0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1], box: [0, 0, 0, 1, 1, 1] },
  ];
  const homeFrames = new Map([
    ['p1', { at: [2, 0, 4], box, door: doorS }],
    ['p2', { at: [10, 0, -6], box, door: doorEnd }],
    ['x', { at: [30, 0, 8] }],
  ]);
  const centre = townCentreOf(homeFrames);
  const seat = {
    gates: gates.map((g) => gateBannerAnchor(g, [0, 0])),
    centre,
    anchors: seatBannerAnchors({ frames: homeFrames, palaceKeys: ['p1', 'p2', 'p1', 'p2'], castle: frames.castle, gates, centre }),
    few: seatBannerAnchors({ frames: homeFrames, palaceKeys: ['p2'], castle: null, gates: gates.slice(0, 1), centre }),
  };
  const piles = { archive: RANDOM_TREASURE_ARCHIVE, icons: [...RANDOM_TREASURE_ICONS], mine: { ...WILD_MINE_MARK } };
  return { fogScaled, piles, minutes, weather, fogEase, windows, corpses, blood, candle, loot, torches, hall, doorMath, seat };
}
