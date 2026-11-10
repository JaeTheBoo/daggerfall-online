// A crossbow hand's own frame: its placement on the screen, Weapon Widget's three modules (Offset, Bob, Inertia - the
// mod's own steps, combat/weapon/weaponWidgetMotion.js) carried between frames, the recoil spring, and the rect the
// whole strip is drawn at. The crossbow's frames are a strip of the owner's art, not a WEAPON*.CIF record, so its width
// is a share of the screen rather than a record's native size (the declared departure from FPSWeapon's OnGUI rect).

import {
  readWidgetSettings,
  offsetStep,
  bobStep,
  inertiaStep,
  widgetTransformRect,
  WEAPON_WIDGET_VENDOR,
} from '../weapon/weaponWidgetMotion.js';
import { MOD_SETTINGS } from '../../systems/modSettings.js';
import { ALIGN } from '../weapon/weaponAlign.js';
import { walkSpeed, runSpeed, crouchSpeed, DIAGONAL_FACTOR } from '../../player/motor.js';
import { CROSSBOW_FEEL } from './crossbowFeel.js';

/**
 * FPSWeapon's OnGUI rect (:378-388), with the width taken as a fraction of the screen: bottom anchored, aligned by the
 * table's Alignment/Offset, and AlignRight becoming AlignLeft under the handedness mirror (:459-464). The recoil lands
 * after the widget transform, in crossbowFrameRect.
 */
export function placeSprite({ canvasW, canvasH, frameW, frameH, widthPct = 0.62, align = ALIGN.Center, offset = 0, flip = false, offsetHeight = 0 }) {
  const w = canvasW * widthPct;
  const h = w * (frameH / frameW);
  const a = flip && align === ALIGN.Right ? ALIGN.Left : align;
  let x;
  if (a === ALIGN.Left) x = canvasW * offset;
  else if (a === ALIGN.Center) x = canvasW / 2 - w / 2;
  else x = canvasW * (1 - offset) - w;
  const y = canvasH - h - offsetHeight;
  return { x, y, w, h };
}

/** The rect the whole union-sized image is drawn at, from a laid-out ANCHOR rect (the rest frame's own box): everything
 *  that lays out or moves the crossbow works on the anchor, and the strip overflows around it as the art does. */
export function unionDrawRect(anchorRect, anchor, union) {
  const scale = anchorRect.w / anchor.w;
  return {
    x: anchorRect.x - (anchor.x - union.x) * scale,
    y: anchorRect.y - (anchor.y - union.y) * scale,
    w: union.w * scale,
    h: union.h * scale,
  };
}

/** FPSWeaponClone's .ctor fields, the ones the three modules carry between frames. */
export function createCrossbowRig() {
  return {
    time: 0,
    position: [0, 0],
    scale: [1, 1],
    offset: [0, 0],
    offsetCurrent: [0, 0],
    offsetTarget: [0, 0],
    moveSmooth: 0,
    bobSmooth: [0, 0],
    inertiaCurrent: [0, 0],
    inertiaTarget: [0, 0],
    inertiaSpeedMod: 1,
    inertiaForwardCurrent: [0, 0],
    inertiaForwardTarget: [0, 0],
  };
}

/** The mod's DECLARED defaults, as its store would answer them. */
export function widgetDefaults() {
  const keys = MOD_SETTINGS[WEAPON_WIDGET_VENDOR].keys;
  const out = {};
  for (const k of Object.keys(keys)) out[k] = keys[k].default;
  return out;
}

/**
 * The settings the crossbow's modules run on. With no `overrides`, the PLAYER's own settings (a mod's switches are
 * theirs), Inertia on: the mod ships it off ("requires double-scaled weapon textures") and the crossbow's high-resolution
 * art is the case that warning names. With `overrides`, the mod's declared defaults under them. `preset` false reads
 * them past Diverse Weapons' preset, which would otherwise lay its own Bob and Inertia over a weapon's own tuning.
 */
