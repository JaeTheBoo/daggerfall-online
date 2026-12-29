// @ts-check
// Draws the grinding of a gem (systems/grindAct.js): the rough stone, the wheel under it, the light between two gold lines
// where the wheel bites, the white line of the edge being ground, and the sparks. It judges nothing.
import { fetchSiteArt } from '../../../systems/siteArt.js';
import { EDGE_FROM_MIDDLE, MISS_MARK_S, cutCorners, facetAngles } from '../../../systems/grindAct.js';
import { decodePng } from '../../../systems/textureReplacement.js';
import { GEM_TONES } from './gemTones.js';

/** The drawing's size and the wheel's place in it, in units of the drawing. */
const VIEW = Object.freeze({ width: 240, height: 200 });
const WHEEL = Object.freeze({ top: 168, left: 14, right: 226, bottom: 190 });
/** How far the flat top of a cut gem reaches from its middle, as a share of the edge. */
const TABLE_SHARE = 0.55;
/** The white line, the gold lines, the dark rim that parts a line from what lies behind it, and the edges to come. */
const LINE = Object.freeze({ moving: 1.5, slot: 1, rim: 0.75, later: 0.6 });
/** The gold blocks at the ends of the light. */
const BLOCK_WIDTH = 8;
/** The most pixels of the canvas to one of the page's: a very dense screen draws no more than the eye can tell. */
const MOST_DENSE = 3;
/** How fast the wheel's specks move, in units a second. */
const WHEEL_SPEED = 150;
const WHEEL_SPECKS = 44;
/** The sparks of one frame, how fast they fall, and how long they last. */
const SPARKS_A_FRAME = 3;
const SPARK_FALL = 260;

const MOVING_LINE = '#ffffff';
const LINE_RIM = 'rgba(6, 7, 10, 0.85)';
const LEADER = 'rgba(255, 255, 255, 0.55)';
const LATER_EDGE = 'rgba(255, 255, 255, 0.3)';
const SLOT_GOLD = '#f3cf86';
const SLOT_EMPTY = '#15130f';
const SLOT_LIT = 'rgba(255, 220, 130, 0.5)';
const MISS_LINE = '#ff6b52';
const SPARK_ORANGE = '#ff9440';
const FINISHED_EDGE = '#fff6dc';

/** @typedef {import('../../../systems/grindAct.js').Point} Point */
/** @typedef {ReturnType<typeof import('../../../systems/grindAct.js').createGrindAct>} GrindAct */

const channels = (/** @type {string} */ hex) => [1, 3, 5].map((at) => parseInt(hex.slice(at, at + 2), 16));
/** A gem's colour at a tone. @param {string} kind @param {number} tone 0 dark to 1 light @returns {number[]} */
function colourAt(kind, tone) {
  const [dark, middle, light] = GEM_TONES[kind].map(channels);
  const [from, to, share] = tone < 0.5 ? [dark, middle, tone * 2] : [middle, light, tone * 2 - 1];
  return from.map((value, index) => Math.round(value + (to[index] - value) * share));
}
const cssColour = (/** @type {string} */ kind, /** @type {number} */ tone) =>
  `rgb(${colourAt(kind, Math.max(0, Math.min(1, tone))).join(' ')})`;

// ── The rough stone's surface ────────────────────────────────────────

/** The surface picture: how light each of its pixels is, for a gem's colours to be laid on. */
export const ROUGH_STONE_URL = 'art/grinding/rough-stone.png';
/** The surface is drawn between these two tones of the gem's colour. */
const SURFACE_TONES = Object.freeze([0.12, 0.66]);

/** The surface's lightness, read once, or null while it is on its way. @type {{ side: number, tones: Uint8Array } | null} */
let surface = null;
/** @type {Promise<void> | null} */
let surfaceLoad = null;
/** Each gem's own surface, drawn once. @type {Map<string, HTMLCanvasElement>} */
const surfaces = new Map();

/** Reads the surface picture. A stone is drawn in one flat colour until it lands, or where it never does. */
export function loadRoughStone() {
  surfaceLoad ??= (async () => {
    try {
      const picture = await decodePng(await fetchSiteArt(ROUGH_STONE_URL));
      const tones = Uint8Array.from({ length: picture.width * picture.height }, (_, index) => picture.data[index * 4]);
      surface = { side: picture.width, tones };
    } catch {
      surfaceLoad = null; // asked again at the next grinding
    }
  })();
  return surfaceLoad;
}

