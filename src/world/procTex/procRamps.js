// @ts-check
// The colour ramps the procedural textures are painted in, darkest stop first. Each is one material's run of light, as
// a Daggerfall palette row runs one hue from shadow to highlight, so light and grain move a texel along its ramp and the
// palette snap (dfLook.js) lands it on the palette's own row of that hue. These are the port's own colours, chosen by
// eye for each material; none is read from the game's files.

/** @typedef {number[][]} Ramp */

/** @type {Record<string, Ramp>} */
export const RAMPS = {
  // stone
  stone: [[16, 16, 20], [40, 40, 46], [70, 70, 76], [102, 102, 108], [136, 136, 142], [176, 176, 182], [214, 214, 218]],
  stoneBlue: [[14, 16, 24], [34, 38, 50], [58, 64, 78], [88, 94, 108], [120, 126, 140], [160, 166, 180], [200, 204, 214]],
  stoneDark: [[10, 10, 12], [26, 26, 30], [44, 44, 50], [66, 66, 72], [92, 92, 98], [124, 124, 130], [162, 162, 168]],
  stoneWarm: [[24, 20, 18], [50, 44, 40], [80, 72, 66], [112, 104, 96], [146, 138, 128], [184, 176, 166], [216, 210, 200]],
  stoneGreen: [[14, 18, 14], [32, 40, 32], [54, 64, 52], [78, 90, 74], [104, 116, 98], [136, 148, 128]],
  sandstone: [[44, 28, 14], [88, 60, 32], [134, 96, 58], [178, 136, 88], [212, 174, 124], [238, 210, 164], [250, 232, 196]],
  adobe: [[38, 24, 12], [74, 48, 28], [110, 76, 46], [144, 106, 68], [176, 138, 96], [204, 172, 130], [228, 204, 166]],
  mortar: [[18, 16, 14], [36, 32, 28], [58, 52, 46], [82, 76, 68], [108, 100, 90]],
  mortarLight: [[60, 56, 50], [96, 90, 82], [132, 126, 116], [168, 162, 150], [200, 194, 182]],
  cobbleBrown: [[28, 18, 9], [62, 41, 21], [100, 69, 38], [138, 100, 58], [174, 134, 84], [204, 168, 116]],
  woodOlive: [[22, 20, 9], [46, 42, 20], [74, 67, 33], [102, 92, 48], [132, 120, 68], [164, 152, 92]],
  rubbleWarm: [[30, 22, 14], [70, 54, 36], [110, 88, 62], [150, 124, 92], [186, 160, 126]],
  flagstone: [[22, 22, 30], [46, 46, 58], [72, 72, 86], [100, 100, 114], [130, 130, 144]],
  rock: [[18, 16, 14], [38, 34, 30], [62, 56, 50], [88, 82, 74], [118, 110, 100], [152, 144, 132], [188, 180, 168]],
  rockGrey: [[14, 14, 16], [34, 34, 38], [58, 58, 62], [86, 86, 90], [116, 116, 120], [150, 150, 154], [190, 190, 194]],
  slate: [[14, 16, 20], [30, 34, 42], [50, 56, 66], [74, 82, 94], [102, 110, 122], [136, 144, 156]],
  // plaster and render
  plaster: [[66, 52, 36], [120, 100, 74], [168, 146, 112], [202, 182, 144], [226, 210, 176], [244, 234, 208]],
  plasterWhite: [[76, 76, 84], [124, 124, 132], [170, 170, 178], [204, 204, 210], [228, 228, 234], [248, 248, 252]],
  plasterGrey: [[50, 50, 54], [88, 88, 94], [126, 126, 132], [162, 162, 168], [196, 196, 200], [224, 224, 228]],
  // wood
  wood: [[26, 15, 8], [52, 32, 17], [84, 54, 29], [116, 78, 43], [148, 104, 61], [182, 136, 86], [210, 168, 116]],
  timber: [[30, 18, 10], [58, 36, 20], [86, 56, 32], [112, 76, 46], [140, 98, 62], [168, 124, 84]],
  woodGap: [[30, 14, 6], [62, 32, 14], [96, 54, 26], [130, 80, 40]],
  woodDark: [[12, 8, 5], [26, 18, 11], [44, 31, 19], [66, 47, 29], [90, 66, 42], [118, 90, 60]],
  woodPale: [[42, 30, 18], [82, 60, 38], [122, 94, 60], [158, 126, 84], [192, 160, 114], [220, 192, 146]],
  woodRed: [[30, 12, 6], [62, 26, 12], [96, 42, 20], [130, 62, 30], [160, 86, 44], [190, 116, 66]],
  woodGrey: [[24, 22, 20], [48, 44, 40], [76, 70, 63], [106, 98, 88], [138, 130, 118], [170, 162, 150]],
  woodPainted: [[30, 12, 8], [70, 22, 14], [112, 34, 20], [150, 52, 30], [182, 78, 48]],
  // brick and roofing
  brick: [[28, 8, 4], [58, 17, 9], [92, 30, 17], [126, 46, 27], [158, 68, 41], [190, 98, 64], [216, 134, 98]],
  brickDark: [[20, 7, 5], [42, 14, 9], [68, 24, 15], [96, 36, 23], [124, 52, 33], [152, 72, 48]],
  brickTan: [[60, 40, 24], [106, 74, 46], [150, 110, 72], [188, 146, 100], [218, 182, 134]],
  roofTile: [[38, 8, 5], [80, 16, 10], [124, 28, 16], [164, 46, 26], [198, 74, 44], [226, 112, 78]],
  thatch: [[38, 28, 11], [78, 59, 24], [120, 92, 42], [160, 128, 64], [196, 166, 94], [226, 202, 134]],
  shingle: [[28, 18, 10], [60, 41, 24], [96, 67, 40], [132, 95, 58], [168, 128, 82], [200, 162, 112]],
  // polished stone
  marble: [[110, 110, 118], [150, 150, 158], [186, 186, 194], [212, 212, 220], [234, 234, 240], [250, 250, 254]],
  marbleTeal: [[6, 34, 38], [14, 62, 68], [26, 92, 98], [48, 124, 128], [84, 160, 160], [140, 200, 194]],
  marblePink: [[84, 50, 64], [124, 82, 96], [164, 116, 130], [200, 156, 166], [228, 194, 202], [246, 226, 230]],
  marbleGreen: [[24, 52, 34], [48, 86, 58], [82, 122, 88], [122, 160, 122], [168, 198, 162], [210, 228, 204]],
  marbleGold: [[54, 44, 8], [94, 80, 18], [134, 116, 32], [172, 154, 56], [208, 192, 92], [236, 224, 140]],
  marbleBlack: [[4, 4, 6], [14, 14, 18], [28, 28, 34], [46, 46, 54], [70, 70, 80], [100, 100, 110]],
  marbleRed: [[50, 12, 10], [90, 26, 20], [130, 44, 34], [168, 70, 54], [204, 110, 90]],
  // metal and glass
  iron: [[10, 12, 14], [28, 32, 36], [52, 58, 64], [82, 90, 96], [118, 126, 132], [164, 172, 178], [210, 216, 220]],
  rust: [[36, 14, 5], [80, 36, 12], [130, 66, 24], [178, 104, 42], [216, 150, 78], [240, 196, 130]],
  bronze: [[20, 16, 8], [44, 36, 18], [74, 60, 30], [106, 88, 46], [140, 120, 66], [180, 158, 96]],
  gold: [[52, 34, 4], [104, 72, 8], [158, 114, 14], [204, 160, 32], [236, 202, 76], [252, 236, 150]],
  silver: [[40, 42, 48], [78, 82, 90], [118, 122, 130], [158, 162, 170], [200, 204, 210], [240, 242, 246]],
  glassDark: [[2, 3, 8], [8, 12, 22], [18, 26, 44], [32, 46, 72], [56, 72, 100]],
  glassBlue: [[14, 26, 64], [26, 50, 112], [44, 82, 160], [80, 128, 204], [140, 180, 232], [200, 222, 248]],
  glassCyan: [[24, 70, 80], [52, 118, 128], [92, 168, 174], [148, 210, 210], [206, 240, 238]],
  glassLit: [[90, 50, 10], [170, 100, 20], [226, 160, 50], [250, 210, 110], [255, 240, 190]],
  // ground
  grass: [[12, 26, 7], [24, 46, 12], [37, 67, 18], [54, 88, 26], [75, 110, 36], [102, 134, 52], [134, 160, 74]],
  grassDry: [[30, 32, 12], [56, 58, 22], [86, 86, 34], [116, 112, 48], [146, 140, 68], [176, 168, 96]],
  grassSwamp: [[10, 20, 10], [22, 38, 18], [36, 58, 28], [52, 78, 38], [72, 100, 50], [96, 124, 66]],
  grassMountain: [[18, 28, 12], [34, 50, 22], [54, 72, 32], [76, 94, 44], [100, 116, 58], [128, 140, 78]],
  dirt: [[36, 22, 11], [72, 46, 24], [108, 74, 40], [142, 102, 58], [176, 134, 82], [206, 166, 110]],
  dirtDark: [[22, 16, 10], [46, 34, 22], [72, 54, 36], [98, 76, 52], [126, 100, 70], [156, 128, 92]],
  sand: [[84, 60, 32], [130, 96, 56], [172, 134, 84], [204, 168, 112], [230, 200, 148], [246, 228, 188]],
  mud: [[18, 16, 9], [36, 33, 18], [58, 52, 30], [82, 74, 44], [108, 98, 60], [136, 124, 80]],
  water: [[6, 14, 36], [14, 30, 70], [22, 50, 104], [34, 72, 138], [54, 100, 170], [88, 134, 196], [140, 176, 220]],
  waterSwamp: [[8, 18, 14], [18, 34, 26], [30, 54, 40], [44, 74, 54], [64, 98, 70], [92, 124, 92]],
  snow: [[92, 100, 118], [134, 142, 160], [174, 182, 198], [204, 210, 224], [228, 232, 242], [246, 248, 254]],
  ice: [[60, 100, 132], [100, 142, 174], [150, 188, 214], [200, 226, 240], [236, 246, 252]],
  lava: [[56, 0, 0], [130, 18, 0], [190, 54, 0], [232, 110, 8], [252, 176, 36], [255, 232, 130]],
  fire: [[96, 22, 0], [176, 52, 0], [226, 106, 10], [248, 170, 36], [255, 226, 120], [255, 250, 210]],
  void: [[0, 0, 0], [4, 4, 6], [10, 10, 14], [20, 20, 26]],
  // growing things
  moss: [[8, 20, 5], [18, 40, 10], [34, 64, 18], [56, 92, 28], [82, 120, 40], [114, 150, 60]],
  leaf: [[5, 18, 9], [12, 36, 18], [22, 60, 30], [38, 86, 44], [60, 114, 60], [92, 144, 80], [132, 172, 104]],
  leafAutumn: [[30, 16, 4], [70, 40, 8], [118, 72, 16], [160, 104, 28], [196, 140, 48], [226, 180, 82]],
  leafBlue: [[6, 14, 20], [14, 30, 40], [26, 52, 62], [42, 76, 84], [64, 102, 106], [96, 132, 130]],
  leafDark: [[4, 12, 6], [10, 24, 12], [18, 40, 20], [30, 58, 30], [46, 78, 42], [68, 100, 58]],
  leafPalm: [[14, 24, 6], [30, 48, 12], [50, 76, 20], [76, 104, 32], [104, 132, 48], [140, 164, 72]],
  needle: [[4, 14, 10], [10, 28, 20], [18, 46, 32], [30, 66, 44], [46, 88, 58], [70, 112, 76]],
  bark: [[18, 12, 8], [38, 26, 16], [62, 44, 28], [88, 64, 42], [116, 88, 60], [148, 116, 82]],
  barkGrey: [[22, 22, 22], [46, 46, 46], [74, 72, 70], [104, 102, 98], [138, 134, 128], [176, 172, 166]],
  barkPale: [[52, 40, 24], [96, 76, 48], [138, 112, 74], [178, 150, 104], [212, 186, 138]],
  cactus: [[8, 26, 14], [18, 50, 26], [32, 76, 40], [52, 102, 56], [80, 130, 76], [116, 160, 100]],
  petalRed: [[60, 4, 4], [120, 14, 10], [180, 30, 20], [220, 66, 44], [246, 120, 96]],
  petalYellow: [[80, 56, 0], [150, 110, 0], [210, 170, 10], [244, 214, 50], [255, 240, 130]],
  petalBlue: [[14, 20, 70], [30, 44, 130], [56, 80, 186], [100, 126, 226], [156, 178, 246]],
  petalPink: [[80, 30, 60], [140, 60, 110], [196, 100, 160], [230, 150, 200], [248, 200, 230]],
  petalWhite: [[120, 120, 110], [170, 170, 160], [210, 210, 200], [236, 236, 228], [252, 252, 246]],
  fungus: [[50, 30, 14], [100, 66, 34], [150, 106, 62], [194, 150, 100], [226, 194, 148]],
  // cloth, leather, paper, bone
  clothRed: [[40, 4, 4], [84, 10, 10], [130, 20, 18], [172, 38, 30], [206, 70, 54], [232, 116, 96]],
  clothBlue: [[8, 12, 40], [18, 28, 80], [30, 50, 124], [48, 78, 164], [78, 112, 198], [124, 156, 226]],
  clothGreen: [[6, 26, 10], [14, 50, 20], [26, 78, 32], [42, 106, 46], [66, 136, 64], [104, 168, 92]],
  clothYellow: [[60, 46, 4], [110, 86, 10], [160, 128, 20], [204, 170, 40], [234, 206, 80], [250, 234, 140]],
  clothPurple: [[30, 8, 34], [60, 18, 66], [94, 32, 102], [128, 52, 136], [164, 84, 170], [200, 128, 204]],
  clothTeal: [[6, 30, 34], [12, 58, 62], [22, 88, 92], [38, 120, 120], [68, 154, 150], [116, 190, 182]],
  clothBrown: [[24, 14, 8], [50, 30, 18], [80, 50, 30], [112, 74, 46], [146, 102, 66]],
  clothWhite: [[90, 88, 84], [140, 138, 132], [184, 182, 176], [216, 214, 208], [240, 238, 234]],
  leather: [[24, 14, 8], [50, 30, 16], [80, 50, 28], [110, 72, 42], [140, 98, 60], [172, 128, 84]],
  parchment: [[84, 64, 36], [130, 104, 66], [176, 148, 102], [210, 186, 138], [234, 216, 176], [248, 238, 210]],
  bone: [[56, 50, 38], [100, 92, 74], [146, 138, 114], [186, 178, 154], [218, 212, 192], [240, 236, 222]],
  flesh: [[50, 26, 16], [96, 56, 36], [140, 90, 62], [180, 126, 92], [212, 162, 126], [234, 196, 164]],
  blood: [[30, 0, 0], [70, 4, 2], [110, 10, 6], [150, 20, 12], [186, 40, 24]],
  slime: [[30, 34, 4], [70, 74, 8], [116, 118, 16], [164, 160, 30], [206, 196, 56]],
  black: [[0, 0, 0], [6, 6, 8], [14, 14, 16], [26, 26, 30]],
  shore: [[40, 44, 46], [70, 76, 76], [100, 106, 104], [132, 136, 132]],
  boulder: [[10, 10, 12], [26, 26, 28], [46, 46, 50], [72, 72, 76], [104, 104, 108], [140, 140, 144]],
  white: [[200, 200, 204], [228, 228, 232], [244, 244, 248], [255, 255, 255]],
  star: [[80, 80, 90], [160, 160, 180], [230, 230, 240], [255, 255, 255]],
};

