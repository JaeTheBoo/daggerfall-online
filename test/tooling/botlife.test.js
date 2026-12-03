// A load bot's health where the game server counts it (tools/lib/botLife.mjs): the server's blows come off it as they
// come off a page's character, it dies, lies and rises by the starting dungeon's rule, and a led fighter's brain keeps
// its health through the same life. The fleet's figures are read as a page's only if its bots live as one does.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { BotLife, LIFE_RISE_MS, lifeFigures, mergeLife, lifeLine } from '../../tools/lib/botLife.mjs';
import { LedBrain } from '../../tools/lib/ledBot.mjs';
import { respawnHealth } from '../../src/systems/deathRespawn.js';
import { lawfulBirth, FIGHTER_SKILLS, BIRTH_SKILLS } from '../../tools/lib/lawfulBirth.mjs';
import { SKILLS } from '../../src/systems/skills.js';

const body = (health = 50, maxHealth = 50) => ({ health, maxHealth });

test('a blow the server rolled comes off the bot’s health, an elite’s at its scale, and a whole character is never taken at one stroke', () => {
  const e = body();
  const life = new BotLife({ entity: e });
  assert.equal(life.harm({ t: 'harm', i: 3, dmg: 0 }), 0, 'a miss takes nothing');
  assert.equal(e.health, 50);
  assert.equal(life.harm({ t: 'harm', i: 3, dmg: 7 }), 7);
  assert.equal(e.health, 43);
  assert.equal(life.harm({ t: 'harm', i: 3, dmg: 4 }, 3), 12, 'an elite’s blow is three times the frame’s');
  assert.equal(e.health, 31);
  assert.equal(life.harm({ t: 'harm', i: 3, dmg: 99 }), 99);
  assert.equal(e.health, 0, 'a wounded character falls to a blow past its health');
  assert.equal(life.harm({ t: 'harm', i: 3, dmg: 5 }), 0, 'and the dead take no more');
  assert.deepEqual(life.tally, { harms: 5, hurt: 118, deaths: 0, rises: 0 });
  // at full health one stroke leaves 1, as the page and the server's count do
  const whole = body();
  new BotLife({ entity: whole }).harm({ t: 'harm', i: 1, dmg: 80 });
  assert.equal(whole.health, 1);
  assert.equal(new BotLife({ entity: null }).harm({ t: 'harm', dmg: 5 }), 0, 'no character, nothing taken');
});

test('at nothing it falls, lies its while, and rises at the starting dungeon’s share of its health', () => {
  const e = body(10);
  const life = new BotLife({ entity: e });
  assert.equal(life.step(1000), null, 'it stands');
  life.harm({ t: 'harm', dmg: 10 });
  assert.equal(life.step(2000), 'fell');
  assert.equal(life.step(2000 + LIFE_RISE_MS - 1), 'lies');
  assert.equal(e.health, 0);
  assert.equal(life.step(2000 + LIFE_RISE_MS), 'rose');
  assert.equal(e.health, respawnHealth(50));
  assert.equal(life.step(2000 + LIFE_RISE_MS + 50), null);
  assert.deepEqual(life.tally, { harms: 1, hurt: 10, deaths: 1, rises: 1 });
  // a second death is counted from its own fall
  e.health = 0;
  assert.equal(life.step(20_000), 'fell');
  assert.equal(life.step(20_000 + 500), 'lies');
  life.reset();
  assert.deepEqual(life.tally, { harms: 0, hurt: 0, deaths: 0, rises: 0 });
  assert.equal(life.step(20_000 + LIFE_RISE_MS), 'rose', 'a step’s reset leaves the life as it stands');
});

test('a led fighter’s brain keeps its health through the bot’s one life: its own foe’s blow is counted, any other foe’s comes off all the same', () => {
  const e = body();
  const life = new BotLife({ entity: e });
  const brain = new LedBrain({ rid: 'bot-1', entity: e, life, rand: () => 0.5 });
  assert.equal(brain.life, life);
  brain.foe = { i: 7, scale: 1 };
  brain.heard({ t: 'harm', i: 7, xs: 1, dmg: 6 }, 0);
  assert.deepEqual([e.health, brain.tally.harms, brain.tally.hurt], [44, 1, 6]);
  // a dungeon's own foe strikes the same seat: off its health, and not among its led foe's blows
  brain.heard({ t: 'harm', i: 2, dmg: 9 }, 0);
  brain.heard({ t: 'harm', i: 9, xs: 1, dmg: 4 }, 0);
  assert.deepEqual([e.health, brain.tally.harms, brain.tally.hurt], [31, 1, 6]);
  assert.deepEqual(life.tally, { harms: 3, hurt: 19, deaths: 0, rises: 0 });
  // dead, the brain does nothing but count the fall and the rise
  e.health = 0;
  const sent = [];
  const send = (f) => sent.push(f) > 0;
  brain.served = true;
  brain.act([0, 0, 0], 1000, { send });
  brain.act([0, 0, 0], 1000 + brain.fight.riseMs, { send });
  assert.deepEqual([brain.tally.deaths, brain.tally.rises, sent.length, e.health], [1, 1, 0, respawnHealth(50)]);
  // a brain given no life makes its own
  assert.ok(new LedBrain({ rid: 'bot-2', entity: body() }).life instanceof BotLife);
});

test('a step’s lives: every thread’s counts summed, and said in a line', () => {
  const a = new BotLife({ entity: body() });
  const b = new BotLife({ entity: body(5) });
  a.harm({ dmg: 3 });
  b.harm({ dmg: 9 });
  b.step(0);
  const one = lifeFigures([a, b]);
  assert.deepEqual(one, { bots: 2, harms: 2, hurt: 12, deaths: 1, rises: 0 });
  const m = mergeLife([one, null, { bots: 3, harms: 1, hurt: 2, deaths: 0, rises: 1 }]);
  assert.deepEqual(m, { bots: 5, harms: 3, hurt: 14, deaths: 1, rises: 1 });
  assert.equal(mergeLife([null, undefined]), null);
  assert.equal(lifeLine(m), '5 bots’ health follows the server: 3 blows taken for 14, 1 deaths, 1 rises'.replace('’', "'"));
  assert.equal(lifeLine(null), '');
});

test('a fighting fleet’s newborn knows a long blade: the class the builder makes of the fighter’s twelve', () => {
  const b = lawfulBirth({ skills: FIGHTER_SKILLS, name: 'Sellsword' });
  assert.deepEqual([...b.career.primarySkills, ...b.career.majorSkills, ...b.career.minorSkills], [...FIGHTER_SKILLS]);
  assert.equal(b.career.name, 'Sellsword');
  assert.equal(new Set(FIGHTER_SKILLS).size, 12);
  assert.ok(b.skills[SKILLS.LongBlade] > b.skills[SKILLS.Axe], 'its blade is a primary skill, an axe is not');
  // the fixtures' class is as it was: no weapon among its twelve
  const plain = lawfulBirth();
  assert.deepEqual([...plain.career.primarySkills, ...plain.career.majorSkills, ...plain.career.minorSkills], [...BIRTH_SKILLS]);
  assert.equal(plain.skills[SKILLS.LongBlade], plain.skills[SKILLS.Axe]);
});
