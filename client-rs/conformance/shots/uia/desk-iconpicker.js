// The spell icon picker with the pointer resting on icon 13.
import { cardsCanvas } from './cards-canvas.js';
import { SpellIconPickerWindow } from '/src/ui/spell/spellIconPickerWindow.js';
import { preloadSpellIcons } from '/src/ui/spell/spellIcons.js';

export async function mount() {
  await cardsCanvas(async (deps) => {
    await preloadSpellIcons?.(deps);
    const w = new SpellIconPickerWindow({});
    const [px, py] = SpellIconPickerWindow.panelOrigin();
    w.hover(px + 2 + 25, py + 2 + 47);
    return w;
  });
}
