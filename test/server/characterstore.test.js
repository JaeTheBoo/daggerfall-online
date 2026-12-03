// A character as rows (game-server/src/store/characterRows.js, characterStore.js) and the importer that takes the
// realm's characters over (tools/importCharacters.mjs): a save taken apart and put back is the same save, an item id
// is one character's alone, and a snapshot of the account service's storage comes over whole.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, writeFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { gzipSync, gunzipSync } from 'node:zlib';
import { DatabaseSync } from 'node:sqlite';
import { WEAPONS } from '../../src/characters/weapons.js';
import { ARROW_TEMPLATE } from '../../src/systems/inventory.js';
import { possessedItemLists } from '../../src/systems/item/possessedItems.js';
import { rowsOf, saveOf, placesOf, partsOf, restOf, PURSE_KIND } from '../../game-server/src/store/characterRows.js';
import { characterTables, writeCharacter, readCharacter } from '../../game-server/src/store/characterStore.js';
import { importCharacters, sameShape } from '../../tools/importCharacters.mjs';

const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const sword = (more = {}) => ({ group: 'Weapons', templateIndex: WEAPONS.Longsword, material: 6, currentCondition: 100, maxCondition: 100, stackCount: 1, ...more });
const arrows = (/** @type {number} */ n) => ({ group: 'Weapons', templateIndex: ARROW_TEMPLATE, stackCount: n });
const letter = (/** @type {number} */ value) => ({ group: 'MiscItems', templateIndex: 275, value, stackCount: 1 });
/** Ids given in turn, so a test names them. */
const minter = (from = 900) => {
  let n = from;
  return () => U(n++);
};

/** A save that holds something in every place a character has, and things in the world that are not its own. */
const richSave = () => ({
  name: 'Aldric',
  level: 7,
  goldPieces: 345,
  stats: { strength: 55 },
  bankAccounts: [{ gold: 20 }],
  rentedRooms: [{ mapId: 5, buildingKey: 9 }],
  ownedShip: 0,
  quest: { machine: { quests: [{ id: 3 }] } },
  discovery: { places: [1, 2, 3] },
  items: [sword({ uid: U(1) }), sword({ material: 7 }), arrows(40), letter(500), null],
  wagonItems: [sword({ uid: U(2) }), arrows(5)],
  bagItems: [],
  otherItems: [sword({ uid: U(3), currentCondition: 1 })],
  dragonKeep: { name: 'Vex', bags: [arrows(9)] },
  sceneCache: {
    scenes: [
      { sceneName: 'Caravan [WAGONS1]', lootContainers: [{ key: 'container:0', items: [sword({ uid: U(4) }), arrows(10)] }, { key: 'container:1', items: null }] },
      { sceneName: 'OnlineHome [MapID=77, BuildingKey=5]', lootContainers: [{ items: [arrows(3)] }], decorItems: { chest1: [sword({ uid: U(5) })] }, decorOwn: { rug: sword({ uid: U(6) }) }, droppedPiles: [{ items: [sword({ uid: U(60) })] }] },
      { sceneName: 'SailingCabin [UID=boat-1]', lootContainers: [{ items: [sword({ uid: U(7) })] }] },
      { sceneName: 'DaggerfallInterior [MapID=5, BuildingKey=9]', lootContainers: [{ items: [arrows(2)] }] },
      { sceneName: 'DaggerfallInterior [MapID=1050578, BuildingKey=16777216]', lootContainers: [{ items: [sword({ uid: U(8) })] }] },
      { sceneName: 'DaggerfallInterior [MapID=999, BuildingKey=1]', lootContainers: [{ items: [sword({ uid: U(61) }), arrows(77)] }] },
    ],
  },
  modData: {
    'come-sail-away': { placedBoats: [{ UID: 'boat-1', Items: [arrows(6)] }], packedCargoes: { c1: [sword({ uid: U(9) })] } },
    NavalCombat: { party: { party: [{ name: 'Mate', items: [sword({ uid: U(10) })] }] } },
    Revenant: { list: [{ id: 'r1', sworn: true, companion: { items: [arrows(4)], gear: { head: sword({ uid: U(11) }) } } }, { id: 'r2', sworn: false, companion: { items: [sword({ uid: U(62) })] } }] },
  },
  world: { piles: [{ items: [sword({ uid: U(63) })] }] },
});

