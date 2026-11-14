// The page's half of a foe's spell the server landed (src/systems/servedSpell.js, scenes/gsMagicHost.js): the frame's
// word is read whole, shown through the player's own sinks with no roll, and what lingers stands as markers that only
// the server's word ends. The last test runs a server's room against the page's cast engine.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { skip, ARENA2, room, caster, clientRig } from './spellRoom.mjs';
import { magicFiles } from '../../game-server/src/magicFiles.js';
import { ROUND_MS } from '../../game-server/src/spells.js';
import { readGsHarm, readGsFx, GS_LINGER, GS_SPELL_WORD, GS_FX_ROUNDS_MAX } from '../../src/net/gsWire.js';
import { landServed, roundServed, setServedLingering, clearServedLingering, isServedEffect } from '../../src/systems/servedSpell.js';
import { entityIsParalyzed, hasActiveEffect, tickActiveEffects } from '../../src/systems/effects.js';
import { sheetSliceOf } from '../../src/net/realm/sheetSlice.js';
import { snapshotPlayer, restorePlayer } from '../../src/systems/save/save.js';
import { setPlayerDoor } from '../../src/systems/playerDoor.js';
import { setLedHost } from '../../src/systems/ledDoor.js';
import { fx } from './spellRoom.mjs';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { createGsShadowHost } from '../../src/scenes/gsShadowHost.js';
import { PlayerMotor } from '../../src/player/motor.js';
import { colliderOfPlace } from '../../game-server/src/places.js';

const PARALYSIS = 50;
const body = () => ({ isPlayer: true, health: 40, maxHealth: 40, stats: {}, skills: [], items: [], activeEffects: [{ kind: 'waterWalking', roundsRemaining: 30 }] });
const sinksOf = (took) => ({ hurt: (n, o) => took.push(['health', n, o]), drainMagicka: (n) => took.push(['magicka', n]), drainFatigue: (n) => took.push(['fatigue', n]) });
const marks = (entity) => entity.activeEffects.filter(isServedEffect).map((a) => [a.kind, a.roundsRemaining]);

test('the wire: a harm’s `sv` and an `fx` frame are read whole or not at all', () => {
  const harm = (sv, more = {}) => readGsHarm({ t: 'harm', i: 2, dmg: 9, sp: 8, sl: 5, w: 3, ev: 77, ...more, sv });
  assert.deepEqual(harm({ o: 0, fx: [] }).sv, { o: 0, m: 0, f: 0, fx: [] });
  assert.deepEqual(harm({ o: 48, m: 12, f: 640, fx: [[1, 4], [3, 9]] }).sv, { o: 48, m: 12, f: 640, fx: [[1, 4], [3, 9]] });
  assert.equal(readGsHarm({ t: 'harm', i: 2, dmg: 9, sp: 8, sl: 5 }).sv, undefined, 'a frame with none reads as it did');
  const bad = [{ o: 64, fx: [] }, { o: -1, fx: [] }, { o: 0 }, { o: 0, fx: [[9, 1]] }, { o: 0, fx: [[1, 0]] }, { o: 0, fx: [[1, GS_FX_ROUNDS_MAX + 1]] }, { o: 0, fx: [[1, 2], [1, 3]] }, { o: 0, m: 0, fx: [] }, { o: 0, f: -4, fx: [] }, 'x'];
  for (const sv of bad) assert.equal(harm(sv), null, JSON.stringify(sv));
  assert.equal(harm({ o: 0, fx: [] }, { rf: 1 }), null, 'never with a reflection asked of the page');
  assert.equal(readGsHarm({ t: 'harm', i: 2, dmg: 9, sv: { o: 0, fx: [] } }), null, 'only a spell carries it');
  assert.deepEqual(readGsFx({ t: 'fx', l: [] }), { l: [], f: 0, m: 0, dmg: 0 });
  assert.deepEqual(readGsFx({ t: 'fx', l: [[3, 2]], f: 128, m: 4, dmg: 6, w: 9, ev: 5 }), { l: [[3, 2]], f: 128, m: 4, dmg: 6, w: 9, ev: 5 });
  for (const frame of [null, { t: 'fx' }, { l: [[4, 1]] }, { l: [], f: 0 }, { l: [], m: -1 }, { l: [], dmg: 0 }, { l: [], dmg: 1.5 }, { l: [], w: -1 }, { l: [], ev: -1 }]) assert.equal(readGsFx(frame), null, JSON.stringify(frame));
});