/** The surface in a gem's colour, or null before it lands. @param {string} kind */
function surfaceOf(kind) {
  if (!surface) return null;
  const drawn = surfaces.get(kind);
  if (drawn) return drawn;
  const { side, tones } = surface;
  const lightest = Math.max(1, ...tones);
  const canvas = Object.assign(document.createElement('canvas'), { width: side, height: side });
  const pen = /** @type {CanvasRenderingContext2D} */ (canvas.getContext('2d'));
  const image = pen.createImageData(side, side);
  const [low, high] = SURFACE_TONES;
  tones.forEach((tone, index) =>
    image.data.set([...colourAt(kind, low + ((high - low) * tone) / lightest), 255], index * 4),
  );
  pen.putImageData(image, 0, 0);
  surfaces.set(kind, canvas);
  return canvas;
}

// ── The drawing ──────────────────────────────────────────────────────

/** @param {CanvasRenderingContext2D} pen @param {readonly Point[]} corners */
function tracePath(pen, corners) {
  pen.beginPath();
  corners.forEach(([x, y], index) => (index === 0 ? pen.moveTo(x, y) : pen.lineTo(x, y)));
  pen.closePath();
}

/** A line with a dark rim that parts it from what lies behind it. @param {CanvasRenderingContext2D} pen @param {Point} from
 *  @param {Point} to @param {number} width @param {string} colour @param {number} [rim] */
function strokeLine(pen, from, to, width, colour, rim = 0) {
  /** @type {[number, string][]} */
  const strokes =
    rim > 0
      ? [
          [width + 2 * rim, LINE_RIM],
          [width, colour],
        ]
      : [[width, colour]];
  for (const [wide, paint] of strokes) {
    pen.beginPath();
    pen.moveTo(...from);
    pen.lineTo(...to);
    pen.lineWidth = wide;
    pen.strokeStyle = paint;
    pen.stroke();
  }
}

/** How bright a facet is as it faces the lamp, which hangs up and to the left. @param {number} angle */
const brightness = (angle) => 0.52 + 0.36 * Math.cos(angle + 0.7 * Math.PI);

/** The facets ground clean so far, each a bright plane from the edge to the gem's flat top. @param {CanvasRenderingContext2D} pen @param {GrindAct['state']['stone']} stone */
function drawFacets(pen, stone) {
  const outer = cutCorners(stone.facets);
  const inner = cutCorners(stone.facets, TABLE_SHARE);
  const angles = facetAngles(stone.facets);
  stone.verdicts.forEach((verdict, facet) => {
    if (verdict !== 'clean') return;
    const before = (facet + stone.facets - 1) % stone.facets;
    tracePath(pen, [outer[before], outer[facet], inner[facet], inner[before]]);
    pen.fillStyle = cssColour(stone.kind, brightness(angles[facet] + stone.turn));
    pen.fill();
    pen.strokeStyle = cssColour(stone.kind, 0.88);
    pen.lineWidth = 1;
    pen.stroke();
  });
  if (stone.verdicts.length < stone.facets) return;
  tracePath(pen, inner);
  pen.fillStyle = cssColour(stone.kind, stone.verdicts.every((verdict) => verdict === 'clean') ? 0.72 : 0.42);
  pen.fill();
}

/** The gem's edges still to grind: thin ones for those to come, the white line for the one that faces the wheel.
 *  @param {CanvasRenderingContext2D} pen @param {GrindAct['state']['stone']} stone */
function drawEdges(pen, stone) {
  const outer = cutCorners(stone.facets);
  for (let facet = stone.facets - 1; facet >= stone.verdicts.length; facet -= 1) {
    const from = outer[(facet + stone.facets - 1) % stone.facets];
    if (facet === stone.verdicts.length) strokeLine(pen, from, outer[facet], LINE.moving, MOVING_LINE, LINE.rim);
    else strokeLine(pen, from, outer[facet], LINE.later, LATER_EDGE);
  }
}

