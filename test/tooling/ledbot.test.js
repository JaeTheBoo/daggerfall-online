// A load bot that fights foes the game server holds (tools/lib/ledBot.mjs) from a body in a cell of the open world
// (tools/lib/fieldBot.mjs). The fleet's figures are only worth reading if its bots do what a page does, so this runs
// one bot against the real room table and seats, through the client's own shadow host, and reads the server's side.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { loadGameFiles, fieldLevel } from '../../game-server/src/levels.js';
import { RoomTable } from '../../game-server/src/rooms.js';
import { seatPlayer, seatFrame, seatLeave } from '../../game-server/src/seats.js';
import { startFieldBody, nearestEdge, metresOfPixel, flatGround, FieldWalker, FIELD, UNITS_PER_M } from '../../tools/lib/fieldBot.mjs';
import { LedBrain, LED_FIGHT, ledFigures, resetLed } from '../../tools/lib/ledBot.mjs';
import { PlayerMotor } from '../../src/player/motor.js';
import { cellRoomOfWire, worldRoom, PIXEL_UNITS, WORLD_CELL } from '../../src/net/wire.js';
import { goldStack } from '../../src/systems/inventory.js';
import { roomContainerName, baseSignature } from '../../src/systems/roomLoot.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const files = skip ? null : loadGameFiles(ARENA2);
const STATS = { speed: 50, running: 30, swimming: 30 };
const BOT = 'bot-0001';
const settle = (ms = 5) => new Promise((r) => setTimeout(r, ms));
/** A cell's side in metres, and a home ten metres west of the edge between cells 12 and 13, in cell 12,27. */
const CELL_M = (WORLD_CELL * PIXEL_UNITS) / UNITS_PER_M;
const EDGE_X = 13 * CELL_M;
const HOME = [EDGE_X - 10, 0, metresOfPixel(200, 440)[2]];
const character = (health = 500) => ({
  level: 1, reflexes: 2, health, maxHealth: health, magicka: 50, maxMagicka: 50, fatigue: 100, maxFatigue: 100, skills: new Array(40).fill(20), skillUses: new Array(40).fill(0), items: [], activeEffects: [],
  stats: { strength: 50, agility: 50, luck: 50, speed: 50, endurance: 50, willpower: 50, intelligence: 50, personality: 50 }, career: {}, isPlayer: true,
});

/** One bot and a game server in one process: the bot's body through the client's shadow host, its brain on the same
 *  socket, and the server's rooms stepped twenty times a second of the test's clock. */
function world(t, { health = 500, fight = LED_FIGHT } = {}) {
  const lines = [];
  const log = (l) => lines.push(l);
  const rooms = new RoomTable({ placeOf: (key) => fieldLevel(files, key), log, onEvent: () => {} });
  const clock = { now: 1000 };
  const socks = [];
  const entity = character(health);
  const brain = new LedBrain({ rid: BOT, wild: true, entity, rand: () => 0.5, fight });
  class Bridge {
    constructor(url) {
      this.url = url;
      this.seat = null;
      this.sent = [];
      socks.push(this);
    }
    send(s) {
      const f = JSON.parse(s);
      this.sent.push(f);
      if (f.t !== 'hello') return void (this.seat && seatFrame(rooms, this.seat, s));
      const conn = {
        send: (out) => {
          const data = JSON.stringify(out);
          this.onmessage?.({ data });
          brain.heard(JSON.parse(data), clock.now);
        },
        close: (code, why) => this.onclose?.({ code, reason: why }),
        open: () => true,
      };
      this.seat = seatPlayer({ rooms, conn, roomKey: f.room, who: { s: 'acct-bot', n: 'Bot', rc: 1, ci: 'r0123456789abcdef0123' }, hello: f, log, clock: () => clock.now, foes: true, vitals: 'enforce' });
    }
    close() {
      if (this.seat) seatLeave(rooms, this.seat, clock.now, log);
      this.seat = null;
    }
  }
  const session = { room: null, id: BOT, mintToken: async () => 'tok' };
  const body = startFieldBody({ home: HOME, stats: STATS, mover: false, url: 'ws://gs:8790', session: () => session, WebSocketImpl: Bridge, entity, now: () => clock.now });
  session.room = body.roomNow();
  const sock = () => socks.at(-1);
  const send = (f) => {
    const s = sock();
    if (!s?.seat) return false;
    s.send(JSON.stringify(f));
    return true;
  };
  let steppedAt = -Infinity;
  /** `acted`, called between the bot's tick and the room's step: a test's hand on the server before it answers. */
  const hooks = { acted: null };
  /** One tick of the bot, `ms` later, as the fleet's thread runs it; the server's room steps when its tick is due. */
  const frame = (ms = 50) => {
    clock.now += ms;
    body.walker.step(ms / 1000);
    brain.act(body.walker.at, clock.now, { send });
    hooks.acted?.();
    if (!sock()?.seat || clock.now - steppedAt < 50) return;
    steppedAt = clock.now;
    rooms.get(session.room)?.step(clock.now);
  };
  /** The seat joins the room its session names: the mint, the socket's open, the hello and the welcome. */
  const knock = async () => {
    const before = socks.length;
    for (let k = 0; k < 40 && socks.length === before; k++) {
      frame();
      await settle(2);
    }
    sock().onopen();
    await settle(5);
    await sock().seat.welcomed;
    await rooms.get(session.room).foes.ready;
  };
  /** Frames until `until()` holds, the awaits between them letting the server build what it was asked for. */
  const play = async (until, most = 600) => {
    for (let k = 0; k < most && !until(); k++) {
      frame();
      if (k % 4 === 0) await settle(1);
    }
    return until();
  };
  t.after(() => {
    session.room = null;
    clock.now += 60_000;
    body.walker.step(0.05);
  });
  const foeOnServer = () => rooms.get(session.room)?.foes.rest.get(brain.foe?.i) ?? null;
  return { rooms, lines, clock, entity, brain, body, session, sock, frame, knock, play, foeOnServer, hooks };
}

