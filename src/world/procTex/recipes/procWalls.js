// @ts-check
// The town's outer walls: every exterior texture set in its four climates, each a family written as a few words - its
// face (plaster, rubble, blocks, bricks, boards...), the frame it stands in, the stones at its corner, its band at the
// top, its window - and the records laid out as Daggerfall lays them: an edge (a corner, a brace, ivy), a plain wall,
// a weathered one, and the wall with the window. A winter set is its summer one with snow on every ledge.
import { Surface, ellipse } from '../procSurface.js';
import { materials } from '../procRamps.js';
import { stream, hash01, fbm } from '../procNoise.js';
import { trowel, plaster, mottle, blocks, rubble, herringbone, planks, marble, moss, ivy, drips, grime, cracks, fleck } from '../procMaterials.js';
import { timberFrame, quoins, blockBand, windowAt, pillar, reliefFace } from '../procFeatures.js';

/**
 * Each set's family by archive. `face` the wall's surface and `mat` its material; `frame` a timber frame's material
 * (its braces on the edge record when `brace`); `quoin` the corner stones' material on the edge record; `strip` a
 * vertical run of bricks up the edge record's left; `ivy` a vine up the edge record ('edge') or over every wall
 * ('all'); `vines` leaves hanging over every wall; `moss` mossy joints; `top` and `foot` bands; `pillars` columns;
 * `window` its kind ('shutters', 'lattice', 'grid', 'arch', 'gothic', 'hole', 'slit', 'tall') and materials.
 */
