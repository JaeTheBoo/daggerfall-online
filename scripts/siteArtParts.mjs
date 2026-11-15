// The things the website's pictures are made of: a sky, moons, ranges, woods, water, a walled city, ships and the
// small figures in front of them. Each is drawn from a few numbers, so one part serves many pictures.
import { box, disc, dot, fade, halo, ink, inkAt, land, line, mixInk, orb, patternOn, ridge, shade, shape, stamp, tint } from './siteArtCanvas.mjs';

/** @typedef {import('./siteArtCanvas.mjs').Sheet} Sheet */
/** @typedef {import('./siteArtCanvas.mjs').Ink} Ink */

/** The sky from its top to the horizon. @param {Sheet} sheet @param {string[]} hues */
export function sky(sheet, hues, depth = sheet.height) {
  fade(sheet, 0, 0, sheet.width, depth, hues.map((hue) => ink(hue)));
}

/** Stars, thicker near the top, a few of them bright enough to throw four rays. @param {Sheet} sheet */
export function stars(sheet, random, count, depth, bright = 0.07) {
  const dim = [ink('#5f7096'), ink('#8ea0c4'), ink('#cfe0ff'), ink('#ffe9b0')];
  for (let at = 0; at < count; at++) {
    const x = Math.floor(random() * sheet.width);
    const y = Math.floor(random() ** 1.7 * depth);
    if (random() < bright) {
      for (const [dx, dy] of [[-1, 0], [1, 0], [0, -1], [0, 1]]) dot(sheet, x + dx, y + dy, ink('#8ea0c4', 190));
      dot(sheet, x, y, ink('#ffffff'));
    } else dot(sheet, x, y, dim[Math.floor(random() * dim.length)]);
  }
}

/** A moon: its glow, its lit ball and its craters. @param {Sheet} sheet @param {string[]} hues dark to lit */
export function moon(sheet, random, cx, cy, size, hues, glow, craters = 7) {
  halo(sheet, cx, cy, size * 2.6, ink(glow), 0.16, 7);
  const inks = hues.map((hue) => ink(hue));
  orb(sheet, cx, cy, size, inks);
  for (let at = 0; at < craters; at++) {
    const turn = random() * Math.PI * 2;
    const out = random() * size * 0.72;
    const wide = 1 + random() * size * 0.16;
    const x = cx + Math.cos(turn) * out;
    const y = cy + Math.sin(turn) * out;
    disc(sheet, x + 1, y + 1, wide, inks[Math.min(inks.length - 1, 2)]);
    disc(sheet, x, y, wide, inks[0]);
  }
}

/** Thin clouds lying along the sky. @param {Sheet} sheet @param {string} hue */
export function clouds(sheet, random, top, depth, hue, count = 9, cover = 0.5) {
  const colour = ink(hue);
  for (let at = 0; at < count; at++) {
    const cx = random() * sheet.width;
    const cy = top + random() * depth;
    const wide = 30 + random() * 90;
    const tall = 2 + random() * 4;
    shade(sheet, Math.round(cx - wide), Math.round(cy - tall), Math.round(wide * 2), Math.round(tall * 2), colour, (col, row) => {
      const fromMid = ((col - cx) / wide) ** 2 + ((row - cy) / tall) ** 2;
      return fromMid >= 1 ? 0 : (1 - fromMid) * cover;
    });
  }
}

/**
 * A range seen far off. Each peak has a face the moon lights and a face in shadow, snow above `snowLine`, and the
 * haze its foot stands in.
 * @param {Sheet} sheet
 * @param {{ top: number, foot: number, hue: string, lit?: string, snow?: string, snowLine?: number, haze?: string, peaks?: number, jag?: number, floor?: number }} look
 */
export function range(sheet, random, look) {
  const count = look.peaks ?? 5;
  const peaks = Array.from({ length: count }, (_unused, at) => ({
    x: ((at + 0.15 + random() * 0.7) / count) * sheet.width,
    tall: (look.foot - look.top) * (0.5 + random() * 0.5),
    slope: 0.45 + random() * 0.5,
  }));
  const jagged = ridge(random, sheet.width, -1, 1, 0.62);
  const shadow = ink(look.hue);
  const face = mixInk(shadow, ink(look.lit ?? look.hue), 0.5);
  const snow = look.snow ? ink(look.snow) : null;
  const snowShadow = snow ? mixInk(snow, shadow, 0.5) : null;
  const floor = look.floor ?? sheet.height;
  const heights = [];
  for (let col = 0; col < sheet.width; col++) {
    let owner = peaks[0];
    let most = -Infinity;
    for (const peak of peaks) {
      const here = peak.tall - Math.abs(col - peak.x) * peak.slope;
      if (here > most) {
        most = here;
        owner = peak;
      }
    }
    const body = Math.max(0, most);
    const top = Math.round(look.foot - body - jagged[col] * (look.jag ?? 4) * (body > 0 ? 1 : 0.3));
    heights.push(top);
    const smooth = look.foot - body;
    const ragged = Math.sin(col * 0.83) * 1.5 + Math.sin(col * 0.29) * 2;
    const snowEnd = snow && look.snowLine && smooth < look.snowLine ? top + (look.snowLine - smooth) * 0.62 + ragged : -1;
    for (let row = top; row < floor; row++) {
      const lit = col > owner.x + (row - (look.foot - owner.tall)) * 0.4;
      const snowy = row < snowEnd && (row < snowEnd - 2 || patternOn(col, row, 0.5));
      dot(sheet, col, row, snowy ? (lit ? snow : snowShadow) : lit ? face : shadow);
    }
  }
  if (look.haze) {
    const reach = Math.round((look.foot - look.top) * 0.9);
    const from = look.foot - reach + 6;
    tint(sheet, 0, from, sheet.width, reach + 40, ink(look.haze), (_col, row) => Math.min(0.85, ((row - from) / reach) * 0.8));
  }
  return heights;
}

