// The website's pictures, each by its name: what stands where, in which light. A picture is one or more layers,
// so a page can move the far ones more slowly than the near ones.
import { box, dot, grown, halo, ink, lay, makeSheet, seededRandom, shade } from './siteArtCanvas.mjs';
import {
  airship, aurora, beacon, breach, campfire, city, clouds, crates, dragon, figure, fireLit, galleon, gatehouse, hall, lighthouse, moon,
  nearGround, pine, range, road, serpent, signpost, sky, stall, standard, stars, sun, tent, tower, trebuchet, wanderer, water, woods,
} from './siteArtParts.mjs';
import { tamrielChartSheet } from './siteArtChart.mjs';
import { logoSheet, logoIcon, withLogo } from './siteArtLogo.mjs';

/** The lights a picture can stand in: the sky's hues from its top down, and the tones of what lies under it. */
export const ART_LIGHTS = Object.freeze({
  night: {
    sky: ['#05070f', '#080d1c', '#0c152b', '#12203d', '#1a2d4f', '#263c60', '#374a6b', '#4e4f6c', '#6d5068', '#8d5560'],
    cloud: '#2d3d5f',
    far: { hue: '#2c3d60', lit: '#4a6088', snow: '#9fb4d6', haze: '#45527a' },
    mid: { hue: '#1a2744', lit: '#2f4266', haze: '#2a3858' },
    wood: { hue: '#0f182c', lit: '#1d2b47' },
    water: ['#3b4a6c', '#263a5c', '#182a48', '#101d36', '#0a1326'],
    ripple: '#3d5275',
    city: { wall: '#0b1222', edge: '#33466b', roof: '#070c18', hill: '#0a1020', haze: '#2a3858' },
    ship: { hull: '#070b15', edge: '#2f4266', sail: '#56658a', sailShade: '#2f3c5c' },
    near: { hue: '#04060c', lit: '#18233c' },
  },
  dusk: {
    sky: ['#120c26', '#1d1238', '#2e184c', '#47205a', '#682a62', '#8f3766', '#b84f62', '#dd7658', '#f2a556', '#f9cd72'],
    cloud: '#7a3a66',
    far: { hue: '#4b2f66', lit: '#a45a86', snow: '#f4c2a6', haze: '#8a4a70' },
    mid: { hue: '#33204e', lit: '#6f3a68', haze: '#5a3060' },
    wood: { hue: '#1f1230', lit: '#48264a' },
    water: ['#e08a58', '#a04a64', '#5a2a5e', '#2e184c', '#1a0f30'],
    ripple: '#f2a556',
    city: { wall: '#190f28', edge: '#5f3462', roof: '#100a1c', hill: '#150c22', haze: '#5a3060' },
    ship: { hull: '#100a1c', edge: '#8f3766', sail: '#a4648a', sailShade: '#5e3564' },
    near: { hue: '#0a0612', lit: '#3a1d44' },
  },
  dawn: {
    sky: ['#1a2440', '#25365a', '#35507a', '#4f7092', '#7a96a4', '#aeb9a6', '#e4cf9c', '#f6c283', '#f2a070'],
    cloud: '#f0b890',
    far: { hue: '#506d8c', lit: '#a9c0c8', snow: '#fff2dc', haze: '#93a8ae' },
    mid: { hue: '#3a5470', lit: '#7a98a4', haze: '#6d8894' },
    wood: { hue: '#22344a', lit: '#4a6676' },
    water: ['#f0c898', '#a8bcb4', '#6a8fa4', '#3f6282', '#2a4564'],
    ripple: '#fff2dc',
    city: { wall: '#1e2a40', edge: '#6f8496', roof: '#162034', hill: '#1c2840', haze: '#6d8894' },
    ship: { hull: '#162034', edge: '#a9c0c8', sail: '#d8d2c0', sailShade: '#8a98a4' },
    near: { hue: '#0e1624', lit: '#40566a' },
  },
  ember: {
    sky: ['#0a0406', '#16070a', '#260a0c', '#3c0e0e', '#581410', '#7a1c12', '#a02a14', '#c8441a', '#e8702a'],
    cloud: '#3c0e0e',
    far: { hue: '#2a0c10', lit: '#7a2418', haze: '#581410' },
    mid: { hue: '#1c080c', lit: '#581410', haze: '#3c0e0e' },
    wood: { hue: '#120508', lit: '#3c0e0e' },
    water: ['#c8441a', '#7a1c12', '#3c0e0e', '#1c080c', '#0a0406'],
    ripple: '#e8702a',
    city: { wall: '#120508', edge: '#a02a14', roof: '#0a0406', hill: '#0e0406', haze: '#3c0e0e' },
    ship: { hull: '#0a0406', edge: '#7a1c12', sail: '#7a2418', sailShade: '#3c0e0e' },
    near: { hue: '#060203', lit: '#581410' },
  },
  frost: {
    sky: ['#04080f', '#06101c', '#0a1a2a', '#0f2638', '#143446', '#1b4452', '#24555c', '#2f6664'],
    cloud: '#1b4452',
    far: { hue: '#1c3a50', lit: '#4a8090', snow: '#c8f0e8', haze: '#2f5a66' },
    mid: { hue: '#12283c', lit: '#2f5a66', haze: '#1c4050' },
    wood: { hue: '#0a1826', lit: '#1c3a48' },
    water: ['#2f6664', '#1b4452', '#0f2638', '#0a1a2a', '#060f1c'],
    ripple: '#4a8f88',
    city: { wall: '#081220', edge: '#3f8a80', roof: '#050c16', hill: '#07101c', haze: '#1c4050' },
    ship: { hull: '#050c16', edge: '#3f8a80', sail: '#5a8a90', sailShade: '#2a4a58' },
    near: { hue: '#03070c', lit: '#143040' },
  },
});

