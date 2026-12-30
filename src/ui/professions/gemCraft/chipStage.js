// @ts-check
// Draws the chipping of an Unknown Gem (systems/chipAct.js): the rock and the crystal under it, what shows of the gem, the
// cracks that spread as the blows run out, the chips that fly, and the tool's reach. It is drawn small and shown large,
// as Daggerfall's own pictures are. It judges nothing.
import {
  CHIP_GEM_SCALE,
  CHIP_MIDDLE,
  CHIP_TOOLS,
  CHIP_VIEW,
  chipGemCorner,
  chipLayersAt,
  chipPixel,
} from '../../../net/chipStone.js';
import { STONE_TONES, colourOfTones } from './gemTones.js';
import { roughSurface } from './roughStone.js';

/** @typedef {ReturnType<typeof import('../../../systems/chipAct.js').createChipAct>} ChipAct */
/** @typedef {readonly number[]} Colour red, green and blue */
/** A picture's pixels, top down. @typedef {{ width: number, height: number, data: Uint8Array | Uint8ClampedArray }} Picture */

const { width: WIDTH, height: HEIGHT } = CHIP_VIEW;
/** The most pixels of the canvas to one of the page's. */
const MOST_DENSE = 3;
/** The stone has few colours, as the game's pictures have. */
const TONE_STEPS = 11;
const GROUND = Object.freeze([13, 15, 20]);
const CRACK = Object.freeze([10, 7, 5]);
const WHITE = Object.freeze([255, 255, 255]);
const RIM = Object.freeze([8, 9, 12]);
const SLIP_RED = Object.freeze([255, 107, 82]);
/** The tone of a gem whose picture has not landed. */
const GEM_TONE = 0.85;
/** The cracks: how many, their length in pixels, and how much each step may turn. */
const CRACKS = Object.freeze({ count: 6, length: 46, turn: 0.9, inwards: 0.012, across: 54, down: 43 });
/** The chips: how long one lasts, how fast it flies and falls, and the most at once. */
const CHIPS = Object.freeze({ lifeS: 0.55, speed: 46, fall: 190, most: 260 });
/** How long a mallet's blow shakes the stone, and how long the red ring of a slip lasts and how far it grows. */
const SHAKE_S = 0.07;
const SLIP = Object.freeze({ lastsS: 0.25, from: 3, grows: 9, dots: 24 });
/** The band of light that crosses the found gem. */
const SHINE = Object.freeze({ half: 9, from: -40, travels: 200, speed: 1.6, slope: 0.6, most: 0.7 });
/** Rock throws a dark rim on the gem, so a player can tell the gem from crystal of the same colour. */
const RIM_SHADE = 0.35;

/** A stone's colour at a tone, in few steps. @param {string} key of STONE_TONES @param {number} tone */
const stoneColour = (key, tone) =>
  colourOfTones(STONE_TONES[key], Math.round(Math.max(0, Math.min(1, tone)) * TONE_STEPS) / TONE_STEPS);

/** The gem's colours in the drawing, a pixel each, from its own picture. @param {Picture} picture
 *  @returns {(Colour | undefined)[]} */
function gemColours({ width, height, data }) {
  const colours = new Array(WIDTH * HEIGHT);
  const { left, top } = chipGemCorner(width, height);
  for (let y = 0; y < height * CHIP_GEM_SCALE; y++) {
    for (let x = 0; x < width * CHIP_GEM_SCALE; x++) {
      const from = (Math.floor(y / CHIP_GEM_SCALE) * width + Math.floor(x / CHIP_GEM_SCALE)) * 4;
      if (data[from + 3] > 0) colours[chipPixel(left + x, top + y)] = [data[from], data[from + 1], data[from + 2]];
    }
  }
  return colours;
}

/** The cracks, each a path of pixels from the stone's edge inwards. @returns {number[][]} */
function crackPaths() {
  const { count, length, turn, inwards, across, down } = CRACKS;
  return Array.from({ length: count }, (_, index) => {
    let angle = ((index + Math.random() * 0.7) * 2 * Math.PI) / count;
    let [x, y] = [CHIP_MIDDLE.x + across * Math.cos(angle), CHIP_MIDDLE.y + down * Math.sin(angle)];
    angle += Math.PI;
    return Array.from({ length }, () => {
      angle += (Math.random() - 0.5) * turn;
      x += Math.cos(angle) + (CHIP_MIDDLE.x - x) * inwards;
      y += Math.sin(angle) + (CHIP_MIDDLE.y - y) * inwards;
      const column = Math.max(0, Math.min(WIDTH - 1, Math.round(x)));
      return chipPixel(column, Math.max(0, Math.min(HEIGHT - 1, Math.round(y))));
    });
  });
}

/** How much brighter or darker a pixel is from the steps around it: the lamp hangs up and to the left.
 *  @param {ChipAct['stone']} stone @param {number} x @param {number} y @param {number} layers */