/** A pine: tiers of branches narrowing to a point. @param {Sheet} sheet @param {Ink} colour */
export function pine(sheet, x, foot, tall, colour, lit) {
  const wide = Math.max(2, Math.round(tall * 0.34));
  for (let row = 0; row < tall; row++) {
    const tier = (row % Math.max(3, Math.round(tall / 4))) / Math.max(3, Math.round(tall / 4));
    const half = Math.max(0, Math.round((row / tall) * wide * (0.55 + tier * 0.6)));
    box(sheet, x - half, foot - tall + row, half * 2 + 1, 1, colour);
    if (lit && half > 0 && row % 2 === 0) dot(sheet, x + half, foot - tall + row, lit);
  }
  box(sheet, x, foot, 1, Math.max(1, Math.round(tall / 6)), colour);
}

/** A wooded rise: rounded ground with pines standing along its line. @param {Sheet} sheet */
export function woods(sheet, random, look) {
  const heights = ridge(random, sheet.width, look.top, look.foot, look.rough ?? 0.45);
  const colour = ink(look.hue);
  land(sheet, heights, colour, look.floor ?? sheet.height);
  for (let col = 0; col < sheet.width; col += 2 + Math.floor(random() * (look.gap ?? 4))) {
    if (look.from != null && (col < look.from || col > look.to)) continue;
    pine(sheet, col, Math.round(heights[col]) + 1, (look.tall ?? 7) + Math.floor(random() * (look.vary ?? 6)), colour, look.lit ? ink(look.lit) : undefined);
  }
  return heights;
}

/**
 * Still water: its hues from the far shore to the near one, the ripples that catch the light, and the long broken
 * path a moon lays on it.
 * @param {Sheet} sheet @param {string[]} hues
 */
export function water(sheet, random, top, hues, { left = 0, width = sheet.width, glints = [], ripple = '#31486c', ripples = 130 } = {}) {
  const depth = sheet.height - top;
  fade(sheet, left, top, width, depth, hues.map((hue) => ink(hue)));
  for (let at = 0; at < ripples; at++) {
    const y = top + Math.floor(random() ** 1.4 * depth);
    const long = 2 + Math.floor(random() * (3 + ((y - top) / depth) * 9));
    box(sheet, left + Math.floor(random() * width), y, long, 1, ink(ripple, 150));
  }
  for (const glint of glints)
    for (let row = 0; row < (glint.depth ?? depth); row++) {
      const spread = (glint.wide ?? 8) + row * (glint.grow ?? 0.5);
      const dashes = Math.max(1, Math.round(spread / 5));
      for (let at = 0; at < dashes; at++) {
        if (random() < (glint.skip ?? 0.35) + (row / depth) * 0.3) continue;
        const long = 1 + Math.floor(random() * Math.max(1, spread / 3));
        box(sheet, Math.round(glint.x + (random() - 0.5) * spread * 2 - long / 2), top + row, long, 1, ink(glint.hue, glint.cover ?? 255));
      }
    }
}

/** A block of masonry with its moonlit edge and, for some, a window with a lamp behind it. @param {Sheet} sheet */
export function block(sheet, random, x, y, wide, tall, look, lamps = 0.3) {
  box(sheet, x, y, wide, tall, look.wall);
  box(sheet, x + wide - 1, y, 1, tall, look.edge);
  if (wide >= 4 && tall >= 5 && random() < lamps) {
    const lampX = x + 1 + Math.floor(random() * (wide - 3));
    const lampY = y + 2 + Math.floor(random() * Math.max(1, tall - 5));
    box(sheet, lampX, lampY, 1, 2, random() < 0.75 ? look.lamp : look.ember);
  }
}

/** A pitched roof over a block. @param {Sheet} sheet */
export function gable(sheet, x, y, wide, look) {
  const tall = Math.ceil(wide / 2);
  for (let row = 0; row < tall; row++) {
    const half = Math.round(((row + 1) / tall) * (wide / 2));
    const from = Math.round(x + wide / 2 - half);
    box(sheet, from, y - tall + row, half * 2, 1, look.roof);
    dot(sheet, from + half * 2 - 1, y - tall + row, look.edge);
  }
}