/**
 * The home page's picture: night over a bay. A walled city stands on its hill to the right, a ship rides at
 * anchor, a gate to the Deadlands burns on the far shore, and a traveller keeps a fire on the near cliff.
 */
export function heroLayers() {
  const light = ART_LIGHTS.night;
  const width = 640;
  const height = 360;
  const horizon = 262;

  const back = makeSheet(width, height);
  const random = seededRandom(1996);
  sky(back, light.sky, horizon + 6);
  box(back, 0, horizon + 6, width, height - horizon - 6, ink(light.sky.at(-1)));
  stars(back, random, 420, horizon - 60);
  clouds(back, random, 150, 90, light.cloud, 12, 0.55);
  moon(back, random, 508, 86, 34, ['#5c2a22', '#8b4030', '#b5553f', '#d98a66', '#f0b890'], '#c86a4a', 9);
  moon(back, random, 584, 150, 12, ['#6f6b63', '#a8a290', '#d8d2c0', '#f4f0e2'], '#cfd6e6', 4);
  halo(back, 196, horizon - 8, 70, ink('#ff3b1c'), 0.12, 7);

  const far = makeSheet(width, height);
  range(far, seededRandom(5), { top: 160, foot: 258, floor: horizon + 4, ...light.far, snowLine: 212, peaks: 7 });
  range(far, seededRandom(21), { top: 222, foot: 262, floor: horizon + 4, ...light.mid, peaks: 9, jag: 3 });

  const mid = makeSheet(width, height);
  const shore = seededRandom(33);
  water(mid, shore, horizon, light.water, {
    ripple: light.ripple,
    glints: [
      { x: 508, wide: 10, grow: 0.35, hue: '#d98a66', skip: 0.3 },
      { x: 196, wide: 4, grow: 0.25, hue: '#e2401a', depth: 46, skip: 0.45 },
      { x: 366, wide: 10, grow: 0.1, hue: '#c9953f', depth: 30, skip: 0.6 },
    ],
  });
  woods(mid, seededRandom(40), { top: 246, foot: 264, floor: horizon + 2, ...light.wood, from: 0, to: 330, tall: 5, vary: 4, gap: 3 });
  breach(mid, 196, horizon + 1, 20);
  galleon(mid, 96, horizon + 12, light.ship);
  for (let row = 0; row < 7; row++) shade(mid, 100 + row, horizon + 13 + row, 40 - row * 2, 1, ink('#070b15'), () => 0.5 - row * 0.06);
  city(mid, seededRandom(55), 372, 300, 250, 62, light.city);
  const bank = seededRandom(60);
  for (let col = 352; col < width; col++) {
    const top = 298 + Math.round(Math.sin(col / 23) * 2 + Math.max(0, 372 - col) * 0.5);
    box(mid, col, top, 1, height - top, ink(light.city.hill));
    if (bank() < 0.2) dot(mid, col, top, ink(light.city.edge));
  }

  const near = makeSheet(width, height);
  const cliff = nearGround(near, seededRandom(71), { top: 300, foot: 322, from: 0, to: 250, slope: 70, drop: 70, ...light.near, tufts: 0.35 });
  const pines = seededRandom(80);
  for (const [col, tall] of [[14, 96], [44, 62], [228, 30]]) pine(near, col, Math.round(cliff[col]) + 2, tall, ink(light.near.hue), ink(light.near.lit));
  campfire(near, 128, Math.round(cliff[131]) - 1, 30);
  fireLit(near, cliff, 131, 34);
  wanderer(near, 150, Math.round(cliff[155]), {}, true);
  const right = nearGround(near, seededRandom(90), { top: 326, foot: 346, from: 430, to: 640, slope: 80, drop: 50, ...light.near, tufts: 0.3 });
  for (const [col, tall] of [[612, 120], [582, 70], [634, 150], [556, 40]]) pine(near, col, Math.round(right[Math.min(639, col)]) + 2, tall + Math.floor(pines() * 6), ink(light.near.hue), ink(light.near.lit));

  const ship = makeSheet(width, height);
  airship(ship, 70, 96, light.ship);

  const glow = makeSheet(width, height);
  halo(glow, 196, horizon - 9, 34, ink('#ff5a2a'), 0.34, 6);
  halo(glow, 131, Math.round(cliff[131]) - 5, 40, ink('#ffa040'), 0.22, 6);

  const sparks = [makeSheet(width, height), makeSheet(width, height)];
  const twinkle = seededRandom(1997);
  for (let at = 0; at < 70; at++) {
    const x = Math.floor(twinkle() * width);
    const y = Math.floor(twinkle() ** 1.5 * (horizon - 90));
    const sheet = sparks[at % 2];
    for (const [dx, dy] of [[-1, 0], [1, 0], [0, -1], [0, 1]]) dot(sheet, x + dx, y + dy, ink('#cfe0ff', 170));
    dot(sheet, x, y, ink('#ffffff'));
  }

  return { width, height, layers: { back, far, ship, mid, glow, near }, extras: { sparkA: sparks[0], sparkB: sparks[1] } };
}

