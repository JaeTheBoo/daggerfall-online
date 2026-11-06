// @ts-check
// SHIPYARDS (2026-10-11): THE PORT'S OWN ART, MADE AT BOOT - every picture the shipyard and the lighthouse wear
// (world/shipyardModel.js, world/lighthouseModel.js) is the port's, made here from noise and drawn shapes the moment a
// host asks, under the pseudo-archive PORT_ARCHIVE (world/merchantYards/merchantYardArt.js's law and its own tools: pixels and numbers,
// no renderer, no GL). Nothing of Daggerfall's is read.
//
// THE YARDS' MATERIALS AT THE YARDS' RECORDS: records 0-7 are the Stable's and the Wagon Yard's timber, boards,
// shingles, straw, earth, gravel, water and iron, painted by the same painters on the same seeds - so the face kit the
// port's models share with the yards (world/merchantYards/merchantYardModels.js) dresses a post or a sign's edge alike under either
// archive. Then the port's own:
//
//   stone     - the lighthouse's tower, its parapet and its lantern, and the yards' walls: grey ashlar, its courses
//               staggered, mortar between.
//   whitewash - the keeper's cottage: lime over stone, mottled, the courses faint under it.
//   slate     - the cottage's roof: blue-grey slates in staggered rows.
//   glass     - the shipyard office lantern's panes: warm lamp-lit glass, brighter at its middle.
//   window    - a window's leaded panes: little diamonds of old green-grey glass in their lead.
//   rope      - hemp: the strands laid at a slant.
//   canvas    - sailcloth: a plain weave, off-white.
//   tar       - tarred timber and the pitch barrels: black, brown streaks, a dull sheen.
//   sawdust   - the shipyard's floor: sandy earth, chips and shavings over it.
//   hull      - the hull on the stocks: fresh oak strakes, their seams caulked dark, treenails in rows.
//   cobble    - the lighthouse's yard: rounded setts, dark joints.
//   door      - a plank door, iron-strapped and studded.
//   notices   - the crew hall's board: bills pinned on a cork board, each lined with a hand's writing.
//   brass     - the ship's bell: worn brass.
//   flame     - BEACON-TOWER: the beacon's fire: tongues of flame, white-hot at their roots to red at their tips, on
//               nothing - a cutout (`PORT_HOW`), and its own light.
//   embers    - BEACON-TOWER: the brazier's coals: black char cracked with glowing orange - their own light.
//   the SIGNBOARD - the yards' board (merchantYardArt.js board) with an iron anchor and SHIPS; the crew hall's with a
//   coil of rope and CREW.
//
// Deterministic (its own rng on fixed seeds): every client's port is the same timber and stone. Not a DFU member.
// Ledger A (SHIPYARDS).
import {
  YARD_ART_KIT,
  SIGN_EMBLEM,
  SIGN_ART_H,
  SIGN_GLYPH_W,
  SIGN_GLYPH_H,
  SIGN_LETTER_SCALE,
  signGlyph,
  yardWoodArt,
  yardPlankArt,
  yardShingleArt,
  yardHayArt,
  yardDirtArt,
  yardGravelArt,
  yardWaterArt,
  yardIronArt,
  YARD_ART_SIZE,
} from './merchantYards/merchantYardArt.js';
import { PORT_PLACES } from '../systems/portPlaces.js';
import { PORT_REC } from './portRecords.js';

const { rng, noiseField, image, put, get, mix, IRON_DARK, IRON_LIGHT, board, paintWord } = YARD_ART_KIT; // the yards' painting tools

export { PORT_ARCHIVE, PORT_WINTER_ARCHIVE, PORT_REC } from './portRecords.js';
const S = YARD_ART_SIZE;

/** Grey ashlar: courses sixteen texels high, blocks of 20 to 36 across, staggered, mortar between, each block its own
 *  shade and a little pitting. Tileable. */
