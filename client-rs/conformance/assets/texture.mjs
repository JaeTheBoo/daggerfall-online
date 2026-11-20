// Every TEXTURE.### in ARENA2 through src/formats/textureFile.js with ART_PAL.COL: each record's size, offset, scale
// and frame count, and each frame's sizes and hashes (see _image.mjs). Cut samples: a solid archive, a raw one, a
// RecordRle one and an ImageRle one. None with raw multi-frame records: cut short, the JS decoder never ends there.
import { TextureFile } from '../../../src/formats/textureFile.js';
import { corpus, frame, palette } from './_image.mjs';

export default function (arena2) {
  const pal = palette(arena2, 'ART_PAL.COL');
  const samples = ['TEXTURE.000', 'TEXTURE.054', 'TEXTURE.233', 'TEXTURE.253'];
  return corpus(arena2, /^TEXTURE\.\d+$/i, samples, (bytes, name) => {
    const t = new TextureFile();
    let loaded;
    try {
      loaded = t.load(bytes, name, pal);
    } catch {
      return { error: true };
    }
    if (!loaded) return { loaded: false };
    const records = [];
    for (let r = 0; r < t.recordCount; r++) {
      const frames = [];
      for (let f = 0; f < t.getFrameCount(r); f++) frames.push(frame(t, () => t.getDFBitmap(r, f)));
      records.push({ size: t.getSize(r), offset: t.getOffset(r), scale: t.getScale(r), frames });
    }
    return { loaded: true, recordCount: t.recordCount, description: t.description, solidType: t.solidType, records };
  });
}
