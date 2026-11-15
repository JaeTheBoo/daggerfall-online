// The dungeon read by eye: the look round, the way out on the compass, the chain's echo and the guidance mark. The
// dungeon host builds it once and calls its frame; it reads the host through `dc`, the settled names by value and
// `_namer`, `api` and `automapRec` live, as they are made after it.
import { actionObjectName, hideInteractTooltip } from '../systems/worldTooltips.js';
import { automapWaySteps } from '../systems/automap/automap.js';
import { boxDistance, createSensePulse, inPlainSight, SENSE_PREF, senseCard, senseFinds, senseFlat, senseMarks, senseRound, senseSecrets, senseTier } from '../systems/dungeon/dungeonSense.js';
import { boxMiddle, createEchoBook, ECHO_FIND_M, ECHO_LOOK_S, ECHO_NEAR_M, ECHO_PREF, echoLine, echoMoved, echoState, isEchoMover } from '../systems/dungeon/dungeonEcho.js';
import { createNodeGlowPass } from '../render/nodeGlow.js';
import { createWayOut, stepHitCuts, WAY_PREF } from '../systems/wayOut.js';
import { getPref } from '../systems/uiPrefs.js';
import { interactionModeAsks } from '../player/interactionMode.js';
import { isEnhanced } from '../systems/uiSkin.js';
import { objectAabb } from '../player/activate.js';
import { questCompassPick } from '../systems/quest/questGuidance.js';

