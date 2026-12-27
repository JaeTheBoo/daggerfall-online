// @ts-check
// What harms the player with no foe's blow behind it (src/systems/harmCause.js): the list of causes, the harm witness at
// the damage door that hears each one (src/characters/playerEntity.js), and the code that lands each harm naming it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { HARM_CAUSES, HARM_CAUSE_CODE_MAX, harmCauseLanding, withHarmCause, landHarmAs, spellHarmCause } from '../../src/systems/harmCause.js';
import { HARM_CAUSE_NAMES, harmCauseName } from '../../game-server/src/harmCauseNames.js';
import { hurtPlayer, registerPlayerHarmWitness, registerPlayerHurtListener, registerPlayerDeathSave } from '../../src/characters/playerEntity.js';
import { runMagicRoundsFor } from '../../src/systems/worldTick.js';
import { inflictPoison } from '../../src/systems/poisons.js';
import { applyFallLanding } from '../../src/scenes/shared.js';

const sourceRoot = new URL('../../src/', import.meta.url);

/** A player the damage door and the magic round can read. @param {object} [more] */
const player = (more = {}) => ({ isPlayer: true, level: 5, health: 100, maxHealth: 100, magicka: 10, maxMagicka: 10, fatigue: 1000, stats: { strength: 50, intelligence: 50, willpower: 50, agility: 50, endurance: 50, personality: 50, speed: 50, luck: 50 }, skills: new Array(40).fill(30), career: {}, activeEffects: [], items: [], ...more });

/**
 * The harms the damage door told its witnesses while \`act\` ran.
 * @param {() => void} act
 * @returns {{ dmg: number, took: number, cause: string | null, foe: any }[]}
 */
function harmsHeard(act) {
  /** @type {any[]} */
  const heard = [];
  registerPlayerHarmWitness('harmcause-test', (/** @type {any} */ _entity, /** @type {any} */ harm) => heard.push(harm));
  try {
    act();
  } finally {
    registerPlayerHarmWitness('harmcause-test', null);
  }
  return heard;
}

test('harm causes: each has a code of its own on the wire and a name of its own in the log', () => {
  const codes = Object.values(HARM_CAUSES);
  assert.equal(new Set(codes).size, codes.length, 'no code is used twice');
  assert.deepEqual(Object.keys(HARM_CAUSE_NAMES), Object.keys(HARM_CAUSES), 'the log has a name for each');
  assert.equal(new Set(Object.values(HARM_CAUSE_NAMES)).size, codes.length, 'no name is used twice');
  assert.ok(codes.every((code) => Number.isInteger(code) && code >= 1 && code <= HARM_CAUSE_CODE_MAX));
  assert.equal(harmCauseName(HARM_CAUSES.trap), 'Trap');
  assert.equal(harmCauseName(HARM_CAUSE_CODE_MAX), `Cause ${HARM_CAUSE_CODE_MAX}`, 'a newer page\'s cause keeps its number');
  assert.equal(harmCauseName(undefined), null);
});

test('harm causes: the innermost cause is the one landing, and none is left after, even past a throw', () => {
  const foe = { level: 3 };
  const answer = withHarmCause('wornItem', () => {
    withHarmCause('bleeding', () => assert.deepEqual(harmCauseLanding(), { cause: 'bleeding', foe }), foe);
    assert.deepEqual(harmCauseLanding(), { cause: 'wornItem', foe: null });
    return 7;
  });
  assert.equal(answer, 7);
  const sum = landHarmAs('trap', (/** @type {number} */ a, /** @type {number} */ b) => (harmCauseLanding()?.cause === 'trap' ? a + b : 0), 2, 3);
  assert.equal(sum, 5, 'a call a host makes keeps its arguments and its answer');
  assert.throws(() => withHarmCause('fall', () => { throw new Error('the landing broke'); }));
  assert.equal(harmCauseLanding(), null);
});

test('harm causes: a spell no foe cast is my own, another player\'s or a trap\'s', () => {
  const me = player();
  assert.equal(spellHarmCause({ entity: me }, me, null), 'spell');
  assert.equal(spellHarmCause({ entity: { isPlayer: true } }, me, null), 'player');
  assert.equal(spellHarmCause(null, me, null), 'trap');
  assert.equal(spellHarmCause(null, me, { onePotion: true }), 'spell', 'a potion has no caster either, but says how it lands');
});

