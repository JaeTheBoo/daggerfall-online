// SCRL00I0.GFX and SCRL01I0.GFX through src/formats/gfxFile.js: header fields and every frame's pixels.
import { GfxFile } from '../../../src/formats/gfxFile.js';
import { fnv, readArena2 } from './_util.mjs';
import { names } from './_image.mjs';

export default function (arena2) {
  const out = {};
  for (const name of names(arena2, /\.GFX$/i)) {
    const f = new GfxFile();
    const loaded = f.load(readArena2(arena2, name), name);
    const frames = f.frames.map((fr) => ({ width: fr.width, height: fr.height, hash: fnv(fr.data) }));
    out[name] = { loaded, frameCount: f.frameCount, width: f.width, height: f.height, pixelDataLength: f.pixelDataLength, frames };
  }
  out['gate:SCRL00I0.IMG'] = new GfxFile().load(new Uint8Array(0), 'SCRL00I0.IMG');
  return out;
}