/**
 * The palette's own runs each material is painted from, when the player's palette is loaded: a list of
 * [run, lightest, darkest], a run being one of the palette's sixteen 16-shade rows (0 its lightest shade, 15 its
 * darkest) and the window the shades a material keeps to. These are index ranges, the palette's layout and not its
 * colours: the colours are read from the player's ART_PAL.COL. A material with no entry is snapped stop by stop.
 */
export const RUN = { yel: 0, tgr: 1, pch: 2, mau: 3, snd: 4, lav: 5, blu: 6, gry: 7, tea: 8, ylw: 9, sag: 10, rbr: 11, grs: 12, org: 13, fir: 14, red: 15 };
const { yel, tgr, pch, mau, snd, lav, blu, gry, tea, ylw, sag, rbr, grs, org, fir, red } = RUN;
/**
 * A material's shades written as a rule: comma-separated runs, each `name peak light/dark *weight` - the run, the
 * shade most of its texels take, how many shades they spread to the light side and to the dark, and the run's
 * weight among the material's runs (1 if left out). A `~` before the name makes the run an accent at that weight.
 * Answers `{ runs, counts }` for `materials`: the runs, and how many texels each palette index takes.
 * @param {string} text
 */
export function shadeSpec(text) {
  /** @type {number[][]} */
  const runs = [];
  /** @type {Record<number, number>} */
  const counts = {};
  for (const part of text.split(',')) {
    const [head, peakText, spreadText, weightText] = part.trim().split(/\s+/);
    const accent = head.startsWith('~');
    const run = RUN[head.replace('~', '')];
    if (run === undefined) throw new Error(`procTex: no run '${head}' in shades '${text}'`);
    const peak = Number(peakText);
    const [light, dark] = spreadText.split('/').map(Number);
    const weight = weightText ? Number(weightText.replace('*', '')) : 1;
    // row 13 is two runs: a peak in its dark half keeps to the dark half, one in its light half to the light
    const floor = run === RUN.org && peak >= 8 ? 8 : 0,
      ceil = run === RUN.org && peak < 8 ? 7 : 15;
    const lo = Math.max(floor, Math.round(peak - 2.5 * light)),
      hi = Math.min(ceil, Math.round(peak + 2.5 * dark));
    if (accent) {
      runs.push([run, lo, hi, weight]);
      continue;
    }
    runs.push([run, lo, hi]);
    let sum = 0;
    const bell = [];
    for (let shade = lo; shade <= hi; shade++) {
      const spread = shade < peak ? light : dark;
      const value = Math.exp(-0.5 * ((shade - peak) / Math.max(0.05, spread)) ** 2);
      bell.push(value);
      sum += value;
    }
    bell.forEach((value, k) => (counts[run * 16 + lo + k] = (1000 * weight * value) / sum));
  }
  return { runs, counts };
}