function edgeLight(stone, x, y, layers) {
  const before = chipLayersAt(stone, x - 1, y - 1);
  if (layers > before) return 0.26;
  if (before > layers) return -0.14 * (before - layers);
  return chipLayersAt(stone, x + 1, y + 1) < layers ? -0.2 : 0;
}

const isBesideRock = (/** @type {ChipAct['stone']} */ stone, /** @type {number} */ x, /** @type {number} */ y) =>
  chipLayersAt(stone, x - 1, y) > 0 ||
  chipLayersAt(stone, x + 1, y) > 0 ||
  chipLayersAt(stone, x, y - 1) > 0 ||
  chipLayersAt(stone, x, y + 1) > 0;

/** @typedef {{ x: number, y: number, right: number, down: number, leftS: number, isBig: boolean, colour: Colour }} Chip */
/** The chips in the air, moved on. @param {readonly Chip[]} chips @param {number} seconds @returns {Chip[]} */
const flown = (chips, seconds) =>
  chips
    .map((chip) => ({
      ...chip,
      x: chip.x + chip.right * seconds,
      y: chip.y + chip.down * seconds,
      down: chip.down + CHIPS.fall * seconds,
      leftS: chip.leftS - seconds,
    }))
    .filter((chip) => chip.leftS > 0 && chip.y < HEIGHT);

/**
 * A stage that draws an act onto a canvas.
 * @param {HTMLCanvasElement} canvas @param {ChipAct} act @param {{ type: string, isCalm?: boolean }} options the Unknown
 *   Gem's type, and `isCalm` for a player who asked for less motion: no chips fly and nothing shakes
 * @returns {{ showGem: (picture: Picture) => void, threw: (broken: readonly import('../../../net/chipStone.js').ChipBreak[]) => void,
 *   struck: (tool: string) => void, slipped: (x: number, y: number) => void, draw: (seconds: number) => void }}
 */
