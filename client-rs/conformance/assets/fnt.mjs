// Every FONT*.FNT through src/formats/fntFile.js: the fixed size, then each of the 240 glyphs' width and an FNV hash
// of getGlyphPixels (colour 127, the default), plus the out-of-range answers. Broken copies of FONT0003 (cut short,
// and with bytes overwritten) hold the Rust reader to the same failures: `{error:true}` where the JS throws.
import { FntFile, FNT_GLYPH_COUNT } from '../../../src/formats/fntFile.js';
import { fnv } from './_util.mjs';
import { corpus } from './_image.mjs';

function one(bytes) {
  try {
    const f = new FntFile().load(bytes);
    const glyphs = [];
    for (let i = 0; i < FNT_GLYPH_COUNT; i++) glyphs.push([f.glyphWidth(i), fnv(f.getGlyphPixels(i))]);
    return {
      fixedWidth: f.fixedWidth,
      fixedHeight: f.fixedHeight,
      glyphs,
      // another colour index, so the Rust reader cannot hard-code 127
      g0c9: fnv(f.getGlyphPixels(0, 9)),
      outOfRange: [f.getGlyphPixels(-1), f.getGlyphPixels(FNT_GLYPH_COUNT), f.glyphWidth(-1), f.glyphWidth(FNT_GLYPH_COUNT)],
    };
  } catch {
    return { error: true };
  }
}

export default function (arena2) {
  return corpus(arena2, /^FONT\d+\.FNT$/i, ['FONT0003.FNT'], one);
}
