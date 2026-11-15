// The traps part of the dungeon engine: notices a trap a player comes near, lights the ones noticed, and disarms one in
// Steal mode through the lockpick. What a trap does stays the action system's; this part only says when it may not.
// A notice and a disarm are the player's own: a trap's bite lands on whoever sets it off, on their own client, so a
// partner who has not seen or disarmed it is still at risk.
import { getPref } from '../../systems/uiPrefs.js';
import { liveStat } from '../../systems/statMods.js';
import { skillValue, SKILLS } from '../../systems/skills.js';
import { interactionModeAsks, getInteractionMode } from '../../player/interactionMode.js';
import { objectAabb, TREASURE_ACTIVATION_DISTANCE } from '../../player/activate.js';
import { createNodeGlowPass } from '../../render/nodeGlow.js';
import { boxDistance, inPlainSight, senseCard, SENSE_M } from '../../systems/dungeon/dungeonSense.js';
import { inflictPoison } from '../../systems/poisons.js';
import {
  TRAP_PREF,
  TRAP_NOTICE_M,
  TRAP_CSS,
  TRAP_FORM,
  trapsOf,
  trapKindOf,
  trapNoticeChance,
  trapNoticed,
  trapLock,
  trapDisarmChance,
  trapPoisonType,
  TRAP_TEXT,
} from '../../systems/dungeon/trapLaw.js';

const KEY = 'engine:trap:';
const LOOK_EVERY_S = 0.25;
const rgbOf = (hex) => {
  const n = parseInt(hex.slice(1), 16);
  return Object.freeze([((n >> 16) & 255) / 255, ((n >> 8) & 255) / 255, (n & 255) / 255]);
};
const TRAP_RGB = rgbOf(TRAP_CSS);

/** The engine part, or null where the dungeon has no trap or no action system. */
export function trapsPart(engine) {
  const { api, deps, player, hud, lockpick, minute, visitSeed, rolls = Math.random } = engine.ctx;
  const actions = api?.actions;
  if (!actions?.objects) return null;
  const traps = trapsOf(actions.objects.values());
  if (!traps.length) return null;
  const on = () => getPref(TRAP_PREF) !== false;   // a rule the room agrees on: its switch alone, never this screen's skin
  const byKey = new Map(traps.map((trap) => [trap.key, trap]));
  const noticed = new Set(),
    disarmed = new Set();
  const seed = (visitSeed ?? (Math.random() * 4294967296)) >>> 0;
  let asks = interactionModeAsks('info'),
    clock = 0,
    lookT = -Infinity;
  const marks = [];
  const glow = deps?.renderer ? createNodeGlowPass(deps.renderer) : null;
  const playerOf = () => player?.() ?? null;

  // A disarmed trap does not bite; its chain still plays, so a lever it shares still works.
  actions.effectGate = (trap) => !(on() && disarmed.has(trap.key));
  // Poison: one of the weapon poisons, by the trap's own number, through the game's own poison door (resistance and
  // immunity as a poisoned blade's).
  actions.poisonPlayer = (trap) => {
    const who = playerOf();
    if (!who || !on()) return;
    if (inflictPoison(who, trapPoisonType(trap), false, { rolls, currentMinute: Math.floor(minute?.() ?? 0) })) hud?.add?.(TRAP_TEXT.poisoned());
  };

  const notice = (trap) => {
    if (noticed.has(trap.key)) return;
    noticed.add(trap.key);
    hud?.add?.(TRAP_TEXT.noticed(trapKindOf(trap)));
  };
  const seen = (trap, eye) => {
    const box = objectAabb(trap);
    return box && inPlainSight(api.collider, eye, box, { skip: trap.key, noSurface: !!trap.isFlat }) ? box : null;
  };

  const unTargets = api.addActivationTargets?.(() => {
    if (!on() || getInteractionMode() !== 'steal') return [];
    const out = [];
    for (const k of noticed) {
      if (disarmed.has(k)) continue;
      const box = objectAabb(byKey.get(k));
      if (!box) continue;
      // a hair larger than the trap, so the ray meets the disarm before the trap's own press
      out.push({ key: KEY + k, aabb: { min: box.min.map((coord) => coord - 0.05), max: box.max.map((coord) => coord + 0.05) }, reach: TREASURE_ACTIVATION_DISTANCE });
    }
    return out;
  });
  const unNamer = api.addActivationNamer?.((key) => (key.startsWith(KEY) ? { title: TRAP_TEXT.name(), subs: [TRAP_TEXT.disarmHint()] } : null));

  return {
    name: 'traps',
    frame(dt, feet, eye) {
      if (!on() || !eye || !feet) return;
      clock += dt;
      const ask = interactionModeAsks('info');
      const lookRound = ask !== asks;
      asks = ask;
      if (!lookRound && clock - lookT < LOOK_EVERY_S) return;
      lookT = clock;
      const who = playerOf();
      const chance = trapNoticeChance(liveStat(who, 'luck'), who ? skillValue(who, SKILLS.Lockpicking) : 0);
      for (const trap of traps) {
        if (noticed.has(trap.key) || disarmed.has(trap.key)) continue;
        const box = objectAabb(trap);
        if (!box) continue;
        const apart = boxDistance(box, feet);
        // a look round reveals every trap in plain sight within its reach; in passing, the trap's one roll this visit
        // (the same answer however often it is asked)
        if (lookRound && apart <= SENSE_M && seen(trap, eye)) notice(trap);
        else if (apart <= TRAP_NOTICE_M && trapNoticed(seed, trap.key, chance) && seen(trap, eye)) notice(trap);
      }
    },
    drawPass(proj, view, eye) {
      if (!glow || !eye || !on()) return;
      marks.length = 0;
      for (const k of noticed) {
        if (disarmed.has(k)) continue;
        const box = objectAabb(byKey.get(k));
        if (!box || boxDistance(box, eye) > SENSE_M) continue;
        marks.push({ key: `trap:${k}`, ...senseCard(box), rgb: TRAP_RGB, gain: 0.8, form: TRAP_FORM });
      }
      glow.draw(marks);
    },
    /** A disarm, in Steal mode: the lockpick at the trap's lock; success turns its bite off for this player. */
    press(key) {
      if (!key.startsWith(KEY)) return null;
      const trap = byKey.get(key.slice(KEY.length));
      if (!trap || disarmed.has(trap.key) || !on()) return 0;
      const who = playerOf();
      const lock = trapLock(trap);
      lockpick?.begin?.({
        lock,
        chance: trapDisarmChance(who?.level ?? 1, lock, who ? skillValue(who, SKILLS.Lockpicking) : 0),
        key: `trap:${trap.key}`,
        what: TRAP_TEXT.what(),
        onOpen: () => {
          disarmed.add(trap.key);
          hud?.add?.(TRAP_TEXT.disarmed());
        },
      });
      return 1;
    },
    snapshot: () => (noticed.size || disarmed.size ? { noticed: [...noticed], disarmed: [...disarmed] } : null),
    restore(rec) {
      noticed.clear();
      disarmed.clear();
      for (const k of rec?.noticed ?? []) if (byKey.has(k)) noticed.add(k);
      for (const k of rec?.disarmed ?? []) if (byKey.has(k)) disarmed.add(k);
    },
    /** For a test: the part's state. */
    state: () => ({ traps: traps.map((trap) => trap.key), noticed: [...noticed], disarmed: [...disarmed], seed }),
    destroy() {
      if (actions.effectGate) actions.effectGate = null;
      if (actions.poisonPlayer) actions.poisonPlayer = null;
      unTargets?.();
      unNamer?.();
      glow?.dispose?.();
    },
  };
}
