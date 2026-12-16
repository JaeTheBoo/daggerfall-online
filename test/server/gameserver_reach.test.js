// How far the game server's rooms reach (src/net/gsReach.js): the word the server and the relay both read, and the
// first step past the Bay's public dungeons, a private instance of one, built whole as its page builds it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { GS_REACHES, gsReachOf, gsReaches } from '../../src/net/gsReach.js';
import { loadGameFiles, dungeonLevel, createLevelSource } from '../../game-server/src/levels.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { gsRunsLayout, gsDungeonRoom, gsInstanceRoom, gsWholeRoom } from '../../server/src/gsDungeons.js';
import { instanceRoomOf } from '../../src/net/instanceRoom.js';

const ARENA2 = process.env.ARENA2_PATH;
const files = ARENA2 ? loadGameFiles(ARENA2) : null;
const OWNER = 'ab'.repeat(8);
const EPOCH = '0badf00d';
const inst = (base) => instanceRoomOf(base, { owner: OWNER, epoch: EPOCH });
const CEMETERY = 'dungeon:m131233';
/** A dungeon the online world draws medium: its public room carries `.m`, and its instance is the dungeon whole. */
const MEDIUM_ID = 2484750;
const HOLD = 'dungeon:m187853213';

test('reach: the word is one of four, each holding the ones before it, and anything else is the Bay', () => {
  assert.deepEqual(GS_REACHES, ['bay', 'dungeons', 'indoors', 'all']);
  for (const [said, want] of [[undefined, 'bay'], ['', 'bay'], ['nonsense', 'bay'], ['1', 'bay'], [' Dungeons ', 'dungeons'], ['indoors', 'indoors'], ['ALL', 'all']])
    assert.equal(gsReachOf(said), want, String(said));
  assert.deepEqual(GS_REACHES.map((r) => gsReaches(r, 'dungeons')), [false, true, true, true]);
  assert.deepEqual(GS_REACHES.map((r) => gsReaches(r, 'all')), [false, false, false, true]);
  assert.equal(gsReaches(undefined, 'bay'), true);
});

test('reach: an instance of a dungeon is built whole under its own key, only where the reach holds dungeons', { skip: !files }, () => {
  const key = inst(`dungeon:m${MEDIUM_ID}`);
  assert.equal(dungeonLevel(files, key), null, 'the Bay alone: no instance');
  assert.equal(dungeonLevel(files, key, undefined, { reach: 'bay' }), null);
  const level = dungeonLevel(files, key, undefined, { reach: 'dungeons' });
  assert.equal(level.roomKey, key, 'under its own key');
  // the public room is the dungeon drawn medium, and the instance Daggerfall's own layout
  const medium = dungeonLevel(files, `dungeon:m${MEDIUM_ID}.m`);
  assert.ok(level.dungeon.blocks.length > medium.dungeon.blocks.length, `${level.dungeon.blocks.length} blocks against ${medium.dungeon.blocks.length}`);
  assert.equal(level.location.mapTableData.mapId >>> 0, MEDIUM_ID);
  // the starting dungeon, which a character keeps as its own
  assert.ok(dungeonLevel(files, inst(HOLD), undefined, { reach: 'dungeons' }).dungeon.blocks.length > 0);
  // an instance at the world's layout is that layout under its own key, at the reach its public room has
  const drawnKey = `dungeon:m${MEDIUM_ID}.m.i${OWNER}.${EPOCH}`;
  const drawn = dungeonLevel(files, drawnKey);
  assert.deepEqual([drawn.roomKey, drawn.dungeon.blocks.length], [drawnKey, medium.dungeon.blocks.length], 'the medium build, the Bay alone');
  assert.equal(dungeonLevel(files, `dungeon:m${MEDIUM_ID}.s.i${OWNER}.${EPOCH}`, undefined, { reach: 'all' }), null, 'a layout the world does not draw is no instance');
  assert.equal(dungeonLevel(files, inst('dungeon:m1'), undefined, { reach: 'all' }), null, 'a dungeon the files do not hold has none');
  // the whole public room of a dungeon drawn medium is a quest's dungeon where no instance can be had: the same build
  const wholeKey = `dungeon:m${MEDIUM_ID}`;
  assert.equal(dungeonLevel(files, wholeKey), null, 'the Bay alone builds the size the world draws');
  const whole = dungeonLevel(files, wholeKey, undefined, { reach: 'dungeons' });
  assert.deepEqual([whole.roomKey, whole.dungeon.blocks.length], [wholeKey, level.dungeon.blocks.length]);
  assert.equal(dungeonLevel(files, `dungeon:m${MEDIUM_ID}.s`, undefined, { reach: 'all' }), null, 'a size the world does not draw is no room');
  // the source reads the reach it was made with
  assert.equal(createLevelSource(ARENA2)(key), null);
  assert.equal(createLevelSource(ARENA2, undefined, { reach: 'dungeons' })(key).roomKey, key);
});