const MAST = { width: 640, height: 220 };
const VIEW = { width: 320, height: 200 };
const lookOf = (hues) => ({ wall: hues.wall, edge: hues.edge, roof: hues.roof });

/** The Game page's picture: dusk, a city under siege works, a dragon in the last light. */
function gameMast() {
  const light = ART_LIGHTS.dusk;
  const sheet = makeSheet(MAST.width, MAST.height);
  const random = seededRandom(301);
  sky(sheet, light.sky, 170);
  stars(sheet, random, 70, 70);
  clouds(sheet, random, 60, 80, light.cloud, 10, 0.6);
  sun(sheet, 132, 166, 9, '#fff0c0', '#ffb040');
  range(sheet, seededRandom(302), { top: 82, foot: 166, ...light.far, snowLine: 122, peaks: 6 });
  range(sheet, seededRandom(303), { top: 132, foot: 170, ...light.mid, peaks: 8, jag: 3 });
  woods(sheet, seededRandom(304), { top: 158, foot: 174, ...light.wood, tall: 5, vary: 4, gap: 3 });
  city(sheet, seededRandom(305), 300, 198, 270, 66, light.city);
  const ground = nearGround(sheet, seededRandom(306), { top: 194, foot: 206, ...light.near, slope: 1, drop: 0 });
  trebuchet(sheet, 70, Math.round(ground[80]) - 1, ink(light.near.hue));
  tent(sheet, 132, Math.round(ground[140]) + 1, 22, ink(light.near.hue), ink(light.near.lit), ink('#d8331c'));
  tent(sheet, 166, Math.round(ground[176]) + 1, 18, ink(light.near.hue), ink(light.near.lit), ink('#c9953f'));
  standard(sheet, 214, Math.round(ground[214]) + 1, 34, ink(light.near.hue), ink('#b91309'), ink('#f5c518'));
  figure(sheet, 'warrior', 228, Math.round(ground[232]) + 1);
  figure(sheet, 'archer', 246, Math.round(ground[250]) + 1);
  dragon(sheet, 70, 34, '#1d1238');
  airship(sheet, 520, 22, light.ship);
  return sheet;
}

/** The World page's picture: northern lights over the sea, a ship, a serpent and the islands. */
function worldMast() {
  const light = ART_LIGHTS.frost;
  const sheet = makeSheet(MAST.width, MAST.height);
  const random = seededRandom(311);
  sky(sheet, light.sky, 156);
  stars(sheet, random, 240, 130);
  aurora(sheet, random, 14, 80, ['#1f6a62', '#2f9a84', '#6fd8b4']);
  moon(sheet, random, 556, 46, 17, ['#5c2a22', '#8b4030', '#b5553f', '#d98a66'], '#c86a4a', 5);
  moon(sheet, random, 604, 86, 6, ['#a8a290', '#d8d2c0', '#f4f0e2'], '#cfd6e6', 2);
  range(sheet, seededRandom(312), { top: 96, foot: 154, floor: 154, ...light.far, snowLine: 126, peaks: 7 });
  water(sheet, seededRandom(313), 152, light.water, { ripple: light.ripple, glints: [{ x: 556, wide: 5, grow: 0.2, hue: '#d98a66', skip: 0.6 }] });
  woods(sheet, seededRandom(314), { top: 136, foot: 156, floor: 156, ...light.wood, from: 20, to: 190, tall: 6, vary: 5 });
  woods(sheet, seededRandom(315), { top: 140, foot: 158, floor: 158, ...light.wood, from: 430, to: 640, tall: 5, vary: 4 });
  galleon(sheet, 232, 176, light.ship);
  serpent(sheet, 360, 190);
  airship(sheet, 96, 34, light.ship);
  return sheet;
}

