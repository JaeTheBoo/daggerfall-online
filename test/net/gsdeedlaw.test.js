// The `deed` frame's law (src/net/gsDeedLaw.js), the page's door to it (src/systems/deedDoor.js) and the page's
// pocket shown from the server's roll (src/systems/talk/talk.js pickpocket `told`): what a page writes the server
// reads, a malformed frame is refused, a pocket waits for the server's roll and shows exactly it, and where the
// server runs nothing the page sends nothing and rolls as before.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readGsDeed, readGsDeedAnswer, deedMarkOf, DEED_ANSWER_MS } from '../../src/net/gsDeedLaw.js';
import { setDeedDoor, deedServed, tellDeed, askPocket, deedHeard, markOf, setDeedLayout, deedFoeOf } from '../../src/systems/deedDoor.js';
import { pickpocket } from '../../src/systems/talk/talk.js';
import { PICKPOCKET_DISTANCE } from '../../src/player/activate.js';
import { PICKPOCKET_REACH_M, seatDeed, pickPocket } from '../../game-server/src/seatDeeds.js';
import { SKILLS } from '../../src/systems/skills.js';
import { existsSync } from 'node:fs';
import { loadGameFiles, fieldLevel } from '../../game-server/src/levels.js';

const ARENA2 = process.env.ARENA2_PATH;
const filesSkip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
/** A front door the game's files hold: Stifylir's Guard's one building (region 44), in its street world:12,27. */
const DOOR = '44:Stifylir_s_Guard:16777216';

/** A class foe: a thief's mark (enemyBasics.js, 128 and up are classes). */
const BARD = 129;
import { activateMobileEnemy } from '../../src/player/mobileEnemyActivate.js';
import { createGsFoesHost } from '../../src/scenes/gsFoesHost.js';

test('deed law: each kind reads as the server takes it, and a malformed frame is refused (mutants: a tone outside the two; a foe\'s number not whole)', () => {
  assert.deepEqual(readGsDeed({ t: 'deed', k: 'pp', q: 3, m: 'p7.1' }), { k: 'pp', q: 3, m: 'p7.1' });
  assert.deepEqual(readGsDeed({ t: 'deed', k: 'pp', q: 4, i: 12, xs: 1 }), { k: 'pp', q: 4, i: 12, xs: true });
  assert.deepEqual(readGsDeed({ t: 'deed', k: 'tk', m: 's9', c: 2, o: 2 }), { k: 'tk', q: 0, m: 's9', c: 2, o: 2 });
  assert.deepEqual(readGsDeed({ t: 'deed', k: 'pl', c: 5, o: 0 }), { k: 'pl', q: 0, c: 5, o: 0 });
  assert.deepEqual(readGsDeed({ t: 'deed', k: 'dr', m: '12:3456', sn: 3 }), { k: 'dr', q: 0, m: '12:3456', sn: 3 });
  for (const bad of [
    { k: 'xx', m: 'a' },
    { k: 'pp' },
    { k: 'pp', i: 1.5 },
    { k: 'pp', i: 2, xs: 2 },
    { k: 'pp', m: 'has space' },
    { k: 'pp', m: 'x'.repeat(97) },
    { k: 'tk', m: 's', c: 1, o: 1 },
    { k: 'tk', c: 1, o: 0 },
    { k: 'pl', c: -1, o: 0 },
    { k: 'dr', m: 'd', sn: 256 },
    { k: 'pp', q: -1, m: 'p' },
  ])
    assert.equal(readGsDeed({ t: 'deed', ...bad }), null, JSON.stringify(bad));
  assert.deepEqual(readGsDeedAnswer({ t: 'deed', k: 'pp', q: 1, ok: 1, g: 4 }), { q: 1, ok: true, g: 4, no: false });
  assert.deepEqual(readGsDeedAnswer({ t: 'deed', k: 'pp', q: 1, ok: 0, g: 0, no: 1 }), { q: 1, ok: false, g: 0, no: true });
  assert.equal(readGsDeedAnswer({ t: 'deed', k: 'pp', q: 1, ok: 1, g: 7 }), null, 'past the game\'s six gold');
  assert.equal(deedMarkOf('front door 7'), 'front_door_7');
  assert.equal(PICKPOCKET_REACH_M, Math.round(PICKPOCKET_DISTANCE * 100) / 100, 'steal mode\'s reach, as the page measures it');
});

