// The classic input box on SPOP.RCI: two rows above the field, the label "Name : " and the value "Brenna".
import { cardsCanvas } from './cards-canvas.js';
import { preloadMessageBoxArt } from '/src/ui/messageBox.js';
import { InputMessageBoxWindow } from '/src/ui/inputMessageBox.js';

export async function mount() {
  await cardsCanvas(async (deps) => {
    await preloadMessageBoxArt(deps);
    return new InputMessageBoxWindow({ lines: ['Name your horse.', 'It will answer to it.'], label: 'Name : ', value: 'Brenna' });
  });
}
