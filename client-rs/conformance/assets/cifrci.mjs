// Every *.CIF and *.RCI in ARENA2 through src/formats/cifRciFile.js with ART_PAL.COL: each record's size, offset and
// frame count, and each frame's sizes and hashes (see _image.mjs). Cut samples: a raw CIF, an RLE one, two weapons
// (the bow has no wielding image) and an RCI.
import { CifRciFile } from '../../../src/formats/cifRciFile.js';
import { corpus, frame, palette } from './_image.mjs';

export default function (arena2) {
  const pal = palette(arena2, 'ART_PAL.COL');
  const samples = ['APAINT.CIF', 'FIRE00C6.CIF', 'WEAPON01.CIF', 'WEAPON09.CIF', 'MPOP.RCI'];
  return corpus(arena2, /\.(CIF|RCI)$/i, samples, (bytes, name) => {
    const c = new CifRciFile();
    let loaded;
    try {
      loaded = c.load(bytes, name, pal);
    } catch {
      return { error: true };
    }
    if (!loaded) return { loaded: false };
    const records = [];
    for (let r = 0; r < c.recordCount; r++) {
      const frames = [];
      for (let f = 0; f < c.getFrameCount(r); f++) frames.push(frame(c, () => c.getDFBitmap(r, f)));
      records.push({ size: c.getSize(r), offset: c.getOffset(r), frames });
    }
    return { loaded: true, records };
  });
}