test('a landing the server made is taken through the player’s sinks as it was said, and answers as a rolled one does', () => {
  const took = [];
  const me = body();
  const spell = { name: 'Wizard Rend', index: 34, icon: 7, element: 4 };
  const r = landServed({ dmg: 9, o: GS_SPELL_WORD.held, m: 12, f: 640, fx: [[GS_LINGER.paralyze, 4]] }, spell, me, sinksOf(took));
  assert.deepEqual(took, [['health', 9, { element: 4 }], ['magicka', 12], ['fatigue', 640]]);
  assert.deepEqual([r.damage, r.paralyzed, r.saved, r.reflected, r.chanceFailed, r.resisted, r.absorbed], [9, true, false, false, false, false, false]);
  const [mark] = me.activeEffects.filter(isServedEffect);
  assert.deepEqual([mark.kind, mark.roundsRemaining, mark.bundleName, mark.bundleSpellIndex, mark.bundleIcon, mark.bundleSelfCast, Number.isInteger(mark.bundleId)], ['paralyze', 4, 'Wizard Rend', 34, 7, false, true]);
  assert.deepEqual(me.activeEffects.map((a) => a.kind), ['waterWalking', 'paralyze'], 'the player’s own effects stay');
  // each bit of the word is one answer, and no other
  const word = (o) => landServed({ dmg: 0, o, fx: [] }, spell, body(), sinksOf([]));
  assert.deepEqual([word(1).saved, word(2).resisted, word(4).absorbed, word(8).reflected, word(16).chanceFailed, word(32).paralyzed], [true, true, true, true, true, true]);
  assert.deepEqual([word(1).resisted, word(0).saved, word(8).saved, word(63 - 8).reflected], [false, false, false, false]);
  // nothing taken: no sink is called
  const none = [];
  landServed({ dmg: 0, o: 1, fx: [] }, spell, body(), sinksOf(none));
  assert.deepEqual(none, []);
});

test('a marker runs no round here, holds whatever this page’s wards say, and ends only by the server’s word', () => {
  const me = body();
  me.activeEffects = [{ kind: 'freeAction', roundsRemaining: 50 }];
  setServedLingering(me, [[GS_LINGER.paralyze, 2], [GS_LINGER.silenced, 1], [GS_LINGER.continuousDamageFatigue, 6]], { name: 'x' });
  assert.equal(entityIsParalyzed(me), true, 'the server holds it, though this page has a Free Action');
  assert.equal(hasActiveEffect(me, 'silenced'), true);
  // the page's own rounds: nothing is drained, rolled or counted down
  const took = [];
  let rolled = 0;
  for (let k = 0; k < 10; k++) tickActiveEffects(me, sinksOf(took), () => (rolled++, 0.5));
  assert.deepEqual([took, rolled], [[], 0]);
  assert.deepEqual(marks(me), [['paralyze', 2], ['silenced', 1], ['continuousDamageFatigue', 6]]);
  assert.equal(me.activeEffects.find((a) => a.kind === 'freeAction').roundsRemaining, 40, 'the page’s own effect ran its rounds');
  // a page's own paralysis under a Free Action holds nothing, as it did
  const other = body();
  other.activeEffects = [{ kind: 'freeAction', roundsRemaining: 50 }, { kind: 'paralyze', roundsRemaining: 5 }];
  assert.equal(entityIsParalyzed(other), false);
  // a round the server ran: what it took, and the list as it stands; a marker that stays keeps the bundle it was made with
  const id = me.activeEffects.find((a) => a.kind === 'paralyze').bundleId;
  assert.equal(roundServed({ l: [[GS_LINGER.paralyze, 1], [GS_LINGER.continuousDamageFatigue, 5]], f: 128, m: 0, dmg: 0 }, me, sinksOf(took)), true, 'the silence ended');
  assert.deepEqual(took, [['fatigue', 128]]);
  assert.deepEqual(marks(me), [['paralyze', 1], ['continuousDamageFatigue', 5]]);
  assert.equal(me.activeEffects.find((a) => a.kind === 'paralyze').bundleId, id);
  assert.equal(hasActiveEffect(me, 'silenced'), false);
  assert.equal(roundServed({ l: [[GS_LINGER.paralyze, 1], [GS_LINGER.continuousDamageFatigue, 4]], dmg: 3, m: 2 }, me, null), false, 'the same kinds, and a body with no sinks takes nothing');
  assert.equal(clearServedLingering(me), true);
  assert.deepEqual(me.activeEffects.map((a) => a.kind), ['freeAction']);
  assert.deepEqual([entityIsParalyzed(me), clearServedLingering(me), setServedLingering(null, [[1, 1]])], [false, false, false]);
  // a code this page does not know, or one named twice, makes no marker of its own
  setServedLingering(me, [[99, 3], [GS_LINGER.silenced, 2], [GS_LINGER.silenced, 7]]);
  assert.deepEqual(marks(me), [['silenced', 2]]);
});