export function createChipStage(canvas, act, { type, isCalm = false }) {
  const pen = canvas.getContext('2d');
  const buffer = Object.assign(document.createElement('canvas'), { width: WIDTH, height: HEIGHT });
  const paint = buffer.getContext('2d');
  const image = paint?.createImageData(WIDTH, HEIGHT);
  const still = new Uint8ClampedArray(WIDTH * HEIGHT * 4);
  const cracks = crackPaths();
  /** @type {(Colour | undefined)[] | null} */
  let colours = null;
  /** The blow the stone was last painted after. */
  let paintedTurn = -1;
  /** @type {Chip[]} */
  let chips = [];
  let shakeS = 0;
  /** @type {{ x: number, y: number, leftS: number } | null} */
  let slip = null;

  /** A pixel's colour, of the stone or of the gem under it. @param {number} x @param {number} y @param {ReadonlySet<number>} cracked
   *  @returns {Colour} */
  function colourAt(x, y, cracked) {
    const { stone } = act;
    const pixel = chipPixel(x, y);
    const owner = stone.owner[pixel];
    if (owner < 0) return GROUND;
    const surface = roughSurface();
    const grain = surface ? surface.tones[(y % surface.side) * surface.side + (x % surface.side)] : 0.5;
    const { layers } = stone.flakes[owner];
    const light = edgeLight(stone, x, y, layers);
    if (layers > 1) {
      if (cracked.has(pixel)) return CRACK;
      const isSeam = light === 0 && x > 0 && y > 0 && stone.owner[pixel - 1] !== owner;
      return stoneColour('rock', 0.16 + 0.3 * grain + 0.07 * layers + light - (isSeam ? 0.1 : 0));
    }
    if (layers === 1) return stoneColour(type, 0.28 + 0.5 * grain + light);
    if (!stone.gem[pixel]) return stoneColour(type, 0.04 + 0.16 * grain + Math.min(0, light));
    const colour = colours?.[pixel] ?? stoneColour(type, GEM_TONE);
    return isBesideRock(stone, x, y) ? colour.map((value) => value * RIM_SHADE) : colour;
  }

  /** The stone and what shows of the gem, painted again only when a blow changed it. */
  function paintStone() {
    const spent = 1 - act.state.left / act.blowsMost;
    const cracked = new Set(cracks.flatMap((path) => path.slice(0, Math.floor(path.length * spent))));
    for (let y = 0; y < HEIGHT; y++) {
      for (let x = 0; x < WIDTH; x++) still.set([...colourAt(x, y, cracked), 255], chipPixel(x, y) * 4);
    }
    paintedTurn = act.state.turn;
  }

  /** @param {Uint8ClampedArray} data @param {number} x @param {number} y @param {Colour} colour @param {number} [share] */
  function put(data, x, y, colour, share = 1) {
    const [column, row] = [Math.round(x), Math.round(y)];
    if (column < 0 || row < 0 || column >= WIDTH || row >= HEIGHT) return;
    const at = chipPixel(column, row) * 4;
    for (let channel = 0; channel < 3; channel++) data[at + channel] += (colour[channel] - data[at + channel]) * share;
  }
  /** A ring of dots. @param {Uint8ClampedArray} data @param {{ x: number, y: number }} middle @param {number} reach
   *  @param {number} dots @param {(dot: number) => [Colour, number]} look */
  function ring(data, middle, reach, dots, look) {
    for (let dot = 0; dot < dots; dot++) {
      const angle = (dot * 2 * Math.PI) / dots;
      put(data, middle.x + reach * Math.cos(angle), middle.y + reach * Math.sin(angle), ...look(dot));
    }
  }
  /** The band of light that crosses the gem when it is free. @param {Uint8ClampedArray} data */
  function drawShine(data) {
    const band = SHINE.from + SHINE.travels * Math.min(1, act.state.share * SHINE.speed);
    act.stone.gem.forEach((isGem, pixel) => {
      if (!isGem) return;
      const [x, y] = [pixel % WIDTH, Math.floor(pixel / WIDTH)];
      const away = Math.abs(x + y * SHINE.slope - band);
      if (away < SHINE.half) put(data, x, y, WHITE, SHINE.most * (1 - away / SHINE.half));
    });
  }

  /** Lays the small drawing on the canvas, a whole number of times as large as the screen allows. */
  function show() {
    if (!pen) return;
    const { phase, share } = act.state;
    const dense = Math.min(MOST_DENSE, globalThis.devicePixelRatio || 1);
    const width = Math.max(WIDTH, Math.round((canvas.clientWidth || WIDTH) * dense));
    if (canvas.width !== width) {
      canvas.width = width;
      canvas.height = Math.round((width * HEIGHT) / WIDTH);
    }
    const nudge = shakeS > 0 ? (canvas.width / WIDTH) * (Math.random() < 0.5 ? 1 : -1) : 0;
    pen.imageSmoothingEnabled = false;
    pen.fillStyle = `rgb(${GROUND.join(' ')})`;
    pen.fillRect(0, 0, canvas.width, canvas.height);
    pen.globalAlpha = phase === 'arrive' ? Math.min(1, share) : 1;
    pen.drawImage(buffer, nudge, nudge, canvas.width, canvas.height);
    pen.globalAlpha = 1;
  }

  return {
    showGem(picture) {
      colours = gemColours(picture);
      paintedTurn = -1;
    },
    threw(broken) {
      if (isCalm) return;
      const flying = broken.flatMap(({ flake, from, to }) => {
        const { x, y } = act.stone.flakes[flake];
        return Array.from({ length: 3 + 2 * (from - to) }, (_, index) => {
          const angle = Math.random() * 2 * Math.PI;
          return {
            x: x + 6 * (Math.random() - 0.5),
            y: y + 6 * (Math.random() - 0.5),
            right: CHIPS.speed * Math.cos(angle) * Math.random(),
            down: CHIPS.speed * (Math.sin(angle) - 0.8) * Math.random(),
            leftS: CHIPS.lifeS * (0.6 + 0.6 * Math.random()),
            isBig: Math.random() < 0.45,
            colour: stoneColour(to === 0 && index % 2 ? type : 'rock', 0.3 + 0.6 * Math.random()),
          };
        });
      });
      chips = [...chips, ...flying].slice(-CHIPS.most);
    },
    struck(tool) {
      if (!isCalm && tool === 'mallet') shakeS = SHAKE_S;
    },
    slipped(x, y) {
      slip = { x, y, leftS: SLIP.lastsS };
    },
    draw(seconds) {
      if (!paint || !image) return;
      shakeS = Math.max(0, shakeS - seconds);
      chips = flown(chips, seconds);
      if (slip) slip = slip.leftS > seconds ? { ...slip, leftS: slip.leftS - seconds } : null;
      if (paintedTurn !== act.state.turn || act.state.phase === 'shown') paintStone();
      const { data } = image;
      data.set(still);
      const { phase, aim, tool } = act.state;
      if (phase === 'shown' && !isCalm) drawShine(data);
      if (slip)
        ring(data, slip, SLIP.from + SLIP.grows * (1 - slip.leftS / SLIP.lastsS), SLIP.dots, () => [SLIP_RED, 1]);
      for (const { x, y, isBig, colour } of chips) {
        put(data, x, y, colour);
        const shade = colour.map((value) => value * 0.75);
        if (isBig)
          for (const [across, down] of [
            [1, 0],
            [0, 1],
            [1, 1],
          ])
            put(data, x + across, y + down, shade);
      }
      if (phase === 'work' && aim.isShown) {
        const { reach } = CHIP_TOOLS[tool];
        ring(data, aim, reach, Math.max(8, Math.round(Math.PI * reach) * 2), (dot) =>
          dot % 2 ? [RIM, 0.6] : [WHITE, 0.95],
        );
        put(data, aim.x, aim.y, WHITE);
      }
      paint.putImageData(image, 0, 0);
      show();
    },
  };
}
