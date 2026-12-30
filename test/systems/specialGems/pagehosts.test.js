// The page's hosts of the special gems (src/scenes/gsGemHost.js, gsGemHolds.js, specialGemHost.js): what a game server
// tells of its room, what the page tells it back, and the player, allies and enemies as the page's scene has them.
import { afterEach, test } from 'node:test';
import assert from 'node:assert/strict';
import { GEM_WORDS_MS } from '../../../src/net/gemWire.js';
import { playerBlowFrame } from '../../../src/scenes/hostCombat.js';
import { gemHolds, showGemHolds } from '../../../src/scenes/gsGemHolds.js';
import { createGsGemHost } from '../../../src/scenes/gsGemHost.js';
import '../../../src/scenes/specialGemHost.js';
import { setPlayerDoor } from '../../../src/systems/playerDoor.js';
import { foeHeldBy, foeLure, HOLD, takeShove } from '../../../src/systems/specialGems/foeHolds.js';
import { tellGemServer } from '../../../src/systems/specialGems/gemLink.js';
import { cureIll, gemBody, giveFromGem, givesPlayer, takeMagicka } from '../../../src/systems/specialGems/gemStage.js';
import { gemStateOf, isReady } from '../../../src/systems/specialGems/gemState.js';
import { endGemScene, gemFoe, gemScene } from '../../gemScene.mjs';

afterEach(endGemScene);

/** A page beside a game server: what it sent, and its host. @param {string[]} effects @param {any} [modes] */
function page(effects, modes = { mode: 'exterior' }) {
  const scene = gemScene(effects, { foes: [gemFoe(2)] });
  const sent = [];
  const clock = { ms: 0 };
  const host = createGsGemHost(modes, {
    send: (frame) => sent.push(frame) > 0,
    entity: scene.player,
    body: () => [10, 0, 10],
    frameOf: () => ({ at: [100, 0, 100] }),
    heldBy: (number) => (number === 4 ? scene.foes[0] : null),
    now: () => clock.ms,
  });
  return { scene, sent, host, clock };
}

test('a show is played only in a room whose fights the server runs, with its enemy and place as the page has them', () => {
  const { scene, host } = page(['circlingStones']);
  const frame = { t: 'gem', l: [{ e: 'circlingStones', i: -4, p: [-88, 0, -90], n: 2 }] };
  host.hear(frame);
  assert.equal(scene.told.shows.length, 0);
  host.welcome(true);
  host.hear(frame);
  const [show] = scene.told.shows;
  assert.equal(show.foe, scene.foes[0]);
  assert.deepEqual([show.at, show.count], [[12, 0, 10], 2]);
  assert.equal(gemStateOf(scene.player).stones.count, 2, 'and the page counts the stones by it');
});

test('a dungeon’s own enemy is found by its number, also after a page counts others before it', () => {
  const foes = [gemFoe(1), gemFoe(2), Object.assign(gemFoe(3), { _surI: 0 }), Object.assign(gemFoe(4), { _encId: 9 })];
  const { scene, host } = page([], { mode: 'dungeon', dungeonCtx: { foes, _layoutFoes: 2 } });
  host.welcome(true);
  const l = [0, 1, 2, -9, -5].map((i) => ({ e: 'reflect', i }));
  host.hear({ t: 'gem', l });
  assert.deepEqual(
    scene.told.shows.map(({ foe }) => foe ?? null),
    [foes[2], foes[1], null, foes[3], null],
  );
});

test('the times a server says stand on the page’s own clock', () => {
  const { scene, host } = page([]);
  host.welcome(true);
  const l = ['giantForm', 'decoy', 'dustVeil'].map((e) => ({ e, s: 8 }));
  host.hear({
    t: 'gem',
    l: [...l, { e: 'staticCharge', n: 3 }, { e: 'overflow', n: 7 }, { e: 'constellation', n: 2, s: 30 }],
  });
  const state = gemStateOf(scene.player);
  const until = scene.clock.now + 8;
  assert.deepEqual([state.giant.until, state.copyUntil, state.dustUntil], [until, until, until]);
  assert.deepEqual([state.charges, state.overflow, state.stars], [3, 7, { count: 2, until: scene.clock.now + 30 }]);
});

