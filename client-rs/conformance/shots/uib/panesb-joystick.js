// The JOYSTICK controls popup on the classic skin: ?layer=main (pinned axes, keys, sliders and boxes, J bound twice so
// both rows draw red) or multiple (the multiple-assignments box). The Rust example pins the same state.
import { canvasShot } from './canvas.js';
import { JoystickControlsWindow } from '/src/ui/joystickControlsWindow.js';
import { preloadMessageBoxArt } from '/src/ui/messageBox.js';

export async function mount(params) {
  const layer = params.layer ?? 'main';
  await canvasShot(async (deps) => {
    await preloadMessageBoxArt(deps);
    const unsaved = {
      keybinds: new Map([
        ['Left-Click', 'KeyJ'], ['Middle-Click', null], ['Right-Click', 'KeyK'], ['Back', 'KeyJ'],
        ['MovementHorizontal', 'Axis1'], ['MovementVertical', 'Axis2'], ['CameraHorizontal', 'Axis4'], ['CameraVertical', ''],
      ]),
      settings: {
        enableController: true, lookSensitivity: 1.5, cursorSensitivity: 2.0, movementThreshold: 0.8, deadzone: 0.2,
        invert: { MovementHorizontal: false, MovementVertical: true, CameraHorizontal: false, CameraVertical: true },
      },
    };
    const w = new JoystickControlsWindow(unsaved);
    if (layer === 'multiple') w.top = 'multiple';
    return w;
  });
}