test('reach: the server stands an instance\'s foes, the whole dungeon\'s', { skip: !files }, async () => {
  const whole = dungeonLevel(files, inst(CEMETERY), undefined, { reach: 'dungeons' });
  const foes = new RoomFoes({ level: whole, log: () => {} });
  await foes.stand(1);
  const open = new RoomFoes({ level: dungeonLevel(files, CEMETERY), log: () => {} });
  await open.stand(1);
  assert.ok(foes.foes.length > 0);
  assert.equal(foes.foes.length, open.foes.length, 'the cemetery is whole in its public room too');
});

test('reach: the relay leaves an instance\'s layout foes to the server only where its own reach holds dungeons', () => {
  const on = { GAME_SERVER_FOES: 'wss://gs.example' };
  const key = inst(`dungeon:m${MEDIUM_ID}`);
  assert.equal(gsDungeonRoom(key), false, 'no public room');
  assert.equal(gsInstanceRoom(key), true);
  assert.equal(gsRunsLayout(on, key), false, 'the reach unset: the room\'s host runs them, as before');
  assert.equal(gsRunsLayout({ ...on, GS_REACH: 'bay' }, key), false);
  assert.equal(gsRunsLayout({ ...on, GS_REACH: 'dungeons' }, key), true);
  assert.equal(gsRunsLayout({ ...on, GS_REACH: 'all' }, key), true);
  assert.equal(gsRunsLayout({ GS_REACH: 'all' }, key), false, 'no game server, no reach');
  // the whole room of a dungeon drawn smaller goes with the instance
  const wholeKey = `dungeon:m${MEDIUM_ID}`;
  assert.deepEqual([gsDungeonRoom(wholeKey), gsWholeRoom(wholeKey), gsWholeRoom(`${wholeKey}.m`), gsWholeRoom(key)], [false, true, false, false]);
  assert.deepEqual([gsRunsLayout(on, wholeKey), gsRunsLayout({ ...on, GS_REACH: 'dungeons' }, wholeKey)], [false, true]);
  for (const base of ['dungeon:m1548576', 'dungeon:m700000']) assert.equal(gsWholeRoom(base), false, base);
  assert.equal(gsWholeRoom('dungeon:m211207'), true, 'the arena\'s undercroft, which the server builds whole');
  // a public room is the server's at any reach, as it was, and so is an instance at its layout
  assert.equal(gsRunsLayout(on, `dungeon:m${MEDIUM_ID}.m`), true);
  assert.equal(gsRunsLayout(on, inst(`dungeon:m${MEDIUM_ID}.m`)), true, 'every dungeon an instance: the Bay\'s reach still runs its foes');
  assert.equal(gsRunsLayout(on, inst(`dungeon:m${MEDIUM_ID}.s`)), false, 'a layout the world does not draw');
  // a sea vault and an id past MAPS.BSA's lanes are no dungeon the server builds, in an instance as in public
  for (const base of ['dungeon:m1548576', `dungeon:m${0x600 * 0x100000 + 500005}`, `dungeon:m${0x729 * 0x100000 + 5}`, 'dungeon:m700000'])
    assert.equal(gsInstanceRoom(inst(base)), false, base);
  // an Ocean Hole's abyss is a dungeon the server builds, as every one the port makes
  assert.equal(gsInstanceRoom(inst(`dungeon:m${0x600 * 0x100000 + 5}`)), true, 'the abyss');
  for (const none of [`interior:m9.2.i${OWNER}.${EPOCH}`, `dungeon:m${MEDIUM_ID}`, '', null]) assert.equal(gsInstanceRoom(none), false, String(none));
});
