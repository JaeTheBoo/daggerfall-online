// @ts-check
// The small pictures procThings.js puts on things: the goods on a shop's shelves, a pinned notice's writing, a shop
// sign's wares, a banner's beasts and an organ's keys and pipes. Each is drawn from a few shapes - ellipses, strokes
// and polygons - in texel units on a Surface, in the parts the record names; the light comes later.
import { fbm, speckle, stream, smooth } from '../procNoise.js';
import { box, ellipse, stroke, polygon } from '../procSurface.js';

/** @typedef {import('../procSurface.js').Surface} Surface */

/** A good's shape on a shelf, its foot at (x, foot) with `room` texels of height above it: each answers its width. */
const GOODS = {
  book(surf, mat, x, foot, room, rng) {
    const wide = 2 + rng.int(2),
      tall = room * rng.range(0.6, 0.9);
    box(x, foot - tall, x + wide, foot, (px, py, relU) =>
      surf.put(px, py, { mat, tone: 0.5 + Math.sin(relU * Math.PI) * 0.2 - (Math.abs(py - (foot - tall * 0.8)) < 0.6 ? 0.25 : 0), height: 1 + Math.sin(relU * Math.PI) }),
    );
    return wide + (rng.next() < 0.15 ? 1 : 0);
  },
  bottle(surf, mat, x, foot, room) {
    const tall = room * 0.7,
      rad = Math.max(1.6, room * 0.1);
    ellipse(x + rad, foot - tall * 0.3, rad, tall * 0.3, (px, py, relU, relV) => surf.put(px, py, { mat, tone: 0.55 - relU * 0.25 - relV * 0.1, height: 2 }));
    box(x + rad - 0.6, foot - tall, x + rad + 0.6, foot - tall * 0.5, (px, py) => surf.put(px, py, { mat, tone: 0.5, height: 2 }));
    return rad * 2 + 1.5;
  },
  jar(surf, mat, x, foot, room) {
    const rad = room * 0.25;
    ellipse(x + rad, foot - rad, rad, rad, (px, py, relU, relV) => surf.put(px, py, { mat, tone: 0.55 - relU * 0.25 - relV * 0.15, height: 2 + (1 - relU * relU) }));
    return rad * 2 + 1.5;
  },
  sack(surf, mat, x, foot, room) {
    const rad = room * 0.4;
    ellipse(x + rad, foot - rad * 0.9, rad, rad * 0.9, (px, py, relU, relV) => surf.put(px, py, { mat, tone: 0.55 - relU * 0.2 - relV * 0.2, height: 2 + (1 - relU * relU - relV * relV) * 2 }));
    return rad * 2;
  },
  skull(surf, mat, x, foot, room, rng, dark) {
    const rad = Math.min(4, room * 0.3);
    ellipse(x + rad, foot - rad, rad, rad, (px, py, relU, relV) => surf.put(px, py, { mat, tone: 0.7 - relU * 0.2 - relV * 0.1, height: 2.5 }));
    for (const side of [-1, 1]) ellipse(x + rad + side * rad * 0.4, foot - rad * 1.1, 0.7, 0.8, (px, py) => surf.put(px, py, { mat: dark, tone: 0.1, height: 1 }));
    return rad * 2 + 1.5;
  },
  scroll(surf, mat, x, foot) {
    box(x, foot - 3, x + 8, foot, (px, py, relU, relV) => surf.put(px, py, { mat, tone: 0.65 - Math.abs(relV - 0.4) * 0.5, height: 2 }));
    return 9;
  },
  helm(surf, mat, x, foot, room) {
    const rad = room * 0.3;
    ellipse(x + rad, foot, rad, rad * 1.2, (px, py, relU, relV) => py < foot && surf.put(px, py, { mat, tone: 0.6 - relU * 0.25 - relV * 0.1 + (Math.abs(relU) < 0.12 ? 0.2 : 0), height: 3 }));
    return rad * 2 + 2;
  },
  blade(surf, mat, x, foot, room) {
    const wide = Math.max(1.6, room * 0.08);
    stroke(x + wide, foot - 1, x + wide * 2, foot - room * 0.9, wide, wide * 0.5, (px, py, relU) => surf.put(px, py, { mat, tone: 0.7 - relU * 0.2, height: 3 }));
    stroke(x, foot - room * 0.25, x + wide * 3, foot - room * 0.28, wide * 0.8, wide * 0.8, (px, py) => surf.put(px, py, { mat, tone: 0.45, height: 3.2 }));
    return wide * 4;
  },
  hat(surf, mat, x, foot, room) {
    const rad = room * 0.28;
    box(x, foot - 1.5, x + rad * 2 + 3, foot, (px, py) => surf.put(px, py, { mat, tone: 0.45, height: 2 }));
    ellipse(x + rad + 1.5, foot - 1.5, rad, rad, (px, py, relU) => py < foot - 1.5 && surf.put(px, py, { mat, tone: 0.55 - relU * 0.2, height: 2.5 }));
    return rad * 2 + 4;
  },
  barrel(surf, mat, x, foot, room) {
    const wide = room * 0.55,
      tall = room * 0.85;
    box(x, foot - tall, x + wide, foot, (px, py, relU, relV) =>
      surf.put(px, py, { mat, tone: 0.55 + Math.sin(relU * Math.PI) * 0.2 - (Math.abs(relV - 0.2) < 0.06 || Math.abs(relV - 0.8) < 0.06 ? 0.35 : 0), height: 2 + Math.sin(relU * Math.PI) * 2 }),
    );
    return wide + 1.5;
  },
  tool(surf, mat, x, foot, room) {
    const wide = Math.max(3, room * 0.15);
    box(x + wide / 2 - 0.6, foot - room * 0.95, x + wide / 2 + 0.6, foot - room * 0.3, (px, py) => surf.put(px, py, { mat, tone: 0.55, height: 2 }));
    polygon(
      [
        [x, foot],
        [x + wide, foot],
        [x + wide * 0.7, foot - room * 0.3],
        [x + wide * 0.3, foot - room * 0.3],
      ],
      (px, py) => surf.put(px, py, { mat, tone: 0.45, height: 2 }),
    );
    return wide + 1;
  },
  herbs(surf, mat, x, foot, room, rng) {
    for (let k = 0; k < 5; k++) {
      const tone = 0.55 + rng.range(-0.1, 0.1);
      ellipse(x + 2 + rng.range(-2, 2), foot - room * rng.range(0.15, 0.6), 1.6, 1.3, (px, py, relU, relV) => surf.put(px, py, { mat, tone: tone - relV * 0.2, height: 2 }));
    }
    return 6;
  },
};