/** The wheel, its specks moved along by the time. @param {CanvasRenderingContext2D} pen @param {number} moved */
function drawWheel(pen, moved) {
  const { top, left, right, bottom } = WHEEL;
  pen.fillStyle = '#25221b';
  pen.fillRect(VIEW.width / 2 - 9, bottom, 18, VIEW.height - bottom);
  pen.fillStyle = '#57534a';
  pen.fillRect(left, top, right - left, bottom - top);
  pen.fillStyle = '#38352d';
  pen.fillRect(left, bottom - 4, right - left, 4);
  for (let speck = 0; speck < WHEEL_SPECKS; speck += 1) {
    const across = (speck * 47 + moved) % (right - left - 4);
    pen.fillStyle = speck % 3 ? '#6c665a' : '#474338';
    pen.fillRect(Math.round(left + across), top + 3 + ((speck * 7) % (bottom - top - 9)), 4, 1);
  }
}

/** Half the light's height: the light itself and the white line's thickness, so a line that touches no gold is clean. @param {number} light */
const slotHalf = (light) => (light + LINE.moving) / 2;

/** The light behind the stone: dark, so the white line and the gold ones both stand out. @param {CanvasRenderingContext2D} pen @param {number} light */
function drawSlotGround(pen, light) {
  pen.fillStyle = SLOT_EMPTY;
  pen.fillRect(WHEEL.left, WHEEL.top - slotHalf(light), WHEEL.right - WHEEL.left, 2 * slotHalf(light));
}

/** The two gold lines the white one must stop between, and the blocks at their ends. @param {CanvasRenderingContext2D} pen
 *  @param {number} light @param {boolean} isLit the white line stands between them now @param {(y: number) => number} onPixel */
function drawSlot(pen, light, isLit, onPixel) {
  const { top, left, right } = WHEEL;
  const half = slotHalf(light);
  if (isLit) {
    pen.fillStyle = SLOT_LIT;
    pen.fillRect(left, top - half, right - left, 2 * half);
  }
  for (const side of [-1, 1]) {
    const y = onPixel(top + side * (half + LINE.slot / 2));
    strokeLine(pen, [left - BLOCK_WIDTH, y], [right + BLOCK_WIDTH, y], LINE.slot, SLOT_GOLD, LINE.rim);
  }
  pen.fillStyle = SLOT_GOLD;
  for (const x of [left - BLOCK_WIDTH, right]) pen.fillRect(x, top - half, BLOCK_WIDTH, 2 * half);
}

/** A thin line on each side of the white one, which leads the eye to the light's ends. @param {CanvasRenderingContext2D} pen
 *  @param {number} y @param {number} facets */
function drawLeaders(pen, y, facets) {
  const half = EDGE_FROM_MIDDLE * Math.tan(Math.PI / facets);
  const middle = VIEW.width / 2;
  strokeLine(pen, [WHEEL.left, y], [middle - half, y], LINE.later, LEADER);
  strokeLine(pen, [middle + half, y], [WHEEL.right, y], LINE.later, LEADER);
}

/** Where a spoiled facet was let go: a red line that fades. @param {CanvasRenderingContext2D} pen @param {{ above: number, leftS: number }} mark */
function drawMiss(pen, mark) {
  const y = WHEEL.top - mark.above;
  pen.globalAlpha = Math.min(1, (2 * mark.leftS) / MISS_MARK_S);
  strokeLine(pen, [WHEEL.left, y], [WHEEL.right, y], LINE.slot, MISS_LINE, LINE.rim);
  pen.globalAlpha = 1;
}

/** @typedef {{ x: number, y: number, right: number, down: number, leftS: number, colour: string }} Spark */
/** The sparks still in the air, moved on. @param {readonly Spark[]} sparks @param {number} seconds @returns {Spark[]} */
const fallen = (sparks, seconds) =>
  sparks
    .map((spark) => ({
      ...spark,
      x: spark.x + spark.right * seconds,
      y: spark.y + spark.down * seconds,
      down: spark.down + SPARK_FALL * seconds,
      leftS: spark.leftS - seconds,
    }))
    .filter((spark) => spark.leftS > 0);
