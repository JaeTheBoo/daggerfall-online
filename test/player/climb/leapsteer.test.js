// @ts-check
// Steering a leap under the Jump spell (src/player/climb/leapSteer.js), asked of the real motor over a real collider
// with the climb's own camera turning the view, as a host runs them.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { PlayerMotor, walkSpeed } from '../../../src/player/motor.js';
import { Collider } from '../../../src/player/collider.js';
import { ClimbFeel, FEEL } from '../../../src/player/climb/climbFeel.js';
import {
  leapUnlessSteered,
  LEAP_PRESS_THROW,
  LEAP_STEER_LOOK_DOT,
  LEAP_TURN_S,
} from '../../../src/player/climb/leapSteer.js';

const STEP_S = 1 / 60;
const DEGREE = Math.PI / 180;
const IDENTITY = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1];
const BOX_INDICES = [
  0, 2, 1, 0, 3, 2, 4, 5, 6, 4, 6, 7, 0, 1, 5, 0, 5, 4, 3, 7, 6, 3, 6, 2, 0, 4, 7, 0, 7, 3, 1, 2, 6, 1, 6, 5,
];
const NO_KEYS = { forward: 0, strafe: 0, run: false, jump: false, crouch: false };
/** Steps after the push-off at which the camera has long come round. */
const TURNED_STEPS = 30;

/** Level ground at y 0 with solid boxes on it, each [x0, y0, z0, x1, y1, z1]. */
function groundWith(...boxes) {
  const collider = new Collider(() => 0);
  boxes.forEach(([x0, y0, z0, x1, y1, z1], index) => {
    const corners = [x0, y0, z0, x1, y0, z0, x1, y1, z0, x0, y1, z0, x0, y0, z1, x1, y0, z1, x1, y1, z1, x0, y1, z1];
    collider.addMesh(`box${index}`, new Float32Array(corners), BOX_INDICES, IDENTITY);
  });
  return collider;
}

/** A climber with the Enhanced Climbing deps, the Jump spell on it or not. */
function climber(collider, { hasJumpSpell = true } = {}) {
  return new PlayerMotor(
    collider,
    { speed: 50, running: 30, swimming: 30 },
    {
      jumpBoost: () => 1.85,
      enhancedJumping: () => hasJumpSpell,
      parkour: {
        enabled: () => true,
        inputs: () => ({ climbing: 50, jumping: 50 }),
        say: () => {},
        tally: () => {},
      },
    },
  );
}

/** Steps a motor and its camera together: the climb's feel turns the view, and `turnView` is the player's own mouse. */
function playerOver(motor, startYaw) {
  const feel = new ClimbFeel();
  const player = {
    yaw: startYaw,
    step(keys, turnView = 0) {
      player.yaw += turnView;
      motor.update(STEP_S, { ...NO_KEYS, ...keys }, player.yaw);
      player.yaw += feel.update(STEP_S, motor, player.yaw).yaw;
    },
    steps(count, keys) {
      for (let index = 0; index < count; index++) player.step(keys);
    },
  };
  return player;
}

/** The roof the climber hangs from: 30 m up, its wall facing -z, so a push-off flies along -z. */
const ROOF = [-3, 0, 1, 3, 30, 4];

/** A climber hung from the roof's edge, then pushed off it with `launchKeys` held (Back and Jump by default). */
function pushedOffRoof({ hasJumpSpell = true, launchKeys = { forward: -1 }, others = [] } = {}) {
  const motor = climber(groundWith(ROOF, ...others), { hasJumpSpell });
  motor.spawn(0, 30.02, 2.5);
  const player = playerOver(motor, Math.PI);
  player.step({ crouch: true });
  for (let index = 0; index < 240 && !motor.hanging; index++) player.step({ forward: 1 });
  assert.ok(motor.hanging, 'hung from the roof');
  player.steps(20, {});
  player.step({ ...launchKeys, jump: true });
  assert.ok(motor.climbFlight, 'pushed off the wall');
  return { motor, player };
}