export function portStoneArt(
  seed = 0x5701,
  { light = [158, 154, 146], dark = [92, 90, 86], mortar = [70, 68, 64] } = {},
) {
  const img = image(S),
    r = rng(seed),
    n = noiseField(seed + 1, 8);
  for (let row = 0; row < S / 16; row++) {
    const cuts = [0];
    while (cuts[cuts.length - 1] < S - 20) cuts.push(cuts[cuts.length - 1] + 20 + Math.floor(r() * 17));
    const shift = Math.floor(r() * S),
      shade = cuts.map(() => 0.35 + 0.5 * r());
    for (let y = row * 16; y < row * 16 + 16; y++)
      for (let x0 = 0; x0 < S; x0++) {
        const x = (x0 + shift) % S;
        let k = 0;
        while (k + 1 < cuts.length && cuts[k + 1] <= x0) k++;
        let c = mix(dark, light, shade[k] + 0.3 * (n(x, y) - 0.5));
        if (y === row * 16 + 15 || x0 === cuts[k]) c = mortar;
        else if (y === row * 16 || x0 === cuts[k] + 1) c = mix(c, [196, 192, 184], 0.25); // the block's lit edge
        if (r() < 0.025) c = mix(c, mortar, 0.6);
        put(img, x, y, c);
      }
  }
  return img;
}
/** Lime over stone: off-white, mottled, the courses faintly through it, a little grime toward the foot (row 63). */
export function portWhitewashArt(seed = 0x3417) {
  const img = image(S),
    n = noiseField(seed, 6),
    fine = noiseField(seed + 1, 24),
    under = portStoneArt(seed + 2);
  for (let y = 0; y < S; y++)
    for (let x = 0; x < S; x++) {
      const base = mix([206, 204, 196], [238, 236, 228], 0.4 + 0.5 * n(x, y) + 0.2 * (fine(x, y) - 0.5));
      put(img, x, y, mix(base, get(under, x, y), 0.08 + 0.05 * (y / S)));
    }
  return img;
}
/** Slates in staggered rows eight texels high, each its own width and shade, the row's foot shadowed. Tileable. */
export function portSlateArt(seed = 0x51a7) {
  const img = image(S),
    r = rng(seed),
    n = noiseField(seed + 1, 16);
  for (let row = 0; row < S / 8; row++) {
    const cuts = [0];
    while (cuts[cuts.length - 1] < S - 12) cuts.push(cuts[cuts.length - 1] + 8 + Math.floor(r() * 5));
    const shift = Math.floor(r() * S),
      shade = cuts.map(() => 0.4 + 0.5 * r());
    for (let y = row * 8; y < row * 8 + 8; y++)
      for (let x0 = 0; x0 < S; x0++) {
        const x = (x0 + shift) % S;
        let k = 0;
        while (k + 1 < cuts.length && cuts[k + 1] <= x0) k++;
        let c = mix([46, 52, 62], [96, 104, 116], shade[k] + 0.2 * (n(x, y) - 0.5));
        if (y === row * 8 + 7) c = [24, 26, 32];
        else if (x0 === cuts[k]) c = mix(c, [30, 32, 40], 0.7);
        put(img, x, y, c);
      }
  }
  return img;
}
/** The lantern's glass, lit: warm white at its middle to amber at its edges. */
export function portGlassArt() {
  const W = 32,
    img = image(W);
  for (let y = 0; y < W; y++)
    for (let x = 0; x < W; x++) {
      const d = Math.sqrt(((x - W / 2 + 0.5) / (W / 2)) ** 2 + ((y - W / 2 + 0.5) / (W / 2)) ** 2);
      put(img, x, y, mix([255, 250, 214], [240, 170, 70], Math.min(1, d * 0.9)));
    }
  return img;
}
/** A window's leaded panes (BEACON-TOWER: they were one sheet of plate glass, a streak of sky across it - a modern
 *  window): little diamonds of old green-grey glass in their lead, each its own shade, dark behind. Row 0 is its top. */
export function portWindowArt(seed = 0x1ead) {
  const W = 32,
    img = image(W),
    r = rng(seed),
    shade = Array.from({ length: 64 }, () => r());
  for (let y = 0; y < W; y++)
    for (let x = 0; x < W; x++) {
      const a = x + y,
        b = x - y + W,
        lead = a % 8 === 0 || b % 8 === 0;
      const pane = shade[((a >> 3) * 8 + (b >> 3)) % 64];
      put(img, x, y, lead ? [34, 34, 38] : mix([26, 36, 38], [74, 94, 92], 0.25 + 0.5 * pane - 0.25 * (y / W)));
    }
  return img;
}
/** Hemp rope: strands laid at a slant, each lit along one edge. Tileable. */
export function portRopeArt() {
  const W = 32,
    img = image(W);
  for (let y = 0; y < W; y++)
    for (let x = 0; x < W; x++) {
      const t = ((x + y) % 8) / 8;
      put(img, x, y, mix([118, 92, 54], [196, 162, 104], t < 0.15 ? 0.1 : 0.4 + 0.6 * Math.sin(t * Math.PI)));
    }
  return img;
}
/** Sailcloth: a plain weave, off-white, a faint stain. Tileable. */
export function portCanvasArt(seed = 0xca57) {
  const W = 32,
    img = image(W),
    n = noiseField(seed, 4, W);
  for (let y = 0; y < W; y++)
    for (let x = 0; x < W; x++) {
      const weave = (x + y) % 2 ? 0.08 : 0;
      put(img, x, y, mix([200, 190, 164], [232, 224, 202], 0.4 + 0.4 * n(x, y) - weave));
    }
  return img;
}
/** Tarred timber: black, brown streaks along u, a dull sheen. Tileable. */
export function portTarArt(seed = 0x7a12) {
  const img = image(S),
    streak = noiseField(seed, 2, S, S, 16),
    n = noiseField(seed + 1, 8);
  for (let y = 0; y < S; y++)
    for (let x = 0; x < S; x++) put(img, x, y, mix([18, 16, 14], [64, 48, 34], 0.15 + 0.5 * streak(x, y) * n(x, y)));
  return img;
}
/** The shipyard's floor: sandy earth, chips of oak and curled shavings strewn over it. Tileable. */
export function portSawdustArt(seed = 0x5a0d) {
  const img = image(S),
    n = noiseField(seed, 8),
    r = rng(seed + 1);
  for (let y = 0; y < S; y++)
    for (let x = 0; x < S; x++) put(img, x, y, mix([118, 98, 70], [166, 142, 104], 0.3 + 0.55 * n(x, y)));
  for (let k = 0; k < 60; k++) {
    // chips: short pale strokes; shavings: little curls
    let x = r() * S,
      y = r() * S;
    const a = r() * Math.PI * 2,
      len = 2 + Math.floor(r() * 4),
      curl = r() < 0.4 ? 0.6 : 0;
    const c = r() < 0.5 ? [214, 186, 132] : [188, 154, 100];
    for (let i = 0; i < len; i++) {
      put(img, (Math.floor(x) + S) % S, (Math.floor(y) + S) % S, c);
      x += Math.cos(a + i * curl);
      y += Math.sin(a + i * curl);
    }
  }
  return img;
}
/** Fresh oak strakes along u, eight texels high: their seams caulked dark, a treenail every sixteen texels. Row 0 is a
 *  seam. Tileable. */
