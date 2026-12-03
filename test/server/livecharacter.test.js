// The characters the game server holds in memory (game-server/src/live): a character changed there and saved is the
// one the store reads back, a save writes only what moved, an item id is one row whoever saves first, and what a crash
// left unsaved comes back from the journal.
import { test, after } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, readdirSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { DatabaseSync } from 'node:sqlite';
import { WEAPONS } from '../../src/characters/weapons.js';
import { ARROW_TEMPLATE } from '../../src/systems/inventory.js';
import { stackKeyOf } from '../../src/net/realm/pieceBook.js';
import { characterTables, writeCharacter, readCharacter, loadCharacter, applyChanges } from '../../game-server/src/store/characterStore.js';
import { LiveCharacter, gathered, gather, changesOf, POS_STEP } from '../../game-server/src/live/liveCharacter.js';
import { openChangeLog, readChangeLog } from '../../game-server/src/live/changeLog.js';
import { createCharacterHost, sqliteStore, SAVE_AGAIN_MS } from '../../game-server/src/live/characterHost.js';

const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const sword = (more = {}) => ({ group: 'Weapons', templateIndex: WEAPONS.Longsword, material: 6, currentCondition: 100, maxCondition: 100, stackCount: 1, ...more });
const arrows = (/** @type {number} */ n) => ({ group: 'Weapons', templateIndex: ARROW_TEMPLATE, stackCount: n });
const ARROWS = stackKeyOf(arrows(1));
const save = () => ({
  name: 'Aldric',
  level: 7,
  goldPieces: 345,
  stats: { strength: 55 },
  bankAccounts: [{ gold: 20 }],
  quest: { machine: { quests: [{ id: 3 }] } },
  items: [sword({ uid: U(1) }), arrows(40), sword({ uid: U(2), material: 7 })],
  wagonItems: [sword({ uid: U(3) }), arrows(5)],
});
const dirs = [];
after(() => {
  for (const d of dirs) rmSync(d, { recursive: true, force: true });
});
const tmp = () => {
  const d = mkdtempSync(join(tmpdir(), 'dfo-live-'));
  dirs.push(d);
  return d;
};
/** A database holding the characters named, each from `save()`. */
function stood(...ids) {
  const db = new DatabaseSync(':memory:');
  characterTables(db);
  let n = 500;
  for (const id of ids) writeCharacter(db, { charId: id, player: `p-${id}`, save: save(), seq: 0 }, { mint: () => U(n++) });
  return db;
}
const live = (/** @type {any} */ db, /** @type {string} */ id) => new LiveCharacter(id, /** @type {any} */ (loadCharacter(db, id)));
/** What the store holds of a character, in the shape `rows()` gives, with its parts' sums. */
function kept(/** @type {any} */ db, /** @type {string} */ id) {
  const c = live(db, id);
  return { ...JSON.parse(JSON.stringify(c.rows())), parts: [...c.parts].map(([name, p]) => [name, p.sum]).sort(), seq: c.rev };
}
const held = (/** @type {LiveCharacter} */ c) => ({ ...JSON.parse(JSON.stringify(c.rows())), parts: [...c.parts].map(([name, p]) => [name, p.sum]).sort(), seq: c.rev });
const writes = (/** @type {any} */ db) => Number(db.prepare('SELECT total_changes() AS n').get().n);

test('a character changed in memory and saved is the character the store reads back, whatever was done to it', () => {
  const db = stood('a');
  const c = live(db, 'a');
  let seed = 7;
  const roll = (/** @type {number} */ n) => ((seed = (seed * 1103515245 + 12345) >>> 0) >>> 8) % n;
  let next = 100;
  const owed = gathered();
  const places = ['pack', 'wagon', 'bag', 'room:OnlineHome [MapID=1, BuildingKey=2]#0'];
  for (let step = 0; step < 600; step++) {
    const uids = [...c.items.keys()];
    const act = roll(9);
    if (act === 0) c.put(U(next++), sword({ material: roll(9) }), places[roll(places.length)]);
    else if (act === 1 && uids.length) c.drop(uids[roll(uids.length)]);
    else if (act === 2 && uids.length) c.move(uids[roll(uids.length)], places[roll(places.length)]);
    else if (act === 3 && uids.length) c.alter(uids[roll(uids.length)], sword({ currentCondition: roll(100) }));
    else if (act === 4) c.pile(places[roll(places.length)], ARROWS, 1 + roll(30), arrows(1));
    else if (act === 5) c.unpile(places[roll(places.length)], ARROWS, 1 + roll(20));
    else if (act === 6) c.earn(1 + roll(500));
    else if (act === 7) c.pay(1 + roll(400));
    else c.set(roll(2) ? 'stats' : 'level', roll(2) ? { strength: 40 + roll(60) } : 1 + roll(30));
    if (roll(4) === 0) {
      const d = c.take();
      if (d) gather(owed, d);
    }
    // a save now and then, as the host makes one: everything owed, over the change the store holds
    if (roll(40) === 0 && owed.n) {
      assert.equal(applyChanges(db, 'a', c.saved, changesOf(owed)), true);
      c.saved = owed.n;
      Object.assign(owed, gathered());
      if (!c.changed) assert.deepEqual(kept(db, 'a'), held(c), `after step ${step}`);
    }
  }
  const last = c.take();
  if (last) gather(owed, last);
  if (owed.n) assert.equal(applyChanges(db, 'a', c.saved, changesOf(owed)), true);
  assert.deepEqual(kept(db, 'a'), held(c));
  assert.ok(c.rev > 50, 'the walk did something');
  // and it is still the save the game loads: every row in a list, the rows of a room the save has not in its pack
  const back = /** @type {any} */ (readCharacter(db, 'a'));
  const listed = back.save.items.length + back.save.wagonItems.length + (back.save.bagItems ?? []).length;
  assert.deepEqual([back.save.goldPieces, back.save.level, listed], [c.gold, c.level, c.items.size + c.piles.size]);
});