test('harm witness: it hears each harm that takes health, also where the hurt listeners are told nothing', () => {
  /** @type {any[]} */
  const listened = [];
  registerPlayerHurtListener('harmcause-test', (/** @type {any} */ _entity, /** @type {any} */ hurt) => listened.push(hurt.dmg));
  try {
    const me = player();
    const drowned = player({ health: 30 });
    const inDuel = player({ health: 20 });
    const heard = harmsHeard(() => {
      hurtPlayer(me, 10, { cause: 'fall' });
      hurtPlayer(me, 5);
      hurtPlayer(drowned, 30, { bypassShield: true, cause: 'drowning' });
      hurtPlayer(inDuel, 50, { spare: () => {}, cause: 'player' });
      hurtPlayer(drowned, 9, { cause: 'fall' });
    });
    assert.deepEqual(heard, [
      { dmg: 10, took: 10, cause: 'fall', foe: null },
      { dmg: 5, took: 5, cause: null, foe: null },
      { dmg: 30, took: 30, cause: 'drowning', foe: null },
      { dmg: 19, took: 19, cause: 'player', foe: null },
    ], 'the dead lose nothing more');
    assert.deepEqual([me.health, drowned.health, inDuel.health], [85, 0, 1], 'a cause changes no harm');
    assert.deepEqual(listened, [10, 5, 9], 'a drowning and a duel\'s blow stay the listeners\' untold ones');
  } finally {
    registerPlayerHurtListener('harmcause-test', null);
  }
});

test('harm witness: a harm past the last health is told with what it took, and one a save turned with what was left', () => {
  const fallen = player({ health: 12 });
  assert.deepEqual(harmsHeard(() => hurtPlayer(fallen, 40, { cause: 'fall' })), [{ dmg: 40, took: 12, cause: 'fall', foe: null }]);
  registerPlayerDeathSave('harmcause-test', () => true);
  try {
    const saved = player({ health: 12 });
    assert.deepEqual(harmsHeard(() => hurtPlayer(saved, 40, { cause: 'fall' })), [{ dmg: 11, took: 11, cause: 'fall', foe: null }]);
  } finally {
    registerPlayerDeathSave('harmcause-test', null);
  }
});

test('harm causes: a fall and a poison\'s round name themselves', () => {
  const falling = player({ health: 5000, maxHealth: 5000 });
  assert.deepEqual(harmsHeard(() => applyFallLanding(falling, 40)).map(({ cause }) => cause), ['fall']);
  assert.deepEqual(harmsHeard(() => applyFallLanding(falling, 40, { hurt: (/** @type {number} */ n, /** @type {any} */ how) => hurtPlayer(falling, n, how) })).map(({ cause }) => cause), ['fall'], 'through a host\'s own door too');

  const poisoned = player({ health: 5000, maxHealth: 5000 });
  inflictPoison(poisoned, 128, true, { currentMinute: 0, rolls: () => 0 });
  const causes = harmsHeard(() => runMagicRoundsFor(poisoned, 0, 600, { sinks: { hurt: (/** @type {number} */ n) => hurtPlayer(poisoned, n) }, rolls: () => 0.5 })).map(({ cause }) => cause);
  assert.ok(causes.length > 0, 'the poison took health');
  assert.deepEqual([...new Set(causes)], ['poison']);
});

test('harm causes: every cause the code names is on the list, and every cause on it is named somewhere', () => {
  const files = readdirSync(sourceRoot, { recursive: true, encoding: 'utf8' }).filter((file) => file.endsWith('.js') && !file.endsWith('harmCause.js'));
  const named = new Set(['spell', 'player', 'trap']); // spellHarmCause's own answers
  for (const file of files) {
    const text = readFileSync(new URL(file.replaceAll('\\', '/'), sourceRoot), 'utf8');
    if (!text.includes('withHarmCause') && !text.includes('landHarmAs') && !text.includes('hurtPlayer') && !text.includes('hurtEntity')) continue;
    for (const [, name] of text.matchAll(/(?:withHarmCause|landHarmAs)\('(\w+)'/g)) named.add(name);
    for (const [, name] of text.matchAll(/(?:hurtPlayer|hurtEntity|hurt)\([^\n]*?\bcause: '(\w+)'/g)) named.add(name);
  }
  assert.deepEqual([...named].sort(), Object.keys(HARM_CAUSES).sort());
});