export const WALL_FAMILIES = Object.freeze({
  // ---- desert -------------------------------------------------------------------------------------------------
  7: { face: 'bricks', mat: 'sandstone', small: true, patchy: true },
  9: { face: 'blocks', mat: 'sandstone', quoin: 'sandstone', window: { kind: 'slit', frame: 'sandstone' }, extra: 'brick' },
  12: { face: 'plaster', mat: 'sandstone', strip: 'brickTan', window: { kind: 'arch', frame: 'sandstone', lead: 'iron' } },
  14: { face: 'plaster', mat: 'sandstone', foot: 'brickTan', window: { kind: 'arch', frame: 'sandstone', lead: 'iron' } },
  17: { face: 'rubble', mat: 'sandstone', window: { kind: 'slit', frame: 'sandstone' } },
  26: { face: 'adobe', mat: 'adobe', pegs: 'woodDark', window: { kind: 'hole', frame: 'adobe' } },
  29: { face: 'rubble', mat: 'sandstone', fence: 'wood' },
  35: { face: 'blocks', mat: 'stoneGreen', quoin: 'stone', moss: 0.08, window: { kind: 'lattice', frame: 'iron', lead: 'iron' } },
  38: { face: 'plaster', mat: 'plasterWhite', quoin: 'sandstone', window: { kind: 'arch', frame: 'sandstone', lead: 'iron' } },
  42: { face: 'bricks', mat: 'sandstone', small: true, top: 'stoneGreen', strip: 'stoneGreen', window: { kind: 'arch', frame: 'stoneGreen', lead: 'iron' } },
  58: { face: 'plaster', mat: 'adobe', posts: 'wood', window: { kind: 'tall', frame: 'wood', lead: 'iron' } },
  61: { face: 'bricks', mat: 'brickTan', pillars: 'stone', window: { kind: 'gothic', frame: 'gold', lead: 'iron' } },
  64: { face: 'adobe', mat: 'adobe', window: { kind: 'hole', frame: 'stone' } },
  // ---- mountain -----------------------------------------------------------------------------------------------
  107: { face: 'blocks', mat: 'stoneDark', moss: 0.2, vines: 0.25 },
  109: { face: 'blocks', mat: 'stone', quoin: 'stone', window: { kind: 'slit', frame: 'woodDark' }, extra: 'stoneDark' },
  112: { face: 'rubble', mat: 'cobbleBrown', dark: true, quoin: 'stone', window: { kind: 'shutters', frame: 'stone', lead: 'woodDark', shutters: 'clothGreen' } },
  114: { face: 'blocks', mat: 'stone', small: true, quoin: 'stone', window: { kind: 'lattice', frame: 'iron', lead: 'iron' } },
  117: { face: 'blocks', mat: 'stoneDark', window: { kind: 'slit', frame: 'stoneDark' } },
  126: { face: 'plaster', mat: 'sandstone', quoin: 'stone', patches: true, window: { kind: 'grid', frame: 'stone', lead: 'iron' } },
  129: { face: 'rubble', mat: 'stone', fence: 'woodDark' },
  135: { face: 'cobbles', mat: 'marblePink', quoin: 'stoneDark', moss: 0.1, vines: 0.15, window: { kind: 'lattice', frame: 'iron', lead: 'iron' } },
  138: { face: 'rubble', mat: 'stoneDark', window: { kind: 'lattice', frame: 'iron', lead: 'iron' } },
  142: { face: 'blocks', mat: 'stone', small: true, window: { kind: 'lattice', frame: 'iron', lead: 'iron' } },
  158: { face: 'blocks', mat: 'stoneDark', panels: 'wood', window: { kind: 'grid', frame: 'woodDark', lead: 'woodDark' } },
  161: { face: 'blocks', mat: 'stoneBlue', pillars: 'stoneBlue', relief: 'demon', window: { kind: 'tall', frame: 'stone', lead: 'iron' } },
  164: { face: 'cobbles', mat: 'stone', frame: 'timber', brace: true, window: { kind: 'lattice', frame: 'iron', lead: 'iron' } },
  // ---- temperate ----------------------------------------------------------------------------------------------
  307: { face: 'blocks', mat: 'stoneDark', moss: 0.25, vines: 0.2 },
  309: { face: 'blocks', mat: 'stone', quoin: 'stone', window: { kind: 'slit', frame: 'woodDark' }, extra: 'brickDark' },
  312: { face: 'plaster', mat: 'sandstone', top: 'brickTan', quoin: 'brickTan', cracked: true, window: { kind: 'shutters', frame: 'woodPale', lead: 'woodPale', shutters: 'woodOlive', sill: 'brickTan' } },
  314: { face: 'stucco', mat: 'plaster', frame: 'timber', brace: true, cracked: true, window: { kind: 'lattice', frame: 'iron', lead: 'iron' } },
  317: { face: 'blocks', mat: 'stone', window: { kind: 'slit', frame: 'stoneDark' } },
  326: { face: 'bricks', mat: 'brickDark', frame: 'timber', brace: true, window: { kind: 'grid', frame: 'iron', lead: 'iron' } },
  329: { face: 'rubble', mat: 'cobbleBrown', fence: 'wood' },
  335: { face: 'rubble', mat: 'cobbleBrown', quoin: 'stone', moss: 0.06, vines: 0.12, foot: 'stone', window: { kind: 'lattice', frame: 'iron', lead: 'iron' } },
  338: { face: 'bricks', mat: 'brick', frame: 'timber', brace: true, window: { kind: 'lattice', frame: 'iron', lead: 'iron' } },
  342: { face: 'herringbone', mat: 'brickDark', frame: 'timber', brace: true, window: { kind: 'lattice', frame: 'iron', lead: 'iron' } },
  358: { face: 'cobbles', mat: 'stone', frame: 'timber', brace: true, posts: 'timber', ivy: 'third', window: { kind: 'tall', frame: 'iron', lead: 'iron' } },
  361: { face: 'marble', mat: 'marbleTeal', pillars: 'bronze', quoin: 'stone', window: { kind: 'gothic', frame: 'stone', lead: 'iron' } },
  364: { face: 'planks', mat: 'wood', ivy: 'edge', window: { kind: 'lattice', frame: 'woodGap', lead: 'iron' } },
  // ---- swamp --------------------------------------------------------------------------------------------------
  407: { face: 'bricks', mat: 'sandstone', small: true, vines: 0.3 },
  409: { face: 'rubble', mat: 'cobbleBrown', moss: 0.12, vines: 0.5, ivy: 'edge', window: { kind: 'lattice', frame: 'iron', lead: 'iron' }, extra: 'sandstone' },
  412: { face: 'cobbles', mat: 'stone', frame: 'timber', brace: true, moss: 0.1, vines: 0.15, window: { kind: 'lattice', frame: 'iron', lead: 'iron' } },
  414: { face: 'bricks', mat: 'brickDark', frame: 'timber', brace: true, vines: 0.25, window: { kind: 'lattice', frame: 'iron', lead: 'iron' } },
  417: { face: 'rubble', mat: 'sandstone', window: { kind: 'slit', frame: 'sandstone' } },
  426: { face: 'vplanks', mat: 'woodDark', vines: 0.5, window: { kind: 'lattice', frame: 'woodDark', lead: 'iron' } },
  429: { face: 'rubble', mat: 'sandstone', fence: 'woodDark' },
  435: { face: 'rubble', mat: 'cobbleBrown', quoin: 'stone', moss: 0.1, vines: 0.12, window: { kind: 'lattice', frame: 'iron', lead: 'iron' } },
  438: { face: 'plaster', mat: 'sandstone', frame: 'timber', brace: true, vines: 0.3, window: { kind: 'lattice', frame: 'iron', lead: 'iron' } },
  442: { face: 'plaster', mat: 'sandstone', vines: 0.5, window: { kind: 'lattice', frame: 'iron', lead: 'iron' } },
  458: { face: 'blocks', mat: 'stone', moss: 0.08, vines: 0.1, window: { kind: 'lattice', frame: 'woodRed', lead: 'woodRed' } },
  461: { face: 'blocks', mat: 'stone', posts: 'wood', vines: 0.08, window: { kind: 'gothic', frame: 'wood', lead: 'iron' } },
  464: { face: 'blocks', mat: 'stoneDark', vines: 0.7, window: { kind: 'lattice', frame: 'iron', lead: 'iron' } },
});

