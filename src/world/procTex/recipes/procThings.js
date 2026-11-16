// @ts-check
// Everything else the forged world wears: the solid colours, the roofs and the doors of every climate, the dungeons'
// three sets, and the archives that stand alone - tapestries, signs, hedges, ships, gravestones, furniture, the
// special places' walls. Each is painted by its kind (a few words an archive) and, where an archive holds many kinds,
// by the use the forges name its record for (a wall, a door, a floor, a cloth, a prop).
import { Surface } from '../procSurface.js';
import { materials } from '../procRamps.js';
import { hash01, stream, fbm } from '../procNoise.js';
import { straw, barrelTiles, shingles, mottle, blocks, rubble, planks, grass, cracks, drips, fleck, crag, grime } from '../procMaterials.js';
import { door, windowAt, frame, band, shelves, runes, strap } from '../procFeatures.js';
import { paintSurfaceKind } from './procRooms.js';
import { PALETTE_RGB } from '../procPalette.js';

/** Each climate's roofs, record by record: a kind and its material. */
const ROOFS = {
  69: [['tiles', 'dirtDark'], ['tiles', 'dirt'], ['shingles', 'sandstone'], ['straw', 'thatch']],
  169: [['straw', 'thatch'], ['sod', 'grass'], ['tiles', 'roofTile'], ['shingles', 'shingle']],
  369: [['straw', 'thatch'], ['sod', 'grass'], ['tiles', 'roofTile'], ['shingles', 'shingle']],
  469: [['sod', 'grassSwamp'], ['straw', 'thatch'], ['slate', 'slate'], ['shingles', 'shingle']],
};

/** Each climate's doors, record by record. */
const DOORS = {
  74: [['strapped', 'woodPale'], ['xbrace', 'woodPale'], ['grille', 'woodPale'], ['clad', 'woodPale']],
  174: [['strapped', 'woodDark'], ['plank', 'woodDark'], ['grille', 'woodDark'], ['iron', 'woodDark']],
  374: [['zbrace', 'wood'], ['plank', 'wood'], ['grille', 'wood'], ['strapped', 'wood']],
  474: [['xbrace', 'woodGrey'], ['plank', 'woodGrey'], ['strapped', 'woodGrey'], ['grille', 'woodGrey']],
};

/** The dungeons' three sets, by climate: their stones. */
const DUNGEON_STONE = { 0: ['sandstone', 'brickTan'], 100: ['stone', 'stoneDark'], 300: ['rubbleWarm', 'stone'], 400: ['stoneGreen', 'stoneDark'] };

/** The archives that stand alone: their kind and material (the uses a record is named for choose within it). */
const LONE = {
  6: ['building', 'sandstone'],
  33: ['leaves', 'leafDark'],
  46: ['stone', 'sandstone'],
  50: ['ship', 'wood'],
  56: ['building', 'stoneDark'],
  57: ['cloth', 'clothRed'],
  67: ['boards', 'wood'],
  71: ['shelves', 'wood'],
  72: ['shelves', 'woodDark'],
  73: ['grave', 'stone'],
  81: ['books', 'woodDark'],
  85: ['stone', 'stone'],
  86: ['stone', 'stoneDark'],
  87: ['hearth', 'stone'],
  88: ['boards', 'woodPale'],
  89: ['leaves', 'leaf'],
  90: ['furniture', 'wood'],
  92: ['furniture', 'woodDark'],
  93: ['iron', 'iron'],
  121: ['arch', 'stone'],
  131: ['building', 'stone'],
  132: ['building', 'stoneBlue'],
  133: ['building', 'stoneDark'],
  146: ['arch', 'stone'],
  149: ['building', 'stoneDark'],
  151: ['building', 'wood'],
  154: ['building', 'stoneGreen'],
  156: ['building', 'stoneDark'],
  167: ['arch', 'sandstone'],
  171: ['boards', 'wood'],
  172: ['boards', 'woodGrey'],
  321: ['arch', 'stone'],
  331: ['building', 'stoneDark'],
  333: ['sign', 'wood'],
  349: ['building', 'stoneBlue'],
  351: ['building', 'stone'],
};