export function portHullArt(seed = 0x0a4c) {
  const img = image(S),
    grain = noiseField(seed, 4, S, S, 16),
    r = rng(seed + 1);
  const shades = Array.from({ length: S / 8 }, () => 0.7 + 0.3 * r());
  for (let y = 0; y < S; y++)
    for (let x = 0; x < S; x++) {
      const strake = Math.floor(y / 8);
      let c = mix([142, 104, 62], [196, 156, 102], (0.25 + 0.6 * grain(x, y)) * shades[strake]);
      if (y % 8 === 0) c = [44, 30, 18];
      else if ((x + strake * 7) % 16 === 3 && y % 8 === 4) c = [92, 64, 36];
      put(img, x, y, c);
    }
  return img;
}
/** Setts: rounded stones in staggered rows, dark joints between. Tileable. */
export function portCobbleArt(seed = 0xc0bb) {
  const img = image(S),
    r = rng(seed),
    n = noiseField(seed + 1, 16);
  for (let row = 0; row < S / 8; row++) {
    const shift = (row % 2) * 5,
      shades = Array.from({ length: S / 10 + 1 }, () => 0.3 + 0.6 * r());
    for (let y = row * 8; y < row * 8 + 8; y++)
      for (let x = 0; x < S; x++) {
        const k = Math.floor(((x + shift) % S) / 10),
          u = ((x + shift) % S) % 10,
          v = y - row * 8;
        const edge = u === 0 || v === 7 || (u === 9 && v === 0);
        let c = mix([84, 82, 78], [150, 146, 136], shades[k % shades.length] + 0.25 * (n(x, y) - 0.5));
        if (edge) c = [44, 42, 40];
        else if (u === 1 || v === 0) c = mix(c, [184, 180, 170], 0.3);
        put(img, x, y, c);
      }
  }
  return img;
}
/** A door: upright boards, two iron straps across with studs along them. Row 0 is its top. */
export function portDoorArt(seed = 0xd007) {
  const img = yardPlankArt(seed);
  for (let y = 0; y < S; y++) for (let x = 0; x < S; x++) put(img, x, y, mix(get(img, x, y), [40, 26, 16], 0.35));
  for (const sy of [12, 48])
    for (let x = 0; x < S; x++)
      for (let y = sy; y < sy + 4; y++) {
        put(img, x, y, mix(IRON_DARK, IRON_LIGHT, y === sy ? 0.6 : 0.2));
        if (x % 8 === 4 && y === sy + 1) {
          put(img, x, y, [150, 146, 142]);
          put(img, x + 1, y + 1, [20, 18, 18]);
        }
      }
  return img;
}
/** The crew hall's board: cork, and six bills pinned on it - paper, a dark line of writing on each, a pin at its top. */
export function portNoticesArt(seed = 0x0b11) {
  const W = 64,
    img = image(W),
    n = noiseField(seed, 16, W),
    r = rng(seed + 1);
  for (let y = 0; y < W; y++)
    for (let x = 0; x < W; x++) put(img, x, y, mix([122, 86, 52], [158, 118, 74], 0.3 + 0.6 * n(x, y)));
  const bills = [
    [4, 5, 16, 20],
    [24, 3, 18, 22],
    [45, 6, 15, 18],
    [6, 32, 18, 26],
    [28, 30, 16, 24],
    [47, 34, 13, 22],
  ];
  for (const [bx, by, bw, bh] of bills) {
    const paper = mix([214, 204, 176], [236, 230, 210], r());
    for (let y = by; y < by + bh; y++) for (let x = bx; x < bx + bw; x++) put(img, x, y, paper);
    for (let ly = by + 4; ly < by + bh - 2; ly += 3)
      for (let x = bx + 2; x < bx + bw - 2 - Math.floor(r() * 5); x++) put(img, x, ly, [58, 50, 44]);
    put(img, bx + Math.floor(bw / 2), by + 1, [170, 30, 26]);
  }
  return img;
}
/** Worn brass. Tileable. */
export function portBrassArt(seed = 0xb2a5) {
  const W = 32,
    img = image(W),
    n = noiseField(seed, 4, W);
  for (let y = 0; y < W; y++)
    for (let x = 0; x < W; x++) put(img, x, y, mix([132, 98, 34], [226, 186, 92], 0.25 + 0.7 * n(x, y)));
  return img;
}

