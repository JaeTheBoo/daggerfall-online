// Every *.IMG in ARENA2 through src/formats/imgFile.js, each with a fresh copy of the palette its paletteName names
// (palettized files then read their own into it): offset, the frame, and the palette name and hash after decoding.
// Cut samples: a file with a header, and a palettized one cut to a headerless length, so its palette is missing.
import { ImgFile } from '../../../src/formats/imgFile.js';
import { fnv } from './_util.mjs';
import { corpus, frame, palette } from './_image.mjs';

export default function (arena2) {
  const pals = {};
  return corpus(arena2, /\.IMG$/i, ['BANK00I0.IMG', 'TITL00I0.IMG@64000'], (bytes, name) => {
    const f = new ImgFile();
    let loaded;
    try {
      loaded = f.load(bytes, name);
    } catch {
      return { error: true };
    }
    if (!loaded) return { loaded: false };
    const pn = f.paletteName;
    f.palette = (pals[pn] ??= palette(arena2, pn)).clone();
    const fr = frame(f, () => f.getDFBitmap(0, 0));
    return {
      loaded: true,
      loadPalette: pn,
      offset: f.imageOffset,
      frame: fr,
      isPalettized: f.isPalettized,
      paletteName: f.paletteName,
      palette: fnv(f.palette.paletteBuffer),
    };
  });
}