/** The level speed the motor gave the last step, [x, z]. */
const levelSpeed = (motor) => [motor._airVelX, motor._airVelZ];

test('a push-off under the Jump spell keeps its launch with no key pressed, and with Back held right through it as the view turns round', () => {
  for (const keys of [{}, { forward: -1 }, { forward: -1, strafe: 0.2 }]) {
    const { motor, player } = pushedOffRoof();
    const launch = levelSpeed(motor);
    player.steps(TURNED_STEPS, keys);
    assert.ok(Math.cos(player.yaw) < -0.99, 'the view came round to the way it flew');
    assert.ok(launch[1] < -3, `the launch is out from the wall (${launch[1].toFixed(2)} m/s)`);
    assert.deepEqual(levelSpeed(motor), launch, `keys ${JSON.stringify(keys)} leave it its launch`);
  }
});

test('a key pressed after the push-off steers the fall under the Jump spell, every way, and letting go stops it as DFU\'s does', () => {
  for (const [keys, isTheWayAsked] of /** @type {[any, (x: number, z: number) => boolean][]} */ ([
    [{ strafe: 1 }, (x, z) => x < -3 && Math.abs(z) < 0.5],
    [{ strafe: -1 }, (x, z) => x > 3 && Math.abs(z) < 0.5],
    [{ forward: 1 }, (x, z) => z < -3 && Math.abs(x) < 0.5],
    [{ forward: -1 }, (x, z) => z > 3 && Math.abs(x) < 0.5],
  ])) {
    const { motor, player } = pushedOffRoof();
    player.steps(TURNED_STEPS, {});
    player.step(keys);
    const [x, z] = levelSpeed(motor);
    assert.ok(isTheWayAsked(x, z), `${JSON.stringify(keys)} flies [${x.toFixed(2)}, ${z.toFixed(2)}]`);
    assert.ok(!motor.grounded && motor.climbFlight === null, 'in the air still, and the leap is over');
    player.step({});
    assert.ok(Math.hypot(...levelSpeed(motor)) < 1e-9, 'no key, no level speed');
  }
});

test('Back held through the push-off steers once let go and pressed again', () => {
  const { motor, player } = pushedOffRoof();
  player.steps(TURNED_STEPS, { forward: -1 });
  player.step({});
  assert.ok(motor.climbFlight, 'letting go is no steer');
  player.step({ forward: -1 });
  assert.ok(levelSpeed(motor)[1] > 3, 'pressed again, it leads back');
});

test('Forward held from the climb through the push-off steers by the mouse once the view has come round', () => {
  // up a sheer wall there is no top or lip in reach, so Jump with Forward held pushes off
  const motor = climber(groundWith([-3, 0, 1, 3, 60, 4]));
  motor.spawn(0, 0.02, 0.6);
  const player = playerOver(motor, 0);
  for (let index = 0; index < 600 && motor.pos[1] < 8; index++) player.step({ forward: 1 });
  player.step({ forward: 1, jump: true });
  assert.ok(motor.climbFlight, 'pushed off with Forward held');
  const launch = levelSpeed(motor);
  player.steps(TURNED_STEPS, { forward: 1 });
  assert.deepEqual(levelSpeed(motor), launch, 'the turning view does not steer it');
  for (let index = 0; index < 6; index++) player.step({ forward: 1 }, 10 * DEGREE);
  const [x, z] = levelSpeed(motor);
  const speed = Math.hypot(x, z);
  assert.ok(
    Math.abs(x / speed - Math.sin(player.yaw)) < 0.2 && Math.abs(z / speed - Math.cos(player.yaw)) < 0.2,
    'the mouse does: the body flies the way the player looks',
  );
});