/** @param {any} dc */
export function createDungeonLegibility(dc) {
  const {
    PROF_VEIN_ONLY, actions, collider, dungeon, hudText, opts, renderer
  } = dc;
  // The look round: an ask for Info mode lights, for a few seconds, what is within SENSE_M and in plain sight that the
  // plaque would name - the press's own list, through the plaque's own ladder (asked as though the plaque were on). The
  // secrets tier adds the walls and doors only a chain moves. Enhanced skin only; the glow is freed with the context.
  const sensePulse = createSensePulse();
  const senseGlow = createNodeGlowPass(renderer);
  let _infoAsks = interactionModeAsks('info');
  function senseLookRound(eye, t) {
    const tier = senseTier(getPref(SENSE_PREF));
    if (!isEnhanced() || tier === 'off' || !eye) return 0;
    // The namers include the extensions' door; one that throws costs the look round, never the frame, said once
    try {
      const hide = hideInteractTooltip();
      const nameOf = (key) => ((key.startsWith('act:') || key.startsWith('door:'))
        ? actionObjectName(actions.objects.get(key) ?? null, { hideInteract: hide })?.title
        : dc._namer(key, null)?.title) ?? null;
      // A flat has no surface of its own - a loot pile, a body, an acting flat
      const sees = (tg) => inPlainSight(collider, eye, tg.aabb, { skip: actions.objects.has(tg.key) ? tg.key : null, noSurface: senseFlat(tg, actions.objects.get(tg.key)) });
      const finds = senseFinds(dc.api.dungeonActivationTargets(), eye, { nameOf, sees });
      const secrets = tier === 'secrets' ? senseSecrets(actions.objects.values(), actions.chainTargets(), eye, { boxOf: objectAabb, sees: (o, box) => inPlainSight(collider, eye, box, { skip: o.key, noSurface: senseFlat(null, o) }) }) : [];
      return sensePulse.pulse(t, senseRound(finds, secrets));   // The one round, merged
    } catch (e) {
      if (!_senseWarned) { _senseWarned = true; console.warn('[sense] the look round failed', e?.message ?? e); }
      return 0;
    }
  }
  let _senseWarned = false;
  function senseFrame(eye) {
    const t = performance.now() / 1000;
    const asks = interactionModeAsks('info');
    if (asks !== _infoAsks) { _infoAsks = asks; senseLookRound(eye, t); }
    echoFrame(eye, t);
    const a = sensePulse.lit(t), b = echoPulse.lit(t);
    senseMarks(b ? echoPulse.marks(t) : null, a ? sensePulse.marks(t) : null, _senseMarks);   // The echo's found first, a key once
    senseGlow.draw(_senseMarks.length ? _senseMarks : null);
  }
  const _senseMarks = [];
  // The way out on the compass: the walked trail walked back to the way in, once the way in has been found; the farthest
  // cell along it the eye can see, a few times a second. Enhanced skin only.
  const wayOut = createWayOut();
  let _wayAt = null, _wayT = -Infinity;
  function wayOutMark(feet, eye) {
    const sm = dungeon.startMarker;
    if (!isEnhanced() || getPref(WAY_PREF) === false || !feet || !eye || !sm || !dc.automapRec?.entranceDiscovered) { _wayAt = null; return null; }
    const t = performance.now() / 1000;
    if (t - _wayT < 0.25) return _wayAt;
    _wayT = t;
    const sees = (p) => {
      const dx = p[0] - eye[0], dy = p[1] + 1 - eye[1], dz = p[2] - eye[2], len = Math.hypot(dx, dy, dz);
      if (!(len > 1e-3)) return true;
      return !(collider.raycast(eye, [dx / len, dy / len, dz / len], len) < len - 0.1);
    };
    _wayAt = wayOut.aim(dc.automapRec.trail, automapWaySteps(dc.automapRec), [sm.x, sm.y, sm.z], feet, sees, t, wayStepClear);   // The walked teleporters and the drops taken, each a one-way step
    return _wayAt;
  }
  /** A step between two trail cells crosses no wall: a waist-high ray against the dungeon's own geometry alone (a door
   *  or a mover the player walked through is no wall), each step asked once. */
  function wayStepClear(p, q) {
    const a = [p[0], p[1] + 0.9, p[2]];
    const dx = q[0] - p[0], dy = q[1] - p[1], dz = q[2] - p[2], len = Math.hypot(dx, dy, dz);
    if (!(len > 1e-3)) return true;
    return !stepHitCuts(collider.raycast(a, [dx / len, dy / len, dz / len], len, PROF_VEIN_ONLY), len);   // a wall at either end is the cell's own
  }
  /** The Exact tier's mark on the compass - of the host's quest marks standing here
   *  (opts.questMarks, the quest debugger's knowledge), the followed quest's nearest, else the nearest. */
  function questCompassMark(feet) {
    return questCompassPick(feet ? opts.questMarks?.() ?? null : null, feet);   // The pick's one home
  }
  // The chain's echo: a mover a press set going, farther than ECHO_NEAR_M and out of plain sight, is said once a press,
  // goes in the book the held map draws, and is found - glowing - once in plain sight within ECHO_FIND_M. Another
  // player's change arrives as a remote act, not a play, and is not heard. Enhanced skin only.
  const echoBook = createEchoBook();
  const echoPulse = createSensePulse();
  const _echoPlayed = [];
  let _echoLookT = -Infinity;
  const echoesOn = () => isEnhanced() && getPref(ECHO_PREF) !== false;
  // Each play is heard with what its mover was before it, so the frame can tell a mover that moved from a door a chain
  // only unlocked
  actions.onPlayed = (o, triggerType) => { if (triggerType === 'ActionObject' && _echoPlayed.length < 64) _echoPlayed.push([o, echoState(o)]); };
  function echoFrame(eye, t) {
    if (_echoPlayed.length) {
      if (eye && echoesOn()) {
        let said = false;
        for (const [o, before] of _echoPlayed) {
          if (!isEchoMover(o) || !echoMoved(o, before)) continue;
          const box = objectAabb(o);
          if (!box) continue;
          const at = boxMiddle(box);
          if (Math.hypot(at[0] - eye[0], at[1] - eye[1], at[2] - eye[2]) <= ECHO_NEAR_M) continue;
          if (inPlainSight(collider, eye, box, { skip: o.key, noSurface: senseFlat(null, o) })) continue;   // A flat's box against a wall is the wall
          echoBook.add(o.key, at);
          if (!said) { hudText.add(echoLine(o, eye, at)); said = true; }
        }
      }
      _echoPlayed.length = 0;
    }
    if (!eye || !echoesOn() || !echoBook.size || t - _echoLookT < ECHO_LOOK_S) return;   // Switched off, the book is kept for when it is on
    _echoLookT = t;
    const found = echoBook.take((e) => {
      const o = actions.objects.get(e.key), box = o ? objectAabb(o) : null;
      return !box || (boxDistance(box, eye) <= ECHO_FIND_M && inPlainSight(collider, eye, box, { skip: e.key, noSurface: senseFlat(null, o) }));
    });
    const lit = [];
    for (const e of found) {
      const o = actions.objects.get(e.key), box = o ? objectAabb(o) : null;
      if (box) lit.push({ key: e.key, kind: 'secret', d: boxDistance(box, eye), ...senseCard(box) });
    }
    if (lit.length) echoPulse.pulse(t, lit);
  }
  /** A load is another run: the context is reused for a load in its own dungeon, and a joiner's memory restores its
   *  walls, so what the abandoned run heard, lit and walked is put away - its echo marks, a play heard as the load
   *  landed, the look round's glow and the way out's field. */
  function forgetDelveRun({ way = true } = {}) {
    echoBook.clear(); echoPulse.clear(); _echoPlayed.length = 0; sensePulse.clear();
    if (way) { wayOut.reset(); _wayAt = null; _wayT = -Infinity; }
  }
  return { echoBook, echoPulse, echoesOn, forgetDelveRun, questCompassMark, senseFrame, senseGlow, sensePulse, wayOut, wayOutMark };
}