/** The materials every thing may ask for. */
const NAMES = ['black', 'mortar', 'iron', 'rust', 'glassDark', 'glassBlue', 'gold', 'bronze', 'stone', 'stoneDark', 'wood', 'woodDark', 'woodPale', 'snow', 'fire', 'clothRed', 'clothBlue', 'clothGreen', 'clothYellow', 'parchment', 'leafDark', 'leaf'];
const kitMats = (...more) => {
  const list = [...new Set([...NAMES, ...more])];
  return materials([...list, ...more.map((n) => `${n}:dim`)]);
};

/** A solid colour: archive 0's record is that palette index, archive 1's the index past 128. */
function paintSolid(ctx) {
  const index = (ctx.archive === 1 ? 128 : 0) + ctx.record;
  const data = new Uint8Array(ctx.width * ctx.height * 4);
  for (let i = 0; i < ctx.width * ctx.height; i++) {
    data[i * 4] = PALETTE_RGB[index * 3];
    data[i * 4 + 1] = PALETTE_RGB[index * 3 + 1];
    data[i * 4 + 2] = PALETTE_RGB[index * 3 + 2];
    data[i * 4 + 3] = 255;
  }
  return { picture: { width: ctx.width, height: ctx.height, data } };
}

/** A roof of `kind` in `mat`. */
function paintRoof(surf, mats, kind, mat, seed) {
  if (kind === 'straw') straw(surf, { mat: mats[mat], seed, strands: 28, rows: 3, course: 21, seam: 0.25 });
  else if (kind === 'tiles') barrelTiles(surf, { mat: mats[mat], gapMat: mats.black, rows: 4, cols: 5, base: 0.55, relief: 6, lobe: 0.3, seed });
  else if (kind === 'shingles') straw(surf, { mat: mats[mat], seed, strands: 14, rows: 6, course: 16, seam: 0.7, amp: 0.6 });
  else if (kind === 'slate') shingles(surf, { mat: mats[mat], rows: 5, perRow: 5, round: 0.2, relief: 2, base: 0.5, shadow: 0.6, amp: 0.12, seed });
  else {
    mottle(surf, { mat: mats[mat], base: 0.5, amp: 0.25, cells: 4, fine: 0.15, seed });
    grass(surf, { mat: mats[mat], seed: seed + 1, density: 2.5, noBase: true, lean: [-0.3, 0.3], dark: 0.25, light: 0.15 });
  }
}

/** A wall of a special place or a lone archive's: stone or boards, a door or a window where its use says. Answers
 *  whether it painted a window. */
function paintBuilding(surf, mats, mat, ctx) {
  const { width, height, seed, uses } = ctx;
  const wooden = mat.startsWith('wood');
  if (wooden) planks(surf, { mat: mats[mat], dir: 'h', count: Math.max(3, Math.round(height / 11)), seed, gapMat: mats[`${mat}:dim`], gapTone: 0.3, base: 0.55, knots: 1, grain: 0.06, amp: 0.2, joints: 'few', crown: 0.4 });
  else blocks(surf, { mat: mats[mat], mortar: mats.mortar, rows: Math.max(2, Math.round(height / 16)), widths: [20, 32], gap: 1, bevel: 1.5, seed, base: 0.48, toneVar: 0.2, amp: 0.4, relief: 0.9, mortarTone: 0.3 });
  const doorway = uses.has('door') && height >= 96 && !uses.has('wall');
  if (doorway) door(surf, 6, 8, width - 6, height, { kind: 'strapped', mat: mats.woodDark, metal: mats.iron, boards: 4, seed });
  const glazed = !doorway && glazeWhereNamed(surf, mats, ctx);
  grime(surf, { k: 0.05, blot: 0.3, seed });
  return glazed;
}

