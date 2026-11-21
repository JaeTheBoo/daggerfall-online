// The guns' flash (dfo_fpview::gun_flash) against src/combat/gun/gunFlash.js: seeded frames of dark metal with
// white-hot blobs, burnt-red flame rims and undrawn texels, each with its core, centre and mask. Read by
// crates/dfo-fpview/tests/gun_flash.rs.
import { flashBody, flashBodyPoint, flashMask } from '../../../src/combat/gun/gunFlash.js';

function mulberry32(a) {
  return () => {
    a |= 0;
    a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

const bits = (m) => (m ? Array.from(m).join('') : null);

export default function gunflash() {
  const r = mulberry32(11);
  const frames = [];
  for (let f = 0; f < 60; f++) {
    const width = 8 + Math.floor(r() * 24),
      height = 6 + Math.floor(r() * 20);
    const data = new Uint8ClampedArray(width * height * 4);
    for (let i = 0; i < width * height; i++) {
      const v = Math.floor(r() * 120);
      data.set([v, v, v, r() < 0.15 ? 0 : 255], i * 4);
    }
    const blobs = Math.floor(r() * 4);
    for (let b = 0; b < blobs; b++) {
      const cx = Math.floor(r() * width),
        cy = Math.floor(r() * height),
        rad = 1 + r() * 4;
      for (let y = 0; y < height; y++)
        for (let x = 0; x < width; x++) {
          const d = Math.hypot(x - cx, y - cy);
          const i = (y * width + x) * 4;
          if (d <= rad) data.set([255, 230 + Math.floor(r() * 26), 200 + Math.floor(r() * 56)], i);
          else if (d <= rad + 2 && r() < 0.7) data.set([245 + Math.floor(r() * 11), 90 + Math.floor(r() * 80), 40], i);
        }
    }
    if (f % 7 === 3) for (let i = 0; i < 6; i++) data.set([255, 255, 255, 255], (Math.floor(r() * width * height)) * 4);
    const img = { width, height, data };
    frames.push({
      width,
      height,
      data: Array.from(data),
      body: bits(flashBody(img)),
      point: flashBodyPoint(img),
      mask: bits(flashMask(img)),
    });
  }
  return { frames };
}
