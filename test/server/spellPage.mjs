// A player in a dungeon the server runs, with its page beside it, for the tests of a foe's spell on a player: the
// seat is one the server seated on a record (spellSeats.mjs), and the page is the real cast engine, magic host and
// vitals host over the player's real damage door, each frame routed as the page's socket routes it.
// Not a .test.js: a helper.
import { openRoom, ARENA2, CEMETERY } from './spellSeats.mjs';
import { magicFiles } from '../../game-server/src/magicFiles.js';
import { createGsMagicHost } from '../../src/scenes/gsMagicHost.js';
import { createGsVitalsHost } from '../../src/scenes/gsVitalsHost.js';
import { createPlayerMagic } from '../../src/scenes/hostMagic.js';
import { setServedCasts } from '../../src/systems/servedCasts.js';
import { setPlayerDoor } from '../../src/systems/playerDoor.js';
import { hurtPlayer } from '../../src/characters/playerEntity.js';
import { _resetLootPowersForTests } from '../../src/systems/loot/lootPowers.js';
import { readGsHarm } from '../../src/net/gsWire.js';
import { maxFatigue } from '../../src/systems/statMods.js';

/**
 * A player in `room` beside one foe that stands still and does nothing of its own: each spell of a test is one the
 * room is told to land. `character`, `gear` and `edit` make the player (spellSeats.mjs enter); `stage` is a room
 * already open, to seat the player in, and `as` the same character's seat in a room it left.
 */
export async function fight(t, { character = {}, gear = [], edit = null, room = CEMETERY, stage = null, as = null, foeLevel = 1 } = {}) {
  await magicFiles({ arena2: ARENA2 });
  _resetLootPowersForTests();
  const R = stage ?? (await openRoom(room));
  const ana = await R.enter('Ana', { character, gear, edit, as });
  ana.stand(R.spot(0));
  const page = ana.page;
  const f = R.foes.foes.find((x) => !x.dead);
  for (const x of R.foes.foes) if (x !== f) x.dead = true;
  f.ai.isHostile = false;
  // a novice of its kind, unless told: a Shield then outlasts more than one of its spells
  f.entity.level = foeLevel;
  const lines = [];
  const sinks = {
    hurt: (n) => hurtPlayer(page, n), heal: (n) => (page.health = Math.min(page.maxHealth, page.health + n)),
    drainMagicka: (n) => (page.magicka = Math.max(0, page.magicka - n)), restoreMagicka: (n) => (page.magicka = Math.min(page.maxMagicka, page.magicka + n)),
    drainFatigue: (n) => (page.fatigue = Math.max(0, page.fatigue - n)), restoreFatigue: (n) => (page.fatigue = Math.min(maxFatigue(page), page.fatigue + n)),
    say: (l) => lines.push(l),
  };
  const none = { hurt() {}, heal() {}, drainMagicka() {}, restoreMagicka() {}, drainFatigue() {}, restoreFatigue() {} };
  const puppet = { dead: false, ai: { feet: [ana.at[0] + 1.5, ana.at[1], ana.at[2]], height: 1.8 }, entity: { level: f.entity.level, health: 40, maxHealth: 40, skills: new Array(40).fill(30), stats: { willpower: 30 }, career: {}, activeEffects: [] } };
  const host = createGsMagicHost({ mode: 'dungeon' }, { live: () => true, send: (frame) => (ana.say(frame), true), entity: page });
  const magic = createPlayerMagic({
    renderer: { createBillboardBatch: () => ({}), destroyBillboardBatch() {} },
    audio: { playOneShot() {}, playOneShotId() {}, play3d() {}, play3dId() {} },
    getTexture: async () => ({ getSize: () => [16, 16], getScale: () => [0, 0] }),
    uploadRecord() {}, uploadRecordFrame() {},
    collider: { raycast: () => Infinity, heightAt: () => -1e6 },
    playerEntity: page, playerSinks: sinks, say: (l) => lines.push(l), surfacePlayer() {},
    foes: () => [puppet], isPuppet: (x) => x === puppet, foeSinks: () => none, absorbCtx: () => ({ inside: true, day: false }), rolls: () => 0.5, startCastAnim: null,
  });
  const vitals = createGsVitalsHost({ mode: 'dungeon' }, { live: () => true, send: (frame) => (ana.say(frame), true), entity: page, now: () => R.clock.now, timers: { setTimeout: () => 1, clearTimeout() {} }, castSeen: () => host.seen });
  vitals.welcome(true);
  // the engine's first frame opens the player's door to the scene, through which a `gain` and a round land
  magic.update(1 / 60, ana.at, [0, 0, 1], 1.8, ana.at);
  t.after(() => {
    vitals.stop();
    host.stop();
    setServedCasts(null);
    setPlayerDoor(null);
    if (!stage) R.close();
  });
  let read = 0;
  /** Every frame the page could not read, as its own readers answer. */
  const unread = [];
  /** The room's clock moves, the room steps, and the page hears what came as its socket hands it on, then reports. */
  const tick = (ms = 250) => {
    R.step(ms);
    for (const frame of ana.heard.slice(read)) {
      if (frame.t === 'harm') vitals.saw(frame, () => host.landing(readGsHarm(frame))?.(puppet, magic));
      else if (frame.t === 'fx') vitals.saw(frame, () => host.rounds(frame) || unread.push(frame));
      else if (frame.t === 'vit') vitals.apply(frame);
      else if (frame.t === 'spell') host.verdict(frame);
      else if (frame.t === 'gain') host.gain(frame);
    }
    read = ana.heard.length;
    vitals.pump(R.clock.now);
  };
  /**
   * The foe's spell meets the player and the server lands it: `spell` an index of the game's spells or a spell,
   * `dice` the room's rolls for the landing (high rolls fail every save and chance). Answers its `harm` frame.
   */
  const struckBy = (spell, dice = () => 0.99) => {
    const was = R.foes.rolls;
    R.foes.rolls = dice;
    try {
      R.foes.spells._harm(ana.seat, f, typeof spell === 'number' ? R.foes.spells.book.get(spell) : spell);
    } finally {
      R.foes.rolls = was;
    }
    const frame = ana.heard.findLast((x) => x.t === 'harm');
    for (let k = 0; k < 3; k++) tick();
    return frame;
  };
  /**
   * The player releases a spell of its book as its page does, aimed at the foe's middle: `which` its index among
   * the game's, or its name.
   */
  const cast = (which) => {
    const eye = [ana.at[0], ana.at[1] + 1.7, ana.at[2]];
    const to = [puppet.ai.feet[0] - eye[0], puppet.ai.feet[1] + 0.9 - eye[1], puppet.ai.feet[2] - eye[2]];
    const far = Math.hypot(to[0], to[1], to[2]);
    const aim = [to[0] / far, to[1] / far, to[2] / far];
    magic.firePending(eye, aim);
    const readied = magic.readySpell(page.spells.find((s) => s.index === which || s.name === which));
    magic.castInput(eye, aim);
    magic.firePending(eye, aim);
    for (let s = 0; s < 1; s += 1 / 60) magic.update(1 / 60, ana.at, aim, 1.8, ana.at);
    for (let k = 0; k < 3; k++) tick();
    return readied;
  };
  const cuts = () => ana.heard.filter((x) => x.t === 'vit' && (x.c > 0 || x.d === 1));
  for (let k = 0; k < 4; k++) tick();
  return { R, ana, page, f, lines, unread, host, magic, vitals, tick, struckBy, cast, selfCast: cast, cuts, L: ana.seat.vitals };
}
