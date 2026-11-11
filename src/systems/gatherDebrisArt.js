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
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/** A blank picture `w` x `h`, its `set(x, y, [r, g, b])` and `get`. Top-down, as the texture pipeline reads it. */
function canvas(w, h) {
  const data = new Uint8Array(w * h * 4);
  const set = (x, y, c) => {
    const xi = Math.round(x),
      yi = Math.round(y);
    if (xi < 0 || yi < 0 || xi >= w || yi >= h) return;
    const i = (yi * w + xi) * 4;
    data[i] = c[0];
    data[i + 1] = c[1];
    data[i + 2] = c[2];
    data[i + 3] = 255;
  };
  const filled = (x, y) => x >= 0 && y >= 0 && x < w && y < h && data[(y * w + x) * 4 + 3] > 0;
  return { width: w, height: h, data, set, filled };
}
const shade = (c, k) => [Math.min(255, Math.round(c[0] * k)), Math.min(255, Math.round(c[1] * k)), Math.min(255, Math.round(c[2] * k))];
/** A dark rim round everything drawn, as Daggerfall's small flats are edged. */
function outline(pic, ink) {
  const { width: w, height: h } = pic;
  const edge = [];
  for (let y = 0; y < h; y++)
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
  const p = canvas(14, 10);
  for (let y = 1; y < 9; y++) {
    const half = Math.round(6 - Math.abs(y - 4.5) * 1.1);
    for (let x = 7 - half; x <= 6 + half; x++) p.set(x, y, y < 3 ? shade(WOOD, 0.55) : shade(WOOD, 0.85 + 0.15 * ((x + y) % 3 === 0 ? 1 : 0)));
  }
  return outline(p, shade(BARK, 0.6));
}
/** A chip of fresh wood. */
function chip() {
  const p = canvas(6, 4);
  for (let y = 0; y < 4; y++) for (let x = y === 0 ? 1 : 0; x < (y === 3 ? 4 : 6); x++) p.set(x, y, x === 0 || y === 3 ? shade(WOOD, 0.75) : WOOD);
  return p;
}
/** A length of trunk lying: its bark in streaks, its cut end showing its rings. */
function log(rng) {
  const p = canvas(36, 13);
  for (let y = 1; y < 12; y++) {
    const round = 1 - Math.abs(y - 6) / 6.5;
    for (let x = 1; x < 30; x++) {
      const streak = (x * 7 + y * 13 + Math.floor(rng() * 3)) % 9 === 0 ? 0.72 : 1;
      p.set(x, y, shade(BARK, (0.6 + 0.55 * round) * streak));
    }
  }
  for (let y = 1; y < 12; y++)
    for (let x = 29; x < 35; x++) {
      const dx = (x - 31.5) / 3,
        dy = (y - 6) / 5.4;
      const r = Math.hypot(dx, dy);
      if (r > 1) continue;
      p.set(x, y, r > 0.85 ? shade(BARK, 0.7) : Math.floor(r * 4) % 2 ? RING : WOOD);
    }
  return outline(p, INK);
}
/** A clump of leaves torn from a crown: three greens in blobs, gaps showing through. */
function leaves(rng) {
  const p = canvas(24, 18);
  const greens = [
    [46, 82, 34],
    [70, 116, 44],
    [104, 148, 60],
  ];
  for (let i = 0; i < 26; i++) {
    const cx = 3 + rng() * 18,
      cy = 3 + rng() * 12,
      r = 1.5 + rng() * 2.5;
    const c = greens[Math.floor(rng() * greens.length)];
    for (let y = Math.floor(cy - r); y <= cy + r; y++)
      for (let x = Math.floor(cx - r); x <= cx + r; x++) if (Math.hypot(x - cx, y - cy) <= r) p.set(x, y, shade(c, y > cy ? 0.85 : 1));
  }
  for (let x = 4; x < 20; x++) p.set(x, Math.round(9 + Math.sin(x * 0.5) * 2), BARK);
  return outline(p, [24, 36, 18]);
}
/** A broken branch: a crooked stick, a fork, a few leaves. */
function twig(rng) {
  const p = canvas(22, 9);
  let y = 6;
  for (let x = 1; x < 20; x++) {
    if (rng() < 0.25) y += rng() < 0.5 ? -1 : 1;
    y = Math.max(2, Math.min(7, y));
    p.set(x, y, BARK);
    if (x === 9) for (let k = 1; k < 5; k++) p.set(x + k, y - k * 0.8, shade(BARK, 0.85));
  }
  for (const [x, ly] of [[15, 1], [5, 3], [18, 4]]) {
    p.set(x, ly, [70, 116, 44]);
    p.set(x + 1, ly, [104, 148, 60]);
  }
  return outline(p, INK);
}
/** A puff of dust and bark-meal, loose grains thinning to its edge. */
function dust(rng) {
  const p = canvas(20, 14);
  for (let y = 0; y < 14; y++)
    for (let x = 0; x < 20; x++) {
      const r = Math.hypot((x - 9.5) / 9.5, (y - 8) / 7);
      if (r < 1 && rng() < (1 - r) * 1.1) p.set(x, y, shade([166, 146, 112], 0.85 + rng() * 0.3));
    }
  return p;
}
/** Mushrooms in the leaves: pale stems under brown caps. */
function mushrooms() {
  const p = canvas(12, 9);
  for (const [cx, top, r] of [[3, 3, 2], [7, 1, 3], [10, 4, 1.5]]) {
    for (let y = top + 1; y < 9; y++) p.set(cx, y, [226, 218, 196]);
    for (let x = Math.floor(cx - r); x <= cx + r; x++) for (let y = top; y <= top + 1; y++) p.set(x, y, y === top ? [138, 88, 52] : [108, 66, 40]);
  }
  return outline(p, INK);
}
/** A clutch of eggs in a nest of twigs. */
function eggs() {
  const p = canvas(12, 7);
  for (let x = 0; x < 12; x++) for (let y = 4; y < 7; y++) p.set(x, y, (x + y) % 2 ? BARK : shade(BARK, 0.75));
  for (const cx of [3, 6, 9]) for (let y = 1; y < 5; y++) for (let x = cx - 1; x <= cx + 1; x++) if (y > 1 || x === cx) p.set(x, y, [236, 228, 206]);
  return outline(p, INK);
}
/** A sprig of berries. */
function berries(rng) {
  const p = canvas(12, 10);
  for (let y = 2; y < 10; y++) p.set(6, y, [70, 116, 44]);
  for (let i = 0; i < 9; i++) {
    const x = 2 + Math.floor(rng() * 8),
      y = 1 + Math.floor(rng() * 6);
    p.set(x, y, [150, 30, 40]);
    p.set(x + 1, y, [190, 50, 60]);
  }
  return outline(p, INK);
}
/** Leaves and petals the sickle throws. */
function herbBits() {
  const p = canvas(6, 4);
  p.set(1, 1, [70, 116, 44]);
  p.set(2, 1, [104, 148, 60]);
  p.set(4, 2, [70, 116, 44]);
  p.set(3, 3, [196, 176, 80]);
  return p;
}
/** A fish's splash: white water thrown up in drops. */
function splash(rng) {
  const p = canvas(22, 12);
  for (let i = 0; i < 40; i++) {
    const a = Math.PI * rng(),
      d = 2 + rng() * 9;
    p.set(11 + Math.cos(a) * d, 11 - Math.sin(a) * d * 0.9, rng() < 0.5 ? [236, 244, 248] : [178, 210, 224]);
  }
  for (let x = 2; x < 20; x++) p.set(x, 11, [200, 226, 236]);
  return p;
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