test('character rows: a save taken apart and put back is the same save, and the rows are what the character holds', () => {
  const save = richSave();
  const rows = rowsOf(save, { mint: minter() });
  // every place the home counts as the character's own is a place of rows, and no other is
  const held = possessedItemLists(save, { crossed: true });
  const places = placesOf(save);
  assert.equal(places.filter((p) => p.list).length + places.filter((p) => p.hold).length, held.length);
  for (const p of places) if (p.list) assert.ok(held.includes(p.list), p.place);
  assert.equal(rows.items.length + rows.stacks.length, held.reduce((n, l) => n + l.length, 0));
  // columns, the server's sheet, and the rest
  assert.deepEqual([rows.name, rows.level, rows.gold, Object.keys(rows.sheet).sort(), 'goldPieces' in rows.rest], ['Aldric', 7, 345, ['bankAccounts', 'ownedShip', 'rentedRooms', 'stats'], false]);
  // a piece with an id keeps it; the one with none is given one; the purse's letter is no piece
  assert.deepEqual([rows.minted, rows.items.map((r) => r.uid).sort().slice(0, 3), rows.stacks.filter((r) => r.kind === PURSE_KIND).length], [1, [U(1), U(2), U(3)], 1]);
  assert.deepEqual(rows.items.find((r) => r.uid === U(6)), { uid: U(6), place: 'set:OnlineHome [MapID=77, BuildingKey=5]#rug', pos: 0, item: sword() });
  // the world's things stay where they were, in the rest
  const text = JSON.stringify(rows.rest);
  for (const n of [60, 61, 62, 63]) assert.ok(text.includes(U(n)), `a piece that is not the character's own stays in the save: ${n}`);
  for (const n of [1, 4, 5, 6, 7, 8, 9, 10, 11]) assert.ok(!text.includes(U(n)), `a piece of its own is a row: ${n}`);
  const back = saveOf(rows);
  assert.deepEqual([back.strays, sameShape(back.save)], [0, sameShape(save)]);
  assert.equal(back.save.items[0].uid, U(1));
  assert.equal(back.save.items[4], null, 'even what is no item stands where it stood');
  // the rest as parts and back: a save with no mod keeps its empty shell
  assert.deepEqual(restOf(partsOf(rows.rest)), rows.rest);
  assert.deepEqual(restOf(partsOf({ a: 1, modData: {} })), { a: 1, modData: {} });
  assert.deepEqual(Object.keys(partsOf({ a: 1, quest: { x: 1 }, modData: { snowfall: [1] } })).sort(), ['misc', 'mod:snowfall', 'quest']);
});

test('character store: an item id is one character\'s alone, a save written again replaces its rows, and a row whose place is gone lands in the pack', () => {
  const db = new DatabaseSync(':memory:');
  characterTables(db);
  const mint = minter();
  const a = writeCharacter(db, { charId: 'a', player: 'p1', save: richSave(), seq: 4 }, { mint });
  assert.deepEqual([a.minted, a.items, a.partsWritten], [1, 12, a.parts]);
  // the player's own things are parts: the quests, the maps, each mod's record, and the small fields together
  assert.deepEqual(db.prepare('SELECT part FROM character_parts WHERE char_id = ? ORDER BY part').all('a').map((/** @type {any} */ r) => r.part), ['discovery', 'misc', 'mod:NavalCombat', 'mod:Revenant', 'mod:come-sail-away', 'quest', 'sceneCache', 'world']);
  // another character whose save names the same ids: its pieces are given ids of their own
  const b = writeCharacter(db, { charId: 'b', player: 'p2', save: { name: 'Brenna', level: 2, goldPieces: 1, items: [sword({ uid: U(1) }), sword({ uid: U(1) }), sword({ uid: U(500) })] } }, { mint });
  assert.equal(b.minted, 2);
  const ids = db.prepare('SELECT COUNT(*) AS n, COUNT(DISTINCT uid) AS u FROM character_items').get();
  assert.deepEqual([ids.n, ids.u], [15, 15]);
  assert.equal(db.prepare('SELECT char_id FROM character_items WHERE uid = ?').get(U(1)).char_id, 'a');
  assert.throws(() => db.prepare('INSERT INTO character_items (uid, char_id, place, pos, item) VALUES (?, ?, ?, ?, ?)').run(U(1), 'b', 'pack', 9, '{}'), /UNIQUE|constraint/i);
  const read = readCharacter(db, 'a');
  assert.deepEqual([read.player, read.seq, read.strays, sameShape(read.save)], ['p1', 4, 0, sameShape(richSave())]);
  // written again with the wagon's sword moved to the pack, and its own ids standing
  const moved = read.save;
  moved.items.push(moved.wagonItems.shift());
  const again = writeCharacter(db, { charId: 'a', player: 'p1', save: moved, seq: 5 }, { mint });
  assert.deepEqual([again.minted, again.partsWritten], [0, 0], 'only the rows moved: no part is written again');
  // a quest moves on: that one part is written, and no other
  moved.quest.machine.quests.push({ id: 4 });
  assert.equal(writeCharacter(db, { charId: 'a', player: 'p1', save: moved, seq: 6 }, { mint }).partsWritten, 1);
  assert.equal(db.prepare('SELECT place FROM character_items WHERE uid = ?').get(U(2)).place, 'pack');
  assert.equal(db.prepare('SELECT COUNT(*) AS n FROM character_items WHERE char_id = ?').get('a').n, 12);
  // the caravan's room gone from the rest: what was in it is not lost
  const scenes = JSON.parse(gunzipSync(db.prepare("SELECT data FROM character_parts WHERE char_id = 'a' AND part = 'sceneCache'").get().data).toString('utf8'));
  scenes.scenes = scenes.scenes.filter((/** @type {any} */ s) => !s.sceneName.startsWith('Caravan'));
  db.prepare("UPDATE character_parts SET data = ? WHERE char_id = 'a' AND part = 'sceneCache'").run(gzipSync(Buffer.from(JSON.stringify(scenes))));
  const stray = readCharacter(db, 'a');
  assert.deepEqual([stray.strays, stray.save.items.some((/** @type {any} */ it) => it?.uid === U(4))], [2, true]);
  assert.equal(readCharacter(db, 'nobody'), null);
});