export function crossbowWidgetSettings(overrides = null, { preset = true } = {}) {
  if (overrides) return readWidgetSettings(() => ({ ...widgetDefaults(), 'Modules.Inertia': true, ...overrides }), { preset });
  const s = readWidgetSettings();
  return s.inertia ? s : { ...s, inertia: true };
}

/**
 * One frame of the three modules, in the component's own order - Offset, then Bob, then Inertia - writing the same three
 * channels the clone publishes. `idle` is the machine's Idle, which the mod gates Bob and Inertia on; `shown` false
 * lowers it to `hiddenTarget`.
 */
export function crossbowRigStep(
  rig,
  s,
  dt,
  {
    screenRect,
    motion,
    look = [0, 0],
    flip = false,
    idle = true,
    shown = true,
    hiddenTarget = CROSSBOW_FEEL.hiddenTarget,
    liveSpeed = 50,
    cursorActive = false,
    swingHeld = false,
  },
) {
  rig.time += dt;
  rig.position = [0, 0];
  rig.scale = [1, 1];
  rig.offset = [0, 0];
  if (s.offset) {
    const o = offsetStep(
      { offsetCurrent: rig.offsetCurrent, offsetTarget: rig.offsetTarget, animating: false, shown, equipCountdown: 0, hiddenTarget },
      dt,
      (liveSpeed / 100) * s.offsetSpeed,
    ); // get_offsetSpeedLive
    rig.offsetCurrent = o.offsetCurrent;
    rig.offsetTarget = o.offsetTarget;
    rig.offset = [rig.offset[0] + o.delta[0], rig.offset[1] + o.delta[1]];
  }
  if (s.bob && idle) {
    const b = bobStep({ moveSmooth: rig.moveSmooth, bobSmooth: rig.bobSmooth, time: rig.time, screenRect }, s, motion, dt);
    rig.moveSmooth = b.moveSmooth;
    rig.bobSmooth = b.bobSmooth;
    rig.position = [rig.position[0] + b.delta[0], rig.position[1] + b.delta[1]];
  }
  if (s.inertia && idle) {
    const i = inertiaStep(
      {
        inertiaCurrent: rig.inertiaCurrent,
        inertiaTarget: rig.inertiaTarget,
        inertiaForwardCurrent: rig.inertiaForwardCurrent,
        inertiaForwardTarget: rig.inertiaForwardTarget,
        screenRect,
        flip,
        look,
        cursorActive,
        swingHeld,
      },
      s,
      motion,
      dt,
    );
    rig.inertiaCurrent = i.inertiaCurrent;
    rig.inertiaTarget = i.inertiaTarget;
    rig.inertiaSpeedMod = i.inertiaSpeedMod;
    rig.inertiaForwardCurrent = i.inertiaForwardCurrent;
    rig.inertiaForwardTarget = i.inertiaForwardTarget;
    rig.scale = [rig.scale[0] + i.scale[0], rig.scale[1] + i.scale[1]];
    rig.position = [rig.position[0] + i.delta[0], rig.position[1] + i.delta[1]];
  }
  return rig;
}

/**
 * THE MOTOR'S FRAME, for a caller with no motor of its own: baseSpeed from GetBaseSpeed's walk arm, speedRatio the live
 * speed over it, and localVel the eye's motion in the body's frame (right, up, forward) - a crouched walk at the
 * motor's crouch speed, a strafe (`strafe` -1 left, 1 right) at the walk's, and with a step forward each axis at
 * PlayerMotor's diagonal .7071; `vertical` the eye's climb or fall in the air, `grounded` false while it lasts.
 */