/** Row 13 holds two runs: an orange-brown one (shades 0-7) and the darkest greys (8-15). */
const DARK = [org, 8, 15];
/** @type {Record<string, number[][]>} */
export const PALETTE_RUNS = {
  stone: [[gry, 4, 13], [lav, 6, 14]],
  stoneBlue: [[lav, 7, 14], [gry, 9, 15, 0.2]],
  stoneDark: [[gry, 6, 13], [lav, 4, 14], DARK],
  stoneWarm: [[tgr, 4, 15], [gry, 7, 14]],
  stoneGreen: [[sag, 7, 15], [gry, 9, 14]],
  sandstone: [[snd, 0, 7], [pch, 0, 7, 0.25]],
  adobe: [[snd, 3, 14], [pch, 4, 15]],
  mortar: [[org, 8, 11], [gry, 13, 15, 0.2]],
  mortarLight: [[gry, 5, 12]],
  rock: [DARK, [lav, 9, 15], [gry, 8, 14]],
  rockGrey: [[gry, 6, 13], [lav, 11, 14]],
  slate: [[lav, 7, 15], DARK],
  cobbleBrown: [[snd, 9, 15], [pch, 12, 15, 0.3], [gry, 6, 13, 0.12]],
  plaster: [[snd, 1, 12], [pch, 1, 6, 0.15]],
  plasterWhite: [[gry, 0, 9], [lav, 0, 6]],
  plasterGrey: [[gry, 4, 11], [lav, 3, 9]],
  wood: [[pch, 6, 12], [rbr, 7, 13]],
  timber: [[pch, 8, 15]],
  woodGap: [[org, 3, 7], [pch, 13, 15]],
  woodDark: [[rbr, 8, 15], [pch, 11, 15], DARK],
  woodPale: [[snd, 4, 15], [pch, 3, 15, 0.18]],
  woodRed: [[pch, 6, 13], [rbr, 6, 12]],
  woodGrey: [[tgr, 4, 15], [gry, 8, 14]],
  woodOlive: [[snd, 9, 15], [pch, 12, 15]],
  woodPainted: [[red, 6, 14], [rbr, 4, 13]],
  brick: [[red, 4, 13], [pch, 5, 14]],
  brickDark: [[red, 7, 13], [pch, 8, 14, 0.18], [snd, 7, 14, 0.05]],
  brickTan: [[snd, 2, 12], [pch, 3, 12]],
  roofTile: [[red, 3, 12], [org, 8, 11, 0.06]],
  thatch: [[snd, 4, 13]],
  shingle: [[snd, 6, 15], [pch, 13, 15, 0.15], [org, 8, 11, 0.09]],
  marble: [[gry, 0, 8], [lav, 0, 6]],
  marbleTeal: [[tea, 3, 14]],
  marblePink: [[mau, 0, 10]],
  marbleGreen: [[sag, 0, 11]],
  marbleGold: [[ylw, 3, 14]],
  marbleBlack: [DARK, [gry, 11, 15]],
  marbleRed: [[rbr, 2, 12], [red, 6, 12]],
  iron: [[gry, 2, 15], DARK],
  rust: [[rbr, 1, 13], [fir, 8, 15, 0.18], [org, 0, 7, 0.1]],
  bronze: [[snd, 7, 15], [org, 0, 7], DARK],
  gold: [[yel, 1, 15], [ylw, 2, 12]],
  silver: [[gry, 0, 12]],
  glassDark: [DARK, [blu, 12, 15]],
  glassBlue: [[blu, 0, 12]],
  glassCyan: [[tea, 3, 14]],
  glassLit: [[fir, 0, 12], [yel, 1, 12]],
  grass: [[grs, 10, 12], [sag, 7, 13]],
  grassDry: [[grs, 6, 15], [snd, 6, 14]],
  grassSwamp: [[sag, 6, 15], [grs, 9, 15]],
  grassMountain: [[sag, 5, 15], [grs, 7, 14]],
  dirt: [[snd, 4, 11]],
  dirtDark: [[snd, 8, 15], [tgr, 10, 15]],
  sand: [[snd, 0, 9], [yel, 8, 15]],
  mud: [[tgr, 8, 15], [snd, 11, 15]],
  water: [[blu, 5, 11], [tea, 6, 12, 0.04]],
  waterSwamp: [[tea, 8, 15], [sag, 10, 15]],
  snow: [[lav, 0, 6], [gry, 0, 5]],
  ice: [[tea, 0, 6], [blu, 0, 4]],
  lava: [[fir, 0, 15], [red, 0, 9]],
  fire: [[fir, 0, 15], [red, 0, 5]],
  void: [DARK],
  moss: [[sag, 7, 15], [grs, 11, 14]],
  leaf: [[grs, 2, 14], [sag, 3, 15]],
  leafAutumn: [[ylw, 4, 15], [pch, 3, 13], [org, 0, 7]],
  leafBlue: [[sag, 6, 15], [tea, 8, 15]],
  leafDark: [[sag, 9, 15], [grs, 10, 15]],
  leafPalm: [[grs, 2, 12], [ylw, 8, 15]],
  needle: [[sag, 7, 15], [grs, 9, 15]],
  bark: [[pch, 9, 15], [snd, 9, 15], [org, 8, 11, 0.06]],
  barkGrey: [[gry, 3, 14], [lav, 6, 14]],
  barkPale: [[snd, 3, 14], [pch, 5, 14]],
  cactus: [[grs, 3, 14], [sag, 5, 13]],
  petalRed: [[red, 2, 12]],
  petalYellow: [[ylw, 0, 10], [yel, 1, 12]],
  petalBlue: [[blu, 0, 10]],
  petalPink: [[mau, 0, 9]],
  petalWhite: [[gry, 0, 5], [yel, 0, 3]],
  fungus: [[snd, 2, 13], [pch, 3, 13]],
  clothRed: [[red, 3, 14], [rbr, 4, 14]],
  clothBlue: [[blu, 3, 15]],
  clothGreen: [[sag, 3, 15], [grs, 6, 15]],
  clothYellow: [[ylw, 1, 13]],
  clothPurple: [[mau, 2, 15]],
  clothTeal: [[tea, 2, 14]],
  clothBrown: [[pch, 8, 15], [rbr, 8, 15]],
  clothWhite: [[gry, 0, 8], [lav, 0, 5]],
  leather: [[pch, 6, 15], [rbr, 7, 15]],
  parchment: [[snd, 0, 9], [pch, 0, 8]],
  bone: [[tgr, 0, 10], [snd, 0, 8]],
  flesh: [[pch, 0, 12]],
  blood: [[red, 7, 15], [rbr, 9, 15]],
  slime: [[ylw, 5, 15], [grs, 6, 12]],
  black: [[org, 8, 12]],
  rubbleWarm: [[snd, 6, 15], [gry, 7, 15], [lav, 12, 15, 0.12], [tea, 14, 15, 0.04]],
  flagstone: [[lav, 8, 14], [blu, 11, 14, 0.1], [gry, 9, 14, 0.15]],
  shore: [[gry, 9, 12], [lav, 8, 11], [sag, 5, 8, 0.3], [mau, 10, 13, 0.06]],
  boulder: [[gry, 6, 13], [org, 8, 14], [lav, 12, 14, 0.16], [snd, 7, 15, 0.07]],
  white: [[gry, 0, 3]],
  star: [[gry, 0, 6], [yel, 1, 4]],
};