/** A tower: its shaft, its battlements or its pointed cap, and a flag for some. @param {Sheet} sheet */
export function tower(sheet, random, x, foot, wide, tall, look, { cap = 'teeth', flag = false } = {}) {
  block(sheet, random, x, foot - tall, wide, tall, look, 0.8);
  if (cap === 'teeth') {
    box(sheet, x - 1, foot - tall - 2, wide + 2, 2, look.wall);
    for (let col = -1; col <= wide; col += 2) box(sheet, x + col, foot - tall - 4, 1, 2, look.wall);
    dot(sheet, x + wide, foot - tall - 2, look.edge);
    dot(sheet, x + wide, foot - tall - 1, look.edge);
  } else {
    const spire = Math.round(wide * 1.5);
    for (let row = 0; row < spire; row++) {
      const half = ((row + 1) / spire) * (wide / 2 + 1);
      box(sheet, Math.round(x + wide / 2 - half), foot - tall - spire + row, Math.max(1, Math.round(half * 2)), 1, look.roof);
      dot(sheet, Math.round(x + wide / 2 + half) - 1, foot - tall - spire + row, look.edge);
    }
    if (flag) {
      const tip = foot - tall - spire;
      box(sheet, Math.round(x + wide / 2), tip - 5, 1, 5, look.wall);
      box(sheet, Math.round(x + wide / 2) + 1, tip - 5, 3, 2, look.flag);
    }
  }
}

/**
 * A walled city on its hill: houses in tiers up the slope, a wall with towers round its foot, a temple, and the
 * keep on the crown.
 * @param {Sheet} sheet
 */
export function city(sheet, random, left, foot, wide, rise, hues) {
  const look = {
    wall: ink(hues.wall),
    edge: ink(hues.edge),
    roof: ink(hues.roof),
    lamp: ink(hues.lamp ?? '#ffcf6b'),
    ember: ink(hues.ember ?? '#ff9a3c'),
    flag: ink(hues.flag ?? '#d8331c'),
  };
  const crest = (col) => {
    const along = (col - left) / wide;
    return along <= 0 || along >= 1 ? foot : foot - rise * Math.sin(along * Math.PI) ** 0.8;
  };
  const hill = Array.from({ length: wide }, (_unused, col) => crest(left + col));
  land(sheet, hill, ink(hues.hill), foot + 4, left);
  for (let tier = 0; tier < 5; tier++) {
    const up = 1 - tier * 0.19;
    const far = mixInk(look.wall, ink(hues.haze ?? hues.edge), (1 - tier / 4) * 0.35);
    const tierLook = { ...look, wall: far, roof: mixInk(look.roof, ink(hues.haze ?? hues.edge), (1 - tier / 4) * 0.3) };
    for (let col = left + wide * 0.08 + random() * 4; col < left + wide * 0.92; ) {
      const houseWide = 5 + Math.floor(random() * 6);
      const houseTall = 5 + Math.floor(random() * 8);
      const ground = Math.round(foot - (foot - crest(col + houseWide / 2)) * up) + 2;
      if (foot - ground > 4) {
        block(sheet, random, Math.round(col), ground - houseTall, houseWide, houseTall + 2, tierLook, 0.22 + tier * 0.09);
        if (random() < 0.75) gable(sheet, Math.round(col), ground - houseTall, houseWide, tierLook);
      }
      col += houseWide + Math.floor(random() * 3) - 1;
    }
  }
  const crown = left + wide * 0.5;
  const top = Math.round(crest(crown));
  block(sheet, random, Math.round(crown - 19), top - 22, 38, 26, look, 1);
  for (let col = -18; col <= 17; col += 2) box(sheet, Math.round(crown + col), top - 24, 1, 2, look.wall);
  for (const [dx, lampY] of [[-12, -15], [-6, -15], [4, -15], [10, -15], [-9, -8], [7, -8]]) box(sheet, Math.round(crown + dx), top + lampY, 1, 3, look.lamp);
  tower(sheet, random, Math.round(crown - 24), top + 4, 8, 38, look, { cap: 'spire' });
  tower(sheet, random, Math.round(crown + 16), top + 4, 8, 34, look, { cap: 'spire' });
  tower(sheet, random, Math.round(crown - 5), top - 18, 11, 28, look, { cap: 'spire', flag: true });
  const shrine = left + wide * 0.24;
  const shrineFoot = Math.round(crest(shrine)) + 3;
  block(sheet, random, Math.round(shrine - 7), shrineFoot - 14, 14, 16, look, 1);
  disc(sheet, shrine, shrineFoot - 14, 7, look.roof, 6);
  box(sheet, Math.round(shrine), shrineFoot - 27, 1, 8, look.roof);
  box(sheet, Math.round(shrine - 7), shrineFoot - 14, 14, 16, look.wall);
  box(sheet, Math.round(shrine + 6), shrineFoot - 14, 1, 16, look.edge);
  box(sheet, Math.round(shrine - 1), shrineFoot - 9, 2, 5, look.lamp);
  for (let col = left + 6; col < left + wide - 6; col++) {
    const along = (col - left) / wide;
    const wallTop = Math.round(foot - rise * 0.2 * Math.sin(along * Math.PI) ** 0.6) - 7;
    box(sheet, col, wallTop, 1, foot - wallTop + 3, look.wall);
    if (col % 2 === 0) dot(sheet, col, wallTop - 1, look.wall);
    if (col % 2 === 0) dot(sheet, col, wallTop, look.edge);
  }
  for (let at = 0; at <= 6; at++) {
    const col = Math.round(left + 8 + (at / 6) * (wide - 24));
    const along = (col + 3 - left) / wide;
    tower(sheet, random, col, foot + 3, 7, Math.round(rise * 0.2 * Math.sin(along * Math.PI) ** 0.6) + 17, look, { cap: at % 3 === 1 ? 'spire' : 'teeth' });
  }
  const gate = Math.round(left + wide * 0.62);
  box(sheet, gate, foot - 6, 5, 9, ink('#05070d'));
  dot(sheet, gate - 1, foot - 5, look.ember);
  dot(sheet, gate + 5, foot - 5, look.ember);
}

