// A seat's special gems in the game server's room (game-server/src/seatGems.js, gemMeans.js): what they keep off a rolled
// hit, how they answer it, what they give through the server's count, what the seat's page is told, and how far the
// page's own word is believed.
import { afterEach, test } from 'node:test';
import assert from 'node:assert/strict';
import { gemMeansOf, gemsOf } from '../../game-server/src/gemMeans.js';
import {
  GEM_STEP_MS,
  gemGuarded,
  gemReflects,
  gemWordHeard,
  gemWorn,
  gemsAnswered,
  gemsHealed,
  gemsKept,
  gemsPageHurt,
  stepSeatGems,
} from '../../game-server/src/seatGems.js';
import { FieldBody } from '../../game-server/src/fieldBody.js';
import { LED_SWING_S } from '../../game-server/src/ledFoes.js';
import { foeDamageScaled } from '../../src/combat/formulas.js';
import { GEM_SHOWS_MAX, readGemShows } from '../../src/net/gemWire.js';
import { encodeFrame } from '../../src/net/gsWire.js';
import { GS_PAGE_HARM } from '../../src/net/gsPageHarms.js';
import { GEM_EFFECTS } from '../../src/systems/specialGems/effectNumbers.js';
import { HOLD, foeHeldBy, holdsWord } from '../../src/systems/specialGems/foeHolds.js';
import { gemStateOf } from '../../src/systems/specialGems/gemState.js';
import { runsOnFoot } from '../../src/systems/specialGems/gemStage.js';
import { ALWAYS, NEVER } from '../gemScene.mjs';
import { endGemRoom, gemRoom, roomFoe } from './gemRoom.mjs';

afterEach(endGemRoom);

/** Has enemy `foe` hit the seat for `rolled`, as the room does: guarded, counted, then answered. */
function hit({ room, seat, clock }, foe, rolled, { resolution = {}, kind = 'melee', missed = false } = {}) {
  const harm = { dmg: gemGuarded(room, seat, foe, rolled, kind, clock.ms) };
  if (harm.dmg > 0) harm.w = room.vitals.harm(seat, foe, harm.dmg, clock.ms);
  gemsAnswered(room, seat, foe, harm, resolution, kind, missed, clock.ms);
  return harm.dmg;
}

/** Steps the room's gems for `ms`, at the room's own pace. */
function pass({ room, clock }, ms) {
  for (const until = clock.ms + ms; clock.ms < until;) {
    clock.ms += GEM_STEP_MS;
    stepSeatGems(room, clock.ms);
  }
}

test('a seat with no gem meets a hit whole, and one whose gem is worn is guarded by it', () => {
  const foe = roomFoe(1, 1);
  const plain = gemRoom([], { foes: [foe] });
  assert.equal(gemWorn(plain.seat, 'arcaneSkin'), false);
  assert.equal(gemGuarded(plain.room, plain.seat, foe, 40, 'spell', plain.clock.ms), 40);
  const worn = gemRoom(['arcaneSkin'], { foes: [foe] });
  assert.equal(gemWorn(worn.seat, 'arcaneSkin'), true);
  worn.seat.vitals.m = { heard: true, v: 100, max: 100 };
  const { share, magicka } = GEM_EFFECTS.arcaneSkin;
  assert.equal(gemGuarded(worn.room, worn.seat, foe, 40, 'spell', worn.clock.ms), 40 * (1 - share / 100));
  assert.equal(worn.done.drained, 40 * (share / 100) * magicka, 'and the magicka it cost is taken from the seat');
});

test('the gems weigh a blow at the enemy’s own scale, and answer in the roll’s terms', () => {
  const foe = roomFoe(1, 1, { entity: { ...roomFoe(1, 1).entity, dmgScale: 2 } });
  const scale = foeDamageScaled(foe.entity, 100) / 100;
  const scene = gemRoom(['overflow'], { foes: [foe] });
  gemStateOf(scene.seat.sheet).overflow = 10;
  assert.equal(gemGuarded(scene.room, scene.seat, foe, 40, 'melee', scene.clock.ms), Math.round(40 - 10 / scale));
  assert.equal(gemStateOf(scene.seat.sheet).overflow, 0);
});

