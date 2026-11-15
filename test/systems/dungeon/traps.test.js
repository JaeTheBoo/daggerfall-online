// Fair traps: which action objects are traps, the notice and disarm laws, the action system's two seams, and the
// dungeon engine's traps part over a real action system and collider.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { ActionSystem, interiorLockpickingChance } from '../../../src/world/actionSystem.js';
import { ACTION_FLAGS, TRIGGER_FLAGS } from '../../../src/world/rdbLayout.js';
import { Collider } from '../../../src/player/collider.js';
import {
  trapKindOf,
  trapsOf,
  trapNoticeChance,
  trapNoticed,
  trapLock,
  trapDisarmChance,
  TRAP_NOTICE_MIN,
  TRAP_NOTICE_MAX,
  TRAP_LOCK_MAX,
  TRAP_TEXT,
  TRAP_PREF,
  trapPoisonType,
} from '../../../src/systems/dungeon/trapLaw.js';
import { trapsPart } from '../../../src/scenes/dungeon/trapsPart.js';
import { askInteractionMode, setInteractionMode } from '../../../src/player/interactionMode.js';
import { setPref } from '../../../src/systems/uiPrefs.js';
import { FEATURES } from '../../../src/systems/features.js';
import { POISON_START_VALUE } from '../../../src/systems/poisons.js';

const rd = (p) => readFileSync(new URL(`../../../${p}`, import.meta.url), 'utf8');
const action = (actionFlag, over = {}) => ({ actionFlag, magnitude: 3, index: 0, axisRaw: 4, isFlat: false, nextObject: -1, triggerFlag: TRIGGER_FLAGS.None, ...over });

test('a trap is an effect object that hurts, casts, drains or poisons; nothing else is', () => {
  const a = new ActionSystem(new Collider(() => -Infinity));
  const hurt = a.addEffect(0, 1, action(ACTION_FLAGS.Hurt23), [0, 0, 0]);
  const spell = a.addEffect(0, 2, action(ACTION_FLAGS.CastSpell), [0, 0, 0]);
  const drain = a.addEffect(0, 3, action(ACTION_FLAGS.DrainMagicka), [0, 0, 0]);
  const poison = a.addEffect(0, 4, action(ACTION_FLAGS.Poison), [0, 0, 0]);
  const relay = a.addRelay(0, 5, action(ACTION_FLAGS.Activate), null);
  assert.deepEqual([hurt, spell, drain, poison, relay].map(trapKindOf), ['hurt', 'spell', 'drain', 'poison', null]);
  assert.deepEqual(trapsOf(a.objects.values()).map((o) => o.key), [hurt.key, spell.key, drain.key, poison.key]);
  assert.equal(trapKindOf({ kind: 'action', actionFlag: ACTION_FLAGS.Hurt22 }), null, 'a mover is no trap, whatever its flag');
  assert.equal(trapKindOf({ kind: 'door', actionFlag: ACTION_FLAGS.Hurt22 }), 'hurt', 'a door that bites is');
});

test('the notice chance: half at an average Luck, a point a point of Luck, a quarter of Lockpicking, held to its bounds', () => {
  assert.equal(trapNoticeChance(50, 0), 50);
  assert.equal(trapNoticeChance(60, 0), 60);
  assert.equal(trapNoticeChance(40, 20), 45);
  assert.equal(trapNoticeChance(0, 0), TRAP_NOTICE_MIN);
  assert.equal(trapNoticeChance(100, 100), TRAP_NOTICE_MAX);
  assert.equal(trapNoticeChance(undefined, undefined), TRAP_NOTICE_MIN, 'an unknown player is as unlucky as can be');
  // one roll a trap a visit: the same answer however often asked, and about the chance over many traps
  assert.equal(trapNoticed(7, 'act:0:1', 50), trapNoticed(7, 'act:0:1', 50));
  const n = 4000;
  let hits = 0;
  for (let i = 0; i < n; i++) if (trapNoticed(11, `act:${i}:9`, 60)) hits++;
  assert.ok(Math.abs(hits / n - 0.6) < 0.03, `about 60% noticed (${hits / n})`);
  assert.equal(trapNoticed(11, 'act:1:9', 100), true);
  assert.equal(trapNoticed(11, 'act:1:9', 0), false);
});