/** The four climates' city specials: a painted timber frame round plaster panels, its colour the record's own. */
const SPECIAL_FRAMES = ['woodRed', 'woodPainted', 'clothBlue'];
/** The city specials' sets, and those of them a winter set snows over (80 is 79's winter, 83 is 82's). */
const SPECIAL_SETS = [79, 80, 82, 83];
export const SPECIAL_SUMMER = Object.freeze([79, 82]);

/** The window's opening on a 64 x 128 wall, by kind: [x0, y0, x1, y1]. */
const OPENING = {
  shutters: [19, 40, 45, 76],
  lattice: [8, 48, 56, 84],
  grid: [10, 46, 54, 82],
  arch: [8, 34, 56, 80],
  gothic: [18, 24, 46, 88],
  hole: [20, 44, 44, 72],
  slit: [24, 40, 40, 100],
  tall: [10, 6, 54, 96],
};

/** A family's materials, with the glass and its leading. */
function familyMats(family) {
  const names = new Set([family.mat, 'mortar', 'black', 'glassDark', 'iron', 'moss', 'leafDark', 'bark', 'snow', 'ice']);
  for (const key of ['frame', 'quoin', 'strip', 'top', 'foot', 'pillars', 'posts', 'panels', 'fence', 'extra', 'pegs'])
    if (typeof family[key] === 'string') names.add(family[key]);
  for (const key of ['frame', 'lead', 'shutters', 'sill']) if (family.window?.[key]) names.add(family.window[key]);
  return materials([...names, `${family.mat}:dim`, ...SPECIAL_FRAMES, 'plaster', 'woodPale']);
}

