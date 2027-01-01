// What the page sends of a blow or a spell between foes when the server holds the foe it meets (scenes/gsFoeCasts.js):
// a held caster's area this page leads goes up once a blast, as the spell and every held foe it met; one turned back
// off this player's ward as `rf`; a companion's swing, shaft or spell as an `ally` ask. Each frame reads on the server.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createGsFoeCasts, landTransferGain, ownCompanion, COMPANION_ASKED_MS } from '../../src/scenes/gsFoeCasts.js';
import { readGsFoeCast, readGsAllyBlow, GS_FOE_CAST_ON_MAX } from '../../src/net/gsWire.js';
import { hearEnemyAttacks } from '../enemyAttacks.mjs';

const FIRE_STORM = { index: 25, rangeType: 3 };
const FIREBALL = { index: 14, rangeType: 4 };
const LIGHTNING = { index: 31, rangeType: 2 };
const SILENCE = { index: 23, rangeType: 1 };
const rig = (doors = {}) => {
  const sent = [];
  const later = [];
  let clock = 0;
  const casts = createGsFoeCasts({
    send: (f) => sent.push(f) > 0,
    held: (f) => f._gs != null,
    inRoom: (p) => [p[0] - 100, p[1], p[2] - 200],
    now: () => clock,
    queue: (fn) => later.push(fn),
    ...doors,
  });
  const flush = () => later.splice(0).forEach((fn) => fn());
  return { sent, casts, flush, wait: (ms) => (clock += ms) };
};
const foe = (i, more = {}) => ({ _gs: i, ai: { feet: [110, 0, 210] }, ...more });
const hand = (more = {}) => ({ companion: {}, seq: 2, mobileType: 144, ai: { feet: [101.234, 0.5, 202] }, ...more });

test('foe casts: my held caster’s blast goes up once, with every held foe it met; another’s, an unheld foe’s, a custom spell’s, the page lands', () => {
  const { sent, casts, flush } = rig();
  const shaman = foe(3, { _gsOwn: true });
  assert.equal(casts.spell(shaman, foe(5), FIRE_STORM), true);
  assert.equal(casts.spell(shaman, foe(6), FIRE_STORM), true);
  assert.equal(casts.spell(shaman, foe(5), FIRE_STORM), true, 'a foe met twice is named once');
  assert.equal(sent.length, 0, 'nothing until the blast has met them all');
  flush();
  assert.deepEqual(sent, [{ t: 'fcast', i: 3, sp: 25, on: [5, 6] }]);
  assert.ok(readGsFoeCast(sent[0]));
  assert.equal(casts.spell(foe(4), foe(5), FIRE_STORM), false, 'a caster another page leads');
  assert.equal(casts.spell(shaman, { ai: {} }, FIRE_STORM), false, 'a foe the server does not hold');
  assert.equal(casts.spell(shaman, foe(5), { ...FIRE_STORM, custom: true }), false, 'a spell of no stock place');
  assert.equal(casts.spell(shaman, shaman, FIRE_STORM), false, 'its own cast on itself');
  assert.equal(casts.spell(foe(3, { _gsOwn: true, dead: true }), foe(5), FIRE_STORM), false);
  flush();
  assert.equal(sent.length, 1);
  // a blast that meets more held foes than the wire names keeps the first
  for (let i = 0; i < GS_FOE_CAST_ON_MAX + 4; i++) casts.spell(shaman, foe(10 + i), FIRE_STORM);
  flush();
  assert.equal(sent[1].on.length, GS_FOE_CAST_ON_MAX);
  assert.ok(readGsFoeCast(sent[1]));
});

test('foe casts: my held caster’s spell turned back off my ward goes up as rf; one I do not lead is not mine to tell', () => {
  const { sent, casts } = rig();
  assert.equal(casts.leads(foe(3, { _gsOwn: true })), true);
  assert.equal(casts.leads(foe(3)), false);
  assert.equal(casts.turned(foe(3, { _gsOwn: true }), FIRE_STORM), true);
  assert.equal(casts.turned(foe(4), FIRE_STORM), false);
  assert.deepEqual(sent, [{ t: 'fcast', i: 3, sp: 25, on: [], rf: 1 }]);
  assert.ok(readGsFoeCast(sent[0])?.rf);
});

