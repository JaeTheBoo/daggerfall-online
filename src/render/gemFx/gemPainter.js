// @ts-check
// The gem effects' brush: a look asks for pictures at places in the world, and the painter keeps them as one frame's
// instances for the pass (gemFxPass.js): hard-edged pictures that hide what is behind them, clear ones, the faces of a
// crystal shield, and the light they throw. A look first says where it stands, and paints in metres from there. It
// holds no GL.
import { GEM_COLOUR_ROWS, isLitColour } from './gemColours.js';
import { heldBetween, partWay } from './fixedRandom.js';

/** Floats of one picture: its middle and pull to the eye, width, height, turn and stance, its box in the atlas, then the
 *  colour table's row, how far it has broken up, how clear it is, whether it is lit, and a stretched one's half length. */
export const PICTURE_FLOATS = 20;
/** Floats of one corner of a shield's face: its place, how far it is from each edge, the fill and the edge's colour. */
export const FACE_FLOATS = 14;
/** The most of each in one frame. */
const PICTURES_MOST = 6000;
const CLEAR_MOST = 300;
const FACES_MOST = 240;
/** How a picture stands: its face to the eye, upright, or stretched between two points. */
export const STANCE = Object.freeze({ faces: 0, stands: 1, stretched: 2 });
/** Nearer the eye than this nothing is drawn, and a star not even at this, in metres. */
const NEAREST_M = 0.3;
const STAR_NEAREST_M = 1.1;
/** How far a stretched picture runs past its two points, so that joints overlap, and how far it is pulled to the eye. */
const STRETCH_LONGER = 1.35;
const STRETCH_BIAS_M = 0.35;
/** How high over its place a light hangs, and how far it reaches, times its pool on the ground. */
const LIGHT_UP_M = 1;
const LIGHT_REACH = 2.5;
/** @typedef {import('./gemColours.js').GemColour} GemColour */
/** @typedef {ArrayLike<number>} Place x, y and z in the scene, in metres */
/** @typedef {[number, number, number]} Spot x, y and z from where the look stands */
/** A star twinkles by changing places with its crossed twin, as in the spell's own animation. */
const TWINS = Object.freeze({
  starGold: 'starYellow',
  starYellow: 'starGold',
  starBlue: 'starCross',
  starCross: 'starBlue',
});

/**
 * @typedef {object} PictureLook
 * @property {number} [high] its height in metres, 0 for its own @property {number} [wide] times its own width
 * @property {boolean} [foot] `y` is its foot, not its middle: it stands upright @property {number} [near] within so many
 *   metres of the eye it breaks up @property {number} [bias] metres in front of itself it hides what it is behind
 * @property {number} [turn] radians @property {any} [flip] @property {number} [fade] 0 whole to 1 broken up
 * @property {number} [glass] 0 to 1 clear @property {GemColour} [colour] @property {any} [twinkles] a star's other half
 */

export class GemPainter {
  /** @param {Record<string, import('./gemSprites.js').GemSprite>} sprites */
  constructor(sprites) {
    this.sprites = sprites;
    this.pictures = new Float32Array(PICTURES_MOST * PICTURE_FLOATS);
    this.clear = new Float32Array(CLEAR_MOST * PICTURE_FLOATS);
    this.faces = new Float32Array(FACES_MOST * 3 * FACE_FLOATS);
    this.pictureCount = 0;
    this.clearCount = 0;
    this.faceCount = 0;
    /** @type {{ at: Spot, radius: number, strength: number, tint: readonly number[] }[]} */
    this.lights = [];
    /** @type {Spot} */
    this.eye = [0, 0, 0];
    /** The way the eye looks over the ground. */
    this.ahead = [0, 1];
    this.stand([0, 0, 0]);
  }

  /** Starts a frame. @param {Place} eye @param {Place} view the camera's matrix, column by column */
  begin(eye, view) {
    this.eye = [eye[0], eye[1], eye[2]];
    const long = Math.hypot(view[2], view[10]) || 1;
    this.ahead = [-view[2] / long, -view[10] / long];
    this.pictureCount = 0;
    this.clearCount = 0;
    this.faceCount = 0;
    this.lights.length = 0;
  }

  /** Whether the frame has nothing to draw. */
  get isEmpty() {
    return !(this.pictureCount || this.clearCount || this.faceCount);
  }

  /**
   * Stands the brush at a place: x is to the right from here on, z ahead and y up. Ahead is north, or the way the eye
   * looks (`eye`), or towards a place.
   * @param {Place} at @param {{ size?: number, ahead?: 'north' | 'eye' | Place }} [how] `size` times every measure
   */
  stand(at, { size = 1, ahead = 'north' } = {}) {
    this.origin = [at[0], at[1], at[2]];
    this.size = size;
    /** @type {readonly number[]} */
    let way = [0, 1];
    if (ahead === 'eye') way = this.ahead;
    else if (ahead !== 'north') {
      const long = Math.hypot(ahead[0] - at[0], ahead[2] - at[2]);
      if (long > 0) way = [(ahead[0] - at[0]) / long, (ahead[2] - at[2]) / long];
    }
    this.way = way;
  }

