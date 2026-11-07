// PVE-CAST (hotfix 2026-11-07): a player's damage spell at a foe lands at most PVE_CAST_PER_SKILL a point of the school's
// live value (gear counted) before its power - the spell maker's 100 + 100 a level no longer rolls past the weapons.
// Offline, a foe's spell and any player target keep their own laws. Pinned by execution through the real applySpell.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { applySpell } from '../../src/systems/effects.js';
import { SKILLS } from '../../src/systems/skills.js';
import { pveCastHold, PVE_CAST_PER_SKILL } from '../../src/systems/spell/spellPower.js';

const BOLT = Object.freeze({
  name: 'Big Bolt', index: -1, custom: true, element: 0, rangeType: 2,
  effects: [{ type: 4, subType: 0, durationBase: 1, durationMod: 1, durationPerLevel: 1, chanceBase: 1, chanceMod: 1,
    chancePerLevel: 1, magnitudeBaseLow: 100, magnitudeBaseHigh: 100, magnitudeLevelBase: 100, magnitudeLevelHigh: 100,
    magnitudePerLevel: 1 }],
});
const player = (destruction, gear = 0) => {
  const skills = Array(35).fill(50);
  skills[SKILLS.Destruction] = destruction;
  return { isPlayer: true, _online: true, level: 45, masteredSkills: [SKILLS.Destruction], skills,
    stats: { strength: 50, intelligence: 50, willpower: 50, agility: 50, endurance: 50, personality: 50, speed: 50, luck: 50 },
    _mods: { skills: { [SKILLS.Destruction]: gear }, stats: {} }, activeEffects: [] };
};
const foe = () => ({ isPlayer: false, level: 40, careerIndex: -1, health: 1e9, maxHealth: 1e9, activeEffects: [],
  skills: Array(35).fill(50),
  stats: { strength: 50, intelligence: 50, willpower: 0, agility: 50, endurance: 50, personality: 50, speed: 50, luck: 0 } });
const zero = () => 0.999; // every roll high: no save, top of each range
const land = (caster, target, online) => {
  const was = globalThis.location;
  globalThis.location = { search: online ? '?online=1' : '', href: online ? 'http://x/?online=1' : 'http://x/' };
  try {
    let got = 0;
    applySpell(BOLT, 45, target, { hurt: (v) => { got += v; } }, zero, { entity: caster }, {});
    return got;
  } finally {
    globalThis.location = was;
  }
};

test('PVE-CAST: online, my spell at a foe holds to 1.5 a point of live Destruction', () => {
  const c = player(100);
  assert.equal(pveCastHold(c, foe(), { online: true }), PVE_CAST_PER_SKILL * 100);
  assert.equal(land(c, foe(), true), 150); // 100 + 100 x 45 = 4,600 rolled, held to 150 (no potency under 100)
});

test('PVE-CAST: gear on Destruction raises the hold', () => {
  const bare = land(player(100), foe(), true);
  const geared = land(player(100, 100), foe(), true);
  assert.equal(geared, 300);
  assert.ok(geared > bare);
});

test('PVE-CAST: a spell under the hold is untouched', () => {
  const small = { ...BOLT, effects: [{ ...BOLT.effects[0], magnitudeBaseLow: 10, magnitudeBaseHigh: 10, magnitudeLevelBase: 1, magnitudeLevelHigh: 1 }] };
  const c = player(100);
  const was = globalThis.location;
  globalThis.location = { search: '?online=1', href: 'http://x/?online=1' };
  let got = 0;
  try { applySpell(small, 45, foe(), { hurt: (v) => { got += v; } }, zero, { entity: c }, {}); } finally { globalThis.location = was; }
  assert.equal(got, 55);
});

test('PVE-CAST: offline, at a player, and a foe casting all keep their old size', () => {
  const c = player(100);
  assert.equal(pveCastHold(c, foe(), { online: false }), Infinity);
  assert.equal(pveCastHold(c, { isPlayer: true }, { online: true }), Infinity);
  assert.equal(pveCastHold({ isPlayer: false }, foe(), { online: true }), Infinity);
  assert.equal(land(c, foe(), false), 4600);
});