test('foe casts: my companion’s spell, swing and shaft at a held foe go up as ally asks from where it stands; its swing’s own number goes nowhere a while', () => {
  const { sent, casts, wait } = rig();
  const c = hand();
  const f = foe(8);
  assert.equal(ownCompanion(c), true);
  assert.equal(ownCompanion(hand({ puppet: true })), false, 'a mate’s companion is its own page’s');
  assert.equal(casts.spell(c, f, FIRE_STORM), true);
  assert.equal(casts.companion(c, f), true);
  assert.equal(casts.companion(c, f, true), true);
  assert.deepEqual(sent, [
    { t: 'ally', i: 8, xs: 1, n: 2, m: 144, f: [1.23, 0.5, 2], sp: 25 },
    { t: 'ally', i: 8, xs: 1, n: 2, m: 144, f: [1.23, 0.5, 2] },
    { t: 'ally', i: 8, xs: 1, n: 2, m: 144, f: [1.23, 0.5, 2], sh: 1 },
  ]);
  for (const frame of sent) assert.ok(readGsAllyBlow(frame), JSON.stringify(frame));
  casts.companion(hand({ revenantCompanion: 'riser' }), f);
  assert.equal(readGsAllyBlow(sent.at(-1)).rv, 'riser', 'a sworn revenant by its record');
  assert.equal(casts.asked(c, f), true);
  assert.equal(casts.asked(c, foe(9)), false, 'another foe');
  wait(COMPANION_ASKED_MS + 1);
  assert.equal(casts.asked(c, f), false);
  assert.equal(casts.companion(hand({ seq: null }), f), false, 'a companion with no number cannot be named');
  assert.equal(casts.companion(c, { ai: {} }), false, 'a foe the server does not hold');
});

test('foe casts: my companion’s spell at a foe the server runs itself goes up by the room’s number for it, a layout foe’s and an encounter’s, and the page lands none of it', () => {
  const layout = { ai: { feet: [110, 0, 210] } };
  const encounter = { ai: { feet: [111, 0, 210] } };
  const numbers = new Map([[layout, { i: 0, xs: false }], [encounter, { i: 41, xs: true }]]);
  const { sent, casts, flush } = rig({ serverFoe: (f) => numbers.get(f) ?? null });
  const shaman = hand({ mobileType: 21, revenantCompanion: 'hexer' });
  for (const spell of [FIRE_STORM, LIGHTNING, SILENCE, FIREBALL]) {
    assert.equal(casts.spell(shaman, layout, spell), true);
    assert.equal(casts.spell(shaman, encounter, spell), true);
  }
  assert.deepEqual(sent.slice(0, 2), [
    { t: 'ally', i: 0, n: 2, m: 21, f: [1.23, 0.5, 2], rv: 'hexer', sp: 25 },
    { t: 'ally', i: 41, xs: 1, n: 2, m: 21, f: [1.23, 0.5, 2], rv: 'hexer', sp: 25 },
  ]);
  assert.deepEqual(sent.map((frame) => readGsAllyBlow(frame)?.sp), [25, 25, 31, 31, 23, 23, 14, 14], 'each a frame the server reads');
  // a foe of nobody's the server runs, a mate's companion, a held foe of mine, and a foe that fell on the way
  assert.equal(casts.spell(shaman, { ai: {} }, LIGHTNING), false);
  assert.equal(casts.spell(hand({ puppet: true }), layout, LIGHTNING), false);
  assert.equal(casts.spell(foe(3, { _gsOwn: true }), layout, FIRE_STORM), false, 'the server takes no held foe’s cast at a foe of its own');
  assert.equal(casts.spell(shaman, Object.assign(layout, { dead: true }), LIGHTNING), false);
  flush();
  assert.equal(sent.length, 8);
});

test('foe casts: a companion its pool never numbered is numbered as it first strikes, and one no pool can number is not named', () => {
  const { sent, casts } = rig({ numberOf: (c) => (c.stray ? null : (c._ownSeq ??= 9)) });
  const fresh = hand({ seq: undefined });
  assert.equal(casts.spell(fresh, foe(8), LIGHTNING), true);
  assert.equal(casts.companion(fresh, foe(8)), true);
  assert.deepEqual(sent.map((frame) => frame.n), [9, 9]);
  assert.equal(casts.companion(hand({ seq: undefined, stray: true }), foe(8)), false);
  assert.equal(sent.length, 2);
});