test('a trap\'s lock: its bite for a hurting trap, fixed for the others, always under the magically held tier', () => {
  assert.equal(trapLock({ kind: 'effect', actionFlag: ACTION_FLAGS.Hurt23, axisRaw: 4 }), 8);
  assert.equal(trapLock({ kind: 'effect', actionFlag: ACTION_FLAGS.Hurt23, isFlat: true, magnitude: 3 }), 6, 'a flat bites by its magnitude');
  assert.equal(trapLock({ kind: 'effect', actionFlag: ACTION_FLAGS.Hurt24, axisRaw: 50 }), TRAP_LOCK_MAX, 'a great bite is still picked by hand');
  assert.equal(trapLock({ kind: 'effect', actionFlag: ACTION_FLAGS.Hurt22, axisRaw: 0 }), 2);
  assert.equal(trapLock({ kind: 'effect', actionFlag: ACTION_FLAGS.CastSpell }), 12);
  assert.equal(trapLock({ kind: 'effect', actionFlag: ACTION_FLAGS.Poison }), 10);
  assert.equal(trapLock({ kind: 'effect', actionFlag: ACTION_FLAGS.DrainMagicka }), 8);
  assert.ok(TRAP_LOCK_MAX < 20);
  assert.equal(trapDisarmChance(10, 8, 40), interiorLockpickingChance(10, 8, 40), 'the lock law\'s own pick');
  for (const k of ['hurt', 'spell', 'drain', 'poison']) assert.ok(TRAP_TEXT.noticed(k).split(' ').length <= 25, k);
});

test('the action system\'s seams: a gate keeps a bite from landing while the chain plays on; Poison bites only through its sink', () => {
  const hurt = [];
  const a = new ActionSystem(new Collider(() => -Infinity), { damagePlayer: (d) => hurt.push(d), playerLevel: () => 2 });
  const lever = a.addRelay(0, 10, action(ACTION_FLAGS.Activate, { nextObject: 20 }), null);
  const trap = a.addEffect(0, 20, action(ACTION_FLAGS.Hurt23, { axisRaw: 5 }), [0, 0, 0]);
  a.receive(trap, 'ActionObject');
  assert.deepEqual(hurt, [10], 'ungated: axis 5 at level 2');
  a.effectGate = (o) => o.key !== trap.key;
  a.receive(trap, 'ActionObject');
  assert.deepEqual(hurt, [10], 'gated: no bite');
  assert.equal(trap.activationCount, 2, 'but it was set off');
  a.effectGate = null;
  a.receive(lever, 'Direct');
  assert.ok(hurt.length >= 1);
  const poisoned = [];
  const p = a.addEffect(0, 30, action(ACTION_FLAGS.Poison), [0, 0, 0]);
  a.receive(p, 'ActionObject');
  assert.deepEqual(poisoned, [], 'no sink: DFU\'s empty delegate');
  a.poisonPlayer = (o) => poisoned.push(o.key);
  a.receive(p, 'ActionObject');
  assert.deepEqual(poisoned, [p.key]);
});

/** A dungeon with one trap and a player: a real action system and collider, the api's doors the part reads. */
function dungeonWithTrap({ luck = 50, rolls = () => 0.99 } = {}) {
  const collider = new Collider(() => -Infinity);
  const hurt = [];
  const actions = new ActionSystem(collider, { damagePlayer: (d) => hurt.push(d), playerLevel: () => 5 });
  const trap = actions.addEffect(2, 777, action(ACTION_FLAGS.Hurt23, { axisRaw: 3 }), [10, 0, 0]);
  trap.aabb = { min: [9.5, 0, -0.5], max: [10.5, 0.2, 0.5] };
  const poison = actions.addEffect(2, 778, action(ACTION_FLAGS.Poison, { axisRaw: 3 }), [30, 0, 0]);
  poison.aabb = { min: [29.5, 0, -0.5], max: [30.5, 0.2, 0.5] };
  const targets = [], namers = [], said = [], begun = [];
  const api = {
    actions, collider,
    addActivationTargets: (fn) => { targets.push(fn); return () => targets.splice(targets.indexOf(fn), 1); },
    addActivationNamer: (fn) => { namers.push(fn); return () => namers.splice(namers.indexOf(fn), 1); },
  };
  const player = { level: 5, career: {}, stats: { luck }, skills: {}, items: [] };
  const engine = { plan: { id: { mapId: 1, locationId: 2 } }, ctx: { api, player: () => player, hud: { add: (t) => said.push(t) }, lockpick: { begin: (o) => { begun.push(o); return true; } }, minute: () => 0, visitSeed: 99, rolls } };
  const part = trapsPart(engine);
  return { part, trap, poison, actions, hurt, said, begun, targets, namers, player };
}