/** The Guide's picture: a camp at first light, the road and the signpost beside it. */
function guideMast() {
  const light = ART_LIGHTS.dawn;
  const sheet = makeSheet(MAST.width, MAST.height);
  const random = seededRandom(321);
  sky(sheet, light.sky, 168);
  clouds(sheet, random, 80, 70, light.cloud, 9, 0.5);
  sun(sheet, 468, 164, 10, '#fff6d8', '#ffd890');
  range(sheet, seededRandom(322), { top: 78, foot: 164, ...light.far, snowLine: 120, peaks: 6 });
  range(sheet, seededRandom(323), { top: 130, foot: 170, ...light.mid, peaks: 8, jag: 3 });
  woods(sheet, seededRandom(324), { top: 156, foot: 174, ...light.wood, tall: 6, vary: 5, gap: 3 });
  const ground = nearGround(sheet, seededRandom(325), { top: 186, foot: 198, ...light.near, slope: 1, drop: 0, tufts: 0.4 });
  road(sheet, 380, 220, 150, 468, 176, ink('#1a2638'), ink(light.near.lit));
  tent(sheet, 96, Math.round(ground[108]) + 1, 30, ink(light.near.hue), ink(light.near.lit), ink('#d8331c'));
  campfire(sheet, 160, Math.round(ground[163]) - 1, 26);
  fireLit(sheet, ground, 163, 30);
  figure(sheet, 'seated', 180, Math.round(ground[184]) + 1);
  wanderer(sheet, 200, Math.round(ground[205]) + 1);
  signpost(sheet, 300, Math.round(ground[300]) + 1, ink(light.near.hue), ink(light.near.lit));
  figure(sheet, 'rider', 420, 200, {}, true);
  for (const [col, tall] of [[20, 80], [48, 52], [600, 96], [628, 70]]) pine(sheet, col, Math.round(ground[col]) + 2, tall, ink(light.near.hue), ink(light.near.lit));
  return sheet;
}

/** A harbour: a lighthouse on its cliff, a ship at the quay, goods waiting. Two pages show it in two lights. */
function coast(light, seed) {
  const sheet = makeSheet(MAST.width, MAST.height);
  const random = seededRandom(seed);
  sky(sheet, light.sky, 156);
  stars(sheet, random, 160, 110);
  clouds(sheet, random, 70, 70, light.cloud, 8, 0.5);
  moon(sheet, random, 96, 50, 13, ['#a8a290', '#d8d2c0', '#f4f0e2'], '#cfd6e6', 4);
  range(sheet, seededRandom(seed + 1), { top: 112, foot: 154, floor: 154, ...light.mid, peaks: 8, jag: 3 });
  water(sheet, seededRandom(seed + 2), 152, light.water, { ripple: light.ripple, glints: [{ x: 96, wide: 6, grow: 0.3, hue: '#d8d2c0', skip: 0.4 }] });
  const cliff = nearGround(sheet, seededRandom(seed + 3), { top: 116, foot: 132, from: 430, to: 700, slope: 46, drop: 120, ...light.near });
  lighthouse(sheet, 540, Math.round(cliff[540]) + 2, 56, lookOf(light.city));
  galleon(sheet, 236, 186, light.ship);
  box(sheet, 0, 190, 214, 30, ink(light.near.hue));
  box(sheet, 0, 190, 214, 1, ink(light.near.lit));
  for (let post = 10; post < 214; post += 34) box(sheet, post, 180, 3, 40, ink(light.near.hue));
  crates(sheet, 40, 190, ink(light.near.hue), ink(light.near.lit));
  crates(sheet, 128, 190, ink(light.near.hue), ink(light.near.lit));
  for (const lampX of [100, 196]) {
    halo(sheet, lampX, 172, 14, ink('#ffb45a'), 0.3, 5);
    box(sheet, lampX, 174, 1, 16, ink(light.near.hue));
    box(sheet, lampX - 1, 171, 3, 3, ink('#ffd98a'));
  }
  figure(sheet, 'warrior', 74, 190);
  return sheet;
}

/** The News page's picture: a city at first light, standards out, an airship coming in. */
function newsMast() {
  const light = ART_LIGHTS.dawn;
  const sheet = makeSheet(MAST.width, MAST.height);
  const random = seededRandom(341);
  sky(sheet, light.sky, 176);
  clouds(sheet, random, 60, 90, light.cloud, 10, 0.5);
  sun(sheet, 110, 172, 10, '#fff6d8', '#ffd890');
  range(sheet, seededRandom(342), { top: 92, foot: 172, ...light.far, snowLine: 128, peaks: 6 });
  woods(sheet, seededRandom(343), { top: 160, foot: 178, ...light.wood, tall: 5, vary: 4, gap: 3 });
  city(sheet, seededRandom(344), 170, 208, 320, 84, light.city);
  box(sheet, 0, 206, MAST.width, 14, ink(light.near.hue));
  airship(sheet, 60, 26, light.ship);
  for (const col of [40, 86, 548, 598]) standard(sheet, col, 208, 40, ink(light.near.hue), ink('#b91309'), ink('#f5c518'));
  return sheet;
}

