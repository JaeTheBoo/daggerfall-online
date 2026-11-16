// @ts-check
// The rooms: every interior texture set in its four climates - three walls (the third with its window), a floor and a
// ceiling - each family written as a few words: the wall's upper face and its wainscot, a timber grid of panels,
// pillars, trims, the window; the floor's and the ceiling's kind. And the marble floors, and the paintings hung on
// the walls.
import { Surface } from '../procSurface.js';
import { materials } from '../procRamps.js';
import { hash01, stream } from '../procNoise.js';
import { trowel, plaster, mottle, blocks, rubble, planks, marble, tiles, cracks, grime } from '../procMaterials.js';
import { timberFrame, band, windowAt, pillar, reliefFace, runes, shelves, frame } from '../procFeatures.js';

/**
 * Each set's family by archive: `upper` and `lower` the wall's faces (`[face, material]`; no lower, the upper runs
 * down), `split` where they meet; `grid` a timber grid of panels (`panel` the panels' material); `posts` a timber post
 * at each side; `pillars` stone ones; `top` and `foot` trims; `runes` a carved band; `window` its kind; `floor` and
 * `ceiling` their `[kind, material]`; `first` and `second` what the first two walls carry (shelves, a relief, a
 * statue, an emblem).
 */
export const ROOM_FAMILIES = Object.freeze({
  16: { upper: ['plaster', 'sandstone'], foot: 'brickTan', window: 'arch', floor: ['diamond', 'brickTan'], ceiling: ['panel', 'wood'] },
  116: { upper: ['plaster', 'plasterWhite'], lower: ['blocks', 'stoneBlue'], split: 92, grid: 'woodDark', window: 'lattice', floor: ['planks', 'woodDark'], ceiling: ['panel', 'woodDark'] },
  316: { upper: ['plaster', 'plasterGrey'], lower: ['vplanks', 'wood'], split: 80, posts: 'wood', top: 'woodDark', window: 'grid', floor: ['planks', 'woodOlive'], ceiling: ['panel', 'woodRed'] },
  416: { upper: ['vplanks', 'wood'], lower: ['cobbles', 'stone'], split: 92, window: 'grid', floor: ['blocks', 'stoneDark'], ceiling: ['planks', 'woodPale'] },
  28: { upper: ['adobe', 'adobe'], window: 'hole', floor: ['diagonal', 'wood'], ceiling: ['panel', 'woodPale'] },
  128: { upper: ['plaster', 'clothBlue'], lower: ['blocks', 'stone'], split: 92, grid: 'wood', window: 'lattice', floor: ['planks', 'wood'], ceiling: ['panel', 'clothBlue'] },
  328: { upper: ['plaster', 'plasterGrey'], grid: 'wood', window: 'grid', floor: ['planks', 'woodPale'], ceiling: ['shutters', 'woodDark'] },
  428: { upper: ['plaster', 'clothBlue'], grid: 'woodDark', window: 'lattice', floor: ['planks', 'woodDark'], ceiling: ['shutters', 'woodDark'] },
  37: { upper: ['granite', 'stoneBlue'], runes: 'stone', first: 'none', second: 'lion', window: 'lattice', floor: ['tiles', 'stoneDark'], ceiling: ['tiles', 'stoneDark'] },
  137: { upper: ['granite', 'stoneDark'], runes: 'stone', second: 'man', window: 'lattice', floor: ['marble', 'marblePink'], ceiling: ['marble', 'marbleGreen'] },
  337: { upper: ['granite', 'stoneDark'], runes: 'stone', frame: 'stone', first: 'shelves', second: 'lion', window: 'lattice', floor: ['marbleTiles', 'stone'], ceiling: ['marble', 'stone'] },
  437: { upper: ['granite', 'stone'], runes: 'stone', frame: 'stone', first: 'shelves', second: 'lion', window: 'lattice', floor: ['marbleTiles', 'stone'], ceiling: ['marble', 'stone'] },
  40: { upper: ['plaster', 'sandstone'], foot: 'brickTan', window: 'arch', floor: ['tiles', 'sandstone'], ceiling: ['panel', 'wood'] },
  140: { upper: ['plaster', 'clothBlue'], lower: ['blocks', 'stone'], split: 92, grid: 'wood', window: 'lattice', floor: ['blocks', 'stoneDark'], ceiling: ['panel', 'wood'] },
  340: { upper: ['bricks', 'brickDark'], lower: ['vplanks', 'wood'], split: 80, window: 'lattice', floor: ['blocks', 'brickDark'], ceiling: ['panel', 'wood'] },
  440: { upper: ['plaster', 'marbleTeal'], top: 'clothBlue', window: 'lattice', floor: ['tiles', 'clothBlue'], ceiling: ['plaster', 'clothBlue'] },
  44: { upper: ['plaster', 'sandstone'], top: 'stoneGreen', window: 'arch', floor: ['tiles', 'marbleTeal'], ceiling: ['plaster', 'sandstone'] },
  144: { upper: ['plaster', 'adobe'], top: 'gold', foot: 'gold', window: 'grid', floor: ['cobbles', 'stone'], ceiling: ['plaster', 'adobe'] },
  344: { upper: ['plaster', 'plasterWhite'], lower: ['vplanks', 'wood'], split: 80, cracked: true, window: 'lattice', floor: ['planks', 'wood'], ceiling: ['shutters', 'woodDark'] },
  444: { upper: ['panelled', 'wood'], lower: ['vplanks', 'woodDark'], split: 92, window: 'lattice', floor: ['tiles', 'stone'], ceiling: ['planks', 'wood'] },
  60: { upper: ['plaster', 'adobe'], lower: ['vplanks', 'woodDark'], split: 100, posts: 'wood', window: 'lattice', floor: ['blocks', 'stoneDark'], ceiling: ['panel', 'wood'] },
  160: { upper: ['plaster', 'adobe'], pillars: 'stone', window: 'grid', floor: ['blocks', 'stoneDark'], ceiling: ['panel', 'wood'] },
  360: { upper: ['plaster', 'plasterGrey'], posts: 'wood', cracked: true, window: 'lattice', floor: ['blocks', 'stoneDark'], ceiling: ['panel', 'wood'] },
  460: { upper: ['blocks', 'stone'], window: 'gothic', floor: ['blocks', 'stoneDark'], ceiling: ['planks', 'woodRed'] },
  63: { upper: ['marble', 'marbleTeal'], window: 'gothic', floor: ['diamond', 'gold'], ceiling: ['blocks', 'stoneDark'] },
  163: { upper: ['granite', 'stoneDark'], frame: 'stone', first: 'statue', window: 'tall', floor: ['blocks', 'stoneDark'], ceiling: ['panel', 'wood'] },
  363: { upper: ['marble', 'marbleTeal'], window: 'gothic', floor: ['diamond', 'gold'], ceiling: ['blocks', 'stoneDark'] },
  463: { upper: ['marble', 'marblePink'], lower: ['vplanks', 'wood'], split: 104, posts: 'wood', second: 'emblem', window: 'gothic', floor: ['tiles', 'marblePink'], ceiling: ['panel', 'marblePink'] },
  66: { upper: ['adobe', 'adobe'], cracked: true, window: 'hole', floor: ['crossed', 'woodPale'], ceiling: ['diagonal', 'woodDark'] },
  166: { upper: ['plaster', 'plasterGrey'], lower: ['cobbles', 'stone'], split: 92, posts: 'wood', window: 'lattice', floor: ['planks', 'woodDark'], ceiling: ['shutters', 'woodDark'] },
  366: { upper: ['planks', 'wood'], lower: ['planks', 'woodPale'], split: 80, window: 'lattice', floor: ['blocks', 'stoneDark'], ceiling: ['planks', 'woodPale'] },
  466: { upper: ['vplanks', 'woodDark'], lower: ['cobbles', 'stoneDark'], split: 100, window: 'lattice', floor: ['blocks', 'stoneDark'], ceiling: ['shutters', 'woodDark'] },
});