test('foe casts: my held foe’s spell at one foe is its page’s to tell, since the server takes its areas alone', () => {
  const { sent, casts, flush } = rig();
  const shaman = foe(3, { _gsOwn: true });
  for (const spell of [LIGHTNING, SILENCE]) assert.equal(casts.spell(shaman, foe(5), spell), false);
  assert.equal(casts.spell(shaman, foe(5), FIREBALL), true, 'an area at range is one');
  flush();
  assert.deepEqual(sent, [{ t: 'fcast', i: 3, sp: 14, on: [5] }]);
});

test('foe casts: of a companion’s Transfer spell the server lands, the page gives the companion what it drew and takes nothing of the foe', () => {
  const gained = [];
  const sinks = { heal: (n) => gained.push(['health', n]), restoreFatigue: (n) => gained.push(['fatigue', n]) };
  const caster = { entity: { level: 5, isPlayer: false, stats: {}, skills: {}, activeEffects: [] }, sinks };
  const struck = { level: 1, health: 40, maxHealth: 40, stats: { willpower: 0 }, skills: {}, career: {}, activeEffects: [] };
  const drawn = { chanceBase: 100, chanceMod: 0, chancePerLevel: 1, magnitudeBaseLow: 6, magnitudeBaseHigh: 6, magnitudeLevelBase: 0, magnitudeLevelHigh: 0, magnitudePerLevel: 1 };
  const touch = (...kinds) => ({ index: 52, element: 4, rangeType: 1, effects: kinds.map(([type, subType]) => ({ type, subType, ...drawn })) });
  // a roll that saves against nothing
  const rolls = () => 0.99;
  landTransferGain(touch([11, 8]), 5, struck, caster, rolls);
  landTransferGain(touch([11, 9], [4, 0]), 5, struck, caster, rolls);
  assert.deepEqual(gained, [['health', 6], ['fatigue', 6 * 64]]);
  landTransferGain(touch([4, 0]), 5, struck, caster, rolls);
  assert.equal(gained.length, 2, 'a plain harm gives nothing back');
  assert.deepEqual([struck.health, struck.activeEffects], [40, []], 'and nothing is written on the foe');
});

test('foe casts: the cast engine lands nothing of a spell the door takes, and a power’s own blow through the player door is named as one', async () => {
  const { clientRig } = await import('../server/spellRoom.mjs');
  const { setServedFoeCasts } = await import('../../src/systems/servedCasts.js');
  const { playerDoor } = await import('../../src/systems/playerDoor.js');
  const { toldCause } = await import('../../src/scenes/gsToldHost.js');
  const { magic, puppet, hurt, touch } = clientRig({ live: () => false });
  const storm = { ...touch, ...FIRE_STORM, name: 'Fire Storm' };
  const shaman = { entity: { level: 5, isPlayer: false, activeEffects: [] }, ai: { feet: [0, 0, 0] } };
  const asked = [];
  setServedFoeCasts({ spell: (c, t, sp) => asked.push([c, t, sp.index]) > 0, leads: () => false, turned: () => false });
  try {
    assert.equal(magic.applySpellToFoe(storm, 5, puppet, { entity: shaman.entity, foe: shaman }), null);
    assert.deepEqual([asked, hurt], [[[shaman, puppet, 25]], []], 'asked of the door, landed nowhere');
    setServedFoeCasts({ spell: () => false, leads: () => false, turned: () => false });
    magic.applySpellToFoe(storm, 5, puppet, { entity: shaman.entity, foe: shaman });
    assert.ok(hurt.length > 0, 'a spell the door does not take lands here');
  } finally {
    setServedFoeCasts(null);
  }
  magic.update(0, [0, 0, 0]);
  hurt.length = 0;
  playerDoor().hurtFoe(puppet, 5);
  assert.deepEqual([hurt, toldCause(puppet)], [[5], 'power']);
});

