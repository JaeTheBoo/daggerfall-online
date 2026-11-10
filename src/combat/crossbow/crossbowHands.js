// The crossbow's first-person frame, one crossbow or a pair: each hand's spring, its guard, its picture, its widget rig,
// its rect and its reload's two sounds, stepped on the hand's own machine (combat/crossbow/crossbowPair.js). What the
// game says that a hand cannot know is a declared input: `away` (the holster), `flipOf` (the handedness) and the
// player's own Offset and Bob switches (crossbowPanelSettings).

import { createCrossbowRig, crossbowRigStep, crossbowFrameRect, crossbowWidgetSettings, createRecoil, RELOAD_CLOSE_LEAD } from './crossbowRig.js';
import { CROSSBOW_FEEL } from './crossbowFeel.js';
import { guardStep, guardOffset, otherHand } from '../twoHands/handsLaw.js';
import { ALIGN } from '../weapon/weaponAlign.js';

/** The two hands, R then L - the order they are stepped in. */
export const CROSSBOW_HANDS = Object.freeze(['R', 'L']);

/** Each hand's own state - its rig, recoil, guard and reload sounds - with the picture and kick it is drawn with this
 *  frame. */
export function createCrossbowHands() {
  const hand = () => ({
    rig: createCrossbowRig(),
    recoil: createRecoil(),
    guard: 0,
    kick: { x: 0, y: 0 },
    frame: 0,
    firing: false,
    opened: false,
    closed: false,
  });
  return { R: hand(), L: hand() };
}

/** A shot from hand `h`: its own spring, at the row's `kick`. */
export function crossbowHandFired(hands, h, kick) {
  hands[h].recoil.punch(kick);
}

/**
 * ONE FRAME OF THE HANDS, from their machines to their rigs.
 *
 * `machines` the pair (`machines.R`, `machines.L` - `{ state: 'Idle' | 'Firing' | 'Cooling', frame }`), `drawn` the
 * hands on screen (`machines.hands()`), `spring` the recoil's stiffness, damping and back, `hiddenTarget` the reload's
 * lower. Per hand: the spring's terms, then THE GUARD (handsLaw - while the other crossbow fires and this one does not,
 * a pair only; or while `lowered(h)`: the other hand strikes with no crossbow in it, a blade or a cast), the spring's
 * step and the picture (the machine's frame while it fires, `restFrame` otherwise). Then each hand's widget rig: Bob
 * and Inertia ONLY while its machine is Idle, the lower while it is Cooling, and `away` the holster's lower.
 */
export function crossbowHandsStep(
  hands,
  dt,
  {
    machines,
    drawn,
    guard = true,
    spring,
    restFrame = 0,
    settings,
    screenRect,
    motion,
    look = [0, 0],
    liveSpeed = 50,
    cursorActive = false,
    hiddenTarget,
    away = false,
    awayTarget = hiddenTarget,
    flipOf = (h) => h === 'L',
    lowered = () => false,
  },
) {
  const dual = drawn.length === 2;
  for (const h of CROSSBOW_HANDS) {
    const s = hands[h],
      m = machines[h],
      other = machines[otherHand(h)];
    const rc = s.recoil;
    rc.stiff = spring.stiff;
    rc.damp = spring.damp;
    rc.back = spring.back;
    s.guard = guardStep(s.guard, (dual && guard && other.state === 'Firing' && m.state !== 'Firing') || (m.state !== 'Firing' && !!lowered(h)), dt);
    s.kick = rc.step(dt);
    s.firing = m.state === 'Firing';
    s.frame = s.firing ? m.frame : restFrame;
  }
  for (const h of CROSSBOW_HANDS) {
    crossbowRigStep(hands[h].rig, settings, dt, {
      screenRect,
      motion,
      look,
      flip: flipOf(h),
      idle: machines[h].state === 'Idle',
      shown: machines[h].state !== 'Cooling' && !away,
      hiddenTarget: away ? awayTarget : hiddenTarget,
      liveSpeed,
      cursorActive,
    });
  }
  return hands;
}