test('a marker is never saved and never told to the character’s home', () => {
  const me = body();
  setServedLingering(me, [[GS_LINGER.paralyze, 3]]);
  assert.deepEqual(sheetSliceOf(me).fx.map((a) => a.kind), ['waterWalking']);
  const snap = snapshotPlayer(me);
  assert.deepEqual(snap.activeEffects.map((a) => a.kind), ['waterWalking']);
  // a save that holds one all the same restores without it
  snap.activeEffects.push({ kind: 'paralyze', roundsRemaining: 3, served: true });
  const back = body();
  back.activeEffects = [];
  restorePlayer(back, snap);
  assert.deepEqual(back.activeEffects.map((a) => a.kind), ['waterWalking']);
});

test('the page’s host: a harm with the server’s word lands with no roll and no word back, an fx frame runs the round, and a new room clears the markers', { skip }, async () => {
  await magicFiles({ arena2: ARENA2 });
  let live = true;
  const rig = clientRig({ live: () => live });
  try {
    const harm = readGsHarm({ t: 'harm', i: 0, dmg: 7, sp: PARALYSIS, sl: 8, w: 1, ev: 5, sv: { o: GS_SPELL_WORD.held, m: 3, fx: [[GS_LINGER.paralyze, 6]] } });
    const landed = rig.host.landing(harm)(rig.puppet, rig.magic);
    assert.deepEqual([rig.took, landed.paralyzed, landed.damage, entityIsParalyzed(rig.player)], [[['health', 7], ['magicka', 3]], true, 7, true]);
    assert.ok(rig.lines.includes('You are paralyzed.'), JSON.stringify(rig.lines));
    assert.deepEqual([rig.sent, rig.rolled()], [[], 0], 'nothing goes back up, and nothing was rolled');
    assert.equal(rig.player.activeEffects.find(isServedEffect).bundleSpellIndex, PARALYSIS, 'the marker is the spell’s bundle');
    // a save the server said was made: the line, and nothing taken
    rig.host.landing(readGsHarm({ t: 'harm', i: 0, dmg: 0, sp: PARALYSIS, sl: 8, sv: { o: GS_SPELL_WORD.saved, fx: [[GS_LINGER.paralyze, 6]] } }))(rig.puppet, rig.magic);
    assert.deepEqual([rig.took.length, rig.lines.at(-1)], [2, 'Save versus spell made.']);
    // one the server reflected: said, and no `reflect` goes up, for the server has landed it
    rig.host.landing(readGsHarm({ t: 'harm', i: 0, dmg: 0, sp: PARALYSIS, sl: 8, sv: { o: GS_SPELL_WORD.reflected, fx: [[GS_LINGER.paralyze, 6]] } }))(rig.puppet, rig.magic);
    assert.deepEqual([rig.sent, rig.puppet.entity.activeEffects, rig.rolled()], [[], [], 0]);
    // a round with no scene's door: the list alone
    setPlayerDoor(null);
    assert.equal(rig.host.rounds({ t: 'fx', l: [[GS_LINGER.paralyze, 5]], f: 64 }), true);
    assert.deepEqual([marks(rig.player), rig.took.length], [[['paralyze', 5]], 2]);
    // with the scene's door: through the player's sinks; a dead player takes nothing, and its markers still follow
    setPlayerDoor({ servedRound: (round) => roundServed(round, rig.player, sinksOf(rig.took)) });
    assert.equal(rig.host.rounds({ t: 'fx', l: [[GS_LINGER.paralyze, 4]], f: 64 }), true);
    assert.deepEqual([marks(rig.player), rig.took.at(-1)], [[['paralyze', 4]], ['fatigue', 64]]);
    // a malformed frame, or a socket that is not live, changes nothing
    assert.equal(rig.host.rounds({ t: 'fx', l: [[7, 1]] }), false);
    live = false;
    assert.equal(rig.host.rounds({ t: 'fx', l: [] }), false);
    live = true;
    assert.deepEqual(marks(rig.player), [['paralyze', 4]]);
    // a new welcome: the last room's hold is gone, and so it is when the door closes
    rig.host.welcome();
    assert.deepEqual([marks(rig.player), entityIsParalyzed(rig.player)], [[], false]);
    setServedLingering(rig.player, [[GS_LINGER.silenced, 2]]);
    rig.host.stop();
    assert.deepEqual(marks(rig.player), []);
  } finally {
    setPlayerDoor(null);
    rig.host.stop();
  }
});

