// @ts-check
// The rooms: every interior texture set in its four climates - three walls (the third with its window), a floor and a
// ceiling - each family written as a few words: the wall's upper face and its wainscot, a timber grid of panels,
// pillars, trims, the window; the floor's and the ceiling's kind. And the marble floors, and the paintings hung on
// the walls.
import { Surface } from '../procSurface.js';
import { materials, shadeSpec, RAMPS } from '../procRamps.js';
import { hash01, fbm, smooth } from '../procNoise.js';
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

/** The paintings' frames by record, the same six in every climate: brown, near black, red-brown, slate, dark gilt,
 *  brown. Each is a moulding four texels wide, dark outside, lit along its crest, a dark line round the canvas. */
const PAINTING_FRAMES = {
  brown: 'snd 6.5 .2/4.6 *.79, pch 14.9 .4/.5 *.21',
  black: 'snd 15 5/.2',
  red: 'pch 11.5 3.9/.2 *.67, red 14 .2/.2 *.17, snd 14.1 .2/1.8 *.16',
  slate: 'org 8.1 5/1.7 *.59, blu 13.2 .5/.4 *.41',
  gilt: 'ylw 13.7 5/.7 *.86, snd 13.9 .8/.5 *.14',
  umber: 'snd 8.1 .2/3.9 *.87, ylw 14.8 1.4/.3 *.13',
};
const FRAME_OF = ['brown', 'black', 'red', 'slate', 'gilt', 'umber'];

/** Where each subject's light falls over the canvas (`across` and `down` 0..1, `n` a slow mottle): the shades of
 *  its rule are laid by this light, so its lightest colours take the lightest places. */
const blob = (across, down, midU, midV, radU, radV) => Math.max(0, 1 - ((across - midU) / radU) ** 2 - ((down - midV) / radV) ** 2);
const SUBJECTS = {
  // a pool among reeds: light leaves above, dark water below
  pool: (across, down, n) => 0.3 + 0.45 * (1 - smooth(0.12, 0.45, down)) + 0.25 * n,
  // a figure standing at the right, lit; the room dim about it
  figure: (across, down, n) => 0.3 + 0.55 * blob(across, down, 0.82, 0.5, 0.13, 0.65) + 0.2 * n,
  // a figure in shadow, a little light on it
  shadow: (across, down, n) => 0.3 + 0.3 * blob(across, down, 0.62, 0.45, 0.2, 0.5) + 0.25 * n,
  // fruit: round shapes heaped in the middle on a dark cloth
  fruit: (across, down, n) => 0.25 + 0.6 * Math.max(blob(across, down, 0.38, 0.55, 0.2, 0.32), blob(across, down, 0.62, 0.5, 0.2, 0.35)) + 0.2 * n,
  // blooms over all of it, the foot darker
  blooms: (across, down, n) => 0.45 + 0.4 * n - 0.2 * down,
  // a warm glow filling the middle
  glow: (across, down, n) => 0.35 + 0.4 * blob(across, down, 0.55, 0.55, 0.5, 0.5) + 0.25 * n,
  // a field under a dark sky
  field: (across, down, n) => (down < 0.32 + 0.06 * Math.sin(across * 5) ? 0.2 : 0.55 + 0.1 * down) + 0.25 * n,
  // a face low at the left under dark hair, the field behind it dark at the right
  portrait: (across, down, n) => 0.3 + 0.55 * blob(across, down, 0.3, 0.72, 0.32, 0.5) + 0.2 * blob(across, down, 0.25, 0.12, 0.4, 0.25) - 0.25 * blob(across, down, 0.45, 0.4, 0.12, 0.22) - 0.2 * smooth(0.6, 0.75, across) + 0.15 * n,
  // a sky of grey cloud, a gleam low at the right
  clouds: (across, down, n) => 0.55 + 0.25 * n - 0.15 * down + 0.2 * blob(across, down, 0.85, 0.8, 0.2, 0.25),
  // all in shade, mottled
  shade: (across, down, n) => 0.4 + 0.5 * n,
  // two robed figures, purple and red, at the right
  robes: (across, down, n) => 0.2 + 0.55 * Math.max(blob(across, down, 0.5, 0.65, 0.14, 0.45), blob(across, down, 0.8, 0.55, 0.16, 0.5)) + 0.15 * n,
  // night: dark, a gleam of water at the left
  night: (across, down, n) => 0.2 + 0.45 * blob(across, down, 0.35, 0.45, 0.3, 0.3) + 0.2 * n,
  // mist: a pale sky over dark land, darkest at the foot of the left
  mist: (across, down, n) => (down < 0.3 ? 0.85 - down : 0.4 - 0.2 * smooth(0.7, 1, down) * (1 - across)) + 0.15 * n,
  // a head in profile looking left, on a dark field
  profile: (across, down, n) => 0.2 + 0.5 * Math.max(blob(across, down, 0.55, 0.45, 0.28, 0.4), blob(across, down, 0.3, 0.55, 0.08, 0.08)) + 0.15 * n,
  // dusk: a bright sky over dark trees, their tops ragged
  dusk: (across, down, n) => (down < 0.7 - 0.25 * Math.abs(Math.sin(across * 7.5 + 0.4)) - 0.08 * n ? 0.85 - down * 0.5 : 0.2) + 0.15 * n,
  // lights: a lit band high in a dark room
  lights: (across, down, n) => 0.2 + 0.5 * blob(across, down, 0.45, 0.3, 0.4, 0.2) + 0.2 * n,
};

