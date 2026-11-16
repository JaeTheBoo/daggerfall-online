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
    // a sack slumped on its foot, its neck tied at the top
    const rad = room * 0.45;
    ellipse(x + rad, foot - rad * 0.75, rad, rad * 0.75, (px, py, relU, relV) => surf.put(px, py, { mat, tone: 0.55 - relU * 0.2 - relV * 0.2 + speckle(9, px, py) * 0.1, height: 2 + (1 - relU * relU - relV * relV) * 2 }));
    polygon(
      [
        [x + rad * 0.55, foot - rad * 1.35],
        [x + rad * 1.45, foot - rad * 1.35],
        [x + rad * 1.1, foot - rad * 1.6],
        [x + rad * 1.2, foot - rad * 1.75],
        [x + rad * 0.85, foot - rad * 1.7],
        [x + rad * 0.9, foot - rad * 1.6],
      ],
      (px, py) => surf.put(px, py, { mat, tone: 0.5, height: 3 }),
    );
    return rad * 1.7;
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
  broom(surf, mat, x, foot, room) {
    // leant against the back: its handle up to the shelf above, its straw fanned out at its foot
    const wide = Math.max(5, room * 0.22);
    stroke(x + wide * 0.95, foot - room * 0.97, x + wide * 0.5, foot - room * 0.38, 1.3, 1.1, (px, py) => surf.put(px, py, { mat, tone: 0.4, height: 2.5 }));
    polygon(
      [
        [x, foot],
        [x + wide, foot],
        [x + wide * 0.62, foot - room * 0.4],
        [x + wide * 0.38, foot - room * 0.4],
      ],
      (px, py) => surf.put(px, py, { mat, tone: 0.62 - (((px - x) * 1.7) % 1) * 0.25 + speckle(7, px, py) * 0.08, height: 2 }),
    );
    return wide + 1.5;
  },
  pan(surf, mat, x, foot, room) {
    // hung by its handle: a dark round pan, its rim catching the light
    const rad = Math.max(3, room * 0.17);
    stroke(x + rad, foot - room * 0.95, x + rad, foot - room * 0.45, 1.4, 1.4, (px, py) => surf.put(px, py, { mat, tone: 0.45, height: 2.5 }));
    ellipse(x + rad, foot - room * 0.45 + rad * 0.2, rad, rad * 1.1, (px, py, relU, relV) =>
      surf.put(px, py, { mat, tone: Math.hypot(relU, relV) > 0.8 ? 0.6 : 0.25 - relV * 0.08, height: 2.6 }),
    );
    return rad * 2 + 2;
  },
  ladle(surf, mat, x, foot, room) {
    stroke(x + 1.5, foot - room * 0.95, x + 1.5, foot - room * 0.35, 1.1, 1.1, (px, py) => surf.put(px, py, { mat, tone: 0.5, height: 2.4 }));
    ellipse(x + 1.5, foot - room * 0.3, 2.2, 1.8, (px, py, relU, relV) => surf.put(px, py, { mat, tone: 0.55 - relV * 0.2, height: 2.6 }));
    return 5;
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
 * of the kinds `goods` names (book, bottle, jar, sack, skull, scroll, helm, blade, hat, barrel, tool, broom, pan, ladle,
 * herbs), each in one of the parts `colours` names for its kind (`{ book: ['red', 'green'] }`; the wood where it names
 * none). `heights` shares the height among the rows; with `lineup` each row stands its goods once, in order, spread
 * across it, as tall as its share `fill` of the row, and each kind takes its colours in turn.
 */
export function wares(surf, mats, opts) {
  const seed = opts.seed ?? 631;
  const rng = stream(seed);
  const w = surf.w,
    tall = surf.h;
  const side = opts.side ?? 4,
    board = opts.board ?? 3;
  const rows = opts.rows ?? 4;
  const shares = opts.heights ?? Array.from({ length: rows }, () => 1 / rows);
  const feet = shares.map((_, k) => board + shares.slice(0, k + 1).reduce((sum, share) => sum + share, 0) * (tall - board));
  surf.each((x, y, i) => {
    surf.mat[i] = mats.back;
    surf.tone[i] = 0.4 + (fbm(seed, x, y, w, tall, { cells: 6, octaves: 3 }) - 0.5) * 0.4;
    surf.height[i] = -2;
  });
  const turns = new Map();
  for (let k = 0; k < rows; k++) {
    const foot = feet[k],
      rowH = foot - (k ? feet[k - 1] : board) + board;
    if (opts.lineup) {
      const line = opts.goods[Math.min(k, opts.goods.length - 1)];
      const step = (w - side * 2 - 2) / line.length;
      line.forEach((kind, at) => {
        const own = (opts.colours ?? {})[kind] ?? ['wood'];
        const turn = turns.get(kind) ?? 0;
        turns.set(kind, turn + 1);
        const room = (rowH - board) * (opts.fill?.[k] ?? 1);
        GOODS[kind](surf, mats[own[turn % own.length]] ?? mats.wood, side + 1 + at * step + rng.next(), foot, room, rng, mats.back);
      });
      box(0, foot, w, foot + board, (px, py, relU, relV) => surf.put(px, py, { mat: mats.wood, tone: 0.65 - relV * 0.35, height: 3 }));
      continue;
    }
    let x = side + 1 + rng.next() * 2;
    while (x < w - side - 4) {
      // a shelf may name its own goods, row by row from the top
      const kind = rng.pick(Array.isArray(opts.goods[0]) ? opts.goods[Math.min(k, opts.goods.length - 1)] : opts.goods);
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

/**
 * A pen for one motif in the box (x0, y0)-(x1, y1): places are shares of the box. `at` maps a share to texels; `fill`
 * lays a material over a shape, lit from the top left across it (`lift` its height).
 */
function pen(surf, x0, y0, x1, y1) {
  const w = x1 - x0,
    tall = y1 - y0;
  const at = (shareX, shareY) => [x0 + shareX * w, y0 + shareY * tall];
  const lay = (mat, tone = 0.55, lift = 2) => (x, y, relU = 0, relV = 0) => surf.put(x, y, { mat, tone: tone - (relU + relV) * 0.15, height: lift, alpha: 255 });
  return {
    w,
    tall,
    at,
    lay,
    oval(shareX, shareY, radX, radY, mat, tone, lift) {
      const [midX, midY] = at(shareX, shareY);
      ellipse(midX, midY, radX * w, radY * tall, lay(mat, tone, lift));
    },
    ring(shareX, shareY, radX, radY, thick, mat, tone, lift) {
      const [midX, midY] = at(shareX, shareY);
      const paint = lay(mat, tone, lift);
      ellipse(midX, midY, radX * w, radY * tall, (x, y, relU, relV) => Math.hypot(relU, relV) > 1 - thick && paint(x, y, relU, relV));
    },
    line(points, width, mat, tone, lift) {
      const paint = lay(mat, tone, lift);
      for (let k = 0; k + 1 < points.length; k++) {
        const [fromX, fromY] = at(...points[k]),
          [toX, toY] = at(...points[k + 1]);
        stroke(fromX, fromY, toX, toY, width, width, (x, y, relU, relV) => paint(x, y, 0, relV * 0.6));
      }
    },
    shape(points, mat, tone, lift) {
      const paint = lay(mat, tone, lift);
      polygon(
        points.map(([shareX, shareY]) => at(shareX, shareY)),
        (x, y, relU, relV) => paint(x, y, relU - 0.5, relV - 0.5),
      );
    },
    rect(fx0, fy0, fx1, fy1, mat, tone, lift) {
      const [fromX, fromY] = at(fx0, fy0),
        [toX, toY] = at(fx1, fy1);
      box(fromX, fromY, toX, toY, (x, y, relU, relV) => lay(mat, tone, lift)(x, y, relU - 0.5, relV - 0.5));
    },
  };
}

/** The letters a sign spells, each its strokes through points of its cell (across, down; 0 to 1). */
const LETTERS = {
  A: [[[0, 1], [0.5, 0], [1, 1]], [[0.25, 0.55], [0.75, 0.55]]],
  E: [[[1, 0], [0, 0], [0, 1], [1, 1]], [[0, 0.5], [0.7, 0.5]]],
  G: [[[1, 0.15], [0.8, 0], [0.2, 0], [0, 0.2], [0, 0.8], [0.2, 1], [0.8, 1], [1, 0.8], [1, 0.55], [0.55, 0.55]]],
  L: [[[0, 0], [0, 1], [1, 1]]],
  N: [[[0, 1], [0, 0], [1, 1], [1, 0]]],
  O: [[[0.2, 0], [0.8, 0], [1, 0.2], [1, 0.8], [0.8, 1], [0.2, 1], [0, 0.8], [0, 0.2], [0.2, 0]]],
  R: [[[0, 1], [0, 0], [0.8, 0], [1, 0.2], [1, 0.35], [0.8, 0.5], [0, 0.5]], [[0.5, 0.5], [1, 1]]],
  S: [[[1, 0.1], [0.8, 0], [0.2, 0], [0, 0.2], [0.2, 0.45], [0.8, 0.55], [1, 0.8], [0.8, 1], [0.2, 1], [0, 0.9]]],
  T: [[[0, 0], [1, 0]], [[0.5, 0], [0.5, 1]]],
};

/** A soft glow filling the box: brightest at its middle, falling to `edge` at its rim, in `mat`. */
function glow(surf, mat, x0, y0, x1, y1, seed) {
  box(x0, y0, x1, y1, (x, y, relU, relV) => {
    const dist = Math.min(1, Math.hypot(relU - 0.5, relV - 0.5) * 1.6);
    surf.put(x, y, { mat, tone: 0.95 - dist * 0.8 + speckle(seed, x, y) * 0.04, height: 0.5 });
  });
}

/** A flame rising from (shareX, shareY) in the pen's box, `size` a share of its height, in `mat`. */
function flame(drawer, shareX, shareY, size, mat) {
  drawer.shape(
    [
      [shareX - size * 0.35, shareY],
      [shareX - size * 0.3, shareY - size * 0.5],
      [shareX - size * 0.05, shareY - size * 1.1],
      [shareX + size * 0.1, shareY - size * 0.55],
      [shareX + size * 0.3, shareY - size * 0.75],
      [shareX + size * 0.35, shareY],
    ],
    mat,
    0.75,
    2,
  );
  drawer.oval(shareX, shareY - size * 0.25, size * 0.12, size * 0.18, mat, 1, 2);
}

/**
 * The motifs a sign, a banner or an organ case carries, each drawn in the box (x0, y0)-(x1, y1) from the parts it
 * names: an ankh, a ring, a triangle, a flask over a flame, clothes, an eye, an anvil, a lily, a crested helm, an
 * amulet, a tankard, a hand, a horn, coins, lettering, scales, an hourglass, a dagger, books, crossed arms, a dragon,
 * a moon, a shield of flowers, a bull, a crow, a lamp, a skeleton, a figure, a keyboard and organ pipes.
 */
export const MOTIFS = {
  ankh(surf, mats, box4) {
    const drawer = pen(surf, ...box4);
    drawer.ring(0.5, 0.2, 0.28, 0.17, 0.4, mats.gold, 0.6, 3);
    drawer.rect(0.1, 0.36, 0.9, 0.44, mats.gold, 0.6, 3);
    drawer.line([[0.5, 0.4], [0.5, 0.97]], Math.max(1.5, drawer.w * 0.16), mats.gold, 0.6, 3);
  },
  ring(surf, mats, box4) {
    pen(surf, ...box4).ring(0.5, 0.5, 0.36, 0.42, 0.3, mats.grey, 0.6, 3);
  },
  triangle(surf, mats, box4) {
    pen(surf, ...box4).line([[0.5, 0.12], [0.92, 0.88], [0.08, 0.88], [0.5, 0.12]], 2.2, mats.teal, 0.55, 3);
  },
  flask(surf, mats, box4) {
    const drawer = pen(surf, ...box4);
    flame(drawer, 0.5, 0.98, 0.32, mats.red);
    drawer.line([[0.35, 0.6], [0.3, 0.9]], 1, mats.grey, 0.6, 2);
    drawer.line([[0.65, 0.6], [0.7, 0.9]], 1, mats.grey, 0.6, 2);
    drawer.oval(0.5, 0.42, 0.32, 0.24, mats.green, 0.6, 3);
    drawer.rect(0.42, 0.08, 0.58, 0.22, mats.teal, 0.55, 3);
    drawer.shape([[0.3, 0.12], [0.5, 0.0], [0.72, 0.1], [0.5, 0.18]], mats.teal, 0.65, 3.5);
  },
  clothes(surf, mats, box4) {
    const drawer = pen(surf, ...box4);
    for (const shareX of [0.08, 0.26]) drawer.shape([[shareX, 0.35], [shareX + 0.12, 0.35], [shareX + 0.12, 0.85], [shareX + 0.2, 0.92], [shareX + 0.2, 1], [shareX, 1]], mats.dark, 0.5, 3);
    drawer.shape([[0.5, 0.1], [0.75, 0.05], [1, 0.35], [0.92, 0.45], [0.82, 0.35], [0.82, 1], [0.5, 1], [0.52, 0.35], [0.42, 0.45], [0.36, 0.3]], mats.blue, 0.55, 3);
  },
  eye(surf, mats, box4) {
    const drawer = pen(surf, ...box4);
    drawer.oval(0.5, 0.5, 0.48, 0.42, mats.dark, 0.3, 2);
    drawer.oval(0.5, 0.5, 0.38, 0.26, mats.gold, 0.7, 3);
    drawer.oval(0.5, 0.5, 0.12, 0.22, mats.red, 0.5, 3.2);
    drawer.oval(0.5, 0.5, 0.04, 0.14, mats.dark, 0.1, 3.3);
  },
  anvil(surf, mats, box4) {
    pen(surf, ...box4).shape([[0, 0.12], [1, 0.12], [0.9, 0.38], [0.66, 0.42], [0.62, 0.7], [0.85, 0.82], [0.85, 0.98], [0.15, 0.98], [0.15, 0.82], [0.38, 0.7], [0.34, 0.42], [0.12, 0.36]], mats.dark, 0.5, 3);
  },
  lily(surf, mats, box4) {
    const drawer = pen(surf, ...box4);
    drawer.line([[0.5, 0.45], [0.55, 1]], 1.4, mats.green, 0.5, 2);
    drawer.shape([[0.55, 0.8], [0.8, 0.62], [0.62, 0.86]], mats.green, 0.55, 2);
    for (const [shareX, shareY] of [[0.3, 0.2], [0.7, 0.18], [0.5, 0.08], [0.35, 0.42], [0.68, 0.42]]) drawer.oval(shareX, shareY, 0.16, 0.16, mats.grey, 0.75, 3);
  },
  helm(surf, mats, box4) {
    const drawer = pen(surf, ...box4);
    drawer.line([[0.5, 0], [0.5, 0.3]], drawer.w * 0.14, mats.red, 0.5, 4);
    drawer.oval(0.5, 0.55, 0.4, 0.42, mats.gold, 0.6, 3);
    drawer.rect(0.44, 0.45, 0.56, 0.95, mats.dark ?? mats.red, 0.2, 2);
  },
  amulet(surf, mats, box4) {
    const drawer = pen(surf, ...box4);
    drawer.line([[0.15, 0], [0.5, 0.6], [0.85, 0]], 1.2, mats.gold, 0.65, 2);
    drawer.oval(0.5, 0.75, 0.14, 0.2, mats.gold, 0.7, 3);
    drawer.oval(0.5, 0.75, 0.08, 0.13, mats.blue, 0.6, 3.5);
  },
  tankard(surf, mats, box4) {
    const drawer = pen(surf, ...box4);
    for (const shareX of [0.08, 0.92]) {
      drawer.ring(shareX, 0.25, 0.12, 0.2, 0.45, mats.gold, 0.65, 3);
      drawer.ring(shareX, 0.75, 0.12, 0.2, 0.45, mats.gold, 0.65, 3);
      drawer.line([[shareX, 0.1], [shareX, 0.9]], 1.6, mats.gold, 0.55, 3);
    }
    drawer.ring(0.7, 0.55, 0.12, 0.2, 0.4, mats.grey, 0.6, 3);
    drawer.rect(0.3, 0.3, 0.66, 0.92, mats.green, 0.55, 3);
    drawer.oval(0.48, 0.3, 0.2, 0.12, mats.grey, 0.85, 3.5);
  },
  hand(surf, mats, box4) {
    const drawer = pen(surf, ...box4);
    drawer.oval(0.45, 0.6, 0.32, 0.3, mats.hand, 0.65, 3);
    for (let k = 0; k < 4; k++) drawer.line([[0.25 + k * 0.13, 0.45], [0.2 + k * 0.15, 0.1]], drawer.w * 0.09, mats.hand, 0.6, 3);
    drawer.line([[0.72, 0.6], [0.95, 0.4]], drawer.w * 0.1, mats.hand, 0.6, 3);
  },
  horn(surf, mats, box4) {
    const drawer = pen(surf, ...box4);
    drawer.shape([[0.2, 0.1], [0.95, 0], [0.95, 0.3], [0.6, 0.35], [0.4, 0.55], [0.3, 0.5]], mats.gold, 0.6, 3);
    drawer.shape([[0.3, 0.5], [0.4, 0.55], [0.38, 0.95], [0.3, 1], [0.24, 0.9]], mats.red, 0.5, 2);
  },
  coins(surf, mats, box4) {
    const drawer = pen(surf, ...box4);
    drawer.oval(0.5, 0.28, 0.18, 0.26, mats.hand ?? mats.gold, 0.5, 3);
    for (let row = 0; row < 3; row++) for (let k = 0; k <= row + 2; k++) drawer.oval(0.5 + (k - (row + 2) / 2) * 0.16, 0.62 + row * 0.15, 0.08, 0.1, mats.gold, 0.7, 3.5);
  },
  letters(surf, mats, box4) {
    const drawer = pen(surf, ...box4);
    // the sign's two words on an arch and a sag, each letter its strokes in a cell a share wide
    for (const { word, shareY, bow } of [
      { word: 'GENERAL', shareY: 0.3, bow: -0.12 },
      { word: 'STORE', shareY: 0.76, bow: 0.1 },
    ])
      [...word].forEach((letter, k) => {
        const left = 0.5 + (k - word.length / 2) * 0.12;
        const lift = bow * Math.cos(((left + 0.05 - 0.5) / 0.45) * Math.PI * 0.5);
        for (const strokeOf of LETTERS[letter])
          drawer.line(
            strokeOf.map(([across, down]) => [left + across * 0.1, shareY + lift + (down - 0.5) * 0.36]),
            1.6,
            mats.gold,
            0.7,
            3,
          );
      });
  },
  scales(surf, mats, box4) {
    const drawer = pen(surf, ...box4);
    drawer.line([[0.5, 0.05], [0.5, 0.95]], 1.6, mats.gold, 0.6, 3);
    drawer.line([[0.12, 0.2], [0.88, 0.2]], 1.4, mats.gold, 0.6, 3);
    for (const shareX of [0.18, 0.82]) {
      drawer.line([[shareX, 0.2], [shareX - 0.1, 0.6]], 0.8, mats.gold, 0.5, 2);
      drawer.line([[shareX, 0.2], [shareX + 0.1, 0.6]], 0.8, mats.gold, 0.5, 2);
      drawer.oval(shareX, 0.7, 0.16, 0.15, mats.gold, 0.6, 3);
    }
  },
  hourglass(surf, mats, box4) {
    const drawer = pen(surf, ...box4);
    drawer.shape([[0.2, 0.08], [0.8, 0.08], [0.52, 0.5], [0.8, 0.92], [0.2, 0.92], [0.48, 0.5]], mats.grey, 0.6, 2);
    drawer.shape([[0.3, 0.75], [0.7, 0.75], [0.8, 0.92], [0.2, 0.92]], mats.red, 0.5, 2.5);
    drawer.rect(0.12, 0.02, 0.88, 0.09, mats.gold, 0.6, 3);
    drawer.rect(0.12, 0.91, 0.88, 0.98, mats.gold, 0.6, 3);
  },
  dagger(surf, mats, box4) {
    const drawer = pen(surf, ...box4);
    drawer.line([[0.2, 0.95], [0.4, 0.6], [0.7, 0.25], [0.95, 0.05]], drawer.w * 0.12, mats.grey, 0.7, 3);
    drawer.line([[0.15, 0.6], [0.5, 0.85]], drawer.w * 0.1, mats.red, 0.5, 3.2);
  },
  books(surf, mats, box4) {
    const drawer = pen(surf, ...box4);
    for (const [shareY, shareX, wide] of [
      [0.72, 0.05, 0.85],
      [0.42, 0.12, 0.75],
      [0.14, 0.2, 0.62],
    ]) {
      drawer.rect(shareX, shareY, shareX + wide, shareY + 0.28, mats.green, 0.55, 3);
      drawer.rect(shareX + wide - 0.06, shareY + 0.04, shareX + wide, shareY + 0.24, mats.grey, 0.8, 3.2);
    }
    drawer.shape([[0.86, 0.75], [0.98, 0.85], [0.86, 0.95]], mats.gold, 0.7, 3.4);
  },
  arms(surf, mats, box4) {
    const drawer = pen(surf, ...box4);
    drawer.line([[0.15, 0.95], [0.85, 0.08]], drawer.w * 0.07, mats.grey, 0.7, 3);
    drawer.line([[0.25, 0.05], [0.8, 0.95]], drawer.w * 0.06, mats.dark, 0.4, 3);
    drawer.shape([[0.12, 0.1], [0.38, 0.0], [0.42, 0.28], [0.2, 0.36]], mats.grey, 0.55, 3.5);
    drawer.rect(0.62, 0.62, 0.86, 0.68, mats.blue ?? mats.grey, 0.5, 3.5);
  },
  dragon(surf, mats, box4) {
    const drawer = pen(surf, ...box4);
    // rearing to the left: a wing raised behind, the neck curled up to the head, the tail coiled below
    drawer.shape([[0.52, 0.48], [0.6, 0.04], [0.7, 0.2], [0.8, 0.02], [0.86, 0.24], [0.98, 0.1], [0.94, 0.4], [0.72, 0.6]], mats.red, 0.4, 2.5);
    drawer.line([[0.78, 0.98], [0.6, 0.9], [0.68, 0.8], [0.56, 0.72]], drawer.w * 0.05, mats.red, 0.5, 3);
    drawer.oval(0.5, 0.6, 0.15, 0.2, mats.red, 0.6, 3);
    drawer.line([[0.46, 0.46], [0.36, 0.3], [0.3, 0.2]], drawer.w * 0.08, mats.red, 0.6, 3);
    drawer.oval(0.25, 0.16, 0.1, 0.06, mats.red, 0.65, 3.2);
    drawer.line([[0.18, 0.14], [0.06, 0.1]], drawer.w * 0.035, mats.red, 0.55, 3.2);
    drawer.line([[0.18, 0.19], [0.08, 0.25]], drawer.w * 0.03, mats.red, 0.5, 3.2);
    drawer.line([[0.28, 0.12], [0.36, 0.02]], drawer.w * 0.025, mats.red, 0.7, 3.4);
    drawer.line([[0.42, 0.56], [0.3, 0.6], [0.24, 0.52]], drawer.w * 0.045, mats.red, 0.55, 3.3);
    drawer.line([[0.5, 0.74], [0.42, 0.88], [0.34, 0.86]], drawer.w * 0.05, mats.red, 0.5, 3.3);
    drawer.oval(0.24, 0.15, 0.015, 0.012, mats.dark ?? mats.red, 0.1, 3.4);
  },
  moon(surf, mats, box4) {
    const drawer = pen(surf, ...box4);
    drawer.oval(0.62, 0.5, 0.3, 0.3, mats.gold, 0.7, 2);
    const paint = drawer.lay(mats.grey, 0.75, 3);
    const [midX, midY] = drawer.at(0.42, 0.5);
    ellipse(midX, midY, drawer.w * 0.32, drawer.tall * 0.36, (x, y, relU, relV) => Math.hypot(relU - 0.45, relV) > 0.82 && paint(x, y, relU, relV));
  },
  shield(surf, mats, box4) {
    const drawer = pen(surf, ...box4);
    drawer.shape([[0.05, 0.02], [0.95, 0.02], [0.95, 0.6], [0.5, 1], [0.05, 0.6]], mats.trim, 0.55, 3);
    drawer.rect(0.12, 0.08, 0.48, 0.45, mats.blue, 0.55, 3.2);
    drawer.rect(0.52, 0.08, 0.88, 0.45, mats.blue, 0.55, 3.2);
    drawer.shape([[0.12, 0.52], [0.88, 0.52], [0.88, 0.6], [0.5, 0.9], [0.12, 0.6]], mats.blue, 0.55, 3.2);
    for (const [shareX, shareY] of [[0.3, 0.26], [0.7, 0.26], [0.5, 0.66]]) {
      drawer.oval(shareX, shareY, 0.12, 0.1, mats.gold, 0.75, 3.5);
      drawer.oval(shareX, shareY, 0.04, 0.035, mats.trim, 0.5, 3.6);
    }
  },
  bull(surf, mats, box4) {
    const drawer = pen(surf, ...box4);
    drawer.oval(0.5, 0.5, 0.32, 0.18, mats.gold, 0.6, 3);
    drawer.oval(0.82, 0.38, 0.12, 0.12, mats.gold, 0.65, 3);
    drawer.line([[0.78, 0.28], [0.72, 0.18]], 1.5, mats.gold, 0.7, 3);
    drawer.line([[0.88, 0.28], [0.95, 0.18]], 1.5, mats.gold, 0.7, 3);
    for (const shareX of [0.28, 0.38, 0.62, 0.72]) drawer.line([[shareX, 0.6], [shareX, 0.9]], drawer.w * 0.05, mats.gold, 0.5, 3);
    drawer.line([[0.18, 0.45], [0.06, 0.6]], 1.2, mats.gold, 0.5, 3);
  },
  crow(surf, mats, box4) {
    const drawer = pen(surf, ...box4);
    drawer.oval(0.5, 0.45, 0.2, 0.28, mats.dark, 0.4, 3);
    drawer.oval(0.4, 0.15, 0.12, 0.1, mats.dark, 0.45, 3);
    drawer.shape([[0.3, 0.13], [0.12, 0.18], [0.3, 0.18]], mats.dark, 0.6, 3);
    drawer.shape([[0.6, 0.55], [0.95, 0.85], [0.6, 0.75]], mats.dark, 0.35, 3);
    for (const shareX of [0.45, 0.55]) drawer.line([[shareX, 0.7], [shareX, 0.85]], 1, mats.gold, 0.6, 3);
  },
  lamp(surf, mats, box4) {
    const drawer = pen(surf, ...box4);
    drawer.oval(0.45, 0.65, 0.3, 0.16, mats.gold, 0.6, 3);
    drawer.line([[0.7, 0.62], [0.95, 0.5]], 1.6, mats.gold, 0.6, 3);
    drawer.ring(0.15, 0.62, 0.1, 0.12, 0.5, mats.gold, 0.55, 3);
    flame(drawer, 0.95, 0.48, 0.3, mats.red ?? mats.gold);
  },
  disc(surf, mats, box4) {
    const drawer = pen(surf, ...box4);
    drawer.oval(0.5, 0.5, 0.42, 0.42, mats.gold, 0.6, 3);
    drawer.oval(0.4, 0.38, 0.14, 0.14, mats.gold, 0.9, 3.2);
  },
  flames(surf, mats, box4) {
    const drawer = pen(surf, ...box4);
    for (const [shareX, size] of [[0.35, 0.6], [0.6, 0.75], [0.8, 0.45]]) flame(drawer, shareX, 0.85, size, mats.red);
  },
  keyboard(surf, mats, box4) {
    const drawer = pen(surf, ...box4);
    const keys = Math.round(drawer.w / 2.6);
    for (let k = 0; k < keys; k++) drawer.rect(k / keys, 0, (k + 0.82) / keys, 1, mats.keys, 0.75, 2);
    for (let k = 0; k < keys - 1; k++) if (k % 7 !== 2 && k % 7 !== 6) drawer.rect((k + 0.6) / keys, 0, (k + 1.2) / keys, 0.55, mats.dark ?? mats.wood, 0.15, 3);
  },
  pipes(surf, mats, box4) {
    const drawer = pen(surf, ...box4);
    const count = Math.max(3, Math.round(drawer.w / 6));
    for (let k = 0; k < count; k++) {
      const top = 0.9 - (0.8 * (k + 1)) / count;
      const fx0 = k / count + 0.08 / count,
        fx1 = (k + 1) / count - 0.08 / count;
      const [fromX, fromY] = drawer.at(fx0, top),
        [toX, toY] = drawer.at(fx1, 1);
      box(fromX, fromY, toX, toY, (x, y, relU, relV) =>
        surf.put(x, y, { mat: mats.gold, tone: 0.45 + Math.sin(relU * Math.PI) * 0.35 - (relU > 0.75 ? 0.2 : 0) - (Math.abs(relV - 0.85) < 0.03 ? 0.3 : 0), height: 2 + Math.sin(relU * Math.PI) * 2 }),
      );
      drawer.oval((fx0 + fx1) / 2, top, (fx1 - fx0) / 2, 0.02, mats.gold, 0.2, 1.5);
    }
  },
  skeleton(surf, mats, box4) {
    const drawer = pen(surf, ...box4);
    const bone = drawer.w * 0.06;
    for (const [mat, grow, tone] of [
      [mats.dark, 1.6, 0.2],
      [mats.bone, 0, 0.7],
    ]) {
      drawer.line([[0.5, 0.16], [0.5, 0.52]], bone * 1.2 + grow, mat, tone, 3);
      for (let k = 0; k < 4; k++) drawer.line([[0.3, 0.22 + k * 0.06], [0.7, 0.22 + k * 0.06]], bone * 0.8 + grow, mat, tone, 3);
      drawer.line([[0.32, 0.2], [0.18, 0.4], [0.16, 0.58]], bone + grow, mat, tone, 3);
      drawer.line([[0.68, 0.2], [0.82, 0.4], [0.84, 0.58]], bone + grow, mat, tone, 3);
      drawer.oval(0.5, 0.54, 0.16, 0.05, mat, tone, 3);
      drawer.line([[0.42, 0.56], [0.4, 0.76], [0.4, 0.98]], bone * 1.2 + grow, mat, tone, 3);
      drawer.line([[0.58, 0.56], [0.6, 0.76], [0.6, 0.98]], bone * 1.2 + grow, mat, tone, 3);
      drawer.oval(0.5, 0.09, 0.12 + grow * 0.01, 0.07 + grow * 0.005, mat, tone, 3.5);
    }
    drawer.oval(0.45, 0.09, 0.035, 0.02, mats.dark, 0.1, 3.6);
    drawer.oval(0.55, 0.09, 0.035, 0.02, mats.dark, 0.1, 3.6);
  },
  figure(surf, mats, box4) {
    const drawer = pen(surf, ...box4);
    const limb = drawer.w * 0.13;
    drawer.line([[0.3, 0.22], [0.15, 0.42], [0.18, 0.6]], limb, mats.body, 0.55, 3);
    drawer.line([[0.7, 0.22], [0.85, 0.42], [0.82, 0.6]], limb, mats.body, 0.5, 3);
    drawer.shape([[0.28, 0.16], [0.72, 0.16], [0.66, 0.55], [0.34, 0.55]], mats.body, 0.6, 3.2);
    drawer.line([[0.4, 0.55], [0.38, 0.97]], limb * 1.1, mats.body, 0.55, 3);
    drawer.line([[0.6, 0.55], [0.62, 0.97]], limb * 1.1, mats.body, 0.5, 3);
    drawer.oval(0.5, 0.09, 0.13, 0.07, mats.body, 0.6, 3.4);
    if (mats.armour !== undefined) {
      drawer.rect(0.32, 0.8, 0.46, 0.98, mats.armour, 0.6, 3.5);
      drawer.rect(0.54, 0.8, 0.68, 0.98, mats.armour, 0.6, 3.5);
      drawer.rect(0.28, 0.16, 0.72, 0.24, mats.armour, 0.6, 3.5);
    }
  },
};

/**
 * A banner's cloth: its field woven in `mats.field`, parted by `layout` - 'plain', 'pale' (halves, the right in
 * `mats.field2`), 'tierce' (three stripes, the middle in `mats.field2`) or 'quarters' (the field top left and bottom
 * right, glows of `mats.glow` in the others, a cross of `mats.gold` between) - edged `border` texels deep in
 * `mats.gold` with knots at the corners, then each of `motifs` [name, x0, y0, x1, y1 as shares] drawn over it.
 */
export function banner(surf, mats, opts) {
  const seed = opts.seed ?? 741;
  const w = surf.w,
    tall = surf.h;
  const layout = opts.layout ?? 'plain';
  surf.each((x, y, i) => {
    const relU = (x + 0.5) / w,
      relV = (y + 0.5) / tall;
    let mat = mats.field;
    if (layout === 'pale' && relU > 0.5) mat = mats.field2;
    if (layout === 'tierce' && relU > 1 / 3 && relU < 2 / 3) mat = mats.field2;
    surf.mat[i] = mat;
    surf.tone[i] = 0.5 + ((Math.floor(x) + Math.floor(y)) & 1) * 0.05 + (fbm(seed, x, y, w, tall, { cells: 4, octaves: 3 }) - 0.5) * 0.4 + speckle(seed, x, y) * 0.06;
    surf.height[i] = 0.3;
  });
  if (layout === 'quarters') {
    glow(surf, mats.glow, w / 2, 0, w, tall / 2, seed);
    glow(surf, mats.glow, 0, tall / 2, w / 2, tall, seed + 1);
    box(w / 2 - 1, 0, w / 2 + 1, tall, (x, y) => surf.put(x, y, { mat: mats.gold, tone: 0.6, height: 1.5 }));
    box(0, tall / 2 - 1, w, tall / 2 + 1, (x, y) => surf.put(x, y, { mat: mats.gold, tone: 0.6, height: 1.5 }));
  }
  const border = opts.border ?? 0;
  if (border)
    surf.each((x, y, i) => {
      const edge = Math.min(x + 0.5, w - x - 0.5, y + 0.5, tall - y - 0.5);
      const corner = Math.min(x + 0.5, w - x - 0.5) < border * 4 && Math.min(y + 0.5, tall - y - 0.5) < border * 4 && Math.abs(Math.min(x + 0.5, w - x - 0.5) - Math.min(y + 0.5, tall - y - 0.5)) < 1.5;
      if (edge >= border && !corner) return;
      surf.mat[i] = mats.border ?? mats.gold;
      surf.tone[i] = 0.55 + speckle(seed + 2, x, y) * 0.2 + (edge < 1 ? -0.2 : 0);
      surf.height[i] = 1.5;
    });
  for (const [name, x0, y0, x1, y1] of opts.motifs ?? []) MOTIFS[name](surf, mats, [x0 * w, y0 * tall, x1 * w, y1 * tall], seed);
}