test('the page’s words go to a server that runs the room, and to none after it', () => {
  const { sent, host, clock } = page(['bodyguard']);
  host.welcome(true);
  tellGemServer({ e: 'shield' });
  assert.deepEqual(sent, [{ t: 'gem', e: 'shield' }]);
  // no sworn Revenant stands and none was told of, so there is nothing to say
  host.pump();
  clock.ms += GEM_WORDS_MS + 1;
  host.pump();
  assert.equal(sent.length, 1);
  host.stop();
  tellGemServer({ e: 'shield' });
  assert.equal(sent.length, 1);
});

test('a record’s holds stand on the page’s enemy, and its shove moves only one whose brain is here, once each', () => {
  gemScene([]);
  const foe = gemFoe(1);
  const onPage = (place) => place.map((value) => value + 1);
  const record = { i: 3, gh: HOLD.fooled, gl: [1, 2, 3], gp: [1, 4, 0] };
  gemHolds(foe, record, null);
  assert.deepEqual(
    [foeHeldBy(foe.entity, 'fooled'), foeLure(foe.entity), takeShove(foe.entity, 1)],
    [true, null, null],
  );
  gemHolds(foe, record, onPage);
  assert.deepEqual(foeLure(foe.entity), [2, 3, 4]);
  assert.ok(takeShove(foe.entity, 0.01).x > 0);
  while (takeShove(foe.entity, 1));
  gemHolds(foe, record, onPage);
  assert.equal(takeShove(foe.entity, 1), null, 'one shove is not made twice');
  gemHolds(foe, { ...record, gp: [2, 0, 5] }, onPage);
  assert.ok(takeShove(foe.entity, 0.01).z > 0);
  gemHolds(foe, { i: 3 }, onPage);
  assert.equal(foeHeldBy(foe.entity, 'fooled'), false, 'and a record that says none ends them');
});

test('a dungeon’s frame holds its own enemies by their numbers and an encounter’s by theirs', () => {
  gemScene([]);
  const foes = [gemFoe(1), Object.assign(gemFoe(2), { _encId: 7 })];
  showGemHolds({ foes }, { f: [{ i: 0, gh: HOLD.stone }, null], x: [{ i: 7, gh: HOLD.frozen }] });
  assert.deepEqual([foeHeldBy(foes[0].entity, 'stone'), foeHeldBy(foes[1].entity, 'frozen')], [true, true]);
  showGemHolds(null, { f: 'x' });
});

/** A scene whose door leaves the page's own host to answer for the player. */
function ownPage(effects) {
  const scene = gemScene(effects, { foes: [gemFoe(1)] });
  const restored = [];
  const door = { ...scene.door, gems: null, restore: (...gift) => restored.push(gift) };
  setPlayerDoor(door);
  const motor = { pos: [0, 0, 0], jumping: false, grounded: true, standing: true, isRunning: false };
  return { scene, door, motor, restored, step: () => playerBlowFrame({ motor, entity: scene.player }) };
}

test('the page’s host answers for its player: the body, a gift, magicka paid and an ill cured', () => {
  const { scene, restored, step } = ownPage([]);
  step();
  assert.deepEqual([gemBody().health, gemBody().runs, gemBody().ill, givesPlayer()], [100, false, false, true]);
  giveFromGem({ health: 3, magicka: 2 }, 'soulLantern');
  assert.deepEqual(restored, [[3, 0, 2]]);
  takeMagicka(30);
  takeMagicka(300);
  assert.equal(scene.player.magicka, 0, 'never under nothing');
  scene.player.activeEffects.push({ kind: 'poison', state: 'active' });
  assert.equal(gemBody().ill, true);
  cureIll();
  assert.equal(gemBody().ill, false);
});

test('a frame of the page lets the gems’ time pass, and hears a landing from a jump once', () => {
  const { scene, motor, step } = ownPage(['aftershock', 'circlingStones']);
  const state = gemStateOf(scene.player);
  step();
  Object.assign(motor, { jumping: true, grounded: false });
  step();
  assert.equal(isReady(state, 'aftershock'), true);
  Object.assign(motor, { jumping: false, grounded: true });
  step();
  assert.equal(isReady(state, 'aftershock'), false, 'the ground shook');
  scene.wait(9);
  step();
  assert.equal(state.stones.count, 1);
});

test('what lies on the ground stays behind when the player walks into another scene', () => {
  const { scene, door, step } = ownPage([]);
  step();
  const state = gemStateOf(scene.player);
  state.patches.push({ kind: 'light', at: [0, 0, 0] });
  setPlayerDoor({ ...door });
  step();
  assert.equal(state.patches.length, 0);
});