// ── THE BEACON (BEACON-TOWER) ──────────────────────────────────────────────────────────────────────────────────
/** The beacon's fire, 32 across and 64 high, row 0 its tips: three tongues of flame swaying up from a bed across the
 *  picture's foot - the middle one the tallest - ragged at their edges; white-hot over the coals, yellow, orange, red at
 *  the tips; NOTHING round them (alpha 0: the mesh shader's cutout). */
export function portFlameArt(seed = 0xf1a3) {
  const W = 32,
    H = 64,
    img = image(W, H),
    rag = noiseField(seed, 8, W, H, 16);
  const tongues = [
    [0.5, 0.97, 0.34, 0],
    [0.27, 0.66, 0.22, 1.7],
    [0.74, 0.74, 0.23, 3.1],
  ]; // [middle, height, half-width at the root, sway's phase]
  for (let y = 0; y < H; y++)
    for (let x = 0; x < W; x++) {
      const u = (x + 0.5) / W,
        h = 1 - (y + 0.5) / H;
      let heat = -1;
      for (const [m, top, w, ph] of tongues) {
        if (h >= top) continue;
        const along = h / top,
          mid = m + 0.06 * Math.sin(along * 7 + ph) * along;
        const half = w * (1 - along) ** 0.8 * (0.85 + 0.3 * rag(x, y));
        const d = Math.abs(u - mid) / Math.max(1e-6, half);
        if (d < 1) heat = Math.max(heat, (1 - d) * (1 - 0.75 * along));
      }
      const i = (y * W + x) * 4;
      if (heat < 0) {
        img.colors[i + 3] = 0;
        continue;
      }
      const c =
        heat > 0.55
          ? mix([255, 214, 110], [255, 246, 214], (heat - 0.55) / 0.45)
          : heat > 0.25
            ? mix([246, 128, 34], [255, 214, 110], (heat - 0.25) / 0.3)
            : mix([196, 52, 18], [246, 128, 34], heat / 0.25);
      put(img, x, y, c);
    }
  return img;
}
/** The brazier's coals: black char, cracked through with glowing orange and here and there a yellow heart. Tileable. */
export function portEmbersArt(seed = 0xe3b1) {
  const W = 32,
    img = image(W),
    n = noiseField(seed, 4, W),
    fine = noiseField(seed + 1, 16, W);
  for (let y = 0; y < W; y++)
    for (let x = 0; x < W; x++) {
      const t = 0.55 * n(x, y) + 0.45 * fine(x, y);
      put(
        img,
        x,
        y,
        t < 0.5
          ? mix([22, 14, 12], [70, 22, 10], t / 0.5)
          : t < 0.72
            ? mix([150, 40, 12], [244, 124, 32], (t - 0.5) / 0.22)
            : mix([250, 150, 40], [255, 226, 140], (t - 0.72) / 0.28),
      );
    }
  return img;
}

/** A kitchen garden's greens: rosettes of leaves, each its own shade, lit at their middles, dark soil between. Tileable. */
export function portGreensArt(seed = 0x9e3a) {
  const img = image(S),
    rand = rng(seed),
    n = noiseField(seed + 1, 8),
    heads = Array.from({ length: 22 }, () => [rand() * S, rand() * S, 5 + rand() * 4, rand()]);
  const wrapD = (/** @type {number} */ delta) => Math.min(Math.abs(delta), S - Math.abs(delta));
  for (let y = 0; y < S; y++)
    for (let x = 0; x < S; x++) {
      let best = null,
        nearest = Infinity;
      for (const head of heads) {
        const dx = wrapD(x - head[0]),
          dy = wrapD(y - head[1]),
          dist = Math.sqrt(dx * dx + dy * dy) / head[2];
        if (dist < nearest) {
          nearest = dist;
          best = head;
        }
      }
      const soil = mix([44, 32, 22], [74, 56, 38], n(x, y));
      if (!best || nearest > 1) put(img, x, y, soil);
      else {
        const vein = Math.abs(Math.sin(Math.atan2(y - best[1], x - best[0]) * 5)) < 0.18;
        put(img, x, y, mix([40, 92, 34], [132, 186, 92], (1 - nearest) * 0.7 + 0.3 * best[3] - (vein ? 0.25 : 0)));
      }
    }
  return img;
}
/** A fisher's net: diamond meshes of tarred twine, knotted where they cross, nothing between - a cutout (PORT_HOW). */
export function portNetArt() {
  const side = 32,
    img = image(side);
  for (let y = 0; y < side; y++)
    for (let x = 0; x < side; x++) {
      const a = (x + y) % 8,
        b = (x - y + side) % 8;
      if (a === 0 || b === 0)
        put(
          img,
          x,
          y,
          a === 0 && b === 0 ? [40, 30, 20] : mix([70, 54, 34], [128, 102, 66], ((x * 7 + y * 3) % 5) / 5),
        );
    }
  return img;
}
/** SIGNAL FLAGS, four to a sheet, each a quarter (BUNTING_FLAGS): a red flag with a white saltire, a blue one with a
 *  yellow band, a yellow and black chequer, a white one bordered red - wool bunting, its weave in the light. */