/** The sparks of one frame of grinding. @param {string} kind @returns {Spark[]} */
const newSparks = (kind) =>
  Array.from({ length: SPARKS_A_FRAME }, () => ({
    x: VIEW.width / 2 + 60 * (Math.random() - 0.4),
    y: WHEEL.top - 1,
    right: 60 + 130 * Math.random(),
    down: -20 - 90 * Math.random(),
    leftS: 0.2 + 0.35 * Math.random(),
    colour: Math.random() < 0.5 ? SPARK_ORANGE : cssColour(kind, 0.55 + 0.4 * Math.random()),
  }));

/** Gives the canvas a pixel for each pixel of the screen it covers, so its lines are sharp, and answers how many a unit takes. @param {HTMLCanvasElement} canvas */
function fitCanvas(canvas) {
  const dense = Math.min(MOST_DENSE, globalThis.devicePixelRatio || 1);
  const width = Math.max(VIEW.width, Math.round((canvas.clientWidth || VIEW.width) * dense));
  if (canvas.width !== width) {
    canvas.width = width;
    canvas.height = Math.round((width * VIEW.height) / VIEW.width);
  }
  return canvas.width / VIEW.width;
}

/**
 * A stage that draws an act onto a canvas.
 * @param {HTMLCanvasElement} canvas @param {GrindAct} act @param {{ isCalm?: boolean }} [options] `isCalm` for a player who
 *   asked for less motion: no sparks, and the wheel's specks stand
 * @returns {{ draw: (seconds: number) => void }} `seconds` since the last frame
 */
export function createGrindStage(canvas, act, { isCalm = false } = {}) {
  const pen = canvas.getContext('2d');
  let clock = 0;
  /** @type {Spark[]} */
  let sparks = [];

  /** The stone itself, cut off where the wheel has ground it away. @param {CanvasRenderingContext2D} paint @param {number} middleY */
  function drawStone(paint, middleY) {
    const { stone, phase, share } = act.state;
    paint.save();
    paint.beginPath();
    paint.rect(0, 0, VIEW.width, WHEEL.top);
    paint.clip();
    paint.translate(VIEW.width / 2, middleY);
    paint.rotate(stone.turn);
    tracePath(paint, stone.corners);
    paint.save();
    paint.clip();
    const skin = surfaceOf(stone.kind);
    if (skin) paint.drawImage(skin, -skin.width, -skin.height, 2 * skin.width, 2 * skin.height);
    else {
      paint.fillStyle = cssColour(stone.kind, 0.35);
      paint.fill();
    }
    drawFacets(paint, stone);
    paint.restore();
    tracePath(paint, stone.corners);
    paint.strokeStyle = phase === 'shown' && share < 0.35 ? FINISHED_EDGE : cssColour(stone.kind, 0.04);
    paint.lineWidth = 2;
    paint.stroke();
    paint.restore();
  }

  return {
    draw(seconds) {
      if (!pen) return;
      const { stone, phase, mark, isGrinding } = act.state;
      clock += seconds;
      sparks = [...fallen(sparks, seconds), ...(isGrinding && !isCalm ? newSparks(stone.kind) : [])];
      const { above } = act;
      const middleY = WHEEL.top - act.height;
      const scale = fitCanvas(canvas);
      const onPixel = (/** @type {number} */ y) => Math.round(y * scale) / scale;
      pen.setTransform(scale, 0, 0, scale, 0, 0);
      pen.clearRect(0, 0, VIEW.width, VIEW.height);
      pen.imageSmoothingEnabled = false;
      pen.lineJoin = 'round';
      drawWheel(pen, isCalm ? 0 : clock * WHEEL_SPEED);
      drawSlotGround(pen, stone.light);
      drawStone(pen, middleY);
      // the sparks fly behind every line, so nothing hides the light
      for (const spark of sparks) {
        pen.fillStyle = spark.colour;
        pen.fillRect(Math.round(spark.x), Math.round(spark.y), 2, 2);
      }
      drawSlot(pen, stone.light, phase === 'press' && Math.abs(above) <= stone.light / 2, onPixel);
      pen.save();
      pen.translate(VIEW.width / 2, middleY);
      pen.rotate(stone.turn);
      drawEdges(pen, stone);
      pen.restore();
      if (phase === 'ready' || phase === 'press') drawLeaders(pen, WHEEL.top - above, stone.facets);
      else if (mark) drawMiss(pen, mark);
    },
  };
}