/** The Status page's picture: a line of signal towers, each with its fire lit. */
function statusMast() {
  const light = ART_LIGHTS.night;
  const sheet = makeSheet(MAST.width, MAST.height);
  const random = seededRandom(351);
  sky(sheet, light.sky, 200);
  stars(sheet, random, 260, 150);
  clouds(sheet, random, 90, 70, light.cloud, 8, 0.5);
  moon(sheet, random, 560, 48, 12, ['#a8a290', '#d8d2c0', '#f4f0e2'], '#cfd6e6', 4);
  range(sheet, seededRandom(352), { top: 86, foot: 170, ...light.far, snowLine: 126, peaks: 6 });
  const farHill = range(sheet, seededRandom(353), { top: 136, foot: 180, ...light.mid, peaks: 7, jag: 3 });
  const look = lookOf(light.city);
  for (const col of [96, 214]) beacon(sheet, random, col, farHill[col + 3] + 2, 13, look);
  const hill = woods(sheet, seededRandom(354), { top: 168, foot: 196, ...light.wood, tall: 6, vary: 5, gap: 3 });
  beacon(sheet, random, 330, Math.round(hill[333]) + 2, 24, look);
  const ground = nearGround(sheet, seededRandom(355), { top: 196, foot: 214, ...light.near, slope: 1, drop: 0 });
  beacon(sheet, random, 470, Math.round(ground[473]) + 2, 40, look);
  for (const [col, tall] of [[18, 70], [42, 44], [612, 86]]) pine(sheet, col, Math.round(ground[col]) + 2, tall, ink(light.near.hue), ink(light.near.lit));
  return sheet;
}

/** The Halls' picture: a great hall on a height with the low sun behind it. */
function hallsMast() {
  const light = ART_LIGHTS.dusk;
  const sheet = makeSheet(MAST.width, MAST.height);
  const random = seededRandom(361);
  sky(sheet, light.sky, 190);
  stars(sheet, random, 60, 60);
  clouds(sheet, random, 50, 90, light.cloud, 10, 0.55);
  sun(sheet, 320, 132, 34, '#f9cd72', '#ffb040', 0.1, 14);
  range(sheet, seededRandom(362), { top: 96, foot: 186, ...light.far, snowLine: 134, peaks: 6 });
  range(sheet, seededRandom(363), { top: 150, foot: 196, ...light.mid, peaks: 8, jag: 3 });
  const ground = nearGround(sheet, seededRandom(364), { top: 188, foot: 200, ...light.near, slope: 240, drop: 30 });
  hall(sheet, 320, Math.round(ground[320]) - 2, { wall: light.near.hue, edge: light.near.lit });
  for (const col of [150, 190, 450, 490]) standard(sheet, col, Math.round(ground[col]) + 2, 44, ink(light.near.hue), ink('#b91309'), ink('#f5c518'));
  figure(sheet, 'warrior', 222, Math.round(ground[226]) + 1);
  figure(sheet, 'mage', 408, Math.round(ground[412]) + 1, {}, true);
  return sheet;
}

/** The Account page's picture: the gate of a city by night, its torches lit and two guards before it. */
function accountMast() {
  const light = ART_LIGHTS.night;
  const sheet = makeSheet(MAST.width, MAST.height);
  const random = seededRandom(371);
  sky(sheet, light.sky, 220);
  stars(sheet, random, 300, 190);
  moon(sheet, random, 566, 44, 14, ['#5c2a22', '#8b4030', '#b5553f', '#d98a66'], '#c86a4a', 5);
  range(sheet, seededRandom(372), { top: 110, foot: 190, ...light.far, snowLine: 140, peaks: 6 });
  gatehouse(sheet, random, 320, 212, light.city);
  box(sheet, 0, 212, MAST.width, 8, ink(light.near.hue));
  figure(sheet, 'warrior', 262, 213);
  figure(sheet, 'warrior', 366, 213, {}, true);
  for (const [col, tall] of [[20, 110], [52, 74], [596, 92], [626, 124]]) pine(sheet, col, 214, tall, ink(light.near.hue), ink(light.near.lit));
  return sheet;
}

