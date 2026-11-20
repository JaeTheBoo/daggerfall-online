// The town's panel standing on its own under the top edge, unfolded, both boards offered, in the Plus dress: the
// Plus sheet and fonts (desk-plus.js) and the kit's rules cut to the panel (townPanelKitCss).
import { createTownPanel, townPanelKitCss } from '/src/ui/hud/townPanel.js';
import { plusHost } from './desk-plus.js';

export async function mount() {
  plusHost();
  document.body.style.background = '#2a2f24';
  const kit = document.createElement('style');
  kit.textContent = townPanelKitCss();
  document.head.append(kit);
  const p = createTownPanel({ doc: document });
  p.show({ name: 'Daggerfall', lines: ['The Mages Guild holds the town.', 'Prosperity: thriving.'], unseen: 2, bounty: true });
  await document.fonts?.ready;
}