test('a hit counts towards Static Charge, a block rings the shield, and a miss gives fatigue', () => {
  const foe = roomFoe(1, 1);
  const { blows } = GEM_EFFECTS.staticCharge;
  const charged = gemRoom(['staticCharge'], { foes: [foe] });
  gemStateOf(charged.seat.sheet).average = 100;
  for (let blow = 0; blow < blows; blow++) hit(charged, foe, 5);
  assert.deepEqual(
    charged.done.landed.map(({ points }) => points),
    [GEM_EFFECTS.staticCharge.share],
    'one wave at the last charge',
  );
  const ringing = gemRoom(['ringingShield'], { foes: [foe] });
  hit(ringing, foe, 0, { resolution: { shieldBlocked: true }, missed: true });
  assert.deepEqual(
    gemsOf(ringing.seat).shows.map(({ e }) => e),
    ['ringingShield'],
  );
  const lucky = gemRoom(['luckyBreak'], { foes: [foe] });
  lucky.seat.vitals.f = { max: 200 };
  hit(lucky, foe, 0, { missed: true });
  assert.deepEqual(
    lucky.done.gains.map(({ fatigue }) => fatigue),
    [(200 * GEM_EFFECTS.luckyBreak.share) / 100],
  );
});

test('a hit that the page kept off after all brings Giant Form no nearer', () => {
  const foe = roomFoe(1, 1);
  const scene = gemRoom(['giantForm'], { foes: [foe] });
  hit(scene, foe, 40);
  const { giant } = gemStateOf(scene.seat.sheet);
  assert.equal(giant.lost, 40);
  gemsKept(scene.seat, 15);
  assert.equal(giant.lost, 25);
  gemsKept(scene.seat, 500);
  assert.equal(giant.lost, 0, 'never under nothing');
});

test('what a page landed itself counts for the gems no further than the health its report shows', () => {
  const scene = gemRoom(['giantForm']);
  const harms = [
    { k: GS_PAGE_HARM.blow, n: 30 },
    { k: GS_PAGE_HARM.spell, n: 30 },
  ];
  gemsPageHurt(scene.room, scene.seat, harms, 45, scene.clock.ms);
  assert.equal(gemStateOf(scene.seat.sheet).giant.lost, 45);
  gemsPageHurt(scene.room, scene.seat, harms, 0, scene.clock.ms);
  assert.equal(gemStateOf(scene.seat.sheet).giant.lost, 45, 'and none of a report that shows no loss');
});

/** A report's harms: `count` of one kind that took `points` each. */
const harmsOf = (kind, count, points) => Array.from({ length: count }, () => ({ k: GS_PAGE_HARM[kind], n: points }));

test('a page tells no more hits than the enemies near can land, and none that took no health to speak of', () => {
  const near = roomFoe(1, 3, { led: true, asker: 'acct-a' });
  const others = [
    roomFoe(2, 4),
    roomFoe(3, 5, { led: true, asker: 'acct-b' }),
    roomFoe(4, 71, { led: true, asker: 'acct-a' }),
    roomFoe(5, 6, { led: true, asker: 'acct-a', dead: true }),
  ];
  const chargesOf = (foes, tell) => {
    const scene = gemRoom(['staticCharge'], { foes });
    const tellAll = (harms, lost) => gemsPageHurt(scene.room, scene.seat, harms, lost, scene.clock.ms);
    tell(tellAll, scene.clock);
    return gemStateOf(scene.seat.sheet).charges;
  };
  assert.equal(
    chargesOf([near], (tell) => tell(harmsOf('blow', 16, 0.05), 1)),
    0,
    'crumbs are no hits',
  );
  assert.equal(
    chargesOf([near, ...others], (tell) => tell(harmsOf('blow', 3, 5), 15)),
    1,
    'one enemy that this page leads is near: one shaft at a time',
  );
  assert.equal(
    chargesOf([near], (tell, clock) => {
      for (let i = 0; i < 4; i++, clock.ms += LED_SWING_S * 500) tell(harmsOf('blow', 1, 5), 5);
    }),
    2,
    'and no sooner again than it swings',
  );
  const pack = [1, 2, 3].map((number) => roomFoe(number, number, { led: true, asker: 'acct-a' }));
  assert.equal(
    chargesOf(pack, (tell) => tell(harmsOf('blow', 4, 5), 20)),
    3,
    'three may each land one',
  );
  assert.equal(
    chargesOf([], (tell) => tell(harmsOf('blow', 2, 5), 10)),
    1,
    'the last shaft of one that fell',
  );
});

