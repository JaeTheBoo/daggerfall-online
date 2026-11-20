// The town's panel standing on its own under the top edge, unfolded, both boards offered. The harness runs no
// enhanced boot, so the kit's frame and button dress is not on it: the shot compares layout and words only.
import { createTownPanel } from '/src/ui/hud/townPanel.js';

export async function mount() {
  document.body.style.background = '#2a2f24';
  const p = createTownPanel({ doc: document });
  p.show({ name: 'Daggerfall', lines: ['The Mages Guild holds the town.', 'Prosperity: thriving.'], unseen: 2, bounty: true });
  await document.fonts?.ready;
}