const SHIP_INKS = (hues) => ({ hull: ink(hues.hull), edge: ink(hues.edge), sail: ink(hues.sail), shade: ink(hues.sailShade), lamp: ink('#ffcf6b'), flag: ink(hues.flag ?? '#d8331c') });

/** A three-masted ship on the water, seen from the side, her bow to the left. @param {Sheet} sheet */
export function galleon(sheet, x, waterline, hues, size = 1) {
  const look = SHIP_INKS(hues);
  const at = (px, py) => [x + px * size, waterline + py * size];
  shape(sheet, [at(2, -8), at(9, -6), at(33, -6), at(37, -12), at(47, -12), at(46, -4), at(41, 0), at(8, 0), at(3, -4)], look.hull);
  line(sheet, ...at(2, -8), ...at(-8, -13), look.hull);
  line(sheet, ...at(37, -12), ...at(47, -12), look.edge);
  for (const [mastX, mastTall, sails] of [[12, 30, [10, 8]], [24, 37, [13, 11, 8]], [36, 28, [9, 7]]]) {
    line(sheet, ...at(mastX, -6), ...at(mastX, -6 - mastTall), look.hull);
    let foot = -10;
    for (const sailWide of sails) {
      const sailTall = 8 * size;
      const [sx, sy] = at(mastX - sailWide / 2, foot - 8);
      box(sheet, sx, sy, sailWide * size, sailTall, look.sail);
      shade(sheet, sx, sy + Math.round(sailTall / 2), sailWide * size, Math.ceil(sailTall / 2), look.shade, () => 0.5);
      box(sheet, sx, sy + sailTall - 1, sailWide * size, 1, look.shade);
      foot -= 10;
    }
  }
  line(sheet, ...at(-8, -13), ...at(12, -36), look.hull);
  line(sheet, ...at(36, -34), ...at(47, -12), look.hull);
  box(sheet, ...at(24, -46), 4 * size, 2 * size, look.flag);
  for (const [lampX, lampY] of [[45, -14], [42, -8], [44, -8], [4, -10]]) dot(sheet, ...at(lampX, lampY), look.lamp);
}

/** An airship: a long bag of gas, the hull slung under it, a fin and her lamps. @param {Sheet} sheet */
export function airship(sheet, x, y, hues, size = 1) {
  const look = SHIP_INKS(hues);
  const at = (px, py) => [x + px * size, y + py * size];
  disc(sheet, ...at(22, 8), 22 * size, look.sail, 8 * size);
  shade(sheet, x, y + 8 * size, 45 * size, 9 * size, look.shade, (_col, row) => (row - y - 8 * size) / (9 * size));
  for (const rib of [8, 15, 22, 29, 36]) line(sheet, ...at(rib, 2), ...at(rib, 15), look.shade);
  shape(sheet, [at(40, 4), at(50, -1), at(50, 16), at(40, 12)], look.shade);
  for (const rope of [10, 18, 26, 34]) line(sheet, ...at(rope, 15), ...at(rope, 22), look.hull);
  shape(sheet, [at(6, 22), at(38, 22), at(35, 29), at(11, 29)], look.hull);
  line(sheet, ...at(6, 22), ...at(38, 22), look.edge);
  line(sheet, ...at(6, 22), ...at(0, 19), look.hull);
  for (const lampX of [12, 20, 28]) dot(sheet, ...at(lampX, 25), look.lamp);
  dot(sheet, ...at(38, 21), look.lamp);
  box(sheet, ...at(22, -4), 1, 4 * size, look.hull);
  box(sheet, ...at(23, -4), 4 * size, 2 * size, look.flag);
}

/** A gate to the Deadlands: two horns of black stone and the fire that stands between them. @param {Sheet} sheet */
export function breach(sheet, x, foot, tall = 22) {
  const stone = ink('#090409');
  halo(sheet, x, foot - tall * 0.5, tall * 1.5, ink('#ff3b1c'), 0.3, 6);
  for (const side of [-1, 1]) {
    for (let row = 0; row < tall; row++) {
      const lean = Math.round(Math.sin((row / tall) * Math.PI) * tall * 0.28);
      box(sheet, x + side * (lean + 2) - (side < 0 ? 2 : 0), foot - row, 3 - Math.floor((row / tall) * 2), 1, stone);
    }
    line(sheet, x + side * 2, foot - tall, x + side * 5, foot - tall - 5, stone);
  }
  for (let row = 1; row < tall - 1; row++) {
    const half = Math.max(0, Math.round(Math.sin((row / tall) * Math.PI) * tall * 0.24) - 1);
    box(sheet, x - half, foot - row, half * 2 + 1, 1, ink('#e2401a'));
    if (half > 1) box(sheet, x - half + 1, foot - row, half * 2 - 1, 1, ink('#ff8a2a'));
    if (half > 2 && row % 2) box(sheet, x - 1, foot - row, 2, 1, ink('#ffe07a'));
  }
}

