// A mod's sprite rebuilt from a classic record (dfo_assets::derived_texture) against src/formats/derivedTexture.js:
// placed and edited pictures, specs derived back, tiled paints scrolled and derived back, and the refusals. Read by
// crates/dfo-assets/tests/derived_texture.rs.
import { composeDerivedPicture, deriveSpec, composeTiledPicture, deriveTiledPaint } from '../../../src/formats/derivedTexture.js';

const pic = (w, h, f) => ({ width: w, height: h, data: Uint8Array.from({ length: w * h * 4 }, (_, i) => f(i)) });
const arr = (p) => p && { width: p.width, height: p.height, data: Array.from(p.data) };
const err = (f) => { try { return { ok: f() }; } catch (e) { return { error: e.message }; } };

export default function derivedtexture() {
  const src = pic(5, 4, (i) => (i % 4 === 3 ? (i % 7 ? 255 : 0) : (i * 37) & 255));
  const specs = [
    { from: [210, 3] },
    { from: [210, 3, 1], size: [8, 6], at: [2, -1], edits: [[0, 0, 'ff8000ff'], [7, 5, '00000000']] },
    { from: [210, 3], size: [3, 3], at: [-2, 1] },
    { from: [210, 3], edits: [[5, 0, 'ffffffff']] },
  ];
  const composed = specs.map((s) => ({ spec: s, out: err(() => arr(composeDerivedPicture(s, src))) }));
  const picture = pic(7, 5, (i) => ((i * 13) % 5 ? (i * 11) & 255 : 0));
  const derived = [[0, 0], [1, 2], [-3, 0]].map((at) => ({ at, spec: deriveSpec([1, 2, 0], picture, src, at) }));
  const paint = pic(6, 6, (i) => (i % 9 < 4 ? [12, 34, 56, 255][i % 4] : (i * 5) & 255));
  const tiled = [[0, [0, 0]], [2, [1, 3]], [-7, [-2, 9]]].map(([scroll, tile]) => ({
    scroll, tile, out: arr(composeTiledPicture({ size: [6, 6], scroll, tile, key: '0c2238ff' }, src, paint)),
  }));
  const back = deriveTiledPaint(tiled[1].out, src, [1, 3], '0c2238ff');
  const refusals = [
    err(() => composeTiledPicture({ size: [5, 5], key: '0c2238ff' }, src, paint)),
    err(() => deriveTiledPaint(paint, src, [0, 0], '0c2238ff')),
  ];
  return { src: arr(src), picture: arr(picture), paint: arr(paint), composed, derived, tiled,
    back: { ...back, paint: arr(back.paint) }, refusals };
}