test('foe casts: my held caster’s spell my Spell Absorption drank goes up once with the held foes its area met, as ab', () => {
  const { sent, casts, flush } = rig();
  const shaman = foe(3, { _gsOwn: true });
  assert.equal(casts.absorbed(shaman, FIRE_STORM), true);
  assert.equal(casts.spell(shaman, foe(5), FIRE_STORM), true);
  flush();
  assert.deepEqual(sent, [{ t: 'fcast', i: 3, sp: 25, on: [5], ab: 1 }]);
  assert.equal(readGsFoeCast(sent[0])?.ab, true);
  casts.spell(shaman, foe(6), FIRE_STORM);
  casts.absorbed(shaman, FIRE_STORM);
  casts.absorbed(shaman, FIRE_STORM);
  flush();
  assert.deepEqual(sent[1], { t: 'fcast', i: 3, sp: 25, on: [6], ab: 1 }, 'drunk after its area met a foe, still one cast');
  assert.equal(casts.absorbed(foe(4), FIRE_STORM), false, 'a caster another page leads');
  assert.equal(casts.absorbed(shaman, { ...FIRE_STORM, custom: true }), false, 'a spell of no stock place');
  flush();
  assert.equal(sent.length, 2);
});

test('foe casts: the cast engine tells the door of my own held caster’s spell my Spell Absorption drank, and of no other', async () => {
  const { clientRig } = await import('../server/spellRoom.mjs');
  const { setServedFoeCasts } = await import('../../src/systems/servedCasts.js');
  const { SPELL_ABSORPTION } = await import('../../src/systems/absorption.js');
  // a roll under the career's absorb chance (absorption.js CAREER_ABSORB_CHANCE)
  const { magic, player, touch } = clientRig({ live: () => false, roll: 0.01 });
  const storm = { ...touch, ...FIRE_STORM, name: 'Fire Storm' };
  const shaman = { _gs: 3, _gsOwn: true, entity: { level: 5, isPlayer: false, activeEffects: [], skills: new Array(40).fill(30), stats: {} }, ai: { feet: [0, 0, 0] } };
  const drunk = [];
  let mine = true;
  setServedFoeCasts({ spell: () => false, leads: () => mine, turned: () => false, absorbed: (c, sp) => drunk.push([c, sp.index]) > 0 });
  try {
    player.career = { spellAbsorptionFlags: SPELL_ABSORPTION.Always };
    player.magicka = 20;
    magic.strikePlayerFrom(storm, 5, shaman);
    assert.ok(player.magicka > 20, 'the page drank it');
    assert.deepEqual(drunk, [[shaman, 25]]);
    mine = false;
    player.magicka = 20;
    magic.strikePlayerFrom(storm, 5, shaman);
    assert.equal(drunk.length, 1, 'a caster I do not lead is not mine to tell');
    mine = true;
    player.career = {};
    magic.strikePlayerFrom(storm, 5, shaman);
    assert.equal(drunk.length, 1, 'a spell not drunk says nothing');
  } finally {
    setServedFoeCasts(null);
  }
});

test('foe casts: a foe’s spell on me is told as an attack, landed or saved against; its later rounds, my own spell and a trap’s are not', async (t) => {
  const { clientRig } = await import('../server/spellRoom.mjs');
  const { tickActiveEffects } = await import('../../src/systems/effects.js');
  const attacks = hearEnemyAttacks(t);
  const shaman = { entity: { level: 5, isPlayer: false, activeEffects: [] }, ai: { feet: [0, 0, 0] } };
  const lands = clientRig({ live: () => false });
  const [blast] = lands.touch.effects;
  const rot = { ...lands.touch, effects: [{ ...blast, type: 1, subType: 0, durationBase: 5 }] };
  lands.magic.strikePlayerFrom(rot, 5, shaman);
  assert.equal(attacks.count, 1);
  const taken = lands.took.length;
  tickActiveEffects(lands.player, { hurt: (n) => lands.took.push(['health', n]) }, () => 0.99);
  assert.ok(lands.took.length > taken, 'a later round took health');
  assert.equal(attacks.count, 1, 'and is no new attack');
  lands.magic.applySpellToPlayer(lands.touch, 5, null);
  lands.magic.applySpellToPlayer(lands.touch, 5, { entity: lands.player, sinks: {} });
  assert.equal(attacks.count, 1, 'a trap\'s and my own');
  const saved = clientRig({ live: () => false, roll: 0 });
  saved.magic.strikePlayerFrom(saved.touch, 5, shaman);
  assert.deepEqual([saved.took, attacks.count], [[], 2], `saved against: ${saved.lines.join(' | ')}`);
});