/** A ramp tinted toward a colour by k in [0, 1], each stop keeping its light. */
export function tint(ramp, rgb, k) {
  return ramp.map((cell) => {
    const along = (cell[0] + cell[1] + cell[2]) / 3 / 255;
    return cell.map((relV, i) => Math.round(relV * (1 - k) + rgb[i] * along * k));
  });
}

/** A ramp darkened (k > 0) or lightened (k < 0): each stop scaled by 1 - k. */
export const shadeRamp = (ramp, k) => ramp.map((cell) => cell.map((relV) => Math.max(0, Math.min(255, Math.round(relV * (1 - k))))));

/** A ramp's colours pulled toward their grey by k in [0, 1]. */
export const desaturate = (ramp, k) =>
  ramp.map((cell) => {
    const grainV = (cell[0] + cell[1] + cell[2]) / 3;
    return cell.map((relV) => Math.round(relV + (grainV - relV) * k));
  });

/**
 * A picture's ramp list from names (or `[name, ramp, runs?, counts?]`): `mats.ramps` for render(), `mats.runs` the
 * palette runs, `mats.counts` how many of each palette index to draw (or null), and `mats.<name>` the index a painter
 * lays. A name may carry a variant, `name:wet`, `name:dry`, `name:dim` or `name:pale`, laid on its ramp and runs.
 * @param {(string | [string, Ramp, number[][]?, Record<number, number>?])[]} names
 */
