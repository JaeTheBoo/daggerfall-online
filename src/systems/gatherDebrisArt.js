// @ts-check
// THE GATHERING'S OWN DEBRIS: the small pictures the tools leave in the world as they work - the cut an axe opens in a
// trunk, the chips it throws, the logs and the leafy branches a felled tree breaks into and the dust it raises, the
// leaves a sickle scatters and the finds that lie under a patch for the Basket. Each is drawn here from numbers, a
// record of an archive that exists only as this art (`standIn`), so no ARENA2 pixel is in any of them and nothing
// ships but code. Their sizes in the world are GATHER_ART_SIZE's, in metres.
import { addVendorTextures } from './textureReplacement.js';

/** The archive the pictures stand in, past every archive Daggerfall and the port's other art use. */
export const GATHER_ART_ARCHIVE = 57600;
/** Each picture's record. */
export const GATHER_ART = Object.freeze({
  notch: 0,
  chip: 1,
  log: 2,
  leaves: 3,
  twig: 4,
  dust: 5,
  mushrooms: 6,
  eggs: 7,
  berries: 8,
  herbBits: 9,
  splash: 10,
});
/** How big each stands in the world, metres. */
export const GATHER_ART_SIZE = Object.freeze({
  notch: Object.freeze({ w: 0.26, h: 0.18 }),
  chip: Object.freeze({ w: 0.09, h: 0.06 }),
  log: Object.freeze({ w: 1.15, h: 0.42 }),
  leaves: Object.freeze({ w: 0.95, h: 0.7 }),
  twig: Object.freeze({ w: 0.7, h: 0.3 }),
  dust: Object.freeze({ w: 1.6, h: 1.1 }),
  mushrooms: Object.freeze({ w: 0.3, h: 0.22 }),
  eggs: Object.freeze({ w: 0.3, h: 0.18 }),
  berries: Object.freeze({ w: 0.3, h: 0.24 }),
  herbBits: Object.freeze({ w: 0.12, h: 0.08 }),
  splash: Object.freeze({ w: 0.9, h: 0.5 }),
});
/** The finds the Basket's search may turn up, as pictures: one is drawn for each spot, by the patch. */
export const FIND_RECORDS = Object.freeze([GATHER_ART.mushrooms, GATHER_ART.eggs, GATHER_ART.berries]);

/** A seeded draw (mulberry32), so a picture is the same every time it is made. */
function seeded(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let mix = a;
    mix = Math.imul(mix ^ (mix >>> 15), mix | 1);
    mix ^= mix + Math.imul(mix ^ (mix >>> 7), mix | 61);
    return ((mix ^ (mix >>> 14)) >>> 0) / 4294967296;
  };
}

/** A blank picture `w` x `tall`, its `set(x, y, [r, g, b])` and `filled`. Top-down, as the texture pipeline reads it. */
function canvas(w, tall) {
  const data = new Uint8Array(w * tall * 4);
  const set = (x, y, colour) => {
    const column = Math.round(x),
      row = Math.round(y);
    if (column < 0 || row < 0 || column >= w || row >= tall) return;
    const i = (row * w + column) * 4;
    data[i] = colour[0];
    data[i + 1] = colour[1];
    data[i + 2] = colour[2];
    data[i + 3] = 255;
  };
  const filled = (x, y) => x >= 0 && y >= 0 && x < w && y < tall && data[(y * w + x) * 4 + 3] > 0;
  return { width: w, height: tall, data, set, filled };
}
const shade = (colour, k) => [Math.min(255, Math.round(colour[0] * k)), Math.min(255, Math.round(colour[1] * k)), Math.min(255, Math.round(colour[2] * k))];
/** A dark rim round everything drawn, as Daggerfall's small flats are edged. */
function outline(pic, ink) {
  const { width: w, height: tall } = pic;
  const edge = [];
  for (let y = 0; y < tall; y++)
    for (let x = 0; x < w; x++)
      if (!pic.filled(x, y) && (pic.filled(x - 1, y) || pic.filled(x + 1, y) || pic.filled(x, y - 1) || pic.filled(x, y + 1))) edge.push([x, y]);
  for (const [x, y] of edge) pic.set(x, y, ink);
  return pic;
}
const BARK = [96, 70, 44],
  WOOD = [214, 178, 118],
  RING = [168, 128, 78],
  INK = [34, 26, 18];

