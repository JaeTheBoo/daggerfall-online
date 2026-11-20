// A mount look painted on the horse (dfo_mobiles::mount_paint) against src/systems/horse/mountPaint.js: a drawn
// horse (hide, legs, outline, mane, tail) upright and mirrored-and-flipped, its anatomy and facing in every view,
// and every look painted over every pixel, flat and not. Read by crates/dfo-mobiles/tests/mount_paint.rs.
import { mountAnatomy, mountFacing, paintMountHide, paintMountPoint, lightOf } from '../../../src/systems/horse/mountPaint.js';

const W = 56, H = 44;
const LOOKS = ['spectral', 'dawnfire', 'warhorse', 'automaton', 'plain'];

function horse(mirror, flip) {
  const src = new Uint8Array(W * H * 4);
  const hideAt = [], points = [];
  const at = (x, y) => (flip ? H - 1 - y : y) * W + (mirror ? W - 1 - x : x);
  const isHide = (x, y) =>
    ((x - 28) / 18) ** 2 + ((y - 18) / 8) ** 2 <= 1 ||
    ((x - 46) / 6) ** 2 + ((y - 10) / 4) ** 2 <= 1 ||
    ([14, 20, 34, 40].some((lx) => x >= lx && x <= lx + 2) && y >= 22 && y <= 40);
  const isMane = (x, y) => x >= 38 && x <= 43 && y >= 3 && y <= 9 && !isHide(x, y);
  const isTail = (x, y) => y >= 13 && y <= 34 && Math.abs(x - (9 - (y - 13) * 0.33)) <= 1.2 && !isHide(x, y);
  const near = (x, y) => [-1, 0, 1].some((dx) => [-1, 0, 1].some((dy) => isHide(x + dx, y + dy)));
  for (let y = 0; y < H; y++)
    for (let x = 0; x < W; x++) {
      const i = at(x, y);
      if (isHide(x, y)) {
        const v = 60 + ((x * 7 + y * 13) % 120);
        src.set([v, Math.floor(v * 0.7), Math.floor(v * 0.4), 255], i * 4);
        hideAt.push(i);
      } else if (isMane(x, y) || isTail(x, y) || near(x, y)) {
        src.set([20, 15, 10, 255], i * 4);
        points.push(i);
      }
    }
  hideAt.sort((a, b) => a - b);
  points.sort((a, b) => a - b);
  return { src, hideAt, points };
}

export default function mountpaint() {
  const cases = [];
  for (const [mirror, flip] of [[false, false], [true, true]]) {
    const { src, hideAt, points } = horse(mirror, flip);
    const dir = flip ? -1 : 1;
    const ys = hideAt.map((i) => Math.floor(i / W)), xs = hideAt.map((i) => i % W);
    const top = flip ? Math.max(...ys) : Math.min(...ys);
    const hideH = Math.max(...ys) - Math.min(...ys) + 1, hideW = Math.max(...xs) - Math.min(...xs) + 1;
    const x0 = Math.min(...xs);
    const down = (i) => (Math.floor(i / W) - top) * dir;
    const an = mountAnatomy(src, W, H, hideAt, points, down, hideW, hideH, dir);
    const facings = [undefined, 0, 1, 2, 3, 4].map((v) => mountFacing(an, W, hideAt, points, down, hideW, hideH, v));
    const { face, heart } = facings[3];
    const pixels = [];
    for (const [list, kind] of [[hideAt, 0], [points, 1]])
      for (const i of list) {
        const x = i % W, y = Math.floor(i / W);
        const t = Math.min(1, Math.max(0, (lightOf(src[i * 4], src[i * 4 + 1], src[i * 4 + 2]) - an.lo) / (an.hi - an.lo)));
        const along = (x - x0) / hideW;
        pixels.push([kind, i, t, 1 - down(i) / hideH, face < 0 ? 1 - along : along, Math.hypot(x - heart[0], y - heart[1]) / heart[2]]);
      }
    const paints = [];
    for (const look of LOOKS)
      for (const [flat, legs, seed] of [[false, true, 12345], [true, true, -7], [false, false, 2 ** 31 + 5]]) {
        const out = src.slice();
        let alphas = '';
        for (const [kind, i, t, up, ur, hd] of pixels) {
          const p = { t, up, ur, edge: an.edge[i], leg: an.leg[i], hem: an.hem[i], far: an.far[i], heart: hd, px: i % W, py: Math.floor(i / W), seed, legs, flat, face };
          alphas += (kind ? paintMountPoint : paintMountHide)(out, i * 4, look, p) ? '1' : '0';
        }
        paints.push({ look, flat, legs, seed, alphas, out: Array.from(out) });
      }
    cases.push({
      src: Array.from(src), hideAt, points, top, dir, hideW, hideH,
      anatomy: { edge: Array.from(an.edge), leg: Array.from(an.leg), hem: Array.from(an.hem), far: Array.from(an.far), lo: an.lo, hi: an.hi },
      facings, pixels, paints,
    });
  }
  return { w: W, h: H, cases };
}