test('a spell may come from any enemy near, whoever runs it, but not from an ally', () => {
  const foes = [roomFoe(1, 3), roomFoe(2, 4), roomFoe(3, 5)];
  foes[2].entity.team = 'PlayerAlly';
  const scene = gemRoom(['giantForm'], { foes });
  gemsPageHurt(scene.room, scene.seat, harmsOf('spell', 4, 5), 20, scene.clock.ms);
  assert.equal(gemStateOf(scene.seat.sheet).giant.lost, 10);
});

test('Reflect is one roll for a spell, and tells the page of the caster', () => {
  const foe = roomFoe(7, 3);
  const sure = gemRoom(['reflect'], { foes: [foe], rolls: ALWAYS });
  assert.equal(gemReflects(sure.room, sure.seat, foe, { element: 0 }, sure.clock.ms), true);
  assert.deepEqual(gemsOf(sure.seat).shows, [{ e: 'reflect', i: 7, el: 'fire' }]);
  const never = gemRoom(['reflect'], { foes: [foe], rolls: NEVER });
  assert.equal(gemReflects(never.room, never.seat, foe, { element: 0 }, never.clock.ms), false);
  assert.deepEqual(gemsOf(never.seat).shows, []);
});

test('the gems’ time passes at the room’s pace, and the page is told in one frame a step', () => {
  const scene = gemRoom(['circlingStones']);
  pass(scene, GEM_EFFECTS.circlingStones.every * 1000 + 2 * GEM_STEP_MS);
  const shows = scene.shows();
  assert.deepEqual([shows.length, shows[0].e, shows[0].n], [1, 'circlingStones', 1]);
  const frame = scene.seat.sent.find(({ t }) => t === 'gem');
  assert.deepEqual(
    readGemShows(JSON.parse(JSON.stringify(frame))).map(({ e }) => e),
    ['circlingStones'],
  );
  const before = scene.seat.sent.length;
  stepSeatGems(scene.room, scene.clock.ms);
  assert.equal(scene.seat.sent.length, before, 'no step before its time, and no empty frame');
});

test('a place goes to the page as a list, also from a body whose place is a typed array', () => {
  const scene = gemRoom(['aftershock'], { foes: [roomFoe(1, 1)] });
  const means = gemMeansOf(scene.room, scene.seat, scene.clock.ms);
  means.show('aftershock', { at: scene.seat.shadow.motor.pos });
  assert.deepEqual(JSON.parse(JSON.stringify(gemsOf(scene.seat).shows)), [{ e: 'aftershock', p: [0, 0, 0] }]);
  for (let show = 0; show < 2 * GEM_SHOWS_MAX; show++) means.show('aftershock', {});
  assert.equal(gemsOf(scene.seat).shows.length, GEM_SHOWS_MAX, 'and one step’s shows have a limit');
});