/** A leaded window in a wall the forges name a window, tall enough to hold one. Answers whether it painted one. */
function glazeWhereNamed(surf, mats, ctx) {
  const { width, height, seed, uses } = ctx;
  if (!uses.has('window') || height < 96) return false;
  windowAt(surf, 14, 36, width - 14, 80, { kind: 'lattice', pitch: 11, frame: mats.iron, glass: mats.glassDark, glassTone: 0.03, lead: mats.iron, leadTone: 0.6, frameW: 2, seed });
  return true;
}

/** Cloth: a woven ground with a border and a motif, a tapestry's or a bed's. */
function paintCloth(surf, mats, mat, seed) {
  const rng = stream(seed);
  const accent = [mats.gold, mats.clothYellow, mats.clothBlue, mats.clothGreen][Math.floor(rng.next() * 4)];
  surf.each((x, y, i) => {
    const weave = ((Math.floor(x) + Math.floor(y)) & 1) * 0.05 + (hash01(seed, x, y) - 0.5) * 0.08;
    surf.mat[i] = mats[mat];
    surf.tone[i] = 0.5 + weave + (fbm(seed + 1, x, y, surf.w, surf.h, { cells: 3 }) - 0.5) * 0.2;
    surf.height[i] = weave * 4;
  });
  const edge = Math.max(2, Math.round(Math.min(surf.w, surf.h) / 10));
  surf.each((x, y, i) => {
    const inEdge = x < edge || y < edge || x >= surf.w - edge || y >= surf.h - edge;
    const midX = surf.w / 2,
      midY = surf.h / 2;
    const motif = Math.abs(Math.abs(x + 0.5 - midX) + Math.abs(y + 0.5 - midY) - Math.min(surf.w, surf.h) * 0.25) < 1.5;
    if (inEdge || motif) {
      surf.mat[i] = accent;
      surf.tone[i] = 0.55 + hash01(seed + 2, x, y) * 0.15;
    }
  });
}

/** A record of the dungeons' three sets: rubble or brick strips, flagstones, framed slabs, cobbles. */
function paintDungeon(ctx) {
  const { archive, record, width, height, seed } = ctx;
  const set = archive % 100,
    base = archive - set;
  const [stoneName, secondName] = DUNGEON_STONE[base] ?? DUNGEON_STONE[300];
  const mats = kitMats(stoneName, secondName, 'flagstone', 'slime', 'moss');
  const surf = new Surface(width, height);
  const strip = height <= 32;
  if (set === 22) {
    if (strip && record <= 1) {
      blocks(surf, { mat: mats[stoneName], mortar: mats.black, rows: 3, widths: [14, 26], bond: 'random', gap: 1.6, bevel: 2, rough: 3, seed, base: 0.58, relief: 1.4, amp: 0.35, mortarTone: 0.5, toneVar: 0.22, round: 2, fine: 0.05 });
      fleck(surf, { from: mats[stoneName], to: mats[secondName], share: 0.45, size: 1.6, seed });
    } else if (record === 2) rubble(surf, { mat: mats.flagstone, mortar: mats.black, cx: 4, cy: 4, flat: true, gap: 0.7, bevel: 0.6, relief: 0.3, seed, base: 0.5, toneVar: 0.06, mortarTone: 0.1 });
    else {
      mottle(surf, { mat: mats[secondName], base: 0.5, amp: 0.15, cells: 6, fine: 0.05, texel: 0.2, bump: 0.3, seed });
      frame(surf, 3, { mat: mats.wood, base: 0.45 });
    }
  } else if (set === 23) {
    if (strip && record <= 1) {
      blocks(surf, { mat: mats[secondName], mortar: mats.mortar, rows: 4, widths: [16, 22], gap: 1, bevel: 1, seed, base: 0.55, relief: 0.8, amp: 0.3, toneVar: 0.16, mortarTone: 0.4 });
      drips(surf, { mat: mats.slime, count: 6, len: 3, seed });
    } else if (strip) rubble(surf, { mat: mats[secondName], mortar: mats.black, cx: 6, cy: 3, dome: 1, gap: 1, seed, base: 0.6, toneVar: 0.05, mortarTone: 0.5, relief: 0.6, bevel: 2.5 });
    else if (record === 2) blocks(surf, { mat: mats[secondName], mortar: mats.black, rows: 4, widths: [20, 30], gap: 1, bevel: 1, seed, base: 0.35, relief: 0.6, toneVar: 0.12 });
    else {
      mottle(surf, { mat: mats[secondName], base: 0.4, amp: 0.15, cells: 6, fine: 0.05, texel: 0.2, seed });
      frame(surf, 3, { mat: mats.woodDark, base: 0.4 });
    }
  } else {
    if (strip && record <= 1) blocks(surf, { mat: mats[secondName], mortar: mats.black, rows: 5, widths: [7, 11], gap: 1, bevel: 0.6, seed, base: 0.5, relief: 0.5, toneVar: 0.15, mortarTone: 0.3 });
    else if (strip) rubble(surf, { mat: mats[secondName], mortar: mats.black, cx: 6, cy: 3, dome: 1, gap: 1, seed, base: 0.45, toneVar: 0.08, mortarTone: 0.5, relief: 0.6, bevel: 2.5 });
    else if (record === 2) {
      rubble(surf, { mat: mats[secondName], mortar: mats[stoneName], cx: 4, cy: 4, flat: true, gap: 0.9, bevel: 0.6, relief: 0.4, seed, base: 0.5, toneVar: 0.06, mortarTone: 0.6 });
      cracks(surf, { count: 3, seed });
    } else blocks(surf, { mat: mats[secondName], mortar: mats.black, rows: 4, widths: [14, 22], gap: 1, bevel: 1, seed, base: 0.45, relief: 0.8, toneVar: 0.15 });
  }
  return { surf, mats, finish: { strength: 0.7 } };
}