/** Paint a family's face over the box (all of the picture by default). */
function paintFace(surf, mats, family, seed, box) {
  const mat = mats[family.mat],
    dim = mats[`${family.mat}:dim`];
  switch (family.face) {
    case 'plaster':
      trowel(surf, { mat, seed, cells: 9, cloud: 1.05, texel: 0.12, count: family.patches ? 4 : 8, wid: 2.2 }, box);
      break;
    case 'stucco':
      plaster(surf, { mat, seed, base: 0.66, amp: 0.1, pits: 0.7, pitSize: 1, bump: 0.4, fine: 0.04 }, box);
      break;
    case 'adobe':
      plaster(surf, { mat, seed, base: 0.55, amp: 0.16, rough: 0.6, patches: 0.1, pits: 0.15, bump: 0.6, fine: 0.05 }, box);
      break;
    case 'rubble':
      blocks(surf, { mat, mortar: mats.black, rows: 10, widths: [12, 20], bond: 'random', gap: 1.6, bevel: 3, round: 3.5, rough: 1.2, dome: 0.9, seed, base: family.dark ? 0.4 : 0.5, toneVar: 0.12, amp: 0.25, mortarTone: 0.45, patch: 4, edge: 1.2 }, box);
      fleck(surf, { from: mat, to: dim, share: 0.2, size: 2, seed });
      break;
    case 'cobbles':
      rubble(surf, { mat, mortar: mats.black, cx: 6, cy: 10, dome: 1, gap: 1, seed, base: 0.6, toneVar: 0.12, mortarTone: 0.4, relief: 0.8, bevel: 2 }, box);
      break;
    case 'blocks':
      blocks(surf, { mat, mortar: mats.mortar, rows: family.small ? 16 : 8, widths: family.small ? [10, 16] : [22, 34], gap: 1, bevel: 1.5, seed, base: 0.45, toneVar: 0.2, amp: 0.5, rough: 0.4, cells: 4, relief: 0.9, mortarTone: 0.3, fine: 0.03 }, box);
      break;
    case 'bricks':
      blocks(surf, { mat, mortar: dim, rows: family.small ? 21 : 16, widths: family.small ? [7, 10] : [12, 16], gap: 1, bevel: 0.8, seed, base: 0.55, toneVar: 0.16, amp: 0.25, relief: 0.6, mortarTone: 0.25, fine: 0.04 }, box);
      if (family.patchy) trowel(surf, { mat, seed: seed + 1, count: 4, cloud: 0.6, mask: (x, y) => fbm(seed + 2, x, y, surf.w, surf.h, { cells: 3 }) > 0.58 }, box);
      break;
    case 'herringbone':
      herringbone(surf, { mat, mortar: mat, rh: 12, bl: 7, slant: 1, gap: 1.7, seed, base: 0.68, toneVar: 0.18, mortarTone: 0.08, edge: 1, amp: 0.15 }, box);
      break;
    case 'planks':
      planks(surf, { mat, dir: 'h', count: 11, seed, gapMat: mat, gapTone: 0.3, base: 0.58, knots: 1, grain: 0.05, amp: 0.18, toneVar: 0.03, joints: 'few', crown: 0.4, edge: 0.5 }, box);
      break;
    case 'vplanks':
      planks(surf, { mat, dir: 'v', count: 6, seed, gapMat: mats.black, gapTone: 0.3, base: 0.45, knots: 2, grain: 0.12, amp: 0.3, joints: 'few', crown: 0.3, edge: 0.6 }, box);
      break;
    case 'marble':
      marble(surf, { mat, veins: 0.3, seed, base: 0.5, amp: 0.25, sharp: 10 }, box);
      break;
    default:
      mottle(surf, { mat, seed, base: 0.5, amp: 0.2, cells: 4 }, box);
  }
}

/** The window of `kind` in its opening, with shutters, a sill, leading; the glass is the picture's glass. */
function paintWindow(surf, mats, win, width, height, seed) {
  const [ox0, oy0, ox1, oy1] = OPENING[win.kind] ?? OPENING.lattice;
  const scaleX = width / 64,
    scaleY = height / 128;
  const [x0, y0, x1, y1] = [ox0 * scaleX, oy0 * scaleY, ox1 * scaleX, oy1 * scaleY].map(Math.round);
  const frameMat = mats[win.frame] ?? mats.iron,
    lead = mats[win.lead] ?? mats.iron;
  if (win.kind === 'hole') {
    windowAt(surf, x0, y0, x1, y1, { kind: 'arch', frame: frameMat, frameTone: 0.5, glass: mats.glassDark, glassTone: 0.02, frameW: 3, seed });
    return;
  }
  if (win.kind === 'slit') {
    windowAt(surf, x0, y0, x1, y1, { kind: 'arch', frame: frameMat, frameTone: 0.55, glass: mats.glassDark, glassTone: 0.05, frameW: 3, seed });
    return;
  }
  // an arched or pointed window is leaded as a lattice is, only its head round or pointed
  const kind = win.kind === 'shutters' || win.kind === 'grid' ? 'grid' : 'lattice';
  windowAt(surf, x0, y0, x1, y1, {
    kind,
    head: win.kind === 'arch' ? 'round' : win.kind === 'gothic' ? 'pointed' : undefined,
    pitch: kind === 'grid' ? 13 : 11,
    leadW: 1.6,
    frame: frameMat,
    frameTone: 0.55,
    glass: mats.glassDark,
    glassTone: 0.03,
    lead,
    leadTone: 0.6,
    frameW: 2,
    mullion: kind === 'lattice',
    shutters: win.shutters ? mats[win.shutters] : undefined,
    shutterW: 12,
    louvres: !!win.shutters,
    sill: win.sill ? mats[win.sill] : undefined,
    seed,
  });
}