test('field bot: a body in a cell is seated by the client’s own shadow host, told in the world’s metres, and a walker crosses an edge by its own feet', { skip }, async (t) => {
  const W = world(t);
  assert.equal(W.session.room, 'world:12,27');
  assert.equal(cellRoomOfWire(...[W.body.wire()[0], W.body.wire()[2]]), worldRoom(207, 440));
  await W.knock();
  const seat = W.sock().seat;
  W.frame();
  W.frame();
  const at = seat.shadow.motor.pos;
  assert.ok(Math.abs(at[0] - HOME[0]) < 0.5 && Math.abs(at[2] - HOME[2]) < 0.5, `the server believes the body at its home: ${[...at]}`);
  assert.deepEqual(nearestEdge(HOME), { axis: 0, at: EDGE_X });
  // a runner walks over its nearest edge and back: its cell changes as it goes
  const motor = new PlayerMotor(flatGround(), STATS);
  motor.spawn(0, 0, 0);
  const runner = new FieldWalker({ home: HOME, edge: nearestEdge(HOME), motor, mover: true, rand: () => 0.5 });
  const cells = new Set();
  let turned = 0;
  let side = runner.side;
  for (let k = 0; k < 4000; k++) {
    runner.step(0.05);
    cells.add(cellRoomOfWire(runner.at[0] * UNITS_PER_M, runner.at[2] * UNITS_PER_M));
    if (runner.side !== side) turned++;
    side = runner.side;
  }
  assert.deepEqual([...cells].sort(), ['world:12,27', 'world:13,27']);
  assert.ok(turned >= 2, `it turned back at each side: ${turned}`);
  assert.ok(Math.abs(runner.at[0] - EDGE_X) <= FIELD.pastEdgeM + 12, 'and stays by its edge');
});