/** The marble floors' four slabs, by archive: each record's marble. */
const MARBLE_FLOORS = {
  41: ['marbleBlack', 'marbleTeal', 'marble', 'marblePink'],
  141: ['marblePink', 'marble', 'marbleRed', 'marblePink'],
  341: ['stone', 'marble', 'marblePink', 'marbleGreen'],
  441: ['stone', 'marble', 'marblePink', 'marbleGreen'],
};

/** A family's materials. */
function roomMats(family) {
  const names = new Set(['black', 'mortar', 'glassBlue', 'glassDark', 'iron', 'wood', 'woodDark', 'stone', 'bronze', 'clothRed', 'clothGreen', 'clothPurple', 'glassCyan', 'petalYellow', 'gold']);
  for (const key of ['upper', 'lower', 'floor', 'ceiling']) if (family[key]) names.add(family[key][1]);
  for (const key of ['grid', 'posts', 'pillars', 'top', 'foot', 'runes', 'frame']) if (typeof family[key] === 'string') names.add(family[key]);
  const list = [...names];
  return materials([...list, ...list.filter((n) => !['black', 'gold', 'bronze'].includes(n)).map((n) => `${n}:dim`)]);
}

/** A face of `kind` in `matName` over the box: the wall's upper or lower part, a floor, a ceiling. */
export function paintSurfaceKind(surf, mats, kind, matName, seed, box) {
  const mat = mats[matName],
    dim = mats[`${matName}:dim`] ?? mats.black;
  const x0 = box?.x0 ?? 0,
    y0 = box?.y0 ?? 0,
    x1 = box?.x1 ?? surf.w,
    y1 = box?.y1 ?? surf.h;
  switch (kind) {
    case 'plaster':
      trowel(surf, { mat, seed, cells: 9, cloud: 0.8, texel: 0.1, count: 5, wid: 2, amp: 0.7 }, box);
      break;
    case 'adobe':
      plaster(surf, { mat, seed, base: 0.55, amp: 0.16, rough: 0.6, patches: 0.1, pits: 0.15, bump: 0.6, fine: 0.05 }, box);
      break;
    case 'granite':
      mottle(surf, { mat, base: 0.5, amp: 0.1, bump: 0.3, cells: 8, fine: 0.08, texel: 0.1, seed }, box);
      break;
    case 'marble':
      marble(surf, { mat, veins: 0.18, seed, base: 0.55, amp: 0.12, sharp: 20 }, box);
      break;
    case 'blocks':
      blocks(surf, { mat, mortar: dim, rows: Math.max(2, Math.round((y1 - y0) / 14)), widths: [18, 30], gap: 1, bevel: 1.2, seed, base: 0.5, toneVar: 0.18, amp: 0.35, relief: 0.8, mortarTone: 0.2 }, box);
      break;
    case 'bricks':
      blocks(surf, { mat, mortar: dim, rows: Math.max(2, Math.round((y1 - y0) / 6)), widths: [10, 14], gap: 1, bevel: 0.6, seed, base: 0.5, toneVar: 0.15, relief: 0.5, mortarTone: 0.25 }, box);
      break;
    case 'cobbles':
      rubble(surf, { mat, mortar: mats.black, cx: 5, cy: Math.max(2, Math.round((y1 - y0) / 8)), dome: 1, gap: 1, seed, base: 0.55, toneVar: 0.12, mortarTone: 0.4, relief: 0.8, bevel: 2 }, box);
      break;
    case 'planks':
      planks(surf, { mat, dir: 'h', count: Math.max(2, Math.round((y1 - y0) / 10)), seed, gapMat: dim, gapTone: 0.25, base: 0.55, knots: 1, grain: 0.1, amp: 0.25, joints: 'few', crown: 0.3, edge: 0.5 }, box);
      break;
    case 'vplanks':
      planks(surf, { mat, dir: 'v', count: Math.max(2, Math.round((x1 - x0) / 11)), seed, gapMat: dim, gapTone: 0.2, base: 0.55, knots: 1, grain: 0.12, amp: 0.3, joints: false, crown: 0.3, edge: 0.6 }, box);
      break;
    case 'diagonal':
    case 'crossed': {
      // boards laid on the slant: stripes along the diagonal, each board its own tone
      const period = 9;
      surf.each(
        (x, y, i) => {
          const along = kind === 'crossed' && x + y < (x1 + y1) / 2 ? x - y : x + y;
          const k = Math.floor(along / period),
            within = (((along % period) + period) % period) / period;
          surf.mat[i] = within < 0.12 ? dim : mat;
          surf.tone[i] = 0.45 + hash01(seed, k) * 0.25 + (within - 0.5) * 0.15;
          surf.height[i] = within < 0.12 ? -0.5 : 0.3;
        },
        x0,
        y0,
        x1,
        y1,
      );
      break;
    }
    case 'tiles':
      mottle(surf, { mat, base: 0.55, amp: 0.15, cells: 6, fine: 0.06, seed }, box);
      tiles(surf, { nx: 2, ny: 2, gap: 1, groutMat: dim, groutTone: 0.3, relief: 0.5 }, box);
      break;
    case 'marbleTiles':
      marble(surf, { mat, dark: true, veins: 0.12, seed, base: 0.62, amp: 0.2, sharp: 14 }, box);
      tiles(surf, { nx: 2, ny: 2, gap: 1, groutMat: dim, groutTone: 0.35, relief: 0.4 }, box);
      break;
    case 'diamond': {
      mottle(surf, { mat, base: 0.55, amp: 0.15, cells: 5, fine: 0.06, seed }, box);
      const midX = (x0 + x1) / 2,
        midY = (y0 + y1) / 2,
        rad = (x1 - x0) * 0.28;
      surf.each(
        (x, y, i) => {
          const away = Math.abs(x + 0.5 - midX) + Math.abs(y + 0.5 - midY);
          if (Math.abs(away - rad) < 1.6) {
            surf.tone[i] += 0.3;
            surf.height[i] += 0.8;
          }
        },
        x0,
        y0,
        x1,
        y1,
      );
      frame(surf, 2, { mat: dim, base: 0.4 });
      break;
    }
    case 'panel':
      planks(surf, { mat, dir: 'v', count: 3, seed, gapMat: dim, gapTone: 0.25, base: 0.55, knots: 1, grain: 0.12, amp: 0.3, joints: false, crown: 0.3 }, box);
      frame(surf, 4, { mat: dim, base: 0.45 });
      break;
    case 'shutters':
      planks(surf, { mat, dir: 'v', count: 8, seed, gapMat: mats.black, gapTone: 0.15, base: 0.5, grain: 0.1, amp: 0.25, joints: false, crown: 0.4 }, box);
      frame(surf, 3, { mat, base: 0.4 });
      band(surf, Math.round((y0 + y1) / 2) - 2, Math.round((y0 + y1) / 2) + 2, { mat, base: 0.45, relief: 1.2 });
      break;
    case 'panelled':
      planks(surf, { mat, dir: 'v', count: 2, seed, gapMat: dim, base: 0.5, grain: 0.1, amp: 0.25, joints: false, crown: 0.2 }, box);
      break;
    default:
      mottle(surf, { mat, base: 0.5, amp: 0.15, cells: 4, seed }, box);
  }
}