/** The leaves that overgrow a swamp's walls: hanging fronds from the top and patches over the face. */
function overgrow(surf, mats, amount, seed) {
  drips(surf, { mat: mats.leafDark, count: Math.round(amount * 90), len: 9, size: 2.2, seed });
  surf.each((x, y, i) => {
    if (fbm(seed + 3, x, y, surf.w, surf.h, { cells: 5, octaves: 3 }) > 1 - amount * 0.55 && hash01(seed + 4, x, y) < 0.85) {
      surf.mat[i] = mats.leafDark;
      surf.tone[i] = 0.3 + hash01(seed + 5, x, y) * 0.45;
      surf.height[i] += 1.2;
    }
  });
}

/** Snow on every ledge and the top, icicles under the timbers: a summer wall's winter. */
export function winterOver(surf, mats, seed) {
  const snowed = materials(['snow']);
  const mat = mats.snow ?? snowed.snow;
  surf.each((x, y, i) => {
    if (y < 3 + hash01(seed, x, 0) * 3) {
      surf.mat[i] = mat;
      surf.tone[i] = 0.75 + hash01(seed + 1, x, y) * 0.2;
      surf.height[i] += 1;
    }
  });
  // a ledge: a texel standing proud of the one above it holds snow
  const lay = [];
  surf.each((x, y, i) => {
    const above = surf.idx(x, y - 1);
    if (above >= 0 && surf.height[i] > surf.height[above] + 0.8 && hash01(seed + 2, x, y) < 0.8) lay.push(i);
  });
  for (const i of lay) {
    surf.mat[i] = mat;
    surf.tone[i] = 0.7 + hash01(seed + 3, i) * 0.25;
  }
  const rng = stream(seed + 4);
  for (let k = 0; k < 9; k++) {
    const x = rng.next() * surf.w,
      len = 3 + rng.next() * 8;
    for (let step = 0; step < len; step++) {
      const i = surf.idx(x, 4 + step);
      if (i >= 0) {
        surf.mat[i] = mats.ice ?? mat;
        surf.tone[i] = 0.85 - step / len / 2;
      }
    }
  }
}

/**
 * Paint a wall record of an exterior set: `ctx` the record ({ archive, record, width, height, seed }). Answers
 * `{ surf, mats, finish }` for the pack to finish, or null for an archive with no family.
 */
