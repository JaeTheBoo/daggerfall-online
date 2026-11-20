// The misc group of dfo-trades: the lockpick, the Witches' Festival and the Battle Pass with its season, the real JS
// run over many inputs and scripted scenarios. Cases are [name, args, answer]; numbers JSON cannot hold are tagged
// ("#num:NaN", "#num:Infinity", "#num:-Infinity", "#num:-0"). The season's map scans are made up here, so no ARENA2
// data is read and nothing of the game's files lands in the fixtures.
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';

import * as law from '../../../src/systems/lockpick/lockpickLaw.js';
import { createLockpickAct } from '../../../src/systems/lockpick/lockpickAct.js';
import * as lpItem from '../../../src/systems/lockpick/lockpickItem.js';
import { LOCKPICK_LAW_ROW } from '../../../src/systems/lockpick/lockpickRow.js';
import { onLockOpened } from '../../../src/systems/lockpick/lockpickHeard.js';
import { createLockpickHost, OPEN_HOLD_MS } from '../../../src/scenes/lockpickHost.js';
import {
  ActionSystem,
  interiorLockpickingChance,
  exteriorLockpickingChance,
  lookAtLockText,
} from '../../../src/world/actionSystem.js';
import { ENEMY_BASICS } from '../../../src/characters/enemy/enemyBasics.js';

import festival from './misc/festival.mjs';
import pass from './misc/pass.mjs';

/** A number JSON can hold, or its tag. */
export const tag = (x) =>
  typeof x !== 'number'
    ? x
    : Number.isNaN(x)
      ? '#num:NaN'
      : x === Infinity
        ? '#num:Infinity'
        : x === -Infinity
          ? '#num:-Infinity'
          : Object.is(x, -0)
            ? '#num:-0'
            : x;
/** A value with every number in it tagged, as JSON would keep it otherwise (undefined fields dropped). */
export const tagged = (v) =>
  typeof v === 'number'
    ? tag(v)
    : Array.isArray(v)
      ? v.map(tagged)
      : v && typeof v === 'object'
        ? Object.fromEntries(Object.entries(v).filter(([, x]) => x !== undefined).map(([k, x]) => [k, tagged(x)]))
        : v === undefined
          ? null
          : v;
/** A seeded stream for the scenarios (mulberry32), its draws kept so the Rust side replays the same ones. */
export function recorded(seed) {
  let a = seed >>> 0;
  const draws = [];
  const next = () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    const v = ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    draws.push(v);
    return v;
  };
  return { next, draws };
}
/** A fixture writer: `add(name, args, answer)`, `save(file)`. */
export function cases(outDir) {
  let list = [];
  return {
    add: (name, args, answer) => list.push([name, tagged(args), tagged(answer)]),
    save(file) {
      writeFileSync(join(outDir, file), JSON.stringify(list));
      list = [];
    },
  };
}

// ═══ THE LOCKPICK ═══════════════════════════════════════════════════════════════════════════════════════════════════
function lockpickLaw(outDir) {
  const { add, save } = cases(outDir);
  const nums = [-5, -0.5, 0, 0.5, 1, 2, 3, 3.99, 4, 7, 8, 11, 13, 14, 15, 16, 19, 20, 24, 30, 100, NaN, Infinity, -Infinity];
  for (const x of nums) {
    add('pinsFor', [x], law.pinsFor(x));
    add('spoolsFor', [x], law.spoolsFor(x));
    add('slipBreakChance', [x], law.slipBreakChance(x));
    add('lockBand', [x], law.lockBand(x));
    add('sensesBinding', [x], law.sensesBinding(x));
  }
  for (const a of [0, 25, 39, 39.5, 40, 59, 60, 79, 79.5, 80, 120]) add('lockBand', [a], law.lockBand(a));
  for (const s of [0, 49, 49.9, 50, 51, 100]) add('sensesBinding', [s], law.sensesBinding(s));
  const chances = [-10, 0, 4, 5, 5.5, 17, 33.3, 50, 72, 94.9, 95, 96, 200, NaN, Infinity, -Infinity];
  for (const c of chances) {
    add('slipBreakChance', [c], law.slipBreakChance(c));
    for (const b of [1, 0.85, 1.15, 1.3, 0, -1, NaN, 2.5]) add('setWindowS', [c, b], law.setWindowS(c, b));
    for (const r of [0, 0.049, 0.05, 0.3, 0.5, 0.949, 0.95, 0.9999, 1, NaN])
      for (const ext of [false, true]) add('autoOpens', [c, r, ext], law.autoOpens(c, r, ext));
  }
  const keys = ['', 'a', 'dungeon:12', 'Daggerfall:door:7', 'wayrest/inn:chest:3', 'é', 'ünïcödé:κλειδί', '\u{1F511}lock', 'x'.repeat(80)];
  for (const k of keys) add('lockSeed', [k], law.lockSeed(k));
  for (let n = -1; n <= 8; n++)
    for (const seed of [0, 1, 0x811c9dc5, 123456789, 4294967295, ...keys.map(law.lockSeed)]) {
      add('bindingOrder', [n, seed], law.bindingOrder(n, seed));
      for (const sp of [0, 1, 2, 5]) add('spoolPins', [n, sp, seed], law.spoolPins(n, sp, seed));
    }
  add('LOCKPICK_ACT', [], law.LOCKPICK_ACT);
  save('lockpick_law.json');
}