test('led bot: it asks the server to hold a foe, leads it, swings and is swung at by the server’s rolls, and claims the body’s list', { skip }, async (t) => {
  const W = world(t);
  await W.knock();
  assert.equal(W.brain.served, true);
  // its first foe: asked for, stood by the server where the bot said, a foe of the wilds its page leads
  assert.ok(await W.play(() => W.brain.foe?.i != null), W.lines.join('\n'));
  const theirs = W.foeOnServer();
  assert.ok(theirs?.led && theirs.asked, 'the server holds it');
  assert.deepEqual([W.brain.tally.asks, W.brain.tally.stood, W.brain.tally.refused], [1, 1, 0]);
  // it falls when the test says: two blows that land would fell a bat before the bot had been swung at twice
  theirs.entity.maxHealth = theirs.entity.health = 10_000;
  // it walks at the bot, the server is told where it stands, and the blows both ways are the server's
  assert.ok(await W.play(() => W.brain.tally.verdicts >= 2 && W.brain.tally.harms >= 2), JSON.stringify(W.brain.tally));
  const near = Math.hypot(theirs.ai.feet[0] - W.body.walker.at[0], theirs.ai.feet[2] - W.body.walker.at[2]);
  assert.ok(near < LED_FIGHT.nearM + 1.5, `the server believes the foe at the bot’s side: ${near.toFixed(2)} m`);
  assert.ok(W.brain.tally.reports > 5 && W.brain.tally.swings >= W.brain.tally.verdicts && W.brain.tally.foeSwings >= W.brain.tally.harms);
  assert.ok(W.brain.waits.verdict.length >= 2 && W.brain.waits.stood.length === 1);
  // what the server rolled came off the bot's own health, and the two counts agree: the seat's record allows less
  // than this character shows, so the server's count is the lower one the bot was cut to. A roll may miss: the
  // fight goes on until one of the server's blows has taken something
  assert.ok(await W.play(() => W.brain.tally.hurt > 0, 2400), JSON.stringify(W.brain.tally));
  for (let k = 0; k < 30; k++) W.frame();
  // every swing was rolled: a blow the server refuses is counted apart from a miss, and this fight has none
  assert.equal(W.brain.tally.blowsRefused, 0, `${JSON.stringify(W.brain.tally)}\n${W.lines.join('\n')}`);
  const count = W.sock().seat.vitals.hp;
  assert.ok(W.brain.tally.hurt > 0 && W.entity.health < 500 && Math.abs(W.entity.health - count) <= W.brain.tally.hurt, `the bot at ${W.entity.health}, the server's count at ${count}`);
  // it falls by the server's word, its list comes, a place of it is claimed and granted, and the body is let go
  // the server's roll for its body is given the moment it falls: a dagger and 25 gold. The room's rolls are the
  // test's from here, low enough that the bot's next blow lands: a new character misses most of its swings
  theirs.entity.health = 0.5;
  W.rooms.get(W.session.room).foes.rolls = () => 0.01;
  W.hooks.acted = () => {
    const room = W.rooms.get(W.session.room);
    const box = theirs.dead ? room.foes.loot.boxes.get(`enc:${theirs.i}`) : null;
    if (!box || box.base) return;
    const items = [{ group: 'Weapons', templateIndex: 113, name: 'Dagger', material: 0, value: 10 }, goldStack(25)];
    box.base = { name: roomContainerName(room.foes.key, `enc:${theirs.i}`, box.terms.g), terms: { ...box.terms }, items, full: [null, 25], rejects: [], lootCap: null, champion: null, h: baseSignature(items) };
  };
  assert.ok(await W.play(() => W.brain.tally.kills === 1), JSON.stringify(W.brain.tally));
  assert.ok(await W.play(() => W.brain.tally.gone === 1, 900), `${JSON.stringify(W.brain.tally)}\n${W.lines.join('\n')}`);
  // the dagger, then the gold a piece at a time: its most claims, each granted
  assert.deepEqual([W.brain.tally.lists, W.brain.tally.claims, W.brain.tally.granted, W.brain.tally.claimsRefused, W.brain.tally.empty], [1, 3, 3, 0, 0], JSON.stringify(W.brain.tally));
  assert.equal(W.brain.foe, null);
  assert.equal(W.lines.some((l) => /refused|threw|closed:/.test(l)), false, W.lines.join('\n'));
  // the figures a step reports, and their reset
  const fig = ledFigures([W.brain]);
  assert.deepEqual([fig.fighters, fig.kills, fig.waits.verdict.length > 0], [1, 1, true]);
  resetLed(W.brain);
  assert.deepEqual([W.brain.tally.kills, W.brain.waits.verdict.length], [0, 0]);
});

test('led bot: over a cell’s edge it asks for its foe again by the same number, and the next room stands it at the health it had', { skip }, async (t) => {
  const W = world(t);
  await W.knock();
  assert.ok(await W.play(() => W.brain.foe?.i != null));
  const first = W.foeOnServer();
  first.entity.health = Math.max(2, Math.floor(first.entity.maxHealth / 2));
  const wounded = first.entity.health;
  assert.ok(await W.play(() => W.brain.foe.health != null && W.brain.foe.health <= wounded));
  const n = W.brain.foe.n;
  // the body crosses the edge: the session joins the next cell, as the fleet joins it when the body's cell changes
  W.body.motor.spawn(20, 0, 0);
  W.session.room = W.body.roomNow();
  assert.equal(W.session.room, 'world:13,27');
  await W.knock();
  assert.ok(await W.play(() => W.brain.tally.carryKept + W.brain.tally.carryLost === 1), JSON.stringify(W.brain.tally));
  assert.deepEqual([W.brain.tally.rooms, W.brain.tally.carried, W.brain.tally.carryKept, W.brain.tally.carryLost, W.brain.foe.n], [2, 1, 1, 0, n]);
  const again = W.foeOnServer();
  assert.ok(again && again !== first && again.entity.health <= wounded, 'the next room’s own copy, at the health the last one had');
});

test('led bot: a fighter the server’s blows fell lies a while, rises where it fell at half its health, and fights on', { skip }, async (t) => {
  const W = world(t, { health: 40 });
  await W.knock();
  assert.ok(await W.play(() => W.brain.foe?.i != null));
  // the server's count is the character's: at nothing it calls the death, and the bot's health follows
  W.entity.health = 0;
  assert.ok(await W.play(() => W.brain.tally.deaths === 1));
  assert.ok(await W.play(() => W.brain.tally.rises === 1, 1200), JSON.stringify(W.brain.tally));
  assert.equal(W.entity.health, 20);
  assert.ok(await W.play(() => W.lines.some((l) => l.includes('rose where it fell')), 1200), W.lines.join('\n'));
  assert.ok(W.lines.some((l) => l.includes(' fell (')), 'and the death was said');
});
