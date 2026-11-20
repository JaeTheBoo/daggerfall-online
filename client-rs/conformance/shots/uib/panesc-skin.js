// The profile's Skin card (skinCard.js) in a 420px column, as the account window holds it. Default: Layered Gearing in
// the character's own (male) body, the Mounted panel closed. `?mounted`: Skins, the Mounted panel open on its five riders.
// The pictures' URLs are logged so the `panes` example draws the same files.
import { skinCard } from '/src/ui/skinCard.js';
import { setModSetting } from '/src/systems/modSettings.js';
import { injectEnhancedStyle, injectEnhancedFonts } from '/src/ui/enhanced/enhancedStyle.js';

export async function mount(params) {
  injectEnhancedStyle(document); // the Plus kit and its faces, as the game lays them at boot
  injectEnhancedFonts(document);
  document.body.style.background = '#000';
  setModSetting('eye-of-the-beholder', 'Enabled', true);
  const mounted = 'mounted' in (params ?? {});
  if (mounted) setModSetting('eye-of-the-beholder', 'Graphics.LayeredGear', 0);
  const host = document.createElement('div');
  host.style.cssText = 'position:absolute;left:40px;top:20px;width:420px;';
  const card = skinCard(document, { gender: () => 'male' });
  host.append(card.root);
  document.body.append(host);
  if (mounted) [...card.root.querySelectorAll('button.skinhead')].at(-1)?.click();
  await Promise.all([...card.root.querySelectorAll('img')].map((i) => i.decode().catch(() => {})));
  for (const i of card.root.querySelectorAll('img')) {
    const r = i.getBoundingClientRect();
    console.error(`img ${new URL(i.src).pathname} ${r.x} ${r.y} ${r.width} ${r.height}`);
  }
  const r = card.root.getBoundingClientRect();
  console.error(`card ${r.x} ${r.y} ${r.width} ${r.height}`);
  await document.fonts?.ready;
}
