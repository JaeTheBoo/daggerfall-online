// Walk mode on the wire: src/player/walkMode.js latches DFU's slow walk, and the hosts hand the motor
// `sneak: held(keys, 'Sneak') || walkModeOn()` (world.js, exterior.js, dungeon.js), which gsWire.js encodeFrame packs
// into the frame's bits. The JS sends no walk-mode message of its own: the sneak bit is the whole of it.
// Each step presses keys (the real bindWalkMode listener, fed key events) and then holds some actions for one frame;
// the step's frame is encodeFrame's answer. crates/dfo-app/src/host/walk.rs replays the steps through its WalkMode,
// dfo-net's MoveKeys law and dfo-wire's encode_frame and compares the frames.
// The host's axes are the held difference here (no MovementAcceleration): the case is about the bits.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

// bindWalkMode listens on the page; Node has no page, so the listener is caught here and fed by hand.
let listener = null;
globalThis.addEventListener = (type, fn) => {
  if (type === 'keydown') listener = fn;
};
globalThis.removeEventListener = () => {};
const { bindWalkMode, walkModeOn, WALK_MODE_ACTION } = await import('../../src/player/walkMode.js');
const { encodeFrame } = await import('../../src/net/gsWire.js');

bindWalkMode((e) => e.actions);
const press = (actions) => listener({ repeat: false, actions });

const has = (held, a) => held.includes(a);
const STEPS = [
  { press: [], held: ['MoveForwards'] },
  { press: [WALK_MODE_ACTION], held: ['MoveForwards'] },
  { press: [], held: ['MoveForwards', 'MoveLeft'] },
  { press: [], held: [] },
  { press: ['Run'], held: ['MoveForwards', 'Run'] },
  { press: [], held: ['MoveForwards', 'Sneak'] },
  { press: [WALK_MODE_ACTION], held: ['MoveBackwards', 'Sneak'] },
  { press: [WALK_MODE_ACTION], held: ['MoveRight', 'FloatUp'] },
  { press: ['Jump'], held: ['MoveForwards', 'FloatDown'] },
];
const DT = 1 / 60;
const cases = STEPS.map((s, i) => {
  if (s.press.length) press(s.press);
  const f = has(s.held, 'MoveForwards') - has(s.held, 'MoveBackwards');
  const input = {
    forward: f,
    strafe: has(s.held, 'MoveRight') - has(s.held, 'MoveLeft'),
    run: has(s.held, 'Run'),
    autoRun: false,
    back: f < 0,
    sneak: has(s.held, 'Sneak') || walkModeOn(),
    jump: false,
    up: has(s.held, 'FloatUp'),
    down: has(s.held, 'FloatDown'),
    crouch: false,
  };
  return { ...s, walk: walkModeOn(), frame: encodeFrame(DT, input, 0.25 * i, -0.1) };
});

const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, 'fixtures', 'walk');
mkdirSync(out, { recursive: true });
writeFileSync(join(out, 'walk.json'), JSON.stringify({ dt: DT, pitch: -0.1, cases }, null, 1) + '\n');
console.log(`walk: ${cases.length} steps`);