test('import: a snapshot of the account service\'s storage comes over whole - each character\'s newest save as rows, packed or plain, and nothing of the source changed', () => {
  const dir = mkdtempSync(join(tmpdir(), 'dfo-import-'));
  try {
    mkdirSync(join(dir, 'blobs'));
    const accounts = new DatabaseSync(join(dir, 'accounts.sqlite'));
    accounts.exec('CREATE TABLE players (id TEXT PRIMARY KEY, handle TEXT); CREATE TABLE realm_characters (id TEXT PRIMARY KEY, player TEXT NOT NULL, seq INTEGER, obj TEXT, dead_at INTEGER, updated_at INTEGER);');
    accounts.prepare('INSERT INTO players VALUES (?, ?)').run('p1', 'aldric');
    const objects = new DatabaseSync(join(dir, 'objects.sqlite'));
    objects.exec('CREATE TABLE _mf_objects (key TEXT PRIMARY KEY, blob_id TEXT)');
    const put = (/** @type {string} */ id, /** @type {any} */ save, /** @type {boolean} */ packed, /** @type {number} */ at) => {
      // a character whose object is gone has a key and no bytes behind it
      const bytes = save === undefined ? null : Buffer.from(JSON.stringify(save));
      if (bytes) writeFileSync(join(dir, 'blobs', `blob-${id}`), packed ? gzipSync(bytes) : bytes);
      objects.prepare('INSERT INTO _mf_objects VALUES (?, ?)').run(`realm/p1/${id}/7-ab`, `blob-${id}`);
      accounts.prepare('INSERT INTO realm_characters VALUES (?, ?, ?, ?, ?, ?)').run(id, 'p1', 7, `realm/p1/${id}/7-ab`, null, at);
    };
    put('c1', richSave(), true, 10);
    put('c2', { name: 'Brenna', level: 2, goldPieces: 9, items: [sword({ uid: U(1) }), arrows(3)] }, false, 20);
    put('c3', undefined, false, 30);
    accounts.prepare('INSERT INTO realm_characters VALUES (?, ?, ?, ?, ?, ?)').run('c4', 'p1', 0, null, null, 40);
    accounts.close();
    objects.close();
    const out = join(dir, 'game.sqlite');
    const counts = importCharacters({ src: dir, out });
    assert.deepEqual(
      { ...counts, ms: 0, outBytes: 0, saveBytes: 0 },
      { characters: 4, imported: 2, empty: 1, unread: 1, items: 13, stacks: 11, minted: 2, strays: 0, differ: 0, saveBytes: 0, ids: 13, idsUnique: 13, outBytes: 0, ms: 0 },
    );
    const db = new DatabaseSync(out, { readOnly: true });
    assert.deepEqual(db.prepare('SELECT char_id, player, name, level, gold, seq, saved_at FROM characters ORDER BY char_id').all().map((r) => ({ ...r })), [
      { char_id: 'c1', player: 'p1', name: 'Aldric', level: 7, gold: 345, seq: 7, saved_at: 10 },
      { char_id: 'c2', player: 'p1', name: 'Brenna', level: 2, gold: 9, seq: 7, saved_at: 20 },
    ]);
    assert.equal(db.prepare('SELECT handle FROM players').get().handle, 'aldric', 'the account tables come with it');
    // the older character keeps the id both saves named
    assert.equal(db.prepare('SELECT char_id FROM character_items WHERE uid = ?').get(U(1)).char_id, 'c1');
    db.close();
  } finally {
    // a failed check may leave a database open, which Windows will not remove: the folder is the system's to clear
    try {
      rmSync(dir, { recursive: true, force: true });
    } catch {
      // left behind
    }
  }
});