test('a save writes only the rows that moved, and its number guards it', () => {
  const db = stood('a');
  const c = live(db, 'a');
  c.put(U(9), sword(), 'pack');
  const one = /** @type {any} */ (c.take());
  assert.deepEqual([one.n, one.items.length, Object.keys(one).sort()], [1, 1, ['items', 'n']]);
  assert.equal(one.items[0][2], c.end('pack') - POS_STEP, 'at the end of its place, a gap past the last');
  const before = writes(db);
  assert.equal(applyChanges(db, 'a', 0, one), true);
  assert.equal(writes(db) - before, 2, 'the character row for its number, and the one piece');
  // the same change again, or any change over a number the store no longer holds, writes nothing
  const at = writes(db);
  assert.equal(applyChanges(db, 'a', 0, one), false);
  assert.equal(writes(db), at);
  c.pay(45);
  c.set('stats', { strength: 60 });
  const two = /** @type {any} */ (c.take());
  assert.deepEqual([two.n, two.cols, Object.keys(two.sheet)], [2, ['Aldric', 7, 300], ['stats']]);
  assert.equal(applyChanges(db, 'a', 1, two), true);
  const back = /** @type {any} */ (loadCharacter(db, 'a'));
  assert.deepEqual([back.seq, back.gold, back.sheet.stats, back.sheet.bankAccounts], [2, 300, { strength: 60 }, [{ gold: 20 }]], 'one field of the sheet set, the others as they were');
  c.set('bankAccounts', undefined);
  assert.equal(applyChanges(db, 'a', 2, /** @type {any} */ (c.take())), true);
  assert.equal('bankAccounts' in /** @type {any} */ (loadCharacter(db, 'a')).sheet, false);
  assert.equal(c.take(), null, 'nothing changed, nothing to take');
});