/**
 * THE RELOAD'S TWO ENDS, hand by hand: the open as a hand starts its reload, the close RELOAD_CLOSE_LEAD before it is
 * loaded. `play(kind, gain)` with kind 'open' (gain 0.9) or 'close' (0.95).
 */
export function crossbowReloadVoice(hands, machines, cooldownMs, play) {
  for (const h of CROSSBOW_HANDS) {
    const s = hands[h],
      m = machines[h];
    if (m.state === 'Cooling' && !s.opened) {
      s.opened = true;
      play('open', 0.9);
    }
    if (m.state === 'Cooling' && !s.closed && m.cooledMs >= Math.max(0, (m.cooldownMs ?? cooldownMs) - RELOAD_CLOSE_LEAD * 1000)) {
      s.closed = true;
      play('close', 0.95);
    } // the machine's own reload: a crossbow beside a blade loads one-handed
    if (m.state !== 'Cooling') {
      s.opened = false;
      s.closed = false;
    }
  }
}

/**
 * WHERE A HAND IS DRAWN: the guard's lowering, a share of the crossbow's own drawn height (`heightPx`, design pixels),
 * added to the hand's kick, through the one frame rect (crossbowRig.js crossbowFrameRect) at the art's pose,
 * right-aligned, the left hand in the mirror - and held to its corner (holdToCorner).
 */
export function crossbowHandRect(hands, h, { canvasW, canvasH, anchor, union, widthPct, offset, raise, heightPx, flip = h === 'L' }) {
  const s = hands[h];
  const [, guardY] = guardOffset(s.guard, flip ? 'left' : 'right', { height: heightPx });
  return holdToCorner(
    crossbowFrameRect({
      canvasW,
      canvasH,
      anchor,
      union,
      rig: s.rig,
      kick: { x: s.kick.x, y: s.kick.y + guardY },
      flip,
      widthPct,
      align: ALIGN.Right,
      offset,
      raise,
    }),
    canvasW,
    canvasH,
    flip,
  );
}

/**
 * THE ART'S FAR EDGES NEVER ENTER THE SCREEN. Each cell's stock runs on past the owner's frame, so the motion is the
 * owner's for all of a bob or a slide; a flick of the mouse can carry it past that, and there the crossbow is held so
 * the art's far side stays on the screen's side - its right edge at the screen's right (the left hand's mirror: its left
 * at 0), its bottom at the bottom. Moves the anchor's rect with it, so the bolt's tip is read where it is drawn. Pure;
 * answers the frame it was handed, moved.
 * @param {{ rect: {x: number, y: number, w: number, h: number}, anchorRect: {x: number, y: number, w: number, h: number} }} fr
 */
export function holdToCorner(fr, canvasW, canvasH, flip = false) {
  const { rect, anchorRect } = fr;
  const dx = flip ? Math.min(0, -rect.x) : Math.max(0, canvasW - (rect.x + rect.w));
  const dy = Math.max(0, canvasH - (rect.y + rect.h));
  if (dx) {
    rect.x += dx;
    anchorRect.x += dx;
  }
  if (dy) {
    rect.y += dy;
    anchorRect.y += dy;
  }
  return fr;
}

/** The order the drawn hands are painted in - the pair's own (`order`, the hand that fired last, last). */
export const crossbowDrawOrder = (order, drawn) => order.filter((h) => drawn.includes(h));

/** THE CROSSBOW'S PANEL, as Weapon Widget settings: its three modules on and its own Bob and Inertia
 *  (crossbowFeel.js CROSSBOW_FEEL.widget). */
export const CROSSBOW_PANEL = Object.freeze({
  'Modules.Offset': true,
  'Modules.Bob': true,
  'Modules.Inertia': true,
  ...CROSSBOW_FEEL.widget,
});

/**
 * THE MODULES' SETTINGS: the mod's declared defaults with the panel over them, past Diverse Weapons' preset. `switches`
 * the game's: the player's own Offset and Bob switches (readWidgetSettings), every magnitude still the panel's; Inertia
 * stays on.
 */
export function crossbowPanelSettings(panel = CROSSBOW_PANEL, switches = null) {
  const s = crossbowWidgetSettings(panel, { preset: false });
  return switches ? { ...s, offset: !!switches.offset, bob: !!switches.bob } : s;
}