/** The Credits page's picture: a company of four on a ridge, watching the sun come up. */
function creditsMast() {
  const light = ART_LIGHTS.dawn;
  const sheet = makeSheet(MAST.width, MAST.height);
  const random = seededRandom(381);
  sky(sheet, light.sky, 180);
  clouds(sheet, random, 70, 80, light.cloud, 10, 0.5);
  sun(sheet, 320, 118, 15, '#fff6d8', '#ffd890', 0.14, 12);
  range(sheet, seededRandom(382), { top: 86, foot: 176, ...light.far, snowLine: 126, peaks: 7 });
  range(sheet, seededRandom(383), { top: 140, foot: 184, ...light.mid, peaks: 8, jag: 3 });
  const ground = nearGround(sheet, seededRandom(384), { top: 176, foot: 196, ...light.near, slope: 260, drop: 36, tufts: 0.4 });
  figure(sheet, 'archer', 262, Math.round(ground[266]) + 1);
  figure(sheet, 'warrior', 290, Math.round(ground[295]) + 1);
  figure(sheet, 'mage', 326, Math.round(ground[330]) + 1, { orb: '#ffe9a8' }, true);
  wanderer(sheet, 352, Math.round(ground[356]) + 1, {}, true);
  for (const [col, tall] of [[24, 60], [612, 74]]) pine(sheet, col, Math.round(ground[col]) + 2, tall, ink(light.near.hue), ink(light.near.lit));
  return sheet;
}

/** A road to a far keep, a rider on it: the world is wide. */
function roamView() {
  const light = ART_LIGHTS.dawn;
  const sheet = makeSheet(VIEW.width, VIEW.height);
  const random = seededRandom(401);
  sky(sheet, light.sky, 132);
  clouds(sheet, random, 30, 70, light.cloud, 6, 0.5);
  sun(sheet, 236, 128, 8, '#fff6d8', '#ffd890');
  range(sheet, seededRandom(402), { top: 52, foot: 128, ...light.far, snowLine: 86, peaks: 4 });
  range(sheet, seededRandom(403), { top: 100, foot: 134, ...light.mid, peaks: 5, jag: 3 });
  const look = { wall: ink(light.city.wall), edge: ink(light.city.edge), roof: ink(light.city.roof), lamp: ink('#ffcf6b'), ember: ink('#ff9a3c'), flag: ink('#d8331c') };
  tower(sheet, random, 196, 134, 6, 16, look, { cap: 'spire', flag: true });
  tower(sheet, random, 186, 134, 5, 10, look);
  tower(sheet, random, 205, 134, 5, 11, look);
  woods(sheet, seededRandom(404), { top: 124, foot: 140, ...light.wood, tall: 5, vary: 4, gap: 3 });
  const ground = nearGround(sheet, seededRandom(405), { top: 150, foot: 162, ...light.near, slope: 1, drop: 0, tufts: 0.4 });
  road(sheet, 150, 200, 130, 200, 140, ink('#1a2638'), ink(light.near.lit));
  signpost(sheet, 74, Math.round(ground[74]) + 1, ink(light.near.hue), ink(light.near.lit));
  figure(sheet, 'rider', 150, 178);
  for (const [col, tall] of [[14, 64], [300, 80], [278, 46]]) pine(sheet, col, Math.round(ground[col]) + 2, tall, ink(light.near.hue), ink(light.near.lit));
  return sheet;
}

/** A gate to the Deadlands and the company that has come to close it. */
function fightView() {
  const light = ART_LIGHTS.ember;
  const sheet = makeSheet(VIEW.width, VIEW.height);
  const random = seededRandom(411);
  sky(sheet, light.sky, 150);
  clouds(sheet, random, 20, 90, light.cloud, 8, 0.7);
  range(sheet, seededRandom(412), { top: 70, foot: 150, ...light.far, peaks: 5, jag: 6 });
  range(sheet, seededRandom(413), { top: 112, foot: 156, ...light.mid, peaks: 6, jag: 5 });
  const ground = nearGround(sheet, seededRandom(414), { top: 156, foot: 168, ...light.near, slope: 1, drop: 0, tufts: 0.1 });
  halo(sheet, 214, 110, 90, ink('#ff3b1c'), 0.2, 8);
  breach(sheet, 214, Math.round(ground[214]) + 2, 84);
  for (let at = 0; at < 60; at++) dot(sheet, 150 + random() * 130, 20 + random() * 130, ink(random() < 0.5 ? '#ff8a2a' : '#ffd34a', 200));
  figure(sheet, 'archer', 52, Math.round(ground[56]) + 1);
  figure(sheet, 'mage', 78, Math.round(ground[84]) + 1, { orb: '#7fd4ff' });
  figure(sheet, 'warrior', 108, Math.round(ground[112]) + 1);
  wanderer(sheet, 134, Math.round(ground[138]) + 1);
  fireLit(sheet, ground, 214, 110, '#c8441a');
  return sheet;
}