test('a landing from a jump shakes the ground once, and a step off a kerb does not', () => {
  const foe = roomFoe(1, 1);
  const scene = gemRoom(['aftershock'], { foes: [foe] });
  const { motor } = scene.seat.shadow;
  pass(scene, GEM_STEP_MS);
  assert.equal(scene.shows().length, 0);
  Object.assign(motor, { jumping: true, grounded: false });
  pass(scene, GEM_STEP_MS);
  Object.assign(motor, { jumping: false, grounded: true });
  pass(scene, 4 * GEM_STEP_MS);
  assert.deepEqual(
    scene.shows().map(({ e }) => e),
    ['aftershock'],
  );
});

test('what a gem gives goes through the count: a heal in a gain frame, the magicka with the pools', () => {
  const scene = gemRoom(['soulLantern']);
  scene.seat.vitals.hp = 50;
  const means = gemMeansOf(scene.room, scene.seat, scene.clock.ms);
  means.give({ health: 12, magicka: 5 }, 'soulLantern');
  assert.deepEqual(
    scene.seat.sent.filter(({ t }) => t === 'gain'),
    [{ t: 'gain', h: 12 }],
  );
  assert.deepEqual(
    scene.done.gains.map(({ magicka }) => magicka),
    [5],
  );
});

test('a heal of the seat’s own spell leaves light that heals a party mate, and no stranger', () => {
  const scene = gemRoom(['healingLight']);
  const mate = scene.enter('acct-mate', [], 1);
  const stranger = scene.enter('acct-other', [], 1);
  scene.seat.events = { kin: new Set(['acct-mate']) };
  for (const { vitals } of [mate, stranger]) vitals.hp = 40;
  gemsHealed(scene.room, scene.seat, 50, scene.clock.ms);
  pass(scene, (GEM_EFFECTS.healingLight.seconds + 1) * 1000);
  const given = (seat) => seat.sent.filter(({ t }) => t === 'gain').reduce((sum, { h }) => sum + h, 0);
  assert.ok(given(mate) > 0);
  assert.equal(given(stranger), 0);
});

test('a hold and a shove act here on an enemy whose brain is here, and its record tells the page that leads it', () => {
  const here = roomFoe(1, 1);
  const led = roomFoe(2, 1, { enc: true, led: true });
  const scene = gemRoom(['frostNova'], { foes: [here, led] });
  const means = gemMeansOf(scene.room, scene.seat, scene.clock.ms);
  means.shove(led, 1.234, -2);
  means.shove(led, 1, 0);
  assert.deepEqual(led.gemShove, [2, 1, 0], 'counted, so that its page hears of each');
  means.stagger(led);
  assert.equal(led.emptyDrains, 1);
  assert.equal(here.gemShove, undefined);
  // under half health Frost Nova holds both
  scene.seat.vitals.hp = 40;
  pass(scene, GEM_STEP_MS);
  assert.deepEqual([foeHeldBy(here.entity, 'frozen'), foeHeldBy(led.entity, 'frozen')], [true, true]);
  assert.equal(holdsWord(led.entity) & HOLD.frozen, HOLD.frozen, 'and its record says so');
  assert.deepEqual(scene.shows()[0].o, [1, -2], 'an encounter’s enemy goes by a number under 0');
});

test('a sworn Revenant stands where the page said it last, for a while, and its page lands what a gem does to it', () => {
  const foe = roomFoe(1, 1);
  const scene = gemRoom(['bodyguard'], { foes: [foe] });
  scene.seat.sworn = [{}];
  assert.equal(hit(scene, foe, 20), 20, 'nobody near');
  gemWordHeard(scene.room, scene.seat, { e: 'sworn', p: [2, 0, 0], h: 300 }, scene.clock.ms);
  scene.clock.ms += 10_000;
  assert.equal(hit(scene, foe, 20), 20, 'the word is old');
  gemWordHeard(scene.room, scene.seat, { e: 'sworn', p: [2, 0, 0], h: 300 }, scene.clock.ms);
  assert.equal(hit(scene, foe, 20), 0);
  const toSworn = gemsOf(scene.seat).shows.find(({ r }) => r !== undefined);
  assert.deepEqual([toSworn.e, toSworn.r < 0], ['bodyguard', true]);
});

