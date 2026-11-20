// A tutorial page on the classic skin (?skin=classic): the parchment message box with a title, a blank row and four
// rows of body, as the tutorial line mounts it (TutorialBox is an ActionTextBox). The rows are fixed here, not read
// from the catalogue, so the shot shows the box and not the catalogue's words.
import { canvasWindow } from './intro-canvas.js';
import { TutorialBox } from '/src/ui/tutorialPopup.js';
import { preloadMessageBoxArt } from '/src/ui/messageBox.js';
import { DFPalette } from '/src/formats/dfPalette.js';
import { getBytes } from '/src/scenes/dataSource.js';

export const TUTORIAL_ROWS = [
  { text: 'Travelling  (1 of 3)', center: true },
  '',
  'Press M to open the travel map.',
  'Pick a place and choose how to go.',
  '',
  '- Inns cost gold but keep you safe.',
];

export async function mount() {
  await canvasWindow(async (renderer) => {
    const palette = new DFPalette();
    palette.load(await getBytes('ART_PAL.COL'), 'ART_PAL.COL');
    await preloadMessageBoxArt({ renderer, fetchBytes: getBytes, palette });
    return new TutorialBox(TUTORIAL_ROWS);
  });
}