/** A keep with its standards out, and the engines of the guild that means to take it. */
function holdView() {
  const light = ART_LIGHTS.dusk;
  const sheet = makeSheet(VIEW.width, VIEW.height);
  const random = seededRandom(421);
  sky(sheet, light.sky, 150);
  stars(sheet, random, 40, 50);
  clouds(sheet, random, 30, 70, light.cloud, 7, 0.55);
  sun(sheet, 60, 146, 8, '#fff0c0', '#ffb040');
  range(sheet, seededRandom(422), { top: 62, foot: 148, ...light.far, snowLine: 98, peaks: 4 });
  range(sheet, seededRandom(423), { top: 112, foot: 152, ...light.mid, peaks: 6, jag: 3 });
  const look = { wall: ink(light.city.wall), edge: ink(light.city.edge), roof: ink(light.city.roof), lamp: ink('#ffcf6b'), ember: ink('#ff9a3c'), flag: ink('#d8331c') };
  const ground = nearGround(sheet, seededRandom(424), { top: 160, foot: 172, ...light.near, slope: 1, drop: 0 });
  box(sheet, 150, 112, 150, 54, look.wall);
  for (let col = 150; col < 300; col += 4) box(sheet, col, 108, 2, 4, look.wall);
  for (const [lampX, lampY] of [[176, 130], [206, 126], [252, 132], [278, 128]]) box(sheet, lampX, lampY, 2, 5, look.lamp);
  tower(sheet, random, 146, 168, 16, 78, look, { cap: 'teeth' });
  tower(sheet, random, 216, 168, 20, 102, look, { cap: 'spire', flag: true });
  tower(sheet, random, 288, 168, 16, 74, look, { cap: 'teeth' });
  box(sheet, 220, 142, 12, 26, ink('#04060c'));
  standard(sheet, 190, 116, 30, look.wall, ink('#b91309'), ink('#f5c518'));
  standard(sheet, 266, 116, 30, look.wall, ink('#b91309'), ink('#f5c518'));
  trebuchet(sheet, 40, Math.round(ground[50]) + 1, ink(light.near.hue));
  tent(sheet, 96, Math.round(ground[104]) + 2, 22, ink(light.near.hue), ink(light.near.lit), ink('#2f8f7f'));
  figure(sheet, 'warrior', 14, Math.round(ground[18]) + 1);
  return sheet;
}

/** A night market: stalls under their lamps, goods stacked, ships' masts behind. */
function tradeView() {
  const light = ART_LIGHTS.night;
  const sheet = makeSheet(VIEW.width, VIEW.height);
  const random = seededRandom(431);
  sky(sheet, light.sky, 170);
  stars(sheet, random, 150, 110);
  moon(sheet, random, 264, 36, 11, ['#a8a290', '#d8d2c0', '#f4f0e2'], '#cfd6e6', 3);
  const look = { wall: ink(light.city.wall), edge: ink(light.city.edge), roof: ink(light.city.roof), lamp: ink('#ffcf6b'), ember: ink('#ff9a3c'), flag: ink('#d8331c') };
  for (let col = 0; col < 320; ) {
    const wide = 14 + Math.floor(random() * 16);
    const tall = 34 + Math.floor(random() * 44);
    box(sheet, col, 168 - tall, wide, tall, look.wall);
    box(sheet, col + wide - 1, 168 - tall, 1, tall, look.edge);
    for (let lampY = 168 - tall + 6; lampY < 150; lampY += 9) if (random() < 0.35) box(sheet, col + 3 + Math.floor(random() * (wide - 7)), lampY, 2, 3, look.lamp);
    if (random() < 0.7) {
      const peak = Math.ceil(wide / 2);
      for (let row = 0; row < peak; row++) box(sheet, col + peak - row - 1, 168 - tall - peak + row, (row + 1) * 2 - (wide % 2), 1, look.roof);
    }
    col += wide + 1;
  }
  box(sheet, 0, 168, 320, 32, ink(light.near.hue));
  box(sheet, 0, 168, 320, 1, ink(light.near.lit));
  stall(sheet, 22, 180, 52, { awning: '#b91309', awningAlt: '#e8dcc0' });
  stall(sheet, 128, 180, 58, { awning: '#2c7341', awningAlt: '#e8dcc0' });
  stall(sheet, 238, 180, 50, { awning: '#c08a3e', awningAlt: '#3a2a1a' });
  crates(sheet, 86, 180, ink('#0a0d16'), ink(light.near.lit));
  crates(sheet, 198, 180, ink('#0a0d16'), ink(light.near.lit));
  wanderer(sheet, 102, 188);
  figure(sheet, 'warrior', 206, 188, {}, true);
  return sheet;
}