export function crossbowMotion({ walking = false, running = false, crouching = false, liveSpeed = 50, strafe = 0, vertical = null } = {}) {
  const base = walkSpeed(liveSpeed);
  const moving = walking || strafe !== 0;
  // PlayerMotor.Speed (player/motor.js motionBagOf): the walk, the run or the crouch the body is set to - never nought
  const stateSpeed = running ? runSpeed(liveSpeed, 50, crouching) : crouching ? crouchSpeed(liveSpeed) : base;
  const speed = moving ? stateSpeed : 0;
  const axis = walking && strafe !== 0 ? speed * DIAGONAL_FACTOR : speed;
  return {
    grounded: vertical === null,
    crouching,
    riding: false,
    standing: !moving && vertical === null,
    speedRatio: base > 0 ? stateSpeed / base : 1,
    baseSpeed: base,
    localVel: [strafe * axis, vertical ?? 0, walking ? axis : 0],
  };
}

/**
 * THE FRAME'S RECT: FPSWeapon's rect over the ANCHOR box, then the mod's three channels over that, then the crossbow's
 * own kick - after, because the mod's transform ends in a floor the rect may never rise above and a kick rises. Then
 * the union expansion. Answers `rect` (what the full image is drawn at) and `anchorRect` (the crossbow's own box in it).
 */
export function crossbowFrameRect({
  canvasW,
  canvasH,
  anchor,
  union,
  rig,
  kick = { x: 0, y: 0 },
  flip = false,
  widthPct = 0.44,
  align = ALIGN.Right,
  offset = 0,
  raise = CROSSBOW_FEEL.raise,
}) {
  // under the mirror the whole composite flips, so the anchor flips with it inside the union box
  const anc = flip ? { ...anchor, x: 2 * union.x + union.w - anchor.x - anchor.w } : anchor;
  const offsetHeight = raise * (canvasH / 200);
  const base = placeSprite({ canvasW, canvasH, frameW: anchor.w, frameH: anchor.h, widthPct, align, offset, flip, offsetHeight });
  const anchorRect = widgetTransformRect(base, {
    position: rig.position,
    scale: rig.scale,
    offset: rig.offset,
    flip,
    screenHeight: canvasH,
    weaponOffsetHeight: offsetHeight,
  });
  const sx = canvasW / 320,
    sy = canvasH / 200;
  anchorRect.x += kick.x * sx * (flip ? -1 : 1);
  anchorRect.y += kick.y * sy;
  return { rect: unionDrawRect(anchorRect, anc, union), anchorRect };
}

/**
 * THE RECOIL, as a DISPLACEMENT rather than an impulse: the crossbow is already up by `kick` on the frame it looses,
 * and the spring's whole job is the ride down. A second shot loosed into the recovery stacks on what is left.
 */
export function createRecoil({
  kick = CROSSBOW_FEEL.kick,
  stiff = CROSSBOW_FEEL.stiff,
  damp = CROSSBOW_FEEL.damp,
  back = CROSSBOW_FEEL.back,
} = {}) {
  const r = { x: 0, y: 0, vx: 0, vy: 0, kick, stiff, damp, back };
  r.punch = (amount = r.kick) => {
    r.y += amount;
    r.x -= amount * r.back;
  };
  r.step = (dt) => {
    // sub-stepped: a spring this stiff integrated on a 30ms frame explodes
    const n = Math.max(1, Math.ceil(dt / 0.004));
    const h = dt / n;
    for (let i = 0; i < n; i++) {
      r.vx += (-r.stiff * r.x - r.damp * r.vx) * h;
      r.vy += (-r.stiff * r.y - r.damp * r.vy) * h;
      r.x += r.vx * h;
      r.y += r.vy * h;
    }
    return { x: r.x, y: -r.y }; // +y is up in the impulse, down on screen
  };
  return r;
}

/** The reload's second sound lands this long before the crossbow is loaded, seconds. */
export const RELOAD_CLOSE_LEAD = 0.42;
/** A loose's pitch: the row's own jitter either side of 1. */
export const crossbowPitch = (rolls = Math.random, feel = CROSSBOW_FEEL) => 1 + (rolls() * 2 - 1) * feel.sfxVary;