test('the traps part: noticed when the player looks round, lit, disarmed in Steal mode through the lockpick, its bite then gone', () => {
  setPref(TRAP_PREF, true);
  setInteractionMode('grab');
  const d = dungeonWithTrap();
  assert.ok(d.part, 'a dungeon with a trap stands the part');
  assert.equal(d.part.name, 'traps');
  // far away: nothing
  d.part.frame(0.1, [50, 0, 50], [50, 1.6, 50]);
  assert.deepEqual(d.part.state().noticed, []);
  // a look round within reach and in plain sight: noticed, said once
  askInteractionMode('info');
  d.part.frame(0.1, [6, 0, 0], [6, 1.6, 0]);
  assert.deepEqual(d.part.state().noticed, [d.trap.key]);
  assert.deepEqual(d.said, [TRAP_TEXT.noticed('hurt')]);
  // the press: no target outside Steal mode, one in it, a hair larger than the trap
  assert.deepEqual(d.targets.flatMap((f) => f()), []);
  setInteractionMode('steal');
  const [t] = d.targets.flatMap((f) => f());
  assert.equal(t.key, `engine:trap:${d.trap.key}`);
  assert.ok(t.aabb.min[0] < d.trap.aabb.min[0] && t.aabb.max[1] > d.trap.aabb.max[1]);
  assert.deepEqual(d.namers.map((f) => f(t.key)?.title), [TRAP_TEXT.name()]);
  assert.equal(d.part.press(t.key), 1);
  assert.equal(d.begun.length, 1);
  assert.equal(d.begun[0].lock, trapLock(d.trap));
  assert.equal(d.begun[0].chance, trapDisarmChance(5, trapLock(d.trap), 0));
  // before the pick succeeds the trap still bites
  d.actions.receive(d.trap, 'ActionObject');
  assert.equal(d.hurt.length, 1);
  d.begun[0].onOpen();
  assert.deepEqual(d.part.state().disarmed, [d.trap.key]);
  d.actions.receive(d.trap, 'ActionObject');
  assert.equal(d.hurt.length, 1, 'disarmed: no bite');
  assert.deepEqual(d.targets.flatMap((f) => f()), [], 'and nothing left to disarm');
  assert.equal(d.part.press(t.key), 0, 'a disarmed trap is not picked again');
  assert.equal(d.part.press('engine:heart:cache'), null, 'another part\'s key is not this one\'s');
  // the save keeps it, the restore lays it back, a stranger's key ignored
  const snap = d.part.snapshot();
  assert.deepEqual(snap, { noticed: [d.trap.key], disarmed: [d.trap.key] });
  const e = dungeonWithTrap();
  e.part.restore({ noticed: [d.trap.key, 'act:9:9'], disarmed: [d.trap.key, 'act:9:9'] });
  assert.deepEqual(e.part.state().disarmed, [d.trap.key]);
  // switched off: the bite is DFU's again
  setPref(TRAP_PREF, false);
  d.actions.receive(d.trap, 'ActionObject');
  assert.equal(d.hurt.length, 2, 'the row off, the gate opens');
  setPref(TRAP_PREF, true);
  // torn down: its seams go with it
  d.part.destroy();
  assert.equal(d.actions.effectGate, null);
  assert.equal(d.actions.poisonPlayer, null);
  assert.equal(d.targets.length, 0);
  assert.equal(d.namers.length, 0);
  setInteractionMode('grab');
});