/**
 * Shelves of wares: a frame of `mats.wood` round `rows` shelves over the dark back (`mats.back`), each lined with goods
 * of the kinds `goods` names (book, bottle, jar, sack, skull, scroll, helm, blade, hat, barrel, tool, herbs), each in
 * one of the parts `colours` names for its kind (`{ book: ['red', 'green'] }`; the wood where it names none).
 */
export function wares(surf, mats, opts) {
  const seed = opts.seed ?? 631;
  const rng = stream(seed);
  const w = surf.w,
    tall = surf.h;
  const side = opts.side ?? 4,
    board = opts.board ?? 3;
  const rows = opts.rows ?? 4;
  const rowH = (tall - board) / rows;
  surf.each((x, y, i) => {
    surf.mat[i] = mats.back;
    surf.tone[i] = 0.4 + (fbm(seed, x, y, w, tall, { cells: 6, octaves: 3 }) - 0.5) * 0.4;
    surf.height[i] = -2;
  });
  for (let k = 0; k < rows; k++) {
    const foot = (k + 1) * rowH;
    let x = side + 1 + rng.next() * 2;
    while (x < w - side - 4) {
      const kind = rng.pick(opts.goods);
      const mat = mats[rng.pick((opts.colours ?? {})[kind] ?? ['wood'])] ?? mats.wood;
      x += GOODS[kind](surf, mat, x, foot, rowH - board, rng, mats.back) + (rng.next() < 0.2 ? 2 : 0.5);
    }
    box(0, foot, w, foot + board, (px, py, relU, relV) => surf.put(px, py, { mat: mats.wood, tone: 0.65 - relV * 0.35, height: 3 }));
  }
  box(0, 0, w, board, (px, py, relU, relV) => surf.put(px, py, { mat: mats.wood, tone: 0.55 - relV * 0.3, height: 3 }));
  for (const x0 of [0, w - side]) box(x0, 0, x0 + side, tall, (px, py, relU) => surf.put(px, py, { mat: mats.wood, tone: 0.5 + Math.sin(relU * Math.PI) * 0.15, height: 4 }));
}

/**
 * A parchment notice pinned on the dark (`mats.back`): a sheet of `mats.paper` `margin` texels in from the edge, its
 * corners curled, browned to `mats.edge` `rim` texels in, lines of writing in `mats.ink` across it `pitch` apart.
 */
export function notice(surf, mats, opts) {
  const seed = opts.seed ?? 641;
  const w = surf.w,
    tall = surf.h;
  const margin = opts.margin ?? 4;
  const rng = stream(seed);
  surf.each((x, y, i) => {
    const dx = Math.min(x + 0.5 - margin, w - margin - x - 0.5),
      dy = Math.min(y + 0.5 - margin, tall - margin - y - 0.5);
    const curled = dx < 6 && dy < 6 && Math.hypot(6 - dx, 6 - dy) > 6.5;
    if (dx < 0 || dy < 0 || curled) {
      surf.mat[i] = mats.back;
      surf.tone[i] = 0.4 + speckle(seed, x, y) * 0.1;
      surf.height[i] = -1;
      return;
    }
    // the sheet browns toward its edges, `rim` texels in, worn ragged
    const toEdge = Math.min(dx, dy) + (fbm(seed + 2, x, y, w, tall, { cells: 8, octaves: 2 }) - 0.5) * 4;
    surf.mat[i] = toEdge < (opts.rim ?? 0) ? (mats.edge ?? mats.paper) : mats.paper;
    surf.tone[i] = 0.4 + (fbm(seed, x, y, w, tall, { cells: 4, octaves: 4 }) - 0.5) * 0.5 + smooth(0, 4, toEdge) * 0.2;
    surf.height[i] = 1 + (dx < 6 && dy < 6 ? (6 - Math.min(dx, dy)) * 0.3 : 0);
  });
  for (let y = margin + 8; y < tall - margin - 6; y += opts.pitch ?? 5) {
    let x = margin + 6 + rng.next() * 2;
    while (x < w - margin - 8) {
      const word = 2 + rng.int(6);
      const tone = 0.3 + rng.next() * 0.3;
      box(x, y, Math.min(x + word, w - margin - 6), y + 1.5, (px, py) => surf.put(px, py, { mat: mats.ink, tone, height: 0.8 }));
      x += word + 2;
    }
  }
}