/** The tumblers driven frame by frame: a hand that mostly presses at the hang, sometimes not, with ticks, moves, aims,
 *  the Auto attempt and a walk-off - every answer and every pin after each step. */
function lockpickActs(outDir) {
  const out = [];
  const pick = recorded(0xc0ffee);
  const configs = [];
  for (let i = 0; i < 22; i++) {
    const lock = [1, 3, 5, 8, 11, 14, 17, 19][i % 8];
    configs.push({
      lock,
      chance: [5, 20, 47.5, 80, 95][i % 5],
      seed: law.lockSeed(`lock-${i}`),
      band: [1, 0.85, 1.3, 1.15][i % 4],
      skill: [10, 60][i % 2],
      exterior: i % 3 === 0,
    });
  }
  for (const [si, cfg] of configs.entries()) {
    const rng = recorded(1000 + si);
    const act = createLockpickAct({ ...cfg, rng: rng.next });
    const ops = [];
    const snap = () => {
      const s = act.state;
      return {
        pos: s.pos,
        next: s.next,
        open: s.open,
        done: s.done,
        broken: s.broken,
        slips: s.slips,
        sets: s.sets,
        last: s.last,
        lastPin: s.lastPin,
        binding: act.binding,
        pins: s.pins.map((p) => [p.phase, tag(p.t), tag(p.y), tag(p.rise), p.falseSet]),
      };
    };
    const head = {
      n: act.state.n,
      order: act.state.order,
      spool: act.state.pins.map((p) => p.spool),
      window: act.state.window,
      breakChance: act.state.breakChance,
      sense: act.state.sense,
    };
    for (let k = 0; k < 160; k++) {
      const r = pick.next();
      const s = act.state;
      const b = act.binding;
      let op;
      if (k === 150 && si % 4 === 0) op = ['cancel'];
      else if (r < 0.04) op = ['auto'];
      else if (r < 0.1) op = ['move', [1, -1, 0, 2.5, -7, NaN][Math.floor(pick.next() * 6)]];
      else if (r < 0.14) op = ['aim', [0, 1, 2, 5, -1, 1.5, 6, NaN][Math.floor(pick.next() * 8)]];
      else if (r < 0.2) op = ['tick', [0.25, 0.4, -0.1, NaN, 0][Math.floor(pick.next() * 5)]];
      else if (r < 0.62) op = ['tick', 1 / 60];
      else if (b >= 0 && s.pos !== b && r < 0.7) op = ['aim', b];
      else if (b >= 0 && s.pins[b].phase === 'hang' && r < 0.95) op = ['press'];
      else if (b >= 0 && s.pins[b].phase === 'rest' && s.pos === b) op = ['press'];
      else op = r < 0.8 ? ['press'] : ['tick', 1 / 30];
      let answer;
      if (op[0] === 'tick') answer = act.tick(op[1]) === act.state;
      else if (op[0] === 'move') answer = act.move(op[1]);
      else if (op[0] === 'aim') answer = act.aim(op[1]);
      else if (op[0] === 'press') answer = act.press();
      else if (op[0] === 'auto') answer = act.auto();
      else answer = act.cancel() === act.state;
      ops.push([tagged(op), tagged(answer), snap()]);
    }
    out.push({ cfg, head: tagged(head), draws: rng.draws, ops, report: act.report() });
  }
  writeFileSync(join(outDir, 'lockpick_act.json'), JSON.stringify(out));
}

