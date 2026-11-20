// The leveling question on the classic skin (?skin=classic): twelve virtues, three attributes, offline; the cursor
// moved to the second option.
import { canvasWindow } from './intro-canvas.js';
import { LevelingChoiceScreen } from '/src/ui/levelingChoice.js';

export async function mount() {
  await canvasWindow(async () => {
    const s = new LevelingChoiceScreen(() => {}, { settings: { attributePoints: 12, maxUpdatableAttribute: 3 } });
    s.cursor = 1;
    return s;
  });
}