test('deed door: unserved, nothing goes up; served, a pocket waits for the server\'s roll and a tone is told with its conversation (mutants: the door\'s live word not read)', async () => {
  const sent = [];
  let live = false;
  setDeedDoor({ live: () => live, send: (f) => (sent.push(f), true) });
  try {
    assert.equal(deedServed(), false);
    assert.equal(tellDeed({ k: 'tk', m: 's1', o: 0 }), false);
    assert.equal(await askPocket({ person: {} }), null);
    assert.equal(sent.length, 0, 'nothing went up where the server runs nothing');
    live = true;
    assert.equal(tellDeed({ k: 'tk', m: 's1', o: 0 }), true);
    assert.equal(readGsDeed(sent[0])?.k, 'tk', 'the told frame is one the server reads');
    const who = { _talkSeed: 42 };
    assert.equal(markOf(who), markOf(who), 'a person keeps one mark');
    const waiting = askPocket({ person: who });
    const ask = sent.at(-1);
    assert.deepEqual([ask.k, ask.m, readGsDeed(ask)?.m], ['pp', markOf(who), markOf(who)]);
    assert.equal(deedHeard({ t: 'deed', k: 'pp', q: ask.q, ok: 1, g: 5 }), true);
    assert.deepEqual(await waiting, { ok: true, g: 5 });
    const refused = askPocket({ foe: 3, xs: true });
    assert.deepEqual([sent.at(-1).i, sent.at(-1).xs], [3, 1]);
    deedHeard({ t: 'deed', k: 'pp', q: sent.at(-1).q, ok: 0, g: 0, no: 1 });
    assert.equal(await refused, null, 'no attempt is shown as nothing');
    assert.ok(DEED_ANSWER_MS >= 1000);
  } finally {
    setDeedDoor(null);
  }
});

test('the server\'s deeds: each act counted once in its unit, a front door in the street alone, a held foe\'s pocket a class foe\'s within reach, rolled on the game\'s dice (mutants: each once dropped; the street not read; a monster\'s pocket; the reach; the gold\'s roll)', { skip: filesSkip }, () => {
  let dice = [0];
  const room = { foes: { rolls: () => dice.shift() ?? 0, rest: new Map(), foes: [] }, level: /** @type {any} */ (fieldLevel(loadGameFiles(/** @type {string} */ (ARENA2)), 'world:12,27')), picks: new Map() };
  const sent = [];
  /** @type {any[]} */
  const fed = [];
  const seat = { account: 'a', ci: 'c', shadow: { motor: { pos: [0, 0, 0] } }, sheet: { skills: Array(35).fill(40), level: 5, items: [] }, sheetFrom: 'stock', events: { declined: new Set(), held: new Map(), onEvent: (/** @type {any} */ ev) => fed.push(ev) }, send: (/** @type {any} */ f) => sent.push(f) };
  const held = (/** @type {number} */ s) => seat.events.held.get(s)?.n ?? 0;
  const deed = (/** @type {any} */ f) => seatDeed(room, seat, /** @type {any} */ (readGsDeed({ t: 'deed', ...f })));
  deed({ k: 'tk', m: 's1', c: 1, o: 0 });
  deed({ k: 'tk', m: 's1', c: 1, o: 0 });
  deed({ k: 'tk', m: 's1', c: 1, o: 2 });
  deed({ k: 'pl', c: 9, o: 2 });
  deed({ k: 'pl', c: 9, o: 2 });
  deed({ k: 'dr', m: DOOR, sn: 0 });
  deed({ k: 'dr', m: DOOR, sn: 0 });
  assert.deepEqual([held(SKILLS.Etiquette), held(SKILLS.Streetwise), held(SKILLS.Lockpicking)], [1, 2, 1]);
  // a door its street holds, The Silver Badger Hostel's, told from no street
  room.level = { ...room.level, field: false };
  deed({ k: 'dr', m: '44:The_Silver_Badger_Hostel:16777216', sn: 0 });
  assert.equal(held(SKILLS.Lockpicking), 1, 'a front door is the street\'s');
  // a person: tried once; its roll the game's (Dice100 under the chance, past FailedRoll(33), Random.Range(0,6)+1)
  dice = [0, 0.99, 0.5];
  deed({ k: 'pp', q: 1, m: 'p1' });
  deed({ k: 'pp', q: 2, m: 'p1' });
  assert.deepEqual(sent.map((f) => [f.q, f.ok, f.g, f.no]), [[1, 1, 4, undefined], [2, 0, 0, 1]]);
  assert.deepEqual(fed, [{ ci: 'c', k: 'loot', gold: 4 }], "the coin goes to the character's home as loot, once");
  // a held foe: a monster has no pocket, a class foe out of reach is no attempt, one within reach is tried once
  const foe = (/** @type {number} */ t, /** @type {number} */ x) => ({ t, ai: { feet: [x, 0, 0] }, entity: { level: 5 } });
  room.foes.rest.set(1, foe(0, 1)).set(2, foe(BARD, 6)).set(3, foe(BARD, 2));
  dice = [0, 0];
  const asked = [1, 2, 3, 3].map((i) => pickPocket(room, seat, { i, xs: true }));
  assert.deepEqual(asked, [null, null, { ok: true, g: 0 }, null]);
  assert.equal(fed.length, 1, 'a pocket with nothing in it pays nothing');
  assert.equal(held(SKILLS.Pickpocket), 2, 'the person\'s and the foe\'s');
  // a dungeon's layout foe by its place, as the server holds it
  room.foes.foes = [foe(0, 1), foe(BARD, 1)];
  dice = [0, 0];
  assert.deepEqual([0, 1].map((i) => pickPocket(room, seat, { i, xs: false })), [null, { ok: true, g: 0 }]);
  assert.equal(held(SKILLS.Pickpocket), 3, 'and the layout foe\'s');
});

