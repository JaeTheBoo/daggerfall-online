// The classic Yes/No box on SPOP.RCI and BUTTONS.RCI: two centred rows.
import { cardsCanvas } from './cards-canvas.js';
import { preloadMessageBoxArt } from '/src/ui/messageBox.js';
import { YesNoBoxWindow } from '/src/ui/yesNoBox.js';

export async function mount() {
  await cardsCanvas(async (deps) => {
    await preloadMessageBoxArt(deps);
    return new YesNoBoxWindow({ rows: ['Sell the horse for 120 gold?', 'It cannot be bought back.'] });
  });
}