function lockpickItems(outDir) {
  const { add, save } = cases(outDir);
  const pick = (n) => lpItem.lockpicks(n);
  for (const n of [undefined, 0, 1, 3, 2.7, -4, NaN, 25, '5']) add('lockpicks', [n ?? null], pick(n));
  const other = { group: 'UselessItems2', templateIndex: 585, stackCount: 4 };
  const packs = [
    [],
    [pick(3)],
    [pick(3), other, pick(1)],
    [{ ...pick(1), stackCount: 0 }, { ...pick(1), stackCount: 2.9 }, { ...pick(1), stackCount: undefined }],
    [{ group: 'Weapons', templateIndex: 584 }, { templateIndex: 584, group: 'UselessItems2', stackCount: '7' }],
    [{ ...pick(30) }],
  ];
  for (const p of packs) {
    add('lockpickCount', [p], lpItem.lockpickCount(p));
    add('isLockpick', [p[0] ?? null], lpItem.isLockpick(p[0]));
    const e = structuredClone(p);
    add('ensureEndlessLockpicks', [p], lpItem.ensureEndlessLockpicks(e));
    for (const took of [0, 1, 7, 30, -2, NaN]) {
      const r = structuredClone(p);
      const changed = lpItem.restockLockpicks(r, took);
      add('restockLockpicks', [p, took], [changed, r]);
    }
  }
  add('lockpickCount', [null], lpItem.lockpickCount(null));
  const careers = [
    null,
    {},
    { primarySkills: [13] },
    { majorSkills: [1, 2], minorSkills: [9, 13] },
    { primarySkills: [1], majorSkills: 'x', minorSkills: [2] },
  ];
  for (const c of careers)
    for (const gift of [undefined, 0, 1, 2, 0.5]) {
      const ent = { career: c, items: c ? [other] : undefined, lockpickGift: gift };
      add('careerPicksLocks', [ent], lpItem.careerPicksLocks(ent));
      const g = structuredClone(ent);
      const got = lpItem.giveLockpickGift(g);
      add('giveLockpickGift', [ent], [got, g]);
    }
  add('giveLockpickGift', [null], [lpItem.giveLockpickGift(null), null]);
  for (const t of [135, 138, 136, 133, 137, 139, 134, 146, 15])
    for (let s = 0; s < 6; s++) {
      const rolls = recorded(t * 31 + s);
      const items = [other];
      const n = lpItem.rogueLockpicks(items, ENEMY_BASICS[t], rolls.next);
      add('rogueLockpicks', [t, rolls.draws], [n, items]);
    }
  add('constants', [], {
    template: lpItem.LOCKPICK_TEMPLATE,
    row: LOCKPICK_LAW_ROW,
    fullRow: lpItem.LOCKPICK_ROW,
    endless: lpItem.ENDLESS_LOCKPICK_STACK,
    kit: lpItem.LOCKPICK_KIT,
    gift: lpItem.LOCKPICK_GIFT,
    rogues: lpItem.ROGUE_LOCKPICKS,
    card: lpItem.LOCKPICK_TEXT.card(),
    use: lpItem.LOCKPICK_TEXT.use(),
    openHoldMs: OPEN_HOLD_MS,
  });
  save('lockpick_item.json');
}

