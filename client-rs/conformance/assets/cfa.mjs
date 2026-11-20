// Every *.CFA in ARENA2 through src/formats/cfaFile.js with ART_PAL.COL: the header, and each frame's sizes and
// hashes (see _image.mjs). Cut sample: the horse.
import { CfaFile } from '../../../src/formats/cfaFile.js';
import { corpus, frame, palette } from './_image.mjs';

export default function (arena2) {
  const pal = palette(arena2, 'ART_PAL.COL');
  return corpus(arena2, /\.CFA$/i, ['MRED00I0.CFA'], (bytes, name) => {
    const c = new CfaFile();
    try {
      c.load(bytes, name, pal);
    } catch {
      return { error: true };
    }
    const frames = [];
    for (let f = 0; f < c.getFrameCount(0); f++) frames.push(frame(c, () => c.getDFBitmap(0, f)));
    return { header: c.header, size: c.getSize(0), frames };
  });
}