export function portBuntingArt(seed = 0xb7f1) {
  const img = image(S),
    weave = noiseField(seed, 16),
    half = S / 2;
  const red = [168, 36, 30],
    white = [222, 216, 200],
    blue = [36, 58, 132],
    yellow = [212, 172, 44],
    black = [30, 28, 26];
  for (let y = 0; y < S; y++)
    for (let x = 0; x < S; x++) {
      const across = x % half,
        down = y % half,
        flag = (y < half ? 0 : 2) + (x < half ? 0 : 1);
      let colour;
      if (flag === 0) colour = Math.abs(across - down) < 3 || Math.abs(across + down - half + 1) < 3 ? white : red;
      else if (flag === 1) colour = down > half / 3 && down < (2 * half) / 3 ? yellow : blue;
      else if (flag === 2) colour = (Math.floor(across / 8) + Math.floor(down / 8)) % 2 ? black : yellow;
      else colour = across < 4 || down < 4 || across >= half - 4 || down >= half - 4 ? red : white;
      const lit = 0.86 + 0.14 * weave(x, y) + ((x + y) % 2) * 0.03;
      put(
        img,
        x,
        y,
        colour.map((channel) => Math.min(255, Math.round(channel * lit))),
      );
    }
  return img;
}
/** Which quarter of the bunting each flag is: [u0, v0, u1, v1]. */
export const BUNTING_FLAGS = Object.freeze({
  saltire: Object.freeze([0, 0, 0.5, 0.5]),
  band: Object.freeze([0.5, 0, 1, 0.5]),
  chequer: Object.freeze([0, 0.5, 0.5, 1]),
  border: Object.freeze([0.5, 0.5, 1, 1]),
});
/** Sea-washed stone: the ashlar's courses, its blocks darkened by the spray, green weed and lichen over them in patches
 *  and a crust of salt here and there. Tileable. */
export function portSeaStoneArt(seed = 0x5e45) {
  const img = portStoneArt(seed, { light: [132, 132, 126], dark: [74, 76, 72], mortar: [52, 54, 50] }),
    weed = noiseField(seed + 2, 6),
    fine = noiseField(seed + 3, 24),
    rand = rng(seed + 4);
  for (let y = 0; y < S; y++)
    for (let x = 0; x < S; x++) {
      const pixel = get(img, x, y),
        w = weed(x, y) + 0.3 * (fine(x, y) - 0.5);
      if (w > 0.62) put(img, x, y, mix(pixel, [62, 84, 46], Math.min(1, (w - 0.62) * 4)));
      else if (w < 0.22) put(img, x, y, mix(pixel, [46, 42, 36], 0.35));
      if (rand() < 0.012) put(img, x, y, [214, 214, 206]);
    }
  return img;
}

// ── THE SIGNBOARDS ───────────────────────────────────────────────────────────────────────────────────────────────
const PAINT = [232, 214, 166];
/** The SHIPS board's anchor: a ring at its head, its shank, a stock across under the ring, and two flukes curving up
 *  from its crown - iron lit along its upper left, a painted cream edge so it reads on the dark board. */
function paintAnchor(img) {
  const cx = SIGN_EMBLEM / 2 + 4,
    top = 10,
    bottom = SIGN_ART_H - 14;
  const iron = (x, y) => {
    const dx = x - cx;
    if (Math.abs(Math.hypot(dx, y - (top + 5)) - 5) < 1.7) return true; // the ring
    if (Math.abs(dx) <= 2 && y >= top + 9 && y <= bottom) return true; // the shank
    if (Math.abs(y - (top + 15)) <= 1.6 && Math.abs(dx) <= 15) return true; // the stock
    const ay = bottom - y,
      arm = Math.hypot(dx, (y - (bottom - 22)) * 1.05);
    if (ay >= -2 && ay <= 16 && Math.abs(arm - 22) < 2.2) return true; // the crown's arms
    for (const s of [-1, 1])
      if (Math.abs(dx - s * 20) <= 3 - Math.abs(y - (bottom - 13)) / 3 && y >= bottom - 19 && y <= bottom - 8)
        return true; // the flukes' palms
    return false;
  };
  for (let y = 0; y < SIGN_ART_H; y++)
    for (let x = 0; x < SIGN_EMBLEM + 8; x++) {
      if (iron(x, y)) continue;
      if (iron(x - 1, y) || iron(x + 1, y) || iron(x, y - 1) || iron(x, y + 1)) put(img, x, y, PAINT);
    }
  for (let y = 0; y < SIGN_ART_H; y++)
    for (let x = 0; x < SIGN_EMBLEM + 8; x++) {
      if (iron(x, y))
        put(img, x, y, mix(IRON_LIGHT, IRON_DARK, 0.3 + 0.5 * ((x - cx + y - top) / (2 * SIGN_ART_H) + 0.5)));
    }
}
/** The CREW board's coil of rope: rings of hemp round a dark middle, a tail hanging from it. */
function paintCoil(img) {
  const cx = SIGN_EMBLEM / 2 + 4,
    cy = SIGN_ART_H / 2;
  for (let y = 0; y < SIGN_ART_H; y++)
    for (let x = 0; x < SIGN_EMBLEM + 8; x++) {
      const d = Math.hypot(x - cx, y - cy);
      if (d > 31 || d < 7) continue;
      const ring = Math.floor(d / 6),
        t = (d % 6) / 6;
      put(img, x, y, mix([110, 82, 44], [214, 176, 112], (ring % 2 ? 0.3 : 0.6) * Math.sin(t * Math.PI) + 0.25));
    }
  for (let y = cy + 28; y < SIGN_ART_H - 6; y++)
    for (let x = cx + 20; x < cx + 25; x++) put(img, x, y, mix([110, 82, 44], [214, 176, 112], ((x + y) % 5) / 5));
}
/** A port signboard: the yards' board (merchantYardArt.js board), its emblem and its word (systems/portPlaces.js
 *  PORT_PLACES `sign`): the shipyard's anchor and SHIPS, the crew hall's coil and CREW. Row 0 is the board's top. */