/** Paint a record of an interior set or a marble floor: `{ surf, mats, finish }`, or null for none of these. */
export function paintRoom(ctx) {
  const { archive, record, width, height, seed } = ctx;
  if (MARBLE_FLOORS[archive]) {
    const name = MARBLE_FLOORS[archive][record % 4];
    const mats = materials([name, 'black']);
    const surf = new Surface(width, height);
    marble(surf, { mat: mats[name], veins: 0.16 + (record % 2) * 0.08, seed, base: 0.55, amp: 0.14, sharp: 20, dark: record === 0 });
    return { surf, mats, finish: { strength: 0.5, contrast: 0.45 } };
  }
  const family = ROOM_FAMILIES[archive];
  if (!family) return null;
  const mats = roomMats(family);
  const surf = new Surface(width, height);
  // the floor and the ceiling: the square records past the three walls
  if (record >= 3 || height < 96) {
    const [kind, mat] = record === 4 ? family.ceiling : family.floor;
    paintSurfaceKind(surf, mats, kind, mat, seed);
    return { surf, mats, finish: { strength: 0.6 } };
  }
  const split = family.lower ? (family.split ?? 80) : height;
  paintSurfaceKind(surf, mats, family.upper[0], family.upper[1], seed, { x0: 0, y0: 0, x1: width, y1: split });
  if (family.lower) {
    paintSurfaceKind(surf, mats, family.lower[0], family.lower[1], seed + 1, { x0: 0, y0: split, x1: width, y1: height });
    band(surf, split - 3, split + 3, { mat: mats[family.grid ?? family.posts ?? 'woodDark'] ?? mats.woodDark, base: 0.45, relief: 1.6 });
  }
  if (family.grid) timberFrame(surf, { mat: mats[family.grid], base: 0.42, posts: [0, 32], rails: [2, 30, 60, split - 2], w: 6 });
  if (family.posts) timberFrame(surf, { mat: mats[family.posts], base: 0.5, posts: [0], rails: [], w: 7 });
  if (family.pillars) {
    pillar(surf, 0, 8, { mat: mats[family.pillars], base: 0.45 });
    pillar(surf, width - 8, width, { mat: mats[family.pillars], base: 0.45 });
  }
  if (family.frame) frame(surf, 3, { mat: mats[family.frame], base: 0.5 });
  if (family.top) band(surf, 0, 6, { mat: mats[family.top], base: 0.5, relief: 1.4 });
  if (family.foot) band(surf, height - 8, height, { mat: mats[family.foot], base: 0.5, relief: 1.2 });
  if (family.runes) runes(surf, 3, 74, width - 3, 84, { mat: mats[family.runes], seed });
  if (family.cracked && record !== 2) cracks(surf, { count: 2, seed });
  const sight = record === 0 ? family.first : record === 1 ? family.second : null;
  if (sight === 'shelves') {
    surf.each((x, y, i) => surf.put(x, y, { mat: mats.black, tone: 0.06, height: -2 }), 12, 50, 52, 68);
    shelves(surf, 12, 50, 52, 68, { rows: 1, back: mats.black, wood: mats.stone, goods: ['jar', 'jar', 'bottle', 'jar'], spines: [mats.clothRed], vessels: [mats.clothRed, mats.glassCyan, mats.petalYellow, mats.clothPurple, mats.clothGreen] });
  }
  if (sight === 'lion' || sight === 'man') reliefFace(surf, 12, 10, 52, 64, { mat: sight === 'lion' ? mats.bronze : mats.stone, kind: sight === 'lion' ? 'beast' : 'man', base: 0.45 });
  if (sight === 'statue') reliefFace(surf, 14, 12, 50, 110, { mat: mats.stone, kind: 'man', base: 0.5 });
  if (sight === 'emblem') reliefFace(surf, 18, 24, 46, 60, { mat: mats.gold, kind: 'demon', base: 0.5 });
  if (record === 2) paintRoomWindow(surf, mats, family.window, width, seed);
  grime(surf, { k: 0.04, blot: 0.2, seed });
  return { surf, mats, finish: { strength: 0.7 }, window: record === 2 };
}