test('a page’s word gives no more than its gem would: a shield only where one stood, once in its wait', () => {
  const foe = roomFoe(1, 1);
  const scene = gemRoom(['shatterward'], { foes: [foe] });
  gemStateOf(scene.seat.sheet).average = 100;
  const say = () => gemWordHeard(scene.room, scene.seat, { e: 'shield' }, scene.clock.ms);
  say();
  assert.equal(scene.done.landed.length, 0, 'no shield and no hit');
  hit(scene, foe, 5);
  say();
  assert.equal(scene.done.landed.length, 0, 'a hit, but no shield');
  scene.seat.vitals.g.shieldTop = 20;
  scene.seat.vitals.g.shieldUntil = scene.clock.ms + 1000;
  say();
  say();
  assert.deepEqual(
    scene.done.landed.map(({ points }) => points),
    [GEM_EFFECTS.shatterward.share],
  );
});

test('a page’s word of an ill that ran its time is held to the server’s own time of it and to the gem’s wait', () => {
  const scene = gemRoom(['clearBlood']);
  const say = () => gemWordHeard(scene.room, scene.seat, { e: 'cure' }, scene.clock.ms);
  say();
  scene.magic.paralysedMs = 1000;
  say();
  assert.equal(scene.done.cured, 0, 'not held, then not long enough');
  scene.magic.paralysedMs = GEM_EFFECTS.clearBlood.after * 1000;
  say();
  assert.equal(scene.done.cured, 1);
  scene.magic.paralysedMs = 5000;
  say();
  assert.equal(scene.done.cured, 1, 'once in its wait');
});

test('a page may say it dodged an enemy that it leads and that stands near, and no other', () => {
  const [near, far, own] = [
    roomFoe(1, 2, { enc: true, led: true }),
    roomFoe(2, 60, { enc: true, led: true }),
    roomFoe(3, 2, { enc: true }),
  ];
  const scene = gemRoom(['slippedMoment'], { foes: [near, far, own] });
  const say = (number) => gemWordHeard(scene.room, scene.seat, { e: 'dodge', i: number }, scene.clock.ms);
  for (const number of [-9, -2, -3]) say(number);
  assert.equal(foeHeldBy(near.entity, 'slippedMoment'), false);
  say(-1);
  assert.equal(foeHeldBy(near.entity, 'slippedMoment'), true);
});

test('in open country a body runs and jumps as its page’s last batch says, and lands when the page says so', () => {
  const body = new FieldBody({});
  const says = (input, more = {}) => {
    const keys = {
      strafe: 0,
      autoRun: false,
      back: false,
      sneak: false,
      jump: false,
      up: false,
      down: false,
      crouch: false,
    };
    const frame = encodeFrame(0.05, { ...keys, ...input }, 0, 0);
    body.push({
      frames: [frame],
      pos: [0, 0, 0],
      water: null,
      free: false,
      anchor: false,
      turn: null,
      jumps: null,
      ...more,
    });
    body.step(0);
    return [runsOnFoot(body.motor), body.motor.jumping];
  };
  assert.deepEqual(says({ forward: 1, run: true }), [false, false], 'the first batch only places it');
  assert.deepEqual(says({ forward: 1, run: true }), [true, false]);
  assert.deepEqual(says({ forward: 1, run: false }), [false, false]);
  assert.deepEqual(says({ forward: 0, run: true }), [false, false]);
  assert.deepEqual(says({ forward: 1, run: true }, { water: 1 }), [false, false], 'nor does a swimmer run');
  assert.deepEqual(says({ forward: 1, run: true }, { jumps: [0] }), [true, true]);
  assert.deepEqual(says({ forward: 1, run: true }), [true, true], 'still in the air, for all the server knows');
  body.landed();
  assert.equal(body.motor.jumping, false);
});