export function portSignArt(place) {
  const crew = place === 'crewhall';
  const img = board(crew ? 0x51b3 : 0x51b1);
  if (crew) paintCoil(img);
  else paintAnchor(img);
  paintWord(img, PORT_PLACES[crew ? 'crewhall' : 'shipyard'].sign);
  return img;
}

// ── THE HARBOUR QUARTER'S PICTURES ────────────────────────────────────────────────────────────────────────────────
/** The harbour's two boards: each its word and the texels between its letters (CHANDLER set close to fit). */
export const HARBOUR_SIGNS = Object.freeze({
  tavern: Object.freeze({ word: 'TAVERN', gap: SIGN_LETTER_SCALE }),
  chandlery: Object.freeze({ word: 'CHANDLER', gap: 2 }),
});
/** Letters the yards' painter has not drawn (merchantYardArt.js SIGN_GLYPHS), in the same hand. */
export const HARBOUR_GLYPHS = Object.freeze({
  V: Object.freeze(['#...#', '#...#', '#...#', '#...#', '.#.#.', '.#.#.', '..#..']),
});
const WORD_SHADOW = [26, 16, 10];
const WOOD_LIGHT = [168, 120, 70];
const WOOD_SHADE = [112, 76, 42];
/** A board's word in the yards' letters, `gap` texels between them, centred right of the emblem; its shadow a texel
 *  down and right. */
function paintBoardWord(img, word, gap) {
  const scale = SIGN_LETTER_SCALE,
    advance = SIGN_GLYPH_W * scale + gap,
    left = SIGN_EMBLEM + Math.round((img.width - SIGN_EMBLEM - 8 - (word.length * advance - gap)) / 2),
    top = Math.round((img.height - SIGN_GLYPH_H * scale) / 2);
  const cells = [];
  [...word].forEach((letter, k) => {
    const glyph = signGlyph(letter) ?? HARBOUR_GLYPHS[letter];
    for (let row = 0; row < SIGN_GLYPH_H; row++)
      for (let col = 0; col < SIGN_GLYPH_W; col++)
        if (glyph?.[row][col] === '#')
          for (let dy = 0; dy < scale; dy++)
            for (let dx = 0; dx < scale; dx++)
              cells.push([left + k * advance + col * scale + dx, top + row * scale + dy]);
  });
  for (const [x, y] of cells) put(img, x + 1, y + 1, WORD_SHADOW);
  for (const [x, y] of cells) put(img, x, y, PAINT);
}
/** An emblem from its parts' tests and their colours: a painted cream edge round them all, then each part filled. */
function paintEmblem(img, parts) {
  const any = (x, y) => parts.some(([inside]) => inside(x, y));
  for (let y = 0; y < SIGN_ART_H; y++)
    for (let x = 0; x < SIGN_EMBLEM + 8; x++) {
      if (any(x, y)) continue;
      if (any(x - 1, y) || any(x + 1, y) || any(x, y - 1) || any(x, y + 1)) put(img, x, y, PAINT);
    }
  for (let y = 0; y < SIGN_ART_H; y++)
    for (let x = 0; x < SIGN_EMBLEM + 8; x++) {
      const part = parts.find(([inside]) => inside(x, y));
      if (part) put(img, x, y, part[1](x, y));
    }
}
/** The TAVERN board's tankard: wooden staves in two iron hoops, its handle, a head of foam spilling over its rim. */
function paintTankard(img) {
  const left = 22,
    right = 52,
    rim = 36,
    foot = 82;
  const heads = [
    [26, 33, 6],
    [34, 28, 8],
    [44, 29, 8],
    [51, 34, 5],
    [36, 35, 7],
    [53, 41, 3],
  ];
  const foam = (x, y) => heads.some(([headX, headY, size]) => Math.hypot(x - headX, y - headY) <= size);
  const hoop = (y) => (y >= 42 && y <= 45) || (y >= 74 && y <= 77);
  const body = (x, y) => x >= left && x <= right && y >= rim && y <= foot;
  const handle = (x, y) => {
    const dist = Math.hypot((x - right) * 1.1, y - 58);
    return x > right && dist >= 8 && dist <= 14;
  };
  paintEmblem(img, [
    [foam, (x, y) => mix([228, 216, 186], [255, 250, 236], ((x * 7 + y * 3) % 5) / 6 + 0.2)],
    [
      body,
      (x, y) =>
        hoop(y)
          ? mix(IRON_LIGHT, IRON_DARK, (y % 4) / 4)
          : (x - left) % 6 === 0
            ? WOOD_SHADE
            : mix(WOOD_LIGHT, WOOD_SHADE, ((x - left) / (right - left)) * 0.6 + 0.1),
    ],
    [handle, (x, y) => mix(WOOD_LIGHT, WOOD_SHADE, (y - 44) / 28)],
  ]);
}
/** The CHANDLER board's tackle block: its wooden shell round a sheave on a brass pin, an iron eye over it and a hook
 *  under it, the rope's two parts running down from the sheave. */