test('a running leap keeps its launch while the player looks along it, and turns with the view under the Jump spell', () => {
  for (const [turnView, isSteered] of /** @type {[number, boolean][]} */ ([[0, false], [6 * DEGREE, true]])) {
    const motor = climber(groundWith([-3, 0, -30, 3, 30, 0]));
    motor.spawn(0, 30.02, -12);
    const player = playerOver(motor, 0);
    const running = { forward: 1, run: true };
    for (let index = 0; index < 400 && !motor.climbFlight; index++) player.step({ ...running, jump: motor.pos[2] > -0.6 });
    assert.ok(motor.climbFlight, 'leapt off the edge');
    const launch = levelSpeed(motor);
    for (let index = 0; index < TURNED_STEPS; index++) player.step(running, index < 10 ? turnView : 0);
    if (!isSteered) assert.deepEqual(levelSpeed(motor), launch, 'the launch, kept');
    else assert.ok(levelSpeed(motor)[0] > 5, `steered to the right (${levelSpeed(motor)[0].toFixed(2)} m/s)`);
  }
});

test('a climber let down onto the wall by Crouch pushes off at a walk, never at the crouch\'s crawl', () => {
  const { motor, player } = pushedOffRoof();
  player.steps(TURNED_STEPS, {});
  player.step({ strafe: 1 });
  assert.equal(motor.isSneaking, false);
  assert.ok(Math.abs(motor.moveSpeed - walkSpeed(50)) < 1e-9, `${motor.moveSpeed.toFixed(2)} m/s`);
});

test('with no Jump spell no key steers a push-off', () => {
  const { motor, player } = pushedOffRoof({ hasJumpSpell: false });
  const launch = levelSpeed(motor);
  player.steps(TURNED_STEPS, {});
  player.steps(10, { strafe: 1 });
  assert.deepEqual(levelSpeed(motor), launch);
  assert.ok(motor.climbFlight, 'and the leap keeps its longer reach for a ledge');
});

test('a steered fall catches the ledge the player steers and looks at, not one along the leap', () => {
  // a second roof beside the leap's way, out of the hands' reach from it
  const { motor, player } = pushedOffRoof({ others: [[-20, 0, -30, -1.2, 28, -1.5]] });
  player.steps(TURNED_STEPS, {});
  assert.ok(!motor.climbMove && !motor.hanging, 'the leap alone passes it by');
  for (let index = 0; index < 3; index++) player.step({}, 30 * DEGREE);
  for (let index = 0; index < 90 && !motor.climbMove && !motor.grounded; index++) player.step({ forward: 1 });
  assert.ok(motor.climbMove, `the hands took it (at ${motor.pos.map((metres) => metres.toFixed(1))})`);
});

test('the steering law: a throw too short is no press, Forward held waits for the turn, and the camera turns for that long', () => {
  const flight = { dir: [0, 0, -1] };
  const back = { forward: -1, strafe: 0 };
  const launched = leapUnlessSteered(flight, back, 0, STEP_S);
  assert.deepEqual(launched?.held, back, 'the keys held at the launch are remembered');
  assert.deepEqual(flight, { dir: [0, 0, -1] }, 'the flight handed in is left as it was');
  assert.ok(launched && leapUnlessSteered(launched, { forward: -1, strafe: LEAP_PRESS_THROW - 0.01 }, 0, STEP_S));
  assert.equal(launched && leapUnlessSteered(launched, { forward: -1, strafe: LEAP_PRESS_THROW + 0.01 }, 0, STEP_S), null);

  const ahead = { forward: 1, strafe: 0 };
  const climbing = leapUnlessSteered(flight, ahead, 0, STEP_S);
  assert.ok(climbing && leapUnlessSteered(climbing, ahead, 0, LEAP_TURN_S / 2), 'the view is still turning');
  assert.equal(climbing && leapUnlessSteered(climbing, ahead, 0, LEAP_TURN_S), null, 'turned, and the look is off the way');
  const wander = Math.acos(LEAP_STEER_LOOK_DOT) - 1 * DEGREE;
  assert.ok(climbing && leapUnlessSteered(climbing, ahead, Math.PI + wander, LEAP_TURN_S), 'a wandering look keeps it');
  assert.equal(FEEL.EJECT_TURN_S, LEAP_TURN_S, 'the wait is the camera\'s own turn');
});