/** A room's window, its glass the night's blue. */
function paintRoomWindow(surf, mats, kind, width, seed) {
  if (kind === 'hole') {
    windowAt(surf, 22, 44, 42, 66, { kind: 'arch', frame: mats.black, frameTone: 0.3, glass: mats.glassDark, glassTone: 0.02, frameW: 2, seed });
    return;
  }
  const box = kind === 'tall' ? [20, 16, 44, 104] : kind === 'gothic' ? [18, 18, 46, 76] : kind === 'arch' ? [8, 30, 56, 66] : [12, 28, 52, 66];
  windowAt(surf, box[0], box[1], Math.min(width, box[2]), box[3], {
    kind: kind === 'grid' ? 'grid' : kind === 'arch' ? 'arch' : kind === 'gothic' ? 'gothic' : 'lattice',
    head: kind === 'arch' ? 'round' : kind === 'gothic' ? 'pointed' : undefined,
    pitch: 11,
    leadW: 1.6,
    frame: mats.wood,
    frameTone: 0.5,
    glass: mats.glassBlue,
    glassTone: 0.4,
    lead: mats.iron,
    leadTone: 0.65,
    frameW: 3,
    mullion: kind !== 'grid',
    lit: true,
    seed,
  });
}

/** A painting: a gilt frame round a landscape - sky, far hills, near ground - its own every record. */
export function paintPainting(ctx) {
  const { width, height, seed } = ctx;
  const mats = materials(['gold', 'glassBlue', 'grassMountain', 'rockGrey', 'sand', 'leafDark', 'white']);
  const surf = new Surface(width, height);
  const rng = stream(seed);
  const horizon = height * (0.45 + rng.next() * 0.2),
    hillAmp = height * 0.12,
    phase = rng.next() * 6;
  surf.each((x, y, i) => {
    const hill = horizon - Math.abs(Math.sin(x / width * 3 + phase)) * hillAmp;
    if (y < hill) {
      surf.mat[i] = mats.glassBlue;
      surf.tone[i] = 0.75 - (y / height) * 0.4;
    } else if (y < horizon + height * 0.1) {
      surf.mat[i] = mats.rockGrey;
      surf.tone[i] = 0.45 + hash01(seed, x, y) * 0.1;
    } else {
      surf.mat[i] = mats.grassMountain;
      surf.tone[i] = 0.4 + hash01(seed + 1, x, y) * 0.2;
    }
  });
  frame(surf, Math.max(2, Math.round(Math.min(width, height) / 12)), { mat: mats.gold, base: 0.55 });
  return { surf, mats, finish: { strength: 0.6, edge: 0 } };
}