test('the character refuses what it does not hold, and only the server\'s fields are set', () => {
  const c = live(stood('a'), 'a');
  assert.equal(c.pay(346), false);
  assert.equal(c.gold, 345);
  assert.equal(c.pay(345), true);
  assert.equal(c.held('pack', ARROWS), 40);
  assert.equal(c.unpile('pack', ARROWS, 41), false);
  assert.equal(c.held('pack', ARROWS), 40, 'nothing taken');
  assert.equal(c.unpile('pack', ARROWS, 40), true);
  assert.equal(c.held('pack', ARROWS), 0);
  assert.throws(() => c.put(U(1), sword(), 'bag'), /here already/);
  assert.throws(() => c.put('not-an-id', sword(), 'bag'), /no piece id/);
  assert.throws(() => c.set('quest', {}), /not the server's field/);
  assert.throws(() => c.earn(-5), /no amount/);
  assert.equal(c.drop(U(99)), null);
  assert.equal(c.move(U(99), 'bag'), false);
});

test('an item id is one row, whichever of two characters saves first', () => {
  for (const giverFirst of [true, false]) {
    const db = stood('a', 'b');
    const a = live(db, 'a');
    const b = live(db, 'b');
    const piece = a.drop(U(1));
    b.put(U(1), piece, 'pack');
    const [da, dbb] = [/** @type {any} */ (a.take()), /** @type {any} */ (b.take())];
    if (giverFirst) assert.deepEqual([applyChanges(db, 'a', 0, da), applyChanges(db, 'b', 0, dbb)], [true, true]);
    else assert.deepEqual([applyChanges(db, 'b', 0, dbb), applyChanges(db, 'a', 0, da)], [true, true]);
    assert.deepEqual(db.prepare('SELECT char_id FROM character_items WHERE uid = ?').all(U(1)).map((r) => r.char_id), ['b'], `giver first: ${giverFirst}`);
    assert.equal(live(db, 'a').items.has(U(1)), false);
  }
});

test('the journal: what a crash left unsaved comes back, and a file goes once its changes are saved', async () => {
  const dir = tmp();
  const db = stood('a', 'b');
  const log = openChangeLog(dir, { timer: false, fileMs: 0 });
  const host = createCharacterHost({ store: sqliteStore(db), log, timer: false });
  const a = /** @type {LiveCharacter} */ (await host.load('a'));
  const b = /** @type {LiveCharacter} */ (await host.load('b'));
  a.put(U(9), sword(), 'pack');
  a.pay(45);
  host.collect();
  log.sync();
  b.pile('pack', ARROWS, 10, arrows(1));
  host.collect();
  a.earn(5);
  host.collect();
  log.sync();
  assert.equal(readdirSync(dir).length, 2, 'two files, a stretch each');
  const want = [held(a), held(b)];
  assert.equal(kept(db, 'a').seq, 0, 'nothing was saved: the game server stops here, as in a crash');

  // the next run reads the journal before anyone plays
  const log2 = openChangeLog(dir, { timer: false });
  const host2 = createCharacterHost({ store: sqliteStore(db), log: log2, timer: false });
  assert.equal(readChangeLog(dir).changes.get('a')?.length, 2);
  assert.equal(await host2.recover(dir), 2);
  assert.deepEqual([kept(db, 'a'), kept(db, 'b')], want);
  assert.equal(readdirSync(dir).length, 0, 'the old files are gone once they are saved');
  assert.equal(await host2.recover(dir), 0);

  // in a run that saves, a file goes as soon as the store holds every change in it
  const c = /** @type {LiveCharacter} */ (await host2.load('a'));
  c.earn(1);
  host2.collect();
  log2.sync();
  assert.equal(readdirSync(dir).length, 1);
  assert.equal(await host2.flush(), 0);
  c.earn(1);
  host2.collect();
  log2.sync();
  assert.equal(readdirSync(dir).length, 1, 'the saved file went when the next was begun');
  log2.close();
});

test('the host: one read for many askers, each character saved at its own moment, and let go once saved', async () => {
  const db = stood('a', 'b');
  let reads = 0;
  let now = 1_000_000;
  const store = sqliteStore(db);
  const host = createCharacterHost({ store: { load: (id) => (reads++, store.load(id)), save: store.save }, clock: () => now, saveEveryMs: 60_000, timer: false });
  const [a1, a2] = await Promise.all([host.load('a'), host.load('a')]);
  assert.equal(a1, a2);
  assert.equal(await host.load('a'), a1);
  assert.equal(reads, 1);
  assert.equal(await host.load('nobody'), null);
  const a = /** @type {LiveCharacter} */ (a1);
  const b = /** @type {LiveCharacter} */ (await host.load('b'));
  a.earn(10);
  a.earn(10);
  b.earn(1);
  await Promise.resolve();
  assert.deepEqual([a.rev, host.stats().owing], [1, 2], 'the changes of one act are one change, gathered when the act is done');
  assert.equal(host.look(now + 29_000), 0, 'none is due before half the wait');
  now += 61_000;
  assert.equal(host.look(), 2);
  await host.unload('b');
  assert.deepEqual([host.get('b'), kept(db, 'b').gold, kept(db, 'a').gold], [null, 346, 365]);
  assert.equal(host.stats().owing, 0);
  // a character nothing changed is let go without a write
  const before = writes(db);
  assert.equal(await host.unload('a'), true);
  assert.equal(writes(db), before);
});

test('the host: a save that fails loses nothing, and what changes while a save is out is owed on top of it', async () => {
  const db = stood('a');
  const store = sqliteStore(db);
  let now = 1_000_000;
  let fail = true;
  /** @type {(() => void) | null} */
  let release = null;
  const errors = [];
  const host = createCharacterHost({
    store: {
      load: store.load,
      save: async (id, base, changes) => {
        if (fail) throw new Error('the line is down');
        await new Promise((go) => (release = () => go(undefined)));
        return store.save(id, base, changes);
      },
    },
    clock: () => now,
    timer: false,
    onError: (what) => errors.push(what),
  });
  const a = /** @type {LiveCharacter} */ (await host.load('a'));
  a.put(U(9), sword(), 'pack');
  assert.equal(await host.unload('a'), false, 'it is not let go unsaved');
  assert.deepEqual([host.get('a'), errors.length, host.stats().failed], [a, 1, 1]);
  fail = false;
  assert.equal(host.look(now + SAVE_AGAIN_MS - 1), 0, 'tried again after a wait');
  now += SAVE_AGAIN_MS;
  assert.equal(host.look(), 1);
  await Promise.resolve();
  a.earn(7);
  host.collect();
  assert.equal(host.look(now + 120_000), 0, 'no second save while one is out');
  /** @type {any} */ (release)();
  await new Promise((r) => setImmediate(r));
  assert.deepEqual([kept(db, 'a').seq, kept(db, 'a').gold, a.saved], [1, 345, 1], 'the first save holds what it was sent');
  now += 120_000;
  assert.equal(host.look(), 1);
  await new Promise((r) => setImmediate(r));
  /** @type {any} */ (release)();
  await new Promise((r) => setImmediate(r));
  assert.deepEqual(kept(db, 'a'), held(a));
  assert.equal(kept(db, 'a').gold, 352);
});