  /** Where a spot of the look lies in the scene. @param {number} x @param {number} y @param {number} z @returns {Spot} */
  #world(x, y, z) {
    const { origin, way, size } = this;
    return [
      origin[0] + (x * way[1] + z * way[0]) * size,
      origin[1] + y * size,
      origin[2] + (z * way[1] - x * way[0]) * size,
    ];
  }

  /** A place of the scene as the look counts from where it stands. @param {Place} place @returns {Spot} */
  from(place) {
    const { origin, way, size } = this;
    const [east, up, north] = [0, 1, 2].map((axis) => (place[axis] - origin[axis]) / size);
    return [east * way[1] - north * way[0], up, east * way[0] + north * way[1]];
  }

  /** The metres from the eye to a place of the scene. @param {Place} place */
  #fromEye(place) {
    return Math.hypot(place[0] - this.eye[0], place[1] - this.eye[1], place[2] - this.eye[2]);
  }

  /** Writes one picture. @param {number[]} values @param {boolean} isClear */
  #write(values, isClear) {
    const count = isClear ? this.clearCount : this.pictureCount;
    if (count >= (isClear ? CLEAR_MOST : PICTURES_MOST)) return;
    (isClear ? this.clear : this.pictures).set(values, count * PICTURE_FLOATS);
    if (isClear) this.clearCount++;
    else this.pictureCount++;
  }

  /** The frame of a picture, its row of colours, and whether the scene lights it. @param {string} name
   *  @param {number} frame of its animation, which goes round @param {PictureLook} look */
  #dress(name, frame, { colour = 'plain', flip = false }) {
    const sprite = this.sprites[name];
    if (!sprite?.frames.length) return null;
    const count = sprite.frames.length;
    const { x, y, width, height } = sprite.frames[((Math.floor(frame) % count) + count) % count];
    const isLit = colour === 'plain' ? sprite.isLit : isLitColour(colour);
    return {
      width,
      height,
      metres: height * sprite.metres,
      box: flip ? [x + width, y, -width, height] : [x, y, width, height],
      row: GEM_COLOUR_ROWS[colour],
      lit: isLit ? 1 : 0,
    };
  }

  /** One picture. What comes right up to the eye breaks up, so it never fills the screen. @param {string} name
   *  @param {number} frame @param {number} x @param {number} y @param {number} z @param {PictureLook} [look] */
  put(name, frame, x, y, z, look = {}) {
    const { high = 0, foot = false, wide = 1, near = 1.5, bias = 0, turn = 0, glass = 0 } = look;
    const twin = TWINS[/** @type {keyof typeof TWINS} */ (name)];
    const at = this.#world(x, y, z);
    const away = this.#fromEye(at);
    if (away < (twin ? STAR_NEAREST_M : NEAREST_M)) return;
    const fade = Math.max(look.fade ?? 0, away < near ? partWay(0.95, 0, away / near) : 0);
    const dress = fade < 1 ? this.#dress(look.twinkles && twin ? twin : name, frame, look) : null;
    if (!dress) return;
    const height = (high || dress.metres) * this.size;
    if (!(height > 0)) return;
    const width = ((height * dress.width) / dress.height) * wide;
    if (foot) at[1] += height / 2;
    const stance = foot ? STANCE.stands : STANCE.faces;
    const placed = [...at, bias, width, height, turn, stance];
    this.#write([...placed, ...dress.box, dress.row, fade, glass, dress.lit, 0, 0, 0, 0], glass > 0);
  }

  /** A picture stretched from one spot to another, `thick` metres wide. @param {string} name @param {number} frame
   *  @param {Place} start @param {Place} end @param {number} thick @param {PictureLook} [look] */
  stretch(name, frame, start, end, thick, look = {}) {
    const { fade = 0, glass = 0 } = look;
    const from = this.#world(start[0], start[1], start[2]);
    const to = this.#world(end[0], end[1], end[2]);
    /** @type {Spot} */
    const middle = [(from[0] + to[0]) / 2, (from[1] + to[1]) / 2, (from[2] + to[2]) / 2];
    const half = to.map((at, axis) => ((at - from[axis]) / 2) * STRETCH_LONGER);
    const dress = fade < 1 && this.#fromEye(middle) > NEAREST_M ? this.#dress(name, frame, look) : null;
    if (!dress) return;
    const wide = thick * this.size;
    const placed = [...middle, STRETCH_BIAS_M, wide, wide, 0, STANCE.stretched];
    this.#write([...placed, ...dress.box, dress.row, fade, glass, dress.lit, ...half, 0], glass > 0);
  }

  /** One clear face of a shield. `solid` and `line` say how much of what is behind the face and its edge they hide.
   *  @param {readonly Place[]} corners three @param {readonly number[]} fill red, green and blue from 0 to 1
   *  @param {readonly number[]} edge @param {number} solid @param {number} line */
  face(corners, fill, edge, solid, line) {
    if (this.faceCount >= FACES_MOST) return;
    corners.forEach((place, corner) => {
      const far = [0, 1, 2].map((other) => (other === corner ? 1 : 0));
      const at = (this.faceCount * 3 + corner) * FACE_FLOATS;
      this.faces.set(
        [...this.#world(place[0], place[1], place[2]), ...far, ...fill, heldBetween(solid), ...edge, heldBetween(line)],
        at,
      );
    });
    this.faceCount++;
  }

  /** Light that falls on what is near a spot of the ground. @param {number} x @param {number} z
   *  @param {number} radius in metres @param {number} strength 0 to 1 @param {readonly number[]} tint red, green, blue */
  glow(x, z, radius, strength, tint) {
    if (strength > 0) this.lights.push({ at: this.#world(x, 0, z), radius: radius * this.size, strength, tint });
  }

  /** The strongest light of the frame as the eye sees it, in the shape of the hosts' lamps, or null for none. */
  light() {
    let best = null;
    let most = 0;
    for (const light of this.lights) {
      const seen = (light.strength * light.radius) / (1 + this.#fromEye(light.at) / 8);
      if (seen > most) [best, most] = [light, seen];
    }
    if (!best) return null;
    const { at, radius, strength, tint } = best;
    const color = tint.map((part) => part * strength * 2);
    return { x: at[0], y: at[1] + LIGHT_UP_M, z: at[2], range: radius * LIGHT_REACH, color, carried: true };
  }
}