const WANDERER = [
  '....hh....',
  '...hhhh...',
  '...hssh...',
  '...hssh...',
  '..cccccc.w',
  '.cccccccc.w',
  '.ccccbccc.w',
  '.ccccbccc.w',
  '.ccccbcccw',
  '.cccccccc.w',
  '..cccccc..w',
  '..cccccc..w',
  '..cc..cc..w',
  '..cc..cc..w',
  '..cc..cc..w',
  '.bbb..bbb.w',
];

/** A traveller in a hooded cloak with a staff, standing with the light behind. @param {Sheet} sheet */
export function wanderer(sheet, x, foot, hues = {}, flip = false) {
  stamp(sheet, WANDERER, x, foot - WANDERER.length, { h: ink(hues.hood ?? '#0a0d16'), s: ink(hues.skin ?? '#1a1f2e'), c: ink(hues.cloak ?? '#0a0d16'), b: ink(hues.belt ?? '#3a2a1a'), w: ink(hues.staff ?? '#2a2118') }, { flip });
}

const FLAME = ['...y...', '..yy...', '..yoy..', '.yooy..', '.oyyoo.', '.orwyo.', 'rorwyor', '.rroor.'];

/** A camp fire: its light on the ground about it, its logs and its flame. @param {Sheet} sheet */
export function campfire(sheet, x, foot, reach = 26) {
  halo(sheet, x + 3, foot - 4, reach, ink('#ff8a2a'), 0.26, 6);
  stamp(sheet, FLAME, x, foot - FLAME.length, { y: ink('#ffd34a'), o: ink('#ff8a2a'), r: ink('#d8331c'), w: ink('#fff3c4') });
  box(sheet, x - 1, foot, 9, 1, ink('#2a1a10'));
  box(sheet, x, foot + 1, 7, 1, ink('#140c08'));
}

/** The near ground: black land with a moonlit lip and tufts of grass. @param {Sheet} sheet */
export function nearGround(sheet, random, look) {
  const heights = ridge(random, sheet.width, look.top, look.foot, look.rough ?? 0.5);
  const from = look.from ?? 0;
  const to = look.to ?? sheet.width;
  const shaped = heights.map((height, col) => {
    if (col < from || col >= to) return sheet.height + 1;
    const edge = Math.min(col - from, to - col) / (look.slope ?? 60);
    return height + Math.max(0, 1 - edge) ** 2 * (look.drop ?? 60);
  });
  land(sheet, shaped, ink(look.hue));
  for (let col = from; col < to; col++) {
    const lip = Math.round(shaped[col]);
    if (lip >= sheet.height) continue;
    if (look.lit) dot(sheet, col, lip, ink(look.lit));
    if (random() < (look.tufts ?? 0.3)) box(sheet, col, lip - 1 - Math.floor(random() * 2), 1, 2, ink(look.hue));
  }
  return shaped;
}

/** Light thrown on the edge of the ground near a fire. @param {Sheet} sheet */
export function fireLit(sheet, heights, x, reach, hue = '#c0622a') {
  for (let col = x - reach; col <= x + reach; col++) {
    const lip = Math.round(heights[col] ?? sheet.height);
    const share = 1 - Math.abs(col - x) / reach;
    if (lip < sheet.height && patternOn(col, lip, share * 1.2)) dot(sheet, col, lip, ink(hue));
  }
}

const FIGURES = {
  warrior: ['.....hh...w', '....hhhh..w', '....hssh..w', '....hhhh..w', '...aaaaaa.w', '.ddaaaaaaaw', 'dddaaaaaa..', 'dddaaaaa...', 'dddaaaaa...', '.d.aaaa....', '...aaaa....', '...aa.aa...', '...aa.aa...', '...aa.aa...', '...aa.aa...', '..bbb.bbb..'],
  mage: ['.....h....o', '....hh...ooo', '...hhhh...o', '...hssh...w', '..hhhhhh..w', '..cccccc..w', '.ccccccccw.', '.cccccccc.w', '.cccccccc.w', '.cccccccc.w', '.cccccccc.w', '.cccccccc.w', '.cccccccc.w', '.cccccccc.w', '.cccccccc.w', '.cccccccc.w'],
  archer: ['....hh.....', '...hhhh..w.', '...hssh.w..', '...hhhh.w..', '..aaaaaaw..', '.aaaaaaawww', '.aaaaaaaw..', '..aaaaa.w..', '..aaaaa.w..', '..aaaaa..w.', '..aaaa.....', '..aa.aa....', '..aa.aa....', '..aa.aa....', '..aa.aa....', '.bbb.bbb...'],
  rider: ['........hh.........', '.......hhhh...w....', '.......hssh...w....', '......ccccc...w....', '.....ccccccc..w.mm.', '.....cccccccc.wmmmm', '...mmmmcccmmmmmmmmm', '..mmmmmmmmmmmmmm.mm', '.mmmmmmmmmmmmmmm...', 'mm.mmmmmmmmmmmmm...', 'm..mmmmmmmmmmmm....', '...mmm.....mmm.....', '...mm.......mm.....', '...mm.......mm.....', '...mm.......mm.....', '..mmm......mmm.....'],
  seated: ['....hh...', '...hhhh..', '...hssh..', '..cccccc.', '.cccccccc', '.cccccccc', 'ccccccccc', 'ccccccccc'],
};

