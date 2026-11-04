// @ts-check
// A RASTER FIELD over world pixels - elevation, rainfall, soil and the
// rest. A grid of `w` x `h` cells, `res` cells to a world pixel, its cell (0, 0) at world pixel (x0, y0); cell (i, j)
// covers [x0 + i / res, x0 + (i + 1) / res). Coordinates are the world's (Bay pixels, negative west and north of it).

/** @typedef {{ x0: number, y0: number, res: number }} FieldFrame */

export class Field {
  /** @param {number} w @param {number} height @param {FieldFrame} frame @param {Float64ArrayConstructor|Float32ArrayConstructor|Int16ArrayConstructor|Uint8ArrayConstructor|Int32ArrayConstructor} [Ctor] */
  constructor(w, height, frame, Ctor = Float64Array) {
    if (!(Number.isInteger(w) && Number.isInteger(height) && w > 0 && height > 0)) throw new Error(`field: bad size ${w} x ${height}`);
    this.w = w;
    this.h = height;
    this.x0 = frame.x0;
    this.y0 = frame.y0;
    this.res = frame.res;
    this.data = new Ctor(w * height);
  }
  /** The frame, to make a sibling on the same grid. @returns {FieldFrame} */
  get frame() { return { x0: this.x0, y0: this.y0, res: this.res }; }
  /** A field of the same grid. @param {any} [Ctor] */
  like(Ctor = Float64Array) { return new Field(this.w, this.h, this.frame, Ctor); }
  clone() {
    const copy = new Field(this.w, this.h, this.frame, /** @type {any} */ (this.data.constructor));
    copy.data.set(/** @type {any} */ (this.data));
    return copy;
  }
  /** A cell's value, its index clamped to the grid. @param {number} i @param {number} j */
  get(i, j) {
    const x = i < 0 ? 0 : i >= this.w ? this.w - 1 : i, y = j < 0 ? 0 : j >= this.h ? this.h - 1 : j;
    return this.data[y * this.w + x];
  }
  /** @param {number} i @param {number} j @param {number} value */
  set(i, j, value) { this.data[j * this.w + i] = value; }
  /** Is the world point inside the grid? @param {number} worldX @param {number} worldY */
  covers(worldX, worldY) {
    const i = (worldX - this.x0) * this.res, j = (worldY - this.y0) * this.res;
    return i >= 0 && j >= 0 && i < this.w && j < this.h;
  }
  /** The cell a world point is in, clamped. @param {number} worldX @param {number} worldY @returns {[number, number]} */
  cellOf(worldX, worldY) {
    const i = Math.floor((worldX - this.x0) * this.res), j = Math.floor((worldY - this.y0) * this.res);
    return [i < 0 ? 0 : i >= this.w ? this.w - 1 : i, j < 0 ? 0 : j >= this.h ? this.h - 1 : j];
  }
  /** Bilinear between cell centres at a world point. @param {number} worldX @param {number} worldY */
  at(worldX, worldY) {
    const gridX = (worldX - this.x0) * this.res - 0.5, gridY = (worldY - this.y0) * this.res - 0.5;
    const i = Math.floor(gridX), j = Math.floor(gridY), fractionX = gridX - i, fractionY = gridY - j;
    const a = this.get(i, j) + (this.get(i + 1, j) - this.get(i, j)) * fractionX;
    const b = this.get(i, j + 1) + (this.get(i + 1, j + 1) - this.get(i, j + 1)) * fractionX;
    return a + (b - a) * fractionY;
  }
  /** Catmull-Rom between cell centres at a world point: smooth slopes across cells, for the ground a body stands on.
   *  @param {number} worldX @param {number} worldY */
  cubicAt(worldX, worldY) {
    const gridX = (worldX - this.x0) * this.res - 0.5, gridY = (worldY - this.y0) * this.res - 0.5;
    const i = Math.floor(gridX), j = Math.floor(gridY), fractionX = gridX - i, fractionY = gridY - j;
    const row = (rowIndex) => catmull(this.get(i - 1, rowIndex), this.get(i, rowIndex), this.get(i + 1, rowIndex), this.get(i + 2, rowIndex), fractionX);
    return catmull(row(j - 1), row(j), row(j + 1), row(j + 2), fractionY);
  }
  /** The least and greatest value. */
  range() {
    let lo = Infinity, hi = -Infinity;
    for (let k = 0; k < this.data.length; k++) { const value = this.data[k]; if (value < lo) lo = value; if (value > hi) hi = value; }
    return [lo, hi];
  }
}

/** Catmull-Rom through p1..p2 at t. */
export function catmull(previous, start, end, next, fraction) {
  return start + 0.5 * fraction * (end - previous + fraction * (2 * previous - 5 * start + 4 * end - next + fraction * (3 * (start - end) + next - previous)));
}

/** The eight neighbours' offsets, D8's order (east, then clockwise), and their distances in cells. */
export const D8X = Int8Array.of(1, 1, 0, -1, -1, -1, 0, 1);
export const D8Y = Int8Array.of(0, 1, 1, 1, 0, -1, -1, -1);
export const D8L = Float64Array.of(1, Math.SQRT2, 1, Math.SQRT2, 1, Math.SQRT2, 1, Math.SQRT2);