export function materials(names) {
  /** @type {any} */
  const out = { ramps: [], runs: [], counts: [] };
  for (const entry of names) {
    const [key, ramp, runs, counts] = Array.isArray(entry) ? entry : [entry, variant(entry), runsOf(entry)];
    if (out[key] !== undefined) continue;
    out[key] = out.ramps.length;
    out.ramps.push(ramp);
    out.runs.push(runs ?? null);
    out.counts.push(counts ?? null);
  }
  return out;
}

/** A material's palette runs; a variant moves its window: darker for `dim` and `wet`, lighter for `pale`. */
function runsOf(name) {
  const [base, kind] = name.split(':');
  const runs = PALETTE_RUNS[base];
  if (!runs) return null;
  const shift = kind === 'dim' || kind === 'wet' ? 2 : kind === 'pale' ? -2 : 0;
  return runs.map(([run, lo, hi, share]) => {
    const floor = run === org && lo >= 8 ? 8 : 0;
    const ceil = run === org && hi <= 7 ? 7 : 15;
    const moved = [run, Math.max(floor, Math.min(ceil, lo + shift)), Math.max(floor, Math.min(ceil, hi + shift))];
    return share === undefined ? moved : [...moved, share];
  });
}

/**
 * Each material's shades in the player's palette, darkest first: the indices its runs cover (never index 0, a
 * record's clear texel), ordered by light. A run given a fourth number is an accent: kept apart, and a texel takes
 * its shade nearest in light at that share (a few teal glints in water, grey stones among lavender ones). `rgb` is
 * the palette's 256 colours, flat. A material with no runs takes the nearest shade to each stop of its ramp; one
 * given counts by index (`materials`' fourth item) is drawn in those proportions. Answers `{ rgb, shades, accents,
 * weights }`, the render's palette.
 */
