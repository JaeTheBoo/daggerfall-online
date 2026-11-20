// Every *.FLC and *.CEL through src/formats/flcFile.js: header, frame headers, and the frame buffer and palette after
// load and after each of NumOfFrames + 1 further frames (one full loop and the wrap to frame 1).
import { FlcFile } from '../../../src/formats/flcFile.js';
import { fnv, readArena2 } from './_util.mjs';
import { names } from './_image.mjs';

export default function (arena2) {
  const out = {};
  const warn = console.warn;
  console.warn = () => {};
  try {
    for (const name of names(arena2, /\.(FLC|CEL)$/i)) {
      const f = new FlcFile();
      let loaded;
      try {
        loaded = f.load(readArena2(arena2, name), name);
      } catch {
        out[name] = { error: true };
        continue;
      }
      const frames = [{ frame: fnv(f.frameBuffer), palette: fnv(f.palette), current: f.currentFrame }];
      for (let i = 0; i <= f.header.numOfFrames; i++) {
        let ok;
        try {
          ok = f.bufferNextFrame();
        } catch {
          ok = 'error';
        }
        frames.push({ ok, frame: fnv(f.frameBuffer), palette: fnv(f.palette), current: f.currentFrame });
        if (ok !== true) break;
      }
      out[name] = { loaded, header: f.header, frameHeaders: f.frameHeaders, colorCount: f.colorCount, frameDelay: f.frameDelay, flipped: fnv(f.getFrame().colors), frames };
    }
    out['gate:AZURA.VID'] = new FlcFile().load(new Uint8Array(0), 'AZURA.VID');
  } finally {
    console.warn = warn;
  }
  return out;
}