test('the traps part: in passing, the trap\'s one roll this visit decides it - noticed at the reach, never before', () => {
  setPref(TRAP_PREF, true);
  const step = (dd, x) => dd.part.frame(0.3, [x, 0, 0], [x, 1.6, 0]);
  for (const luck of [0, 50, 100]) {
    const d = dungeonWithTrap({ luck });
    const roll = trapNoticed(99, d.trap.key, trapNoticeChance(luck, 0));
    for (const x of [20, 15, 14]) step(d, x);
    assert.deepEqual(d.part.state().noticed, [], `${luck}: out of reach, nothing`);
    for (const x of [12.9, 11, 12, 11.5, 12.5]) step(d, x);
    assert.deepEqual(d.part.state().noticed, roll ? [d.trap.key] : [], `${luck}: the roll's answer, however often passed`);
    assert.equal(d.said.length, roll ? 1 : 0, 'said once');
  }
});

test('the traps part: a poison trap poisons through the game\'s poison door, a failed save and all', () => {
  setPref(TRAP_PREF, true);
  assert.equal(trapPoisonType({ axisRaw: 3 }), POISON_START_VALUE + 3);
  assert.equal(trapPoisonType({ isFlat: true, magnitude: 9 }), POISON_START_VALUE + 1, 'a flat by its magnitude, one of the eight');
  for (let n = 0; n < 40; n++) assert.ok(trapPoisonType({ axisRaw: n }) < POISON_START_VALUE + 8);
  const d = dungeonWithTrap({ rolls: () => 0.99 });
  d.actions.receive(d.poison, 'ActionObject');
  assert.deepEqual((d.player.activeEffects ?? []).filter((a) => a.kind === 'poison').map((a) => a.poison), [POISON_START_VALUE + 3]);
  assert.deepEqual(d.said, [TRAP_TEXT.poisoned()]);
  setPref(TRAP_PREF, false);
  const off = dungeonWithTrap({ rolls: () => 0.99 });
  off.actions.receive(off.poison, 'ActionObject');
  assert.equal((off.player.activeEffects ?? []).length, 0, 'the row off: DFU\'s empty delegate');
  setPref(TRAP_PREF, true);
});

test('a dungeon with no trap stands no traps part', () => {
  const actions = new ActionSystem(new Collider(() => -Infinity));
  actions.addRelay(0, 1, action(ACTION_FLAGS.Activate), null);
  assert.equal(trapsPart({ plan: {}, ctx: { api: { actions } } }), null);
  assert.equal(trapsPart({ plan: {}, ctx: { api: {} } }), null);
});

test('fair traps: the Features row, the Settings place, the engine runs the part and the hosts route its keys', () => {
  const f = FEATURES.find((x) => x.id === 'dungeon-traps');
  assert.deepEqual(f.kinds, ['enhanced']);
  assert.deepEqual({ ...f.control }, { store: 'prefs', key: TRAP_PREF, initial: true, online: true });
  assert.match(rd('src/ui/settings/settingsMap.js'), /'feat:dungeon-way-out',\s*'feat:dungeon-traps'/);
  assert.match(rd('src/scenes/dungeon/dungeonParts.js'), /DUNGEON_ENGINE_PARTS = Object\.freeze\(\[[^\]]*\btrapsPart\b/);
  for (const h of ['src/scenes/worldModes.js', 'src/scenes/dungeon.js']) assert.match(rd(h), /key\.startsWith\('aurum:'\) \|\| key\.startsWith\('engine:'\)/, h);
  const dc = rd('src/scenes/dungeonContext.js');
  assert.match(dc, /if \(kind === 'engine'\) return dungeonEngine\.press\(key, mode\);/);
  assert.match(dc, /if \(kind === 'engine'\) return dungeonEngine\.contents\(key\);/);
  assert.match(rd('src/world/actionSystem.js'), /_runEffect\(o\) \{\n\s+if \(this\.effectGate && !this\.effectGate\(o\)\) return;/);
});
