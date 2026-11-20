// The start question, classic face: a Nord's homeland (Skyrim) chosen first, the Imperial start shut by the host.
import { canvasShot } from './canvas.js';
import { StartChoiceScreen } from '/src/ui/startChoice.js';

export async function mount() {
  await canvasShot(async () =>
    new StartChoiceScreen(() => {}, {
      race: 'Nord',
      open: (s) => s.key !== 'Imperial',
      why: () => 'Offline only',
    }),
  );
}