export function paletteShades(mats, rgb) {
  const lum = (i) => 0.2126 * rgb[i * 3] + 0.7152 * rgb[i * 3 + 1] + 0.0722 * rgb[i * 3 + 2];
  // a run's shades go light to dark by index, the order its painters laid them (a red run turns brown as it darkens
  // rather than losing light)
  const order = (list, byLight = false) =>
    Int16Array.from(list.sort((a, b) => (byLight ? lum(a.idx) - lum(b.idx) : a.key - b.key || lum(a.idx) - lum(b.idx))).map((e) => e.idx));
  const shades = [],
    accents = [],
    weights = [];
  mats.ramps.forEach((ramp, k) => {
    const runs = mats.runs[k];
    const own = [];
    const acc = [];
    if (runs)
      for (const [run, lo, hi, share] of runs) {
        const list = [];
        for (let i = lo; i <= hi; i++) if (run * 16 + i > 0) list.push({ idx: run * 16 + i, key: hi === lo ? 0.5 : (i - lo) / (hi - lo) });
        // index lo is the run's lightest: key 1 at lo, 0 at hi
        for (const e of list) e.key = 1 - e.key;
        if (share === undefined) own.push(...list);
        else {
          const sorted = order(list);
          acc.push({ share, shades: sorted, lum: [...sorted].map(lum) });
        }
      }
    else
      for (const cell of ramp) {
        let best = 1,
          bestDist = Infinity;
        for (let i = 1; i < 256; i++) {
          const dist = (rgb[i * 3] - cell[0]) ** 2 + (rgb[i * 3 + 1] - cell[1]) ** 2 + (rgb[i * 3 + 2] - cell[2]) ** 2;
          if (dist < bestDist) {
            bestDist = dist;
            best = i;
          }
        }
        if (!own.some((e) => e.idx === best)) own.push({ idx: best, key: lum(best) / 255 });
      }
    // one run keeps its own order; runs merged as equals are ordered by light, so neighbours never jump
    const primaries = runs ? runs.filter((rad) => rad[3] === undefined).length : 0;
    const list = order(own, primaries > 1 || !runs);
    shades.push(list);
    accents.push(acc);
    // one set of counts over the same shades is one set of weights, so the render ranks its materials together
    const counts = mats.counts?.[k];
    const twin = counts ? weights.findIndex((_, j) => mats.counts[j] === counts && shades[j].join() === list.join()) : -1;
    weights.push(twin >= 0 ? weights[twin] : counts ? Float32Array.from(list, (idx) => counts[idx] ?? 0) : null);
  });
  return { rgb, shades, accents, lum, weights };
}

function variant(name) {
  const [base, kind] = name.split(':');
  const rad = RAMPS[base];
  if (!rad) throw new Error(`procTex: no ramp '${base}'`);
  if (kind === 'wet') return desaturate(shadeRamp(rad, 0.22), 0.2);
  if (kind === 'dry') return desaturate(tint(rad, [200, 180, 120], 0.25), 0.1);
  if (kind === 'dim') return shadeRamp(rad, 0.3);
  if (kind === 'pale') return shadeRamp(rad, -0.12);
  return rad;
}