export function paintWall(ctx) {
  const family = WALL_FAMILIES[ctx.archive] ?? (SPECIAL_SETS.includes(ctx.archive) ? { special: true } : null);
  if (!family) return null;
  const { width, height, record, seed } = ctx;
  if (family.special) return paintSpecial(ctx);
  const mats = familyMats(family);
  const surf = new Surface(width, height);
  const tall = height >= 96 && width >= 64;
  // the extra record a castle set keeps: a plain run of its second stone
  if (family.extra && record >= 4) {
    paintFace(surf, mats, { ...family, mat: family.extra, face: family.extra.startsWith('brick') ? 'bricks' : 'blocks', small: true }, seed);
    return { surf, mats, finish: { strength: 0.75 } };
  }
  if (family.fence && width >= 64 && height <= 32 && record >= 4) {
    planks(surf, { mat: mats[family.fence], dir: 'v', count: 8, seed, gapMat: mats.black, gapTone: 0.2, base: 0.5, knots: 1, grain: 0.1, amp: 0.3, joints: false, crown: 0.4, edge: 0.6 });
    return { surf, mats, finish: { strength: 0.8 } };
  }
  paintFace(surf, mats, family, seed);
  if (family.panels && tall)
    for (const [x0, x1] of [[10, 54]])
      planks(surf, { mat: mats[family.panels], dir: 'v', count: 3, seed: seed + 1, gapMat: mats.black, base: 0.5, grain: 0.1, amp: 0.25, joints: false, crown: 0.3 }, { x0, y0: 10, x1, y1: 76 });
  if (family.pillars && tall) {
    pillar(surf, 0, 6, { mat: mats[family.pillars], base: 0.5 });
    pillar(surf, 58, 64, { mat: mats[family.pillars], base: 0.5 });
  }
  if (family.posts && tall)
    for (const x of [0]) timberFrame(surf, { mat: mats[family.posts], base: 0.45, posts: [x], rails: [], w: 7 });
  if (family.frame && tall)
    timberFrame(surf, { mat: mats[family.frame], base: 0.4, posts: [0], rails: [2, 45, 89, 126], braces: family.brace && record === 0 ? [[4, 50, 58, 126, -0.55]] : [], w: 7 });
  if (family.top && tall) blockBand(surf, 0, 6, { mat: mats[family.top], mortar: mats[`${family.mat}:dim`], widths: [12, 16], gap: 1, seed, base: 0.55, edge: 1, amp: 0.15 });
  if (family.foot && tall) blockBand(surf, height - 6, height, { mat: mats[family.foot], mortar: mats.mortar, widths: [12, 16], gap: 1, seed: seed + 1, base: 0.5, edge: 1, amp: 0.15, lift: 1 });
  if (record === 0 && tall) {
    if (family.quoin) quoins(surf, { mat: mats[family.quoin], mortar: mats.mortar, w: 18, h: 16, side: 'left', base: 0.55 });
    if (family.strip) blocks(surf, { mat: mats[family.strip], mortar: mats.mortar, rows: Math.round(height / 6), widths: [8, 14], gap: 1, bevel: 0.8, seed: seed + 2, base: 0.55, toneVar: 0.15, relief: 0.8, mortarTone: 0.3 }, { x0: 0, y0: 0, x1: 8, y1: height });
    if (family.ivy === 'edge') ivy(surf, { mat: mats.leafDark, stemMat: mats.bark, x: 9, stems: 2, spread: 4, reach: height - 8, leaves: 0.4, leafSize: 4.6, fan: 10, seed });
  }
  if (record === 2 && family.ivy === 'third' && tall) ivy(surf, { mat: mats.leafDark, stemMat: mats.bark, x: 30, stems: 2, spread: 4, reach: 50, leaves: 0.3, leafSize: 3.4, fan: 10, seed });
  if (record === 1 && family.relief && tall) reliefFace(surf, 18, 10, 46, 40, { mat: mats[family.mat], kind: family.relief, base: 0.5 });
  // the ends of the roof's beams, round and dark, along the top of an adobe wall
  if (family.pegs && tall)
    for (const x of [10, 26, 42, 58])
      ellipse(x, 5, 3, 3, (px, py, relU, relV) => surf.put(px, py, { mat: mats[family.pegs], tone: 0.55 - (relU + relV) * 0.15, bump: 1.5 }));
  if ((record === 2 || record === 0) && family.cracked) cracks(surf, { count: 3, seed });
  const glazed = record === 3 && !!family.window && tall;
  if (glazed) paintWindow(surf, mats, family.window, width, height, seed);
  if (family.moss) moss(surf, { mat: mats.moss, below: 0, joints: 0.35, amount: family.moss, seed });
  if (family.vines) overgrow(surf, mats, family.vines, seed);
  grime(surf, { k: 0.05, blot: 0.3, seed });
  return { surf, mats, finish: { strength: 0.75 }, window: glazed };
}

/** A city's special walls: a painted timber frame (red, green or blue) round plaster panels, a window in some. */
function paintSpecial(ctx) {
  const { width, height, record, seed } = ctx;
  const mats = materials(['plaster', 'sandstone', 'glassDark', 'iron', 'black', 'brickTan', 'snow', 'ice', ...SPECIAL_FRAMES]);
  const surf = new Surface(width, height);
  trowel(surf, { mat: mats.sandstone, seed, cells: 9, cloud: 1.05, texel: 0.12, count: 6, wid: 2.2 });
  const paint = mats[SPECIAL_FRAMES[record % SPECIAL_FRAMES.length]];
  const rails = height >= 96 ? [2, 45, 89, 126] : [2, height / 2, height - 2];
  timberFrame(surf, { mat: paint, base: 0.5, posts: [0, width / 2], rails, braces: record % 2 ? [[4, 50, width - 6, height - 2, -0.4]] : [], w: 7 });
  const glazed = record % 2 === 0 && height >= 96;
  if (glazed) paintWindow(surf, mats, { kind: 'lattice', frame: 'iron', lead: 'iron' }, width, height, seed);
  return { surf, mats, finish: { strength: 0.75 }, window: glazed };
}

/** A record's seed: its archive and record, so every client paints the same wall. An animated record's frames share
 *  it, so only the part that moves reads its frame. */
export const wallSeed = (archive, record) => archive * 131 + record * 17 + 1;