/** A ship and the serpent she has come to fight. */
function seaView() {
  const light = ART_LIGHTS.frost;
  const sheet = makeSheet(VIEW.width, VIEW.height);
  const random = seededRandom(441);
  sky(sheet, light.sky, 128);
  stars(sheet, random, 150, 100);
  aurora(sheet, random, 8, 60, ['#1f6a62', '#2f9a84']);
  moon(sheet, random, 60, 44, 15, ['#5c2a22', '#8b4030', '#b5553f', '#d98a66'], '#c86a4a', 5);
  range(sheet, seededRandom(442), { top: 84, foot: 126, floor: 126, ...light.far, snowLine: 104, peaks: 5 });
  water(sheet, seededRandom(443), 124, light.water, { ripple: light.ripple, ripples: 110, glints: [{ x: 60, wide: 6, grow: 0.3, hue: '#d98a66', skip: 0.35 }] });
  galleon(sheet, 36, 164, light.ship, 1);
  serpent(sheet, 190, 176);
  for (let at = 0; at < 14; at++) box(sheet, 180 + random() * 110, 174 + random() * 8, 3 + random() * 4, 1, ink('#c8f0e8', 180));
  return sheet;
}

/** The Sky-Ketch on station over the towers of a capital. */
function skyView() {
  const light = ART_LIGHTS.dusk;
  const sheet = makeSheet(VIEW.width, VIEW.height);
  const random = seededRandom(451);
  sky(sheet, light.sky, 200);
  stars(sheet, random, 60, 60);
  clouds(sheet, random, 70, 90, light.cloud, 9, 0.6);
  range(sheet, seededRandom(452), { top: 120, foot: 190, ...light.far, snowLine: 150, peaks: 4 });
  city(sheet, seededRandom(453), 30, 214, 270, 70, light.city);
  airship(sheet, 96, 26, light.ship, 2);
  for (const rope of [128, 176]) for (let row = 86; row < 124; row += 2) dot(sheet, rope, row, ink(light.ship.hull));
  return sheet;
}

/** A line of dark woods that repeats side to side without a seam: the edge the foot of every page stands under. */
function footRidge() {
  const sheet = makeSheet(640, 44);
  const random = seededRandom(501);
  const dark = ink('#04060c');
  const lip = (col) => 30 + Math.sin((col / 640) * Math.PI * 2) * 4 + Math.sin((col / 640) * Math.PI * 6 + 1) * 3;
  for (let col = 0; col < 640; col++) box(sheet, col, Math.round(lip(col)), 1, 44, dark);
  for (let col = 3; col < 636; col += 3 + Math.floor(random() * 5)) pine(sheet, col, Math.round(lip(col)) + 1, 8 + Math.floor(random() * 16), dark);
  return sheet;
}

let heroOnce = null;
const hero = () => (heroOnce ??= heroLayers());

/** The name over the picture a link's preview shows: how wide it is, and how far from the top. */
const SHARE_NAME = Object.freeze({ width: 760, top: 96 });

/** Every picture the site shows, by the name a page asks for it with. The home page's layers are one each. */
export const SITE_ART = Object.freeze({
  'hero-back': () => hero().layers.back,
  'hero-far': () => hero().layers.far,
  'hero-ship': () => hero().layers.ship,
  'hero-mid': () => hero().layers.mid,
  'hero-glow': () => hero().layers.glow,
  'hero-near': () => hero().layers.near,
  'hero-spark-a': () => hero().extras.sparkA,
  'hero-spark-b': () => hero().extras.sparkB,
  'share': () => withLogo(grown(flat(hero()), 2), 'wordmark', SHARE_NAME.width, 640, SHARE_NAME.top),
  'foot-ridge': footRidge,
  'logo-bar': () => logoSheet('emblem', 96),
  'logo-foot': () => logoSheet('wordmark', 360),
  'logo-mark': () => logoSheet('wordmark', 640, 128),
  'icon-tab': () => logoIcon('emblem', 64),
  'icon-touch': () => logoIcon('emblem', 180, ink(ART_LIGHTS.night.sky[0])),
  'chart-tamriel': tamrielChartSheet,
  'mast-game': gameMast,
  'mast-world': worldMast,
  'mast-guide': guideMast,
  'mast-download': () => coast(ART_LIGHTS.night, 331),
  'mast-support': () => coast(ART_LIGHTS.dusk, 336),
  'mast-news': newsMast,
  'mast-status': statusMast,
  'mast-halls': hallsMast,
  'mast-account': accountMast,
  'mast-credits': creditsMast,
  'view-roam': roamView,
  'view-fight': fightView,
  'view-hold': holdView,
  'view-trade': tradeView,
  'view-sea': seaView,
  'view-sky': skyView,
});

/** A picture's layers pressed into one sheet, for a page that shows it still. */
export function flat(picture) {
  const out = makeSheet(picture.width, picture.height);
  for (const layer of Object.values(picture.layers)) lay(out, layer);
  return out;
}