/** Paint a thing: `{ surf, mats, finish }` or `{ picture }` (a solid colour), or null for an archive it does not know. */
export function paintThing(ctx) {
  const { archive, record, width, height, seed, uses } = ctx;
  if (archive === 0 || archive === 1) return paintSolid(ctx);
  const set = archive % 100;
  if (archive < 500 && (set === 22 || set === 23 || set === 24)) return paintDungeon(ctx);
  if (ROOFS[archive]) {
    const [kind, mat] = ROOFS[archive][record % 4];
    const mats = kitMats(mat);
    const surf = new Surface(width, height);
    paintRoof(surf, mats, kind, mat, seed);
    return { surf, mats, finish: { strength: 0.8 } };
  }
  if (DOORS[archive]) {
    const [kind, mat] = DOORS[archive][record % 4];
    const mats = kitMats(mat, 'woodGrey');
    const surf = new Surface(width, height);
    door(surf, 0, 0, width, height, { kind, mat: mats[mat], metal: kind === 'clad' ? mats.rust : mats.iron, frameMetal: mats.iron, boards: 4, dark: mats.glassDark, seed });
    frame(surf, 4, { mat: mats[mat], base: 0.45 });
    return { surf, mats, finish: { strength: 0.85 } };
  }
  const lone = LONE[archive];
  if (!lone) return null;
  const [kind, mat] = lone;
  const mats = kitMats(mat, 'woodGrey', 'stoneBlue', 'stoneGreen', 'sandstone');
  const surf = new Surface(width, height);
  let glazed = false;
  // a record named for a floor, a ceiling or a roof is painted as one, whatever its archive
  if (uses.has('floor') && !uses.has('wall')) paintSurfaceKind(surf, mats, mat.startsWith('wood') ? 'planks' : 'blocks', mat, seed);
  else if (uses.has('ceiling') && !uses.has('wall')) paintSurfaceKind(surf, mats, 'panel', mat.startsWith('wood') ? mat : 'woodDark', seed);
  else if (uses.has('roof') && !uses.has('wall')) paintRoof(surf, mats, 'shingles', 'woodDark', seed);
  else if (uses.has('cloth') || kind === 'cloth') paintCloth(surf, mats, kind === 'cloth' ? [mat, 'clothBlue', 'clothGreen'][record % 3] : 'clothRed', seed);
  else if (kind === 'leaves') {
    mottle(surf, { mat: mats[mat], base: 0.45, amp: 0.3, cells: 8, fine: 0.2, texel: 0.25, bump: 1.5, seed });
    crag(surf, { mat: mats[mat], seed, cells: 6, rows: 6, sharp: 4, amp: 0.4, cloud: 0.2, relief: 1.5, mask: (x, y) => hash01(seed, x, y) < 0.5 });
  } else if (kind === 'boards' || kind === 'ship' || kind === 'furniture') {
    planks(surf, { mat: mats[mat], dir: width >= height ? 'h' : 'v', count: Math.max(2, Math.round(Math.max(width, height) / 12)), seed, gapMat: mats[`${mat}:dim`], gapTone: 0.25, base: 0.55, knots: 1, grain: 0.1, amp: 0.25, joints: 'few', crown: 0.3, edge: 0.5 });
    glazed = glazeWhereNamed(surf, mats, ctx);
  } else if (kind === 'shelves' || kind === 'books') {
    planks(surf, { mat: mats[mat], dir: 'v', count: 3, seed, gapMat: mats.black, base: 0.45, grain: 0.1, amp: 0.2, joints: false });
    shelves(surf, 4, 4, width - 4, height - 4, { rows: Math.max(1, Math.round(height / 24)), back: mats.black, wood: mats[mat], goods: kind === 'books' ? ['books', 'books', 'books'] : ['jar', 'books', 'bottle', 'sack'], spines: [mats.clothRed, mats.clothBlue, mats.clothGreen, mats.parchment], vessels: [mats.clothRed, mats.glassBlue, mats.gold] });
  } else if (kind === 'grave') {
    blocks(surf, { mat: mats[mat], mortar: mats.mortar, rows: 1, widths: [64, 64], gap: 0, bevel: 2, seed, base: 0.5, toneVar: 0.1, amp: 0.4, relief: 1 });
    runes(surf, Math.round(width * 0.2), Math.round(height * 0.3), Math.round(width * 0.8), Math.round(height * 0.45), { mat: mats[mat], seed });
    cracks(surf, { count: 2, seed });
  } else if (kind === 'sign') {
    planks(surf, { mat: mats[mat], dir: 'h', count: 2, seed, gapMat: mats.black, base: 0.55, grain: 0.1, amp: 0.25, joints: false });
    frame(surf, 2, { mat: mats.woodDark, base: 0.4 });
    const rng = stream(seed);
    const paint = [mats.gold, mats.clothRed, mats.clothBlue, mats.parchment][Math.floor(rng.next() * 4)];
    runes(surf, Math.round(width * 0.25), Math.round(height * 0.3), Math.round(width * 0.75), Math.round(height * 0.7), { mat: paint, seed });
  } else if (kind === 'hearth') {
    blocks(surf, { mat: mats[mat], mortar: mats.mortar, rows: Math.max(2, Math.round(height / 10)), widths: [12, 18], gap: 1, bevel: 1, seed, base: 0.5, toneVar: 0.18, relief: 0.8 });
    if (ctx.frames > 1) surf.each((x, y, i) => {
      if (y > height * 0.35 && Math.abs(x - width / 2) < width * 0.3) {
        surf.mat[i] = mats.fire;
        surf.tone[i] = 0.4 + hash01(seed + ctx.frame, x, y) * 0.6;
      }
    });
  } else if (kind === 'iron') {
    mottle(surf, { mat: mats.iron, base: 0.45, amp: 0.2, cells: 5, fine: 0.1, seed });
    for (const y of [Math.round(height * 0.25), Math.round(height * 0.75)]) strap(surf, 0, width, y, { mat: mats.iron, h: 3 });
  } else if (kind === 'arch' || kind === 'building') glazed = paintBuilding(surf, mats, mat, ctx);
  else blocks(surf, { mat: mats[mat], mortar: mats.mortar, rows: Math.max(2, Math.round(height / 16)), widths: [18, 28], gap: 1, bevel: 1.2, seed, base: 0.5, toneVar: 0.18, relief: 0.8 });
  return { surf, mats, finish: { strength: 0.75 }, window: glazed };
}