/** Each painting by archive and record: its subject and the shades it is painted in, and its frame where it is not
 *  the record's own. */
const PAINTINGS = {
  48: [
    ['pool', 'tea 8.5 3.6/.7 *.45, blu 9 2.6/1.8 *.28, lav 9.9 4/.9 *.27, gry 8.9 2.8/1.6 *.098, sag 7 1.2/1.2 *.028'],
    ['figure', 'gry 8.4 2.2/2.2 *.53, lav 6.6 1.9/1.6 *.26, snd 10.2 1.9/1.6 *.22, tea 5.3 1.3/1.9 *.087, sag 4.6 1.4/3.4 *.087, mau 5.3 1.3/1.9 *.07'],
    ['fruit', 'gry 10.6 1.2/.6 *.41, sag 5.7 .8/1.1 *.22, snd 5.6 1/1.9 *.21, pch 14.4 .4/.2 *.15, grs 4 .4/.8 *.049'],
    ['shadow', 'snd 12.3 3.1/.9 *.47, gry 12.2 1.6/1.1 *.37, sag 8.7 1/1.3 *.16, grs 6.8 1.9/2.5 *.055, pch 11.8 2.3/1.3 *.039'],
    ['blooms', 'mau 4.3 2.8/1.7 *.44, snd 8.3 5/1.9 *.31, gry 5.5 2.8/2.1 *.25, pch 1.7 .7/.9 *.048, sag 3.3 .9/.7 *.026'],
    ['glow', 'snd 2.3 .2/4.8 *.35, fir 12.7 1.7/.2 *.23, mau 7.6 2.6/.3 *.15, pch 3.5 1.7/.2 *.14, org .6 .8/.2 *.13, gry 9.2 .5/.3 *.033'],
  ],
  148: [
    ['field', 'snd 2.1 .6/5 *.43, gry 12.7 4.8/.2 *.21, sag 1.6 .3/1 *.13, grs 1.5 .6/.9 *.13, mau 2.8 1/1.9 *.11, pch 6 2/3.2 *.052'],
    ['portrait', 'snd 2.6 .4/5 *.45, gry 10.7 1.4/1.1 *.25, blu 11.3 .4/1 *.17, lav 8.4 .3/2.4 *.12, tea 10.1 .8/.8 *.058, mau 6.2 .9/2.7 *.05'],
    ['fruit', 'snd 3.4 .2/3.3 *.37, gry 10.8 1.8/.9 *.3, pch 14.5 .6/.2 *.17, sag 6.5 2.7/1.3 *.15, grs 3.1 .5/1.1 *.054, mau 6 .8/1.2 *.04'],
    ['clouds', 'gry 2.4 .2/1.9 *.83, lav 2 .5/1.2 *.17, tea 1.9 .4/1.6 *.074'],
    ['shade', 'gry 11.6 2/.7 *.38, snd 11.1 1.4/1.6 *.33, sag 7.6 .3/1.9 *.29, mau 8.1 .9/1.1 *.052, lav 9.6 1.1/.9 *.041, tea 9.2 .9/1.9 *.041'],
    ['robes', 'mau 13.2 5/1.4 *.32, red 3.2 1.3/5 *.3, snd 11 5/2.2 *.24, pch 13.2 .7/.7 *.14, rbr 7.6 .6/1.8 *.038, fir 12.8 1.1/.5 *.027'],
  ],
  348: [
    ['night', 'gry 12.5 1.6/1.4 *.5, lav 12.7 4.8/.7 *.19, tea 4.1 .7/5 *.18, snd 11.8 .8/2.9 *.13, blu 9.6 2.2/2.2 *.094, sag 7.1 1.6/2.8 *.068'],
    ['figure', 'gry 12.3 .9/.4 *.57, snd 8 1.4/2.7 *.43, mau 8.6 1.4/2.2 *.036, pch 9.5 1.8/1.8 *.025, lav 11.6 .7/.5 *.021, sag 7.3 .9/.7 *.021'],
    ['mist', 'gry 11.1 2.1/1 *.38, lav 7.3 .2/2.1 *.23, tea .5 .2/4.6 *.15, snd 12.3 5/.7 *.13, blu 4.6 2.2/.2 *.11, sag 5.9 2/1.2 *.079', 'slate'],
    ['mist', 'gry 11.1 2.1/1 *.38, lav 7.3 .2/2.1 *.23, tea .5 .2/4.6 *.15, snd 12.3 5/.7 *.13, blu 4.6 2.2/.2 *.11, sag 5.9 2/1.2 *.079'],
    ['blooms', 'mau 4.3 2.8/1.7 *.44, snd 8.3 5/1.9 *.31, gry 5.5 2.8/2.1 *.25, pch 1.7 .7/.9 *.048, sag 3.3 .9/.7 *.026'],
    ['profile', 'rbr 12.6 3.5/.2 *.55, pch 14.6 4.3/.2 *.24, red 14.5 2.4/.2 *.21, snd 13.9 1.6/.4 *.071, org 3.9 .8/1.2 *.06'],
  ],
  448: [
    ['glow', 'snd 3.7 .4/4.4 *.52, gry 10.7 2.1/.9 *.34, mau 3.5 .3/2.5 *.14, pch 5.1 1.2/3.2 *.084, fir 12.3 .5/.7 *.024'],
    ['figure', 'gry 12.3 .9/.4 *.57, snd 8 1.4/2.7 *.43, mau 8.6 1.4/2.2 *.036, pch 9.5 1.8/1.8 *.025, lav 11.6 .7/.5 *.021, sag 7.3 .9/.7 *.021'],
    ['lights', 'gry 12 3.1/.6 *.48, pch 13.8 .4/.3 *.18, snd 8.2 1.1/3.5 *.18, mau 6.1 1.1/1.6 *.16, ylw 14.2 .1/.3 *.044, lav 10.9 .8/.4 *.023'],
    ['dusk', 'gry 13.6 2.1/.2 *.42, snd 1.3 .2/5 *.38, grs 1.5 .6/1.1 *.2, sag 6 2/1.6 *.07, fir 4.2 1.3/1.9 *.065, lav 11.7 .7/.9 *.045, tea 13.7 .7/.1 *.044'],
    ['shade', 'gry 11.6 2/.7 *.38, snd 11.1 1.4/1.6 *.33, sag 7.6 .3/1.9 *.29, mau 8.1 .9/1.1 *.052, lav 9.6 1.1/.9 *.041, tea 9.2 .9/1.9 *.041'],
    ['profile', 'rbr 12.6 3.5/.2 *.55, pch 14.6 4.3/.2 *.24, red 14.5 2.4/.2 *.21, snd 13.9 1.6/.4 *.071, org 3.9 .8/1.2 *.06'],
  ],
};