/** The face cut an axe opens: a wedge of pale fresh wood, its lip in shadow. */
function notch() {
  const pic = canvas(14, 10);
  for (let y = 1; y < 9; y++) {
    const half = Math.round(6 - Math.abs(y - 4.5) * 1.1);
    for (let x = 7 - half; x <= 6 + half; x++) pic.set(x, y, y < 3 ? shade(WOOD, 0.55) : shade(WOOD, 0.85 + 0.15 * ((x + y) % 3 === 0 ? 1 : 0)));
  }
  return outline(pic, shade(BARK, 0.6));
}
/** A chip of fresh wood. */
function chip() {
  const pic = canvas(6, 4);
  for (let y = 0; y < 4; y++) for (let x = y === 0 ? 1 : 0; x < (y === 3 ? 4 : 6); x++) pic.set(x, y, x === 0 || y === 3 ? shade(WOOD, 0.75) : WOOD);
  return pic;
}
/** A length of trunk lying: its bark in streaks, its cut end showing its rings. */
function log(rng) {
  const pic = canvas(36, 13);
  for (let y = 1; y < 12; y++) {
    const round = 1 - Math.abs(y - 6) / 6.5;
    for (let x = 1; x < 30; x++) {
      const streak = (x * 7 + y * 13 + Math.floor(rng() * 3)) % 9 === 0 ? 0.72 : 1;
      pic.set(x, y, shade(BARK, (0.6 + 0.55 * round) * streak));
    }
  }
  for (let y = 1; y < 12; y++)
    for (let x = 29; x < 35; x++) {
      const dx = (x - 31.5) / 3,
        dy = (y - 6) / 5.4;
      const ring = Math.hypot(dx, dy);
      if (ring > 1) continue;
      pic.set(x, y, ring > 0.85 ? shade(BARK, 0.7) : Math.floor(ring * 4) % 2 ? RING : WOOD);
    }
  return outline(pic, INK);
}
/** A clump of leaves torn from a crown: three greens in blobs, gaps showing through. */
function leaves(rng) {
  const pic = canvas(24, 18);
  const greens = [
    [46, 82, 34],
    [70, 116, 44],
    [104, 148, 60],
  ];
  for (let i = 0; i < 26; i++) {
    const midX = 3 + rng() * 18,
      midY = 3 + rng() * 12,
      radius = 1.5 + rng() * 2.5;
    const green = greens[Math.floor(rng() * greens.length)];
    for (let y = Math.floor(midY - radius); y <= midY + radius; y++)
      for (let x = Math.floor(midX - radius); x <= midX + radius; x++) if (Math.hypot(x - midX, y - midY) <= radius) pic.set(x, y, shade(green, y > midY ? 0.85 : 1));
  }
  for (let x = 4; x < 20; x++) pic.set(x, Math.round(9 + Math.sin(x * 0.5) * 2), BARK);
  return outline(pic, [24, 36, 18]);
}
/** A broken branch: a crooked stick, a fork, a few leaves. */
function twig(rng) {
  const pic = canvas(22, 9);
  let y = 6;
  for (let x = 1; x < 20; x++) {
    if (rng() < 0.25) y += rng() < 0.5 ? -1 : 1;
    y = Math.max(2, Math.min(7, y));
    pic.set(x, y, BARK);
    if (x === 9) for (let k = 1; k < 5; k++) pic.set(x + k, y - k * 0.8, shade(BARK, 0.85));
  }
  for (const [x, leafY] of [[15, 1], [5, 3], [18, 4]]) {
    pic.set(x, leafY, [70, 116, 44]);
    pic.set(x + 1, leafY, [104, 148, 60]);
  }
  return outline(pic, INK);
}
/** A puff of dust and bark-meal, loose grains thinning to its edge. */
function dust(rng) {
  const pic = canvas(20, 14);
  for (let y = 0; y < 14; y++)
    for (let x = 0; x < 20; x++) {
      const out = Math.hypot((x - 9.5) / 9.5, (y - 8) / 7);
      if (out < 1 && rng() < (1 - out) * 1.1) pic.set(x, y, shade([166, 146, 112], 0.85 + rng() * 0.3));
    }
  return pic;
}
/** Mushrooms in the leaves: pale stems under brown caps. */
function mushrooms() {
  const pic = canvas(12, 9);
  for (const [stem, top, cap] of [[3, 3, 2], [7, 1, 3], [10, 4, 1.5]]) {
    for (let y = top + 1; y < 9; y++) pic.set(stem, y, [226, 218, 196]);
    for (let x = Math.floor(stem - cap); x <= stem + cap; x++) for (let y = top; y <= top + 1; y++) pic.set(x, y, y === top ? [138, 88, 52] : [108, 66, 40]);
  }
  return outline(pic, INK);
}
/** A clutch of eggs in a nest of twigs. */
function eggs() {
  const pic = canvas(12, 7);
  for (let x = 0; x < 12; x++) for (let y = 4; y < 7; y++) pic.set(x, y, (x + y) % 2 ? BARK : shade(BARK, 0.75));
  for (const egg of [3, 6, 9]) for (let y = 1; y < 5; y++) for (let x = egg - 1; x <= egg + 1; x++) if (y > 1 || x === egg) pic.set(x, y, [236, 228, 206]);
  return outline(pic, INK);
}
/** A sprig of berries. */
function berries(rng) {
  const pic = canvas(12, 10);
  for (let y = 2; y < 10; y++) pic.set(6, y, [70, 116, 44]);
  for (let i = 0; i < 9; i++) {
    const x = 2 + Math.floor(rng() * 8),
      y = 1 + Math.floor(rng() * 6);
    pic.set(x, y, [150, 30, 40]);
    pic.set(x + 1, y, [190, 50, 60]);
  }
  return outline(pic, INK);
}
/** Leaves and petals the sickle throws. */
function herbBits() {
  const pic = canvas(6, 4);
  pic.set(1, 1, [70, 116, 44]);
  pic.set(2, 1, [104, 148, 60]);
  pic.set(4, 2, [70, 116, 44]);
  pic.set(3, 3, [196, 176, 80]);
  return pic;
}
/** A fish's splash: white water thrown up in drops. */
function splash(rng) {
  const pic = canvas(22, 12);
  for (let i = 0; i < 40; i++) {
    const a = Math.PI * rng(),
      thrown = 2 + rng() * 9;
    pic.set(11 + Math.cos(a) * thrown, 11 - Math.sin(a) * thrown * 0.9, rng() < 0.5 ? [236, 244, 248] : [178, 210, 224]);
  }
  for (let x = 2; x < 20; x++) pic.set(x, 11, [200, 226, 236]);
  return pic;
}

