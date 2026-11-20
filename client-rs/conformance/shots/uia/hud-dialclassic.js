// The quick dial's classic pictures (dialClassicArt.js readClassicDial) for a Breton man at face 3: the face, the
// spellbook star, the sack and the scroll, each at its drawn size, pixelated, in a row 40 px apart, tops at y 40.
import { getBytes } from '/src/scenes/dataSource.js';
import { DFPalette } from '/src/formats/dfPalette.js';
import { readClassicDial } from '/src/ui/dialClassicArt.js';

export async function mount() {
  document.body.style.background = '#000';
  const palette = new DFPalette();
  palette.load(await getBytes('ART_PAL.COL'), 'ART_PAL.COL');
  const pics = await readClassicDial({ fetchBytes: getBytes, palette }, { race: 'Breton', gender: 'male', faceIndex: 3 });
  const cv = document.createElement('canvas');
  cv.width = 960; cv.height = 600;
  cv.style.cssText = 'position:fixed;left:0;top:0';
  document.body.append(cv);
  const g = cv.getContext('2d');
  g.imageSmoothingEnabled = false;
  let x = 40;
  for (const name of ['skills', 'magic', 'items', 'map']) {
    const p = pics[name];
    if (!p) throw new Error(`no ${name} picture`);
    const src = document.createElement('canvas');
    src.width = p.width; src.height = p.height;
    src.getContext('2d').putImageData(new ImageData(p.rgba, p.width, p.height), 0, 0);
    const w = Math.round(p.width * p.scale), h = Math.round(p.height * p.scale);
    g.drawImage(src, x, 40, w, h);
    x += w + 40;
  }
}