/**
 * A painting: Daggerfall's own subjects - a portrait, a figure, fruit, blooms, a field, a misty shore - in its own
 * colours, each laid by the subject's light and broken into a painter's dabs, in the record's moulded frame.
 */
export function paintPainting(ctx) {
  const { archive, record, width, height, seed } = ctx;
  const [subject, canvasRule, frameName] = PAINTINGS[archive]?.[record] ?? PAINTINGS[48][record % 6];
  const canvas = shadeSpec(canvasRule),
    moulding = shadeSpec(PAINTING_FRAMES[frameName ?? FRAME_OF[record % 6]]);
  const mats = materials([
    ['canvas', RAMPS.clothRed, canvas.runs, canvas.counts],
    ['frame', RAMPS.wood, moulding.runs, moulding.counts],
  ]);
  const surf = new Surface(width, height, { tile: false });
  const light = SUBJECTS[subject];
  const rim = 4,
    innerW = width - rim * 2,
    innerH = height - rim * 2;
  // the moulding's light across it, outside in: dark, lit, lit crest, a dark line at the canvas
  const MOULD = [0.3, 0.55, 0.85, 0.05];
  surf.each((x, y, i) => {
    const edge = Math.min(x, y, width - 1 - x, height - 1 - y);
    surf.height[i] = 0;
    if (edge < rim) {
      surf.mat[i] = mats.frame;
      surf.tone[i] = MOULD[Math.floor(Math.max(0, edge))] + (hash01(seed, x, y) - 0.5) * 0.08;
      return;
    }
    const across = (x + 0.5 - rim) / innerW,
      down = (y + 0.5 - rim) / innerH;
    const mottle = fbm(seed + 1, x, y, width, height, { cells: 4, octaves: 3 });
    surf.mat[i] = mats.canvas;
    // a painter's dabs: each texel its own touch
    surf.tone[i] = light(across, down, mottle) + (hash01(seed + 2, Math.floor(x + 0.5), Math.floor(y + 0.5)) - 0.5) * 0.18;
  });
  return { surf, mats, finish: { strength: 0, edge: 0, ao: 0, cast: 0 } };
}