test('a held class foe\'s pocket, served, is asked of the server by the room\'s number, and its roll is what the player sees (mutants: the encounter\'s number not read)', async () => {
  const sent = [];
  setDeedDoor({ live: () => true, send: (f) => (sent.push(f), true) });
  try {
    const player = { level: 5, skills: Array(35).fill(5), goldPieces: 0, items: [] };
    const said = [];
    const foe = { _encId: 4, entity: { isClass: true, level: 3 }, ai: { isHostile: true } };
    const dice = () => {
      throw new Error('the page cast a die');
    };
    assert.equal(activateMobileEnemy(foe, 1, 'steal', player, { hud: (m) => said.push(m), modal: (m) => said.push(m), rolls: dice }), true);
    assert.deepEqual([sent.at(-1)?.k, sent.at(-1)?.i, sent.at(-1)?.xs], ['pp', 4, 1]);
    assert.equal(said.length, 0, 'nothing shows before the server rolls');
    deedHeard({ t: 'deed', k: 'pp', q: sent.at(-1).q, ok: 1, g: 2 });
    await new Promise((r) => setImmediate(r));
    assert.equal(said.length, 1);
    assert.equal(player.goldPieces, 0, "the server's gold comes through the character's home, and none of the page's");
    // a layout foe of a served dungeon, by the place the dungeon foes host names
    const laid = { entity: { isClass: true, level: 3 }, ai: { isHostile: true } };
    setDeedLayout((f) => (f === laid ? 7 : null));
    assert.equal(activateMobileEnemy(laid, 1, 'steal', player, { hud: (m) => said.push(m), modal: (m) => said.push(m), rolls: dice }), true);
    assert.deepEqual([sent.at(-1)?.i, sent.at(-1)?.xs], [7, undefined]);
    assert.deepEqual(deedFoeOf({ _gs: 2 }), { i: 2, xs: true });
    assert.equal(deedFoeOf({}), null, 'a foe the server does not hold is the page\'s');
  } finally {
    setDeedDoor(null);
    setDeedLayout(null);
  }
});

test('the dungeon foes host names a layout foe the server runs by its place, and no other (mutants: the layout\'s count not read; a companion named)', () => {
  const foes = [{ i: 'a' }, { companion: 1 }, { i: 'quest' }, { _surI: 9 }];
  const modes = { mode: 'dungeon', dungeonCtx: { foes, _layoutFoes: 2 }, applyDungeonFoes: () => true };
  const host = createGsFoesHost({}, modes, { send: () => true, log: () => {} });
  try {
    assert.equal(deedFoeOf(foes[0]), null, 'not before the server runs the room');
    host.welcome(true);
    host.apply({ lc: 2, f: [] });
    assert.deepEqual(foes.map((f) => deedFoeOf(f)?.i ?? null), [0, null, null, 9]);
    modes.mode = 'interior';
    assert.equal(deedFoeOf(foes[0]), null, 'and only in the dungeon');
  } finally {
    setDeedLayout(null);
  }
});

test('the page\'s pocket shows the server\'s roll exactly, and rolls nothing of its own then (mutants: told not read)', () => {
  const player = { level: 5, skills: Array(35).fill(5), goldPieces: 0, items: [] };
  const dice = () => {
    throw new Error('the page cast a die');
  };
  const gold = pickpocket(player, { rolls: dice, told: { ok: true, g: 3 } });
  assert.deepEqual([gold.success, gold.gold], [true, 3]);
  assert.equal(player.goldPieces, 0, "the server's coin comes through the character's home, not the page");
  const seq = [0, 0.99, 0.5];
  const mine = { ...player, goldPieces: 0, skills: Array(35).fill(100) };
  const own = pickpocket(mine, { rolls: () => seq.shift() ?? 0 });
  assert.deepEqual([own.gold, mine.goldPieces], [4, 4], 'where no server rolls, the page rolls its own and keeps it');
  const nothing = pickpocket(player, { rolls: dice, told: { ok: true, g: 0 }, nothingText: () => 'none' });
  assert.deepEqual([nothing.success, nothing.gold, nothing.message], [true, 0, 'none']);
  const caught = pickpocket({ ...player, crimeCommitted: 0 }, { rolls: dice, told: { ok: false, g: 0 } });
  assert.equal(caught.success, false);
});