test('the cast engine’s own door runs a served round through the player’s sinks, and takes nothing from a dead player', { skip }, async () => {
  await magicFiles({ arena2: ARENA2 });
  const rig = clientRig({ live: () => true });
  try {
    rig.magic.update(1 / 60, [0, 0, 0], [0, 0, -1], 1.8, [0, 0, 0]);
    assert.equal(rig.host.rounds({ t: 'fx', l: [[GS_LINGER.continuousDamageFatigue, 3]], f: 64, m: 2 }), true);
    assert.deepEqual([rig.took, marks(rig.player)], [[['magicka', 2], ['fatigue', 64]], [['continuousDamageFatigue', 3]]]);
    rig.player.health = 0;
    assert.equal(rig.host.rounds({ t: 'fx', l: [], f: 64 }), true);
    assert.deepEqual([rig.took.length, marks(rig.player)], [2, []]);
  } finally {
    setPlayerDoor(null);
    rig.host.stop();
  }
});

test('a server’s room against the page: the page is held exactly as long as the server holds its seat, and freed by its word', { skip }, async () => {
  await magicFiles({ arena2: ARENA2 });
  const { foes, used: [f], book } = await room([[1.2, 0, 0]]);
  foes.spells.landsOnSeats();
  foes.nowMs = 1000;
  const seat = caster([0, 0, 0], []);
  foes.vitals.ledger(seat, 1000);
  const rig = clientRig({ live: () => true });
  const route = (frame) => (frame.t === 'harm' ? rig.host.landing(readGsHarm(frame))?.(rig.puppet, rig.magic) : frame.t === 'fx' ? rig.host.rounds(frame) : null);
  try {
    const list = [0, 0.99];
    foes.rolls = () => (list.length ? list.shift() : 0.99);
    foes.spells._harm(seat, f, book.get(PARALYSIS));
    route(seat.sent.at(-1));
    assert.deepEqual([foes.spells.magic.paralysed(seat), entityIsParalyzed(rig.player)], [true, true]);
    let at = foes.nowMs;
    let rounds = 0;
    while (foes.spells.magic.paralysed(seat) && rounds++ < 200) {
      const from = seat.sent.length;
      foes.spells.magic.step((at += ROUND_MS));
      for (const frame of seat.sent.slice(from)) route(frame);
      assert.equal(entityIsParalyzed(rig.player), foes.spells.magic.paralysed(seat), `round ${rounds}`);
    }
    assert.ok(rounds > 1, 'it held for rounds');
    assert.deepEqual([entityIsParalyzed(rig.player), marks(rig.player), rig.rolled()], [false, [], 0]);
  } finally {
    setPlayerDoor(null);
    rig.host.stop();
  }
});