/** A small figure by its kind, dark against the light, with one bright cell where it carries a flame or a spell. */
export function figure(sheet, kind, x, foot, hues = {}, flip = false) {
  const dark = ink(hues.body ?? '#06080f');
  const rows = FIGURES[kind];
  stamp(sheet, rows, x, foot - rows.length, { h: dark, s: ink(hues.skin ?? '#1a1f2e'), a: dark, c: dark, d: ink(hues.shield ?? '#141a2a'), b: dark, m: dark, w: ink(hues.arm ?? '#1c2233'), o: ink(hues.orb ?? '#7fd4ff') }, { flip });
}

const DRAGON = ['......................ww..', '....................wwww..', '..................wwwww...', 'h...............wwwwww....', 'hhh...........wwwwwww.....', '.hhhh.......wwwwwwww......', '..hbbbbbbbbbbbbbbb........', '...bbbbbbbbbbbbbbbbbt.....', '.....bbbbbbbbbbbb..ttt....', '.......wwwwww........ttt..', '........wwww...........tt.', '.........ww.............t.'];

/** A dragon on the wing, far off. @param {Sheet} sheet */
export function dragon(sheet, x, y, hue = '#070a14', flip = false) {
  const dark = ink(hue);
  stamp(sheet, DRAGON, x, y, { h: dark, b: dark, w: dark, t: dark }, { flip });
}

/** The coils of a sea serpent standing out of the water, its head raised. @param {Sheet} sheet */
export function serpent(sheet, x, waterline, hues = {}) {
  const body = ink(hues.body ?? '#0b2428');
  const rim = ink(hues.rim ?? '#3f8a80');
  for (const [arcX, reach] of [[34, 7], [56, 5], [72, 3]])
    for (let turn = 0; turn <= 40; turn++) {
      const bend = (turn / 40) * Math.PI;
      const px = x + arcX + Math.cos(bend) * reach * 1.3;
      const py = waterline - Math.sin(bend) * reach * 1.5;
      disc(sheet, px, py, reach > 4 ? 2.4 : 1.6, body);
      dot(sheet, px, py - (reach > 4 ? 3 : 2), rim);
    }
  for (let turn = 0; turn <= 50; turn++) {
    const along = turn / 50;
    const px = x + 22 - along * 16 - Math.sin(along * Math.PI) * 5;
    const py = waterline - along * 34;
    disc(sheet, px, py, 3.4 - along * 1.2, body);
    dot(sheet, px + 3 - along, py - 1, rim);
  }
  shape(sheet, [[x + 8, waterline - 39], [x - 6, waterline - 35], [x - 8, waterline - 31], [x + 2, waterline - 30], [x + 9, waterline - 33]], body);
  dot(sheet, x + 1, waterline - 35, ink(hues.eye ?? '#ffd34a'));
  for (const fin of [waterline - 30, waterline - 24, waterline - 18]) line(sheet, x + 12, fin, x + 16, fin - 3, body);
}

/** A lighthouse on its rock, its lamp lit and its beam thrown two ways. @param {Sheet} sheet */
export function lighthouse(sheet, x, foot, tall, hues) {
  const wall = ink(hues.wall);
  const edge = ink(hues.edge);
  const lamp = ink('#ffe9a8');
  const top = foot - tall;
  shape(sheet, [[x - 6, top - 4], [x - 90, top - 22], [x - 90, top + 4]], ink('#ffe9a8', 46));
  shape(sheet, [[x + 6, top - 4], [x + 70, top - 16], [x + 70, top + 2]], ink('#ffe9a8', 34));
  halo(sheet, x, top - 4, 16, lamp, 0.35, 5);
  shape(sheet, [[x - 4, top], [x + 4, top], [x + 7, foot], [x - 7, foot]], wall);
  line(sheet, x + 4, top, x + 7, foot, edge);
  for (let band = 1; band < 4; band++) box(sheet, x - 5 - band, top + Math.round((tall * band) / 4), 11 + band * 2, 2, ink(hues.roof));
  box(sheet, x - 6, top - 1, 13, 1, wall);
  box(sheet, x - 3, top - 7, 7, 6, lamp);
  box(sheet, x - 4, top - 8, 9, 1, wall);
  shape(sheet, [[x - 4, top - 8], [x + 5, top - 8], [x + 0.5, top - 13]], ink(hues.roof));
  box(sheet, x - 1, foot - 6, 2, 4, lamp);
}

/** A signal tower with a fire burning on its top. @param {Sheet} sheet */
export function beacon(sheet, random, x, foot, tall, hues, lit = true) {
  const look = { wall: ink(hues.wall), edge: ink(hues.edge), roof: ink(hues.roof), lamp: ink('#ffcf6b'), ember: ink('#ff9a3c'), flag: ink('#d8331c') };
  if (lit) halo(sheet, x + 3, foot - tall - 7, 20, ink('#ff8a2a'), 0.32, 6);
  tower(sheet, random, x, foot, 7, tall, look, { cap: 'teeth' });
  if (lit) stamp(sheet, FLAME, x, foot - tall - 4 - FLAME.length, { y: ink('#ffd34a'), o: ink('#ff8a2a'), r: ink('#d8331c'), w: ink('#fff3c4') });
}

