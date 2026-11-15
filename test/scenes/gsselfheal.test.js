// A held foe's spell on itself (scenes/gsFoeCasts.js `self`, characters/enemy/enemyCasting.js): a foe this page
// leads goes up as `fcast` with `me`, and the server lands the spell on its copy (game-server/src/heldCasts.js). A
// heal alone lands nothing on the page, which takes the server's health for a while after, a rise too.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createGsFoeCasts, SELF_CAST_TAKEN_MS } from '../../src/scenes/gsFoeCasts.js';
import { readGsFoeCast } from '../../src/net/gsWire.js';
import { castEnemySpell } from '../../src/characters/enemy/enemyCasting.js';
import { setServedFoeCasts } from '../../src/systems/servedCasts.js';

const HEAL = { index: 64, rangeType: 0, element: 4, effects: [{ type: 10, subType: 8 }] };
const HEAL_AND_WARD = { ...HEAL, effects: [...HEAL.effects, { type: 23, subType: 0 }] };
const rig = () => {
  const sent = [];
  let clock = 0;
  const casts = createGsFoeCasts({ send: (f) => sent.push(f) > 0, held: (f) => f._gs != null, inRoom: (p) => p, now: () => clock, queue: (fn) => fn() });
  return { sent, casts, wait: (ms) => (clock += ms) };
};
const foe = (i, more = {}) => ({ _gs: i, ai: { feet: [0, 0, 0] }, entity: { level: 4, magicka: 30, health: 20, maxHealth: 40 }, ...more });

test('self heal: my held foe\'s heal on itself goes up as me and lands nothing here; a spell that does more lands here too; another\'s foe is not mine to tell', () => {
  const { sent, casts } = rig();
  const shaman = foe(5, { _gsOwn: true });
  assert.equal(casts.self(shaman, HEAL), true, 'a heal alone: the server\'s');
  assert.deepEqual(sent, [{ t: 'fcast', i: 5, sp: 64, on: [], me: 1 }]);
  assert.deepEqual(readGsFoeCast(sent[0]), { i: 5, sp: 64, on: [], me: true }, 'the server reads it');
  assert.equal(readGsFoeCast({ ...sent[0], ab: 1 }), null, 'a spell on itself is drunk by no player');
  assert.equal(shaman._gsHealed, SELF_CAST_TAKEN_MS, 'its health is the server\'s a while');
  assert.equal(casts.self(shaman, HEAL_AND_WARD), false, 'a heal with more: told, and landed here for what it shows');
  assert.equal(sent.length, 2);
  assert.equal(casts.self(foe(6), HEAL), false, 'a held foe another page leads');
  assert.equal(casts.self(foe(7, { _gsOwn: true, dead: true }), HEAL), false);
  assert.equal(casts.self(shaman, { ...HEAL, custom: true }), false, 'a spell of no stock place');
  assert.equal(sent.length, 2);
});

test('self heal: the foe cast executor lands a caster-only spell the held foe\'s door took on nothing, and lands one it did not as it always did', (t) => {
  t.after(() => setServedFoeCasts(null));
  const applied = [];
  const deps = {
    playerEntity: { level: 9, skills: [] },
    noSpellPointCost: true,
    applySpell: (spell, lvl, target) => applied.push(target),
    foeSinks: () => ({}),
    calculateCastCost: () => ({ sp: 0 }),
    silenceBlocksCast: () => false,
  };
  const f = foe(5, { _gsOwn: true });
  setServedFoeCasts({ spell: () => false, turned: () => false, leads: () => true, self: (g, spell) => g === f && spell === HEAL });
  assert.equal(castEnemySpell(f, HEAL, deps), true, 'cast');
  assert.deepEqual(applied, [], 'and landed by the server alone');
  assert.equal(castEnemySpell(f, HEAL_AND_WARD, deps), true);
  assert.deepEqual(applied, [f.entity], 'one the door left to the page lands on its caster');
  setServedFoeCasts(null);
  castEnemySpell(f, HEAL, deps);
  assert.equal(applied.length, 2, 'with no server, the page lands it');
});