function paintBlock(img) {
  const midX = 44,
    midY = 44;
  const shell = (x, y) => ((x - midX) / 16) ** 2 + ((y - midY) / 21) ** 2 <= 1;
  const sheave = (x, y) => Math.hypot(x - midX, y - midY + 3) <= 9;
  const pin = (x, y) => Math.hypot(x - midX, y - midY + 3) <= 2.5;
  const eye = (x, y) => {
    const dist = Math.hypot(x - midX, y - 17);
    return dist >= 3.5 && dist <= 7 && y <= 22;
  };
  const hook = (x, y) => {
    if (Math.abs(x - midX) <= 2 && y >= 64 && y <= 77) return true;
    const dist = Math.hypot(x - midX + 7, y - 77);
    return dist >= 5 && dist <= 9 && y >= 77;
  };
  const rope = (x, y) => (Math.abs(x - midX + 11) <= 2 || Math.abs(x - midX - 11) <= 2) && y >= 50 && y <= 88;
  paintEmblem(img, [
    [pin, () => [222, 186, 96]],
    [sheave, (x, y) => mix([60, 40, 26], [96, 66, 40], ((x + y) % 4) / 4)],
    [rope, (x, y) => mix([118, 92, 54], [214, 176, 112], ((x + y) % 5) / 5)],
    [shell, (x, y) => mix(WOOD_LIGHT, WOOD_SHADE, ((x - midX) / 16 + (y - midY) / 21) * 0.4 + 0.45)],
    [eye, () => IRON_LIGHT],
    [hook, (x, y) => mix(IRON_LIGHT, IRON_DARK, (y - 64) / 26)],
  ]);
}
/** A harbour board: the yards' board, its emblem (the tavern's tankard, the chandler's block) and its word. Row 0 is
 *  the board's top. */
export function portHarbourSignArt(place) {
  const tavern = place === 'tavern',
    img = board(tavern ? 0x51b5 : 0x51b7),
    sign = HARBOUR_SIGNS[tavern ? 'tavern' : 'chandlery'];
  if (tavern) paintTankard(img);
  else paintBlock(img);
  paintBoardWord(img, sign.word, sign.gap);
  return img;
}
/** Fish laid on wet boards, for a market's tables and crates and a drying rack: dark grey boards glistening with wet,
 *  and silver-grey fish across them each at its own angle - a dark back, a pale belly, a tail, an eye. Tileable. */
export function portFishArt(seed = 0xf154) {
  const size = YARD_ART_SIZE,
    img = image(size),
    rand = rng(seed),
    grain = noiseField(seed + 1, 4, size, size, 16);
  const shades = Array.from({ length: size / 16 }, () => 0.7 + 0.3 * rand());
  for (let y = 0; y < size; y++)
    for (let x = 0; x < size; x++) {
      let colour = mix([50, 46, 42], [94, 88, 80], (0.3 + 0.55 * grain(x, y)) * shades[Math.floor(y / 16)]);
      if (y % 16 === 0) colour = [26, 24, 22];
      else if (rand() < 0.025) colour = mix(colour, [176, 184, 188], 0.55);
      put(img, x, y, colour);
    }
  const wrap = (delta) => ((((delta + size / 2) % size) + size) % size) - size / 2;
  const fish = Array.from({ length: 6 }, (_, k) => ({
    at: [(k % 2) * 32 + 16 + (rand() - 0.5) * 8, Math.floor(k / 2) * 21.3 + 10 + (rand() - 0.5) * 5],
    ang: (k % 2 ? Math.PI : 0) + (rand() - 0.5) * 0.7,
    len: 24 + rand() * 6,
    tone: rand(),
  }));
  for (let y = 0; y < size; y++)
    for (let x = 0; x < size; x++)
      for (const one of fish) {
        const dx = wrap(x - one.at[0]),
          dy = wrap(y - one.at[1]),
          half = one.len / 2;
        const along = dx * Math.cos(one.ang) + dy * Math.sin(one.ang),
          across = -dx * Math.sin(one.ang) + dy * Math.cos(one.ang);
        const reach = Math.max(0, 1 - (along / (half * 0.8)) ** 2),
          width = half * 0.3 * Math.sqrt(reach);
        const inBody = Math.abs(along) < half * 0.8 && Math.abs(across) <= width,
          inTail = along <= -half * 0.72 && along >= -half && Math.abs(across) <= (-along - half * 0.72) * 1.1 + 0.6;
        if (!inBody && !inTail) continue;
        const side = inBody ? across / Math.max(1, width) : 0;
        let colour = mix([62, 78, 92], [206, 212, 214], 0.5 + side * 0.5 + 0.15 * one.tone);
        if (inTail) colour = mix([60, 70, 80], [140, 150, 156], one.tone);
        else if (Math.abs(across + width * 0.2) < 0.5) colour = mix(colour, [40, 46, 54], 0.5);
        if (Math.hypot(along - half * 0.6, across + width * 0.15) < 1.4) colour = [18, 18, 22];
        else if (Math.abs(along - half * 0.48) < 0.6 && inBody) colour = mix(colour, [90, 60, 60], 0.5);
        put(img, x, y, colour);
      }
  return img;
}
/** Thatch: combed straw in courses eight texels deep, each strand its own shade, weathered grey-gold, the course over
 *  it casting a line of shadow at its foot and the reeds' butt ends showing there. Tileable. */