/** A siege engine: its frame, its long arm and its sling. @param {Sheet} sheet */
export function trebuchet(sheet, x, foot, colour) {
  shape(sheet, [[x, foot], [x + 4, foot], [x + 14, foot - 22], [x + 12, foot - 22]], colour);
  shape(sheet, [[x + 26, foot], [x + 22, foot], [x + 12, foot - 22], [x + 14, foot - 22]], colour);
  box(sheet, x - 2, foot, 30, 2, colour);
  line(sheet, x - 14, foot - 8, x + 32, foot - 34, colour);
  line(sheet, x - 14, foot - 9, x + 32, foot - 35, colour);
  box(sheet, x + 28, foot - 34, 7, 8, colour);
  line(sheet, x - 14, foot - 8, x - 18, foot - 1, colour);
  disc(sheet, x - 18, foot, 1.5, colour);
}

/** A tent with its pole and a pennant. @param {Sheet} sheet */
export function tent(sheet, x, foot, wide, colour, edge, pennant) {
  const tall = Math.round(wide * 0.7);
  shape(sheet, [[x, foot], [x + wide, foot], [x + wide / 2, foot - tall]], colour);
  line(sheet, x + wide / 2, foot - tall, x + wide, foot, edge);
  box(sheet, x + Math.round(wide / 2) - 1, foot - Math.round(tall * 0.45), 2, Math.round(tall * 0.45), ink('#ffb45a'));
  box(sheet, x + Math.round(wide / 2), foot - tall - 5, 1, 5, colour);
  box(sheet, x + Math.round(wide / 2) + 1, foot - tall - 5, 3, 2, pennant);
}

/** A standard on a tall pole, its cloth hanging. @param {Sheet} sheet */
export function standard(sheet, x, foot, tall, pole, cloth, mark) {
  box(sheet, x, foot - tall, 1, tall, pole);
  box(sheet, x - 4, foot - tall, 9, 1, pole);
  for (let row = 0; row < 12; row++) box(sheet, x - 3, foot - tall + 1 + row, row > 9 ? 7 - (row - 9) * 2 : 7, 1, cloth);
  box(sheet, x - 1, foot - tall + 4, 3, 3, mark);
}

/** A market stall: posts, a striped awning, a counter with wares and a lantern. @param {Sheet} sheet */
export function stall(sheet, x, foot, wide, hues) {
  const wood = ink(hues.wood ?? '#0a0d16');
  box(sheet, x, foot - 16, 1, 16, wood);
  box(sheet, x + wide - 1, foot - 16, 1, 16, wood);
  for (let col = 0; col < wide + 4; col++) {
    const stripe = Math.floor(col / 3) % 2 ? ink(hues.awning) : ink(hues.awningAlt);
    box(sheet, x - 2 + col, foot - 20, 1, 4 + (col % 3 === 1 ? 1 : 0), stripe);
  }
  box(sheet, x - 1, foot - 7, wide + 2, 7, wood);
  box(sheet, x - 1, foot - 7, wide + 2, 1, ink(hues.edge ?? '#33466b'));
  for (let col = 2; col < wide - 2; col += 3) box(sheet, x + col, foot - 9, 2, 2, ink(col % 2 ? '#c9953f' : '#7fb08a'));
  halo(sheet, x + Math.round(wide / 2), foot - 13, 12, ink('#ffb45a'), 0.3, 5);
  box(sheet, x + Math.round(wide / 2), foot - 14, 2, 3, ink('#ffd98a'));
}

/** A stack of crates and a barrel. @param {Sheet} sheet */
export function crates(sheet, x, foot, colour, edge) {
  for (const [dx, dy, size] of [[0, 0, 7], [8, 0, 6], [3, -7, 6]]) {
    box(sheet, x + dx, foot - size + dy, size, size, colour);
    box(sheet, x + dx, foot - size + dy, size, 1, edge);
    box(sheet, x + dx + size - 1, foot - size + dy, 1, size, edge);
  }
  disc(sheet, x + 18, foot - 4, 3, colour, 4);
  box(sheet, x + 15, foot - 5, 7, 1, edge);
}

/** A signpost with two boards. @param {Sheet} sheet */
export function signpost(sheet, x, foot, colour, edge) {
  box(sheet, x, foot - 18, 2, 18, colour);
  shape(sheet, [[x - 9, foot - 17], [x + 8, foot - 17], [x + 11, foot - 15], [x + 8, foot - 13], [x - 9, foot - 13]], colour);
  shape(sheet, [[x + 10, foot - 11], [x - 7, foot - 11], [x - 10, foot - 9], [x - 7, foot - 7], [x + 10, foot - 7]], colour);
  box(sheet, x - 9, foot - 17, 17, 1, edge);
}

/**
 * A gatehouse seen close: two great towers, the wall between them, the arch with its grille, torches and hanging
 * standards.
 * @param {Sheet} sheet
 */