/** The rule parts of world/actionSystem.js's lockpicking and scenes/lockpickHost.js. */
function lockpickHost(outDir) {
  const { add, save } = cases(outDir);
  for (const level of [1, 5, 12, 30])
    for (const lock of [0, 1, 4, 9, 15, 19, 20, 25])
      for (const skill of [0, 5, 22, 40, 47, 63, 80, 100, 140]) {
        add('interiorLockpickingChance', [level, lock, skill], interiorLockpickingChance(level, lock, skill));
        add('exteriorLockpickingChance', [lock, skill], exteriorLockpickingChance(lock, skill));
        add('lookAtLockText', [lock, level, skill], lookAtLockText(lock, level, skill));
      }
  for (const x of [NaN, Infinity, -Infinity]) {
    add('interiorLockpickingChance', [1, x, 10], interiorLockpickingChance(1, x, 10));
    add('exteriorLockpickingChance', [x, 10], exteriorLockpickingChance(x, 10));
  }
  // AttemptLockpicking on a door, its graph's hooks recorded
  const proto = ActionSystem.prototype;
  for (const state of ['start', 'end', 'forward', 'reverse'])
    for (const lock of [0, 3, 19, 20, 30])
      for (const failed of [0, 22, 40])
        for (const hooked of [false, true])
          for (const roll of [0, 0.3, 0.6, 0.99]) {
            const calls = [];
            const fake = {
              _changed: (fn) => fn(),
              _lockpickSkill: () => 22,
              _playerLevel: () => 6,
              _rolls: () => roll,
              onLockpickAttempt: hooked ? (o) => calls.push(['attempt', o.key]) : null,
              onLockpickTally: () => calls.push(['tally']),
              onLockpickResult: (o, ok) => calls.push(['result', ok]),
              toggleDoor: (o, b) => calls.push(['toggle', b]),
            };
            const o = { key: 7, state, currentLockValue: lock, failedSkillLevel: failed };
            const r = proto.attemptLockpicking.call(fake, o);
            add('attemptLockpicking', [state, lock, failed, hooked, roll], [
              r,
              calls,
              { currentLockValue: o.currentLockValue, failedSkillLevel: o.failedSkillLevel },
            ]);
            const calls2 = [];
            const o2 = { key: 7, state, currentLockValue: lock };
            const r2 = proto.lockpicked.call({ _changed: (fn) => fn(), toggleDoor: (o, b) => calls2.push(['toggle', b]) }, o2);
            add('lockpicked', [state, lock], [r2, calls2, o2.currentLockValue]);
          }
  // the host: a fake overlay drives its answers; every door it calls is recorded
  const heard = [];
  onLockOpened((o) => heard.push(o));
  const scripts = [
    ['open'],
    ['break', 'open'],
    ['break', 'break', 'break'],
    ['lift', 'set', 'slip', 'break', 'open'],
    ['break', 'open', 'close-other'],
    ['close-self-early'],
    ['open', 'dead'],
    ['open', 'dispose'],
  ];
  for (const [si, script] of scripts.entries())
    for (const picks of [0, 1, 2, 5])
      for (const kind of ['begin', 'frontDoor', 'inside', 'wire']) {
        const log = [];
        const player = {
          items: picks ? [lpItem.lockpicks(picks)] : [],
          level: 4,
          health: 50,
          skills: { 13: 31 },
          skillUses: { 13: 0 },
          stats: { agility: 63 },
          career: {},
        };
        let ov = null;
        const host = createLockpickHost({
          mount: () => log.push(['mount']),
          line: (l) => log.push(['line', l]),
          player,
          say: (l) => log.push(['say', l]),
          audio: { playOneShot: (s, v) => log.push(['sound', s, v]) },
          changed: () => log.push(['changed']),
          gentle: () => false,
          reduced: () => false,
          rolls: () => 0.5,
          overlay: (deps) => {
            ov = {
              done: false,
              deps,
              out: () => log.push(['out']),
              shut: () => log.push(['shut']),
              dispose: () => log.push(['dispose']),
            };
            log.push(['overlay', deps.what, deps.seed, deps.skill, deps.difficulty, deps.picks()]);
            return ov;
          },
        });
        const key = `door-${si}`;
        const onOpen = () => log.push(['onOpen']);
        const actions = { lockpicked: () => (log.push(['lockpicked']), true), onLockpickResult: si % 2 ? null : (o, ok) => log.push(['result', ok]) };
        const start = () =>
          kind === 'begin'
            ? host.begin({ lock: 7, chance: 40, key, onOpen })
            : kind === 'frontDoor'
              ? host.frontDoor({ lock: 4, skill: 50, key, enter: () => log.push(['enter']) })
              : kind === 'inside'
                ? host.inside({ lock: 9, key, what: 'the chest', onOpen })
                : (host.wire(actions, 'crypt'), actions.onLockpickAttempt({ currentLockValue: 6, key: 3 }));
        log.push(['begun', start()]);
        log.push(['busy', host.busy]);
        if (ov) log.push(['again', start()]);
        for (const a of script) {
          const n0 = heard.length;
          if (!ov) break;
          if (a === 'close-other') ov.deps.onClose(false);
          else if (a === 'close-self-early') ov.deps.onClose(true);
          else if (a === 'dead') {
            player.health = 0;
            ov.deps.onClose(true);
          } else if (a === 'dispose') {
            host.dispose();
            ov.deps.onClose(true);
          } else {
            ov.deps.onAnswer(a);
            if (a === 'open') ov.deps.onClose(true);
          }
          log.push(['step', a, lpItem.lockpickCount(player.items), player.skillUses[13], player.thievesGuildRequirementTally ?? 0, heard.slice(n0), host.busy]);
        }
        add('host', [kind, script, picks], log.filter((e) => !(e[0] === 'sound' && typeof e[1] === 'string')));
      }
  save('lockpick_host.json');
}

export default async function (outDir) {
  lockpickLaw(outDir);
  lockpickActs(outDir);
  lockpickItems(outDir);
  lockpickHost(outDir);
  await festival(outDir);
  await pass(outDir);
}
