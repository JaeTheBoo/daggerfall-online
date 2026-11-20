// The ADVANCED controls popup on the classic skin: ?layer=main (pinned sliders, checks and keys, F9 drawn as a clash)
// or remove (the remove prompt for QuickSave). The Rust example pins the same state.
import { canvasShot } from './canvas.js';
import { MouseControlsWindow } from '/src/ui/mouseControlsWindow.js';
import { preloadMessageBoxArt } from '/src/ui/messageBox.js';

export const KEYS = { Escape: 'Escape', AutoRun: 'KeyQ', PrintScreen: 'F12', QuickSave: 'F9', QuickLoad: 'F10' };

export async function mount(params) {
  const layer = params.layer ?? 'main';
  await canvasShot(async (deps) => {
    await preloadMessageBoxArt(deps);
    const unsaved = { primary: new Map(Object.entries(KEYS)), secondary: new Map(), usingPrimary: true };
    const w = new MouseControlsWindow(unsaved);
    w._refresh = () => {};
    w.dupes = { internal: new Set(['F9']), cross: new Set(), shared: new Set() };
    w.sliders.mouseSmoothing.scrollIndex = 3;
    w.sliders.mouseSensitivity.scrollIndex = 19;
    w.sliders.weaponSwingMode.scrollIndex = 1;
    w.sliders.meleeAttackDetection.scrollIndex = 1;
    w.checks = { invertMouseVertical: true, movementAcceleration: false, bowDrawback: true, toggleSneak: false,
      meleeAttackFriendlyProtection: true };
    w.threshold = { text: '', defaultText: '0.1', focus: false };
    if (layer === 'remove') { w.top = 'remove'; w._removeAction = 'QuickSave'; }
    return w;
  });
}