test('the page’s socket hands an `fx` frame to the player’s markers, and the next welcome takes them off', async () => {
  class FakeSocket {
    static last = null;
    constructor() {
      this.sent = [];
      FakeSocket.last = this;
    }
    send(s) {
      this.sent.push(JSON.parse(s));
    }
    close() {}
  }
  const stats = { speed: 50, running: 30, swimming: 30 };
  const floor = colliderOfPlace({ v: 1, room: 'dungeon:4242', buckets: [{ key: 'floor', tris: [-60, 0, -60, 60, 0, -60, 60, 0, 60, -60, 0, -60, 60, 0, 60, -60, 0, 60] }] });
  const motor = new PlayerMotor(floor, stats);
  motor.spawn(0, 0, 0);
  const modes = { mode: 'dungeon', dungeonCtx: { foes: [], weaponRig: () => ({ playerWeapon: { sheathed: false } }), actions: { collectSaveData: () => [] } }, setDungeonAuthority() {}, applyDungeonFoes: () => true };
  const session = { room: 'dungeon:m4242', mintToken: async () => 'tok' };
  const was = playerEntity.activeEffects;
  playerEntity.activeEffects = [];
  setPlayerDoor(null);
  try {
    createGsShadowHost(motor, () => session, modes, { url: 'ws://gs:8790', WebSocketImpl: FakeSocket, now: () => 0, log() {} });
    motor.update(1 / 60, { forward: 0, strafe: 0 }, 0);
    await new Promise((r) => setImmediate(r));
    const sock = FakeSocket.last;
    sock.onopen();
    const hear = (frame) => sock.onmessage({ data: JSON.stringify(frame) });
    hear({ t: 'welcome', stats, foes: true });
    hear({ t: 'fx', l: [[GS_LINGER.paralyze, 3]] });
    assert.deepEqual([marks(playerEntity), entityIsParalyzed(playerEntity)], [[['paralyze', 3]], true]);
    hear({ t: 'welcome', stats, foes: true });
    assert.deepEqual(marks(playerEntity), []);
  } finally {
    playerEntity.activeEffects = was;
  }
});

test('the cast engine lands no touch on a foe of its own that the server holds, and still lands a missile there', { skip }, async () => {
  await magicFiles({ arena2: ARENA2 });
  const rig = clientRig({ live: () => true });
  const mine = { dead: false, ai: { feet: [0, 0, 1.5], height: 1.8 }, entity: { level: 1, health: 40, maxHealth: 40, magicka: 0, maxMagicka: 0, skills: new Array(40).fill(30), stats: { willpower: 30 }, career: {}, activeEffects: [] } };
  const landed = [];
  const sinks = { hurt: (n) => landed.push(n), heal() {}, drainMagicka() {}, restoreMagicka() {}, drainFatigue() {}, restoreFatigue() {} };
  setLedHost({ doorOf: () => ({ held: (f) => f === mine }) });
  try {
    const bolt = { ...rig.touch, name: 'Bolt', rangeType: 2, effects: [fx(4, 0, { durationBase: 0 })] };
    assert.equal(rig.magic.applySpellToFoe(rig.touch, 5, mine, null, undefined, sinks), null, 'the server lands a touch on it');
    assert.deepEqual(landed, []);
    assert.ok(rig.magic.applySpellToFoe(bolt, 5, mine, null, undefined, sinks), 'a missile is the page\'s still');
    assert.ok(landed.length >= 1);
    // a foe the server does not hold takes the touch here, as it always did
    setLedHost({ doorOf: () => ({ held: () => false }) });
    assert.ok(rig.magic.applySpellToFoe(rig.touch, 5, mine, null, undefined, sinks));
  } finally {
    setLedHost(null);
    rig.host.stop();
  }
});