/** Every picture by its record, made from its own seed. */
export const GATHER_ART_MAKERS = Object.freeze({
  [GATHER_ART.notch]: () => notch(),
  [GATHER_ART.chip]: () => chip(),
  [GATHER_ART.log]: () => log(seeded(11)),
  [GATHER_ART.leaves]: () => leaves(seeded(23)),
  [GATHER_ART.twig]: () => twig(seeded(31)),
  [GATHER_ART.dust]: () => dust(seeded(41)),
  [GATHER_ART.mushrooms]: () => mushrooms(),
  [GATHER_ART.eggs]: () => eggs(),
  [GATHER_ART.berries]: () => berries(seeded(53)),
  [GATHER_ART.herbBits]: () => herbBits(),
  [GATHER_ART.splash]: () => splash(seeded(61)),
});

/** A picture as the texture pipeline takes it: `{ width, height, data }`, top-down RGBA. */
export function gatherArtPicture(record) {
  const make = GATHER_ART_MAKERS[record];
  if (!make) return null;
  const { width, height, data } = make();
  return { width, height, data };
}

let _registered = false;
/** Register the pictures once, as the archive's stand-ins. Answers how many took. */
export function registerGatherArt(addTextures = addVendorTextures) {
  if (_registered || typeof addTextures !== 'function') return 0;
  _registered = true;
  return addTextures(
    Object.values(GATHER_ART).map((record) => ({
      archive: GATHER_ART_ARCHIVE,
      record,
      frame: 0,
      standIn: true,
      cutout: true,
      fileName: `gather-art-${record}`,
      build: async () => gatherArtPicture(record),
    })),
  );
}
export function _resetGatherArt() {
  _registered = false;
}

registerGatherArt();