export function portThatchArt(seed = 0x7a7c) {
  const size = YARD_ART_SIZE,
    img = image(size),
    rand = rng(seed),
    blot = noiseField(seed + 1, 4);
  const strands = Array.from({ length: size }, () => rand());
  for (let y = 0; y < size; y++)
    for (let x = 0; x < size; x++) {
      const course = Math.floor(y / 8),
        within = y % 8,
        strand = strands[(x + course * 5 + Math.floor(within / 3)) % size];
      let colour = mix([92, 80, 58], [170, 148, 104], 0.2 + 0.5 * strand + 0.3 * (blot(x, y) - 0.5) + within * 0.025);
      if (within === 7) colour = mix(colour, [46, 38, 28], 0.6);
      else if (within === 6 && strand > 0.7) colour = mix(colour, [204, 184, 132], 0.5);
      put(img, x, y, colour);
    }
  return img;
}

/** Each picture of the port's own and its painter, in record order - painted one at a time (scenes/portHost.js paints a
 *  few a frame: the twenty-six at once were a frame's ~60 ms at the first port stood, AUDIT SHIPYARDS L5-5).
 *  @type {ReadonlyArray<readonly [number, () => any]>} */
export const PORT_PAINTERS = Object.freeze([
  [PORT_REC.wood, () => yardWoodArt()],
  [PORT_REC.plank, () => yardPlankArt()],
  [PORT_REC.shingle, () => yardShingleArt()],
  [PORT_REC.hay, () => yardHayArt()],
  [PORT_REC.dirt, () => yardDirtArt()],
  [PORT_REC.gravel, () => yardGravelArt()],
  [PORT_REC.water, () => yardWaterArt()],
  [PORT_REC.iron, () => yardIronArt()],
  [PORT_REC.stone, () => portStoneArt()],
  [PORT_REC.whitewash, () => portWhitewashArt()],
  [PORT_REC.slate, () => portSlateArt()],
  [PORT_REC.glass, () => portGlassArt()],
  [PORT_REC.window, () => portWindowArt()],
  [PORT_REC.rope, () => portRopeArt()],
  [PORT_REC.canvas, () => portCanvasArt()],
  [PORT_REC.tar, () => portTarArt()],
  [PORT_REC.sawdust, () => portSawdustArt()],
  [PORT_REC.hull, () => portHullArt()],
  [PORT_REC.cobble, () => portCobbleArt()],
  [PORT_REC.door, () => portDoorArt()],
  [PORT_REC.notices, () => portNoticesArt()],
  [PORT_REC.brass, () => portBrassArt()],
  [PORT_REC.signShips, () => portSignArt('shipyard')],
  [PORT_REC.signCrew, () => portSignArt('crewhall')],
  [PORT_REC.flame, () => portFlameArt()],
  [PORT_REC.embers, () => portEmbersArt()],
  [PORT_REC.greens, () => portGreensArt()],
  [PORT_REC.net, () => portNetArt()],
  [PORT_REC.seaStone, () => portSeaStoneArt()],
  [PORT_REC.bunting, () => portBuntingArt()],
  [PORT_REC.signTavern, () => portHarbourSignArt('tavern')],
  [PORT_REC.signChandler, () => portHarbourSignArt('chandlery')],
  [PORT_REC.fish, () => portFishArt()],
  [PORT_REC.thatch, () => portThatchArt()],
]);
/** BEACON-TOWER: HOW A PICTURE IS UPLOADED where it is not as the rest - the flame a CUTOUT (renderer.uploadTexture's
 *  `cutout`: a texel under half alpha is a hole), and the fire's two their OWN LIGHT (renderer.uploadEmissionTexture,
 *  `white`: the picture is its own emission, as the gate's fires and the realm's lights are - lit at any hour, by
 *  nothing else's light). By record. */
export const PORT_HOW = Object.freeze({
  [PORT_REC.flame]: Object.freeze({ cutout: true, glows: true }),
  [PORT_REC.embers]: Object.freeze({ cutout: false, glows: true }),
  [PORT_REC.net]: Object.freeze({ cutout: true, glows: false }),
});
/** Every picture the port's two wear, by record - what a host uploads under PORT_ARCHIVE before it draws. */
export const portArt = () => PORT_PAINTERS.map(([rec, paint]) => [rec, paint()]);
