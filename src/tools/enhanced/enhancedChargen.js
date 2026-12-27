// The PROTOTYPE host for enhanced character creation, at /chargen.html.
//
// Thin, like the menu's: the screen lives in src/ui/enhanced/enhancedChargen.js
// and the game will mount that same module. What this adds is the
// data - a REAL ChargenFlow off the real CLASS*.CFG, BIOG*.TXT,
// CLASSES.DAT and FACTION.TXT, and the real heads - so the prototype is
// argued with on the game's own numbers rather than on invented ones.
//
// It needs ARENA2, which the enhanced MENU deliberately does not: the
// heads are drawn from the player's own files.
import { mountEnhancedChargen, attachChargenText } from '../../ui/enhanced/enhancedChargen.js';
import { createChargenFlow } from '../../systems/chargenSession.js';
import { ensureArena2, getBytes } from '../../scenes/dataSource.js';
import { DFPalette } from '../../formats/dfPalette.js';
import { TextRsc } from '../../formats/textRsc.js';
import { CifRciFile } from '../../formats/cifRciFile.js';
import { raceArt, FACES_PER_RACE } from '../../systems/races.js';
import { bitmapCanvas } from '../../ui/bitmapCanvas.js';

const app = document.getElementById('app');

/** The face loader, on ART_PAL: the palette every paperdoll head is drawn in. */
async function loadFaceArt() {
  try {
    const pal = new DFPalette();
    pal.load(await getBytes('ART_PAL.COL'), 'ART_PAL.COL');
    return { loadFaces: makeFaceLoader(pal) };
  } catch (e) {
    console.warn('[chargen prototype] ART_PAL.COL is unavailable', e);
    return { loadFaces: null };
  }
}

async function loadText() {
  try {
    return new TextRsc().load(await getBytes('TEXT.RSC'));
  } catch (e) {
    console.warn('[chargen prototype] TEXT.RSC unavailable', e);
    return null;
  }
}

/** The ten head records for one identity, as canvases. The CIF reader
 *  and the palette are the game's own; only the canvas is ours. */
function makeFaceLoader(pal) {
  if (!pal) return null;
  const rgb = (i) => {
    const c = pal.get(i);
    return [c.r, c.g, c.b];
  };
  return async (raceKey, gender) => {
    const name = raceArt(raceKey, gender).heads;
    const cif = new CifRciFile();
    cif.load(await getBytes(name), name, pal);
    const out = [];
    for (let i = 0; i < FACES_PER_RACE; i++) {
      out.push(bitmapCanvas(cif.getDFBitmap(i, 0), rgb, { scale: 2 }));
    }
    return out;
  };
}

await ensureArena2();
const [{ flow }, faceArt, textRsc] = await Promise.all([createChargenFlow(getBytes), loadFaceArt(), loadText()]);
attachChargenText(flow, textRsc);
mountEnhancedChargen(app, {
  flow,
  ...faceArt,
  onExit: (why) => console.log('[chargen prototype]', why),
});
