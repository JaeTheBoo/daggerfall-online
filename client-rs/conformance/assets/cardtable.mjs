// Where a tavern's card table stands (src/world/placedCardTable.js placedTableSpot): made-up rooms (a hall with a
// counter and posts, a hall cut by a wall with one gap, a room too small), each walked from a few entrances for both
// card tables in turn - the second keeping off the first and its ring - with the spot's numbers as float64 bits.
import './_worldpins.mjs';

const { placedTableSpot, TAVERN_CARD_TABLES, PLACE_RING_M } = await import('../../../src/world/placedCardTable.js');

const bits = (x) => {
  const d = new DataView(new ArrayBuffer(8));
  d.setFloat64(0, x);
  return d.getBigUint64(0).toString(16).padStart(16, '0');
};

/** The rooms: each a floor (or null) and an open test, mirrored by the Rust test. */
export const ROOMS = [
  {
    // a hall 12 x 11 m, a counter (its top at 1 m) and two posts
    floor: (x, y, z) => (Math.abs(x) > 6 || z < -1 || z > 10 ? null : x > 2 && x < 5 && z > 3 && z < 4 ? 1 : 0.05 * (x > 0 ? 1 : 0)),
    open: (x, y, z, r) =>
      Math.abs(x) + r < 6 && z - r > -1 && z + r < 10 && Math.hypot(x + 3, z - 6) > r + 0.3 && Math.hypot(x, z - 8) > r + 0.3,
  },
  {
    // two rooms through one gap in a wall at z 4
    floor: (x, y, z) => (Math.abs(x) > 5 || z < 0 || z > 12 ? null : 0),
    open: (x, y, z, r) =>
      Math.abs(x) + r < 5 && z - r > 0 && z + r < 12 && (Math.abs(z - 4) > r + 0.1 || Math.abs(x - 3) + r < 0.8),
  },
  {
    // a box room, 3 x 3 m: no table fits
    floor: (x, y, z) => (Math.abs(x) > 1.5 || Math.abs(z) > 1.5 ? null : 0),
    open: (x, y, z, r) => Math.abs(x) + r < 1.5 && Math.abs(z) + r < 1.5,
  },
];
export const STARTS = [
  [0, 0, 0],
  [-4.5, 0.1, 9],
  [3, 0, 1],
  [0, 0, 11],
];
export const BOXES = [
  [
    [-0.75, 0, -0.5],
    [0.75, 0.8, 0.5],
  ],
  [
    [-0.3, -0.1, -1.1],
    [0.5, 0.9, 1.1],
  ],
];
export const AVOID = [
  [1, 0, 3, 0.5],
  [-2, 6, 5, 0.6],
];

export default function () {
  const cases = [];
  ROOMS.forEach((room, ri) =>
    STARTS.forEach((start, si) =>
      BOXES.forEach((box, bi) => {
        const avoid = [...AVOID];
        const spots = [];
        for (let t = 0; t < TAVERN_CARD_TABLES; t++) {
          const s = placedTableSpot({ min: box[0], max: box[1] }, start, room, avoid);
          spots.push(s && Object.fromEntries(Object.entries(s).map(([k, v]) => [k, bits(v)])));
          if (s) avoid.push([s.cx, start[1], s.cz, s.hx, s.hz]);
        }
        cases.push({ room: ri, start: si, box: bi, spots });
      }),
    ),
  );
  return { ring: bits(PLACE_RING_M), cases };
}