export function gatehouse(sheet, random, x, foot, hues) {
  const look = { wall: ink(hues.wall), edge: ink(hues.edge), roof: ink(hues.roof), lamp: ink('#ffcf6b'), ember: ink('#ff9a3c'), flag: ink(hues.flag ?? '#d8331c') };
  box(sheet, x - 150, foot - 46, 300, 50, look.wall);
  for (let col = -150; col < 150; col += 6) box(sheet, x + col, foot - 51, 3, 5, look.wall);
  shade(sheet, x - 150, foot - 44, 300, 46, look.edge, (col, row) => ((col + row * 3) % 17 === 0 ? 0.6 : 0.04));
  for (const side of [-1, 1]) {
    const left = side < 0 ? x - 58 : x + 30;
    box(sheet, left, foot - 104, 28, 108, look.wall);
    box(sheet, left + 27, foot - 104, 1, 108, look.edge);
    box(sheet, left - 3, foot - 110, 34, 6, look.wall);
    for (let col = -3; col < 31; col += 5) box(sheet, left + col, foot - 116, 3, 6, look.wall);
    for (const lampY of [-88, -62]) box(sheet, left + 12, foot + lampY, 3, 7, look.lamp);
    halo(sheet, left + 13, foot - 30, 16, ink('#ff8a2a'), 0.3, 5);
    box(sheet, left + 12, foot - 33, 3, 4, ink('#ffd34a'));
    box(sheet, left + 13, foot - 29, 1, 5, look.roof);
    for (let row = 0; row < 26; row++) box(sheet, left + 6, foot - 100 + row, row > 21 ? 16 - (row - 21) * 4 : 16, 1, look.flag);
    box(sheet, left + 12, foot - 92, 4, 4, look.lamp);
  }
  box(sheet, x - 30, foot - 70, 60, 74, look.wall);
  for (let col = -30; col < 30; col += 6) box(sheet, x + col, foot - 75, 3, 5, look.wall);
  disc(sheet, x, foot - 34, 17, ink('#03050a'));
  box(sheet, x - 17, foot - 34, 35, 38, ink('#03050a'));
  for (let col = -15; col <= 15; col += 5) box(sheet, x + col, foot - 49, 1, 53, look.edge);
  for (let row = -44; row < 0; row += 7) box(sheet, x - 17, foot + row, 35, 1, look.edge);
  halo(sheet, x, foot - 8, 26, ink('#ffb45a'), 0.2, 5);
}

/** A great hall on a height: steps, a row of columns, a pediment and two braziers. @param {Sheet} sheet */
export function hall(sheet, x, foot, hues) {
  const wall = ink(hues.wall);
  const edge = ink(hues.edge);
  for (let step = 0; step < 4; step++) box(sheet, x - 62 - step * 4, foot - 4 + step * 2, 124 + step * 8, 2, step % 2 ? wall : edge);
  box(sheet, x - 56, foot - 50, 112, 46, ink('#04060c'));
  for (let col = -52; col <= 46; col += 14) {
    box(sheet, x + col, foot - 50, 6, 46, wall);
    box(sheet, x + col + 5, foot - 50, 1, 46, edge);
    box(sheet, x + col - 1, foot - 52, 8, 2, wall);
  }
  box(sheet, x - 60, foot - 58, 120, 6, wall);
  box(sheet, x - 60, foot - 58, 120, 1, edge);
  shape(sheet, [[x - 62, foot - 58], [x + 62, foot - 58], [x, foot - 84]], wall);
  line(sheet, x, foot - 84, x + 62, foot - 58, edge);
  disc(sheet, x, foot - 67, 5, ink('#c9953f'));
  disc(sheet, x, foot - 67, 3, wall);
  halo(sheet, x, foot - 20, 40, ink('#ffb45a'), 0.22, 6);
  box(sheet, x - 7, foot - 30, 14, 26, ink('#ffcf6b'));
  box(sheet, x - 5, foot - 28, 10, 24, ink('#fff0c0'));
  for (const side of [-1, 1]) {
    const bx = x + side * 78;
    halo(sheet, bx, foot - 16, 20, ink('#ff8a2a'), 0.3, 5);
    box(sheet, bx - 1, foot - 9, 2, 11, wall);
    box(sheet, bx - 4, foot - 11, 8, 2, wall);
    stamp(sheet, FLAME, bx - 3, foot - 11 - FLAME.length, { y: ink('#ffd34a'), o: ink('#ff8a2a'), r: ink('#d8331c'), w: ink('#fff3c4') });
  }
}

/** A sun or a low moon sitting on the horizon, with its glow. @param {Sheet} sheet */
export function sun(sheet, x, y, size, hue, glow, strength = 0.2, rings = 8) {
  halo(sheet, x, y, size * 5, ink(glow), strength, rings);
  disc(sheet, x, y, size, ink(hue));
}

/** A road running from the near ground away to a point on the horizon. @param {Sheet} sheet */
export function road(sheet, nearX, nearY, nearWide, farX, farY, colour, edge) {
  shape(sheet, [[nearX - nearWide / 2, nearY], [nearX + nearWide / 2, nearY], [farX + 1, farY], [farX - 1, farY]], colour);
  line(sheet, nearX + nearWide / 2, nearY, farX + 1, farY, edge);
}

/** Bands of northern light hanging in the sky. @param {Sheet} sheet */
export function aurora(sheet, random, top, depth, hues) {
  for (let band = 0; band < hues.length; band++) {
    const colour = ink(hues[band]);
    const phase = random() * 6;
    for (let col = 0; col < sheet.width; col++) {
      const y = top + band * (depth / hues.length) * 0.6 + Math.sin(col / 46 + phase) * 12 + Math.sin(col / 17 + phase * 2) * 4;
      const tall = 16 + Math.sin(col / 29 + phase) * 8;
      for (let row = 0; row < tall; row++) if (patternOn(col, Math.round(y + row), (1 - row / tall) * 0.5)) dot(sheet, col, Math.round(y + row), colour);
    }
  }
}

/** The ink at a cell as a plain colour, for a test that asks whether a part was drawn. */
export const partInkAt = inkAt;
