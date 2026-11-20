// The HUD editor (Alt+U) over a stand-in HUD: plain boxes where the compass, the bars, the target bar and the hotbar
// stand, so the shot shows the editor's outlines, name tags, handles and banner rather than the HUD's own art.
import { setUiSkin } from '/src/systems/uiSkin.js';
import { setHudLocked, tickHudLayout } from '/src/ui/hud/hudLayout.js';

export const LAYOUT_PIECES = [
  ['hud-compass', [380, 8, 200, 28]],
  ['hud-foe', [330, 56, 300, 18]],
  ['hud-bars', [16, 516, 220, 40]],
  ['hb', [300, 540, 360, 44]],
];

export async function mount() {
  setUiSkin('enhanced');
  setHudLocked(false);
  document.body.style.background = '#2a2f24';
  const hud = document.createElement('div');
  hud.className = 'hud';
  hud.style.cssText = 'position:fixed;inset:0;';
  for (const [cls, [x, y, w, h]] of LAYOUT_PIECES) {
    const n = document.createElement('div');
    n.className = cls;
    n.style.cssText = `position:fixed;left:${x}px;top:${y}px;width:${w}px;height:${h}px;background:#3a4031;`;
    if (cls === 'hud-bars')
      for (const [i, b] of ['hud-health', 'hud-magicka', 'hud-fatigue'].entries()) {
        const bar = document.createElement('div');
        bar.className = b;
        bar.style.cssText = `position:absolute;left:0;top:${i * 14}px;width:220px;height:10px;background:#5a6048;`;
        n.append(bar);
      }
    hud.append(n);
  }
  document.body.append(hud);
  tickHudLayout(document);
  await new Promise((r) => setTimeout(r, 300));
  await document.fonts?.ready;
}
