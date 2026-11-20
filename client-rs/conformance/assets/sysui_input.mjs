// The gamepad and touch layers' pure laws, run through the JS that owns them (src/systems/gamepad.js,
// src/systems/padCursor.js, src/ui/touch/touchGestures.js, touchLook.js, touchButtons.js, touchDevice.js) for the crate
// dfo-ui-systems' tests/input.rs. Numbers only; no game data is read.
export default async function () {
  const gp = await import('../../../src/systems/gamepad.js');
  const pc = await import('../../../src/systems/padCursor.js');
  const tg = await import('../../../src/ui/touch/touchGestures.js');
  const tl = await import('../../../src/ui/touch/touchLook.js');
  const tb = await import('../../../src/ui/touch/touchButtons.js');
  const td = await import('../../../src/ui/touch/touchDevice.js');
  const grid = [-1, -0.7, -0.3, -0.19, -0.05, 0, 0.05, 0.19, 0.3, 0.7, 1];
  const movement = [];
  const camera = [];
  for (const h of grid)
    for (const v of grid)
      for (const inv of [false, true]) {
        const m = gp.movementAxes(h, v, { deadzone: 0.1, threshold: 0.9, invertH: inv, invertV: false });
        movement.push({ h, v, inv, m: m && { x: m.x, y: m.y, actions: m.actions, clears: m.clearsAutorun } });
        const c = gp.cameraAxes(h, v, { deadzone: 0.25, invertH: false, invertV: inv });
        camera.push({ h, v, inv, x: c.x, y: c.y, scroll: gp.uiScrollMovement(h, v, { deadzone: 0.1 }) });
      }
  const pads = [
    { axes: [0.5, -0.1, 0.18, 0.9], pressed: [0, 6, 12, 15] },
    { axes: [-0.2, 0.19, -1, 0], pressed: [7, 9, 11, 13, 14] },
    { axes: [0, 0, 0, 0], pressed: [] },
  ].map(({ axes, pressed }) => {
    const pad = { axes, buttons: Array.from({ length: 17 }, (_, i) => ({ pressed: pressed.includes(i), value: pressed.includes(i) ? 1 : 0 })) };
    return { axes, pressed, unity: [...gp.unityAxes(pad)], buttons: [...gp.unityButtons(pad)].sort() };
  });
  const keys = [];
  for (let k = 4998; k < 5034; k++) keys.push({ k, name: gp.axisKeyName(k), parsed: gp.parseAxisKeyName(gp.axisKeyName(k)) });
  const cursor = [];
  const st = pc.createPadCursorState();
  for (let i = 0; i < 60; i++) {
    const h = i < 40 ? 1 : 0, v = i < 20 ? 0.4 : 0;
    const target = i >= 45 ? { x: 120, y: 80, inside: false } : null;
    const r = pc.stepPadCursor(st, { h, v, dt: 0.016, deadzone: 0.1, speed: 900, over: i % 7 === 0, target, at: [100, 70] });
    cursor.push({ h, v, target: !!target, over: i % 7 === 0, dx: r.dx, dy: r.dy });
  }
  const g = tg.createGestureRecognizer();
  const gestures = [];
  const run = (name, steps) => {
    const evs = [];
    for (const [op, x, y, t] of steps) evs.push(...(op === 'b' ? g.begin(x, y, t) : op === 'm' ? g.move(x, y, t) : op === 'e' ? g.end(t) : g.cancel()));
    gestures.push({ name, steps, evs });
  };
  run('look', [['b', 0, 0, 0], ['m', 5, 0, 10], ['m', 14, 3, 20], ['m', 20, 5, 30], ['e', 0, 0, 40]]);
  run('swipe', [['b', 0, 0, 0], ['m', 2, 0, 100], ['m', 30, -10, 200], ['m', 40, -12, 210], ['e', 0, 0, 260]]);
  run('tap', [['b', 3, 4, 0], ['m', 5, 6, 50], ['e', 0, 0, 120]]);
  run('long', [['b', 3, 4, 0], ['e', 0, 0, 900]]);
  run('cancel', [['b', 0, 0, 0], ['m', 40, 0, 400], ['c', 0, 0, 0]]);
  const analog = [];
  for (const dx of [-80, -30, -10, 0, 7, 20, 56]) for (const dy of [-60, -14, 0, 30]) analog.push({ dx, dy, a: tl.analogAxes(dx, dy, 56) });
  const gyro = [];
  for (const o of ['landscape-primary', 'landscape-secondary', 'portrait-primary', 'portrait-secondary'])
    gyro.push({ o, d: tl.gyroLookDelta({ alpha: 0, beta: 30, gamma: -12 }, o, 0.016, 0.0022, 1.5) });
  const norms = [[400, 1], [800, 1], [0, 2], [300, 9], [300, 0.1]].map(([h, s]) => ({ h, s, n: tl.lookNormalisation(h, s) }));
  const strokes = [0, 0.1, 0.2, 0.34, 0.5, 0.67, 0.83, 0.99].map((r) => ({ r, s: tb.attackStroke(() => r) }));
  const corner = [
    { ids: ['Jump', 'ReadyWeapon', 'Interact'], mode: true, social: true },
    { ids: ['none', 'Attack', 'TravelMap'], mode: false, social: true },
  ].map(({ ids, mode, social }) => {
    const l = tb.layoutTouchCorner(ids.map((i) => tb.touchButtonAction(i)), { mode, social });
    return { ids, mode, social, slots: l.slots.map((s) => [s.action.id, s.right]), modeAt: l.mode, socialAt: l.social, extent: l.extent };
  });
  const actions = tb.TOUCH_BUTTON_ACTIONS.map((a) => ({ id: a.id, label: a.label, glyph: a.glyph, kind: a.kind, w: a.w ?? 0 }));
  const doors = ['', '?touch=on', '?a=1&touch=off', '?xtouch=on', '?touch=maybe'].map((s) => ({ s, d: td.touchDoor(s) }));
  return { movement, camera, pads, keys, cursor, gestures, analog, gyro, norms, strokes, corner, actions, cornerMax: tb.TOUCH_CORNER_MAX, doors };
}
