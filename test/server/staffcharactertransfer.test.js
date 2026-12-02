// The staff page's Transfer (server-account/src/staffCharacterTransfer.js), driven through the real Worker on the
// node:sqlite database every account pin stands on (test/accountDb.mjs) with R2 beside it (test/realmSeat.mjs): every
// table that names a character is listed once, a preview changes nothing, a transfer moves the character's row, saves
// and rows to the new account and leaves the old account's own records, the new account plays it and the old cannot,
// and each refusal holds.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { standService, d1 } from '../accountDb.mjs';
import { seatRealm, freshSave, recordOf } from '../realmSeat.mjs';
import { staffWords, STAFF_SESSION_HEADER } from '../../server-account/src/staff.js';
import { STAFF_ROUTES } from '../../server-account/src/service.js';
import { CHARACTER_TRANSFER_PATH, TRANSFER_MOVES, TRANSFER_STAYS, TRANSFER_NAMES } from '../../server-account/src/staffCharacterTransfer.js';
import { NAME_COPIES } from '../../server-account/src/staffPlayers.js';
import { realmPrefix, REALM_CHARACTERS_MAX } from '../../server-account/src/realm.js';
import worker from '../../server-account/src/index.js';

const { subtle } = globalThis.crypto;
const encoder = new TextEncoder();
const nowSeconds = () => Math.floor(Date.now() / 1000);
const PASSWORD = 'a good long one';
const base64url = (bytes) => Buffer.from(bytes).toString('base64url');

/** A column that holds a realm character's id: `ci` is the character that claimed a Panoply piece. */
const CHARACTER_COLUMN_RE = /(^|_)char(_id)?$|^character_id$|^ci$/;
/** The character columns of a moved table with no account column beside them: the record a piece or a prize went to,
 *  the character a bounty is on, and the character claiming a piece. Each needs no change. */
const CHARACTER_ONLY_COLUMNS = Object.freeze({
  item_uids: ['claim_char'],
  sea_bounties: ['target_char'],
  sea_bounty_owed: ['target_char'],
  sea_prizes: ['to_char'],
  wild_escrow: ['to_char'],
});

async function extensionKey() {
  const pair = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const pub = base64url(new Uint8Array(await subtle.exportKey('raw', pair.publicKey)));
  let last = 0;
  const proof = async (what, handle, ts = Math.max(nowSeconds(), last + 1)) => {
    last = Math.max(last, ts);
    const signature = await subtle.sign({ name: 'Ed25519' }, pair.privateKey, encoder.encode(staffWords(what, handle.toLowerCase(), ts)));
    return { pub, ts, sig: base64url(new Uint8Array(signature)) };
  };
  return { pub, proof };
}

/** The Worker with Chief (an Admin) and Asynian (a Moderator) signed in to the panel, and Giver's character to move. */
async function stand() {
  const chiefKey = await extensionKey();
  const service = await standService({
    DEVELOPER_HANDLES: 'SirMcMobdon', MODERATOR_HANDLES: 'Asynian', OWNER_HANDLES: 'SirMcMobdon', OWNER_KEYS: `SirMcMobdon:${chiefKey.pub}`,
  });
  const database = service.env.DB._raw;
  const staff = async (path, body = {}, token = null) => {
    const response = await service.fetch(`https://accounts.invalid${path}`, {
      method: 'POST',
      headers: { 'content-type': 'application/json', 'cf-connecting-ip': '203.0.113.9', ...(token ? { [STAFF_SESSION_HEADER]: token } : {}) },
      body: JSON.stringify(body),
    });
    return { status: response.status, body: await response.json().catch(() => null) };
  };
  for (const handle of ['SirMcMobdon', 'Asynian']) await service.registered(handle);
  const chief = (await staff('/v1/staff/login', { handle: 'SirMcMobdon', password: PASSWORD, ...(await chiefKey.proof('login', 'SirMcMobdon')) })).body;
  const invite = await staff('/v1/staff/invite', { handle: 'Asynian' }, chief.session);
  const moderatorKey = await extensionKey();
  const moderator = (await staff('/v1/staff/enroll', { handle: 'Asynian', password: PASSWORD, invite: invite.body.invite, ...(await moderatorKey.proof('enroll', 'Asynian')) })).body;
  assert.ok(chief.session && moderator.session);
  const admin = (body) => staff(CHARACTER_TRANSFER_PATH, body, chief.session);
  const giver = await service.registered('Giver');
  const taker = await service.registered('Taker');
  const seated = await seatRealm(service.env, giver.secret, 'Wanderer');
  const row = (id = seated.id) => ({ ...database.prepare('SELECT * FROM realm_characters WHERE id = ?').get(id) });
  const audits = (act) => database.prepare('SELECT act, target, detail, outcome FROM staff_audit WHERE act = ? ORDER BY id').all(act)
    .map((entry) => ({ ...entry, detail: entry.detail ? JSON.parse(entry.detail) : null }));
  /** A checkpoint of `save` by `who`, one on from where the row stands, under the row's lease. */
  const checkpoint = async (who, id, save) => {
    const now = row(id);
    const response = await worker.fetch(new Request(`https://accounts.invalid/v1/realm/${id}/data`, {
      method: 'PUT',
      headers: { authorization: `Bearer ${who.secret}`, 'x-realm-lease': now.lease ?? '0'.repeat(32), 'x-realm-seq': String(now.seq + 1) },
      body: JSON.stringify(save),
    }), service.env);
    return response.status;
  };
  const roster = async (who) => {
    const response = await worker.fetch(new Request('https://accounts.invalid/v1/realm', { headers: { authorization: `Bearer ${who.secret}` } }), service.env);
    return (await response.json()).characters.map((character) => character.id);
  };
  return { ...service, database, staff, admin, moderator, giver, taker, character: seated.id, row, audits, checkpoint, roster };
}

let serial = 0;
/** One row in `table`: `values`, and a value of its own for every other column that needs one. Seeded with the
 *  foreign keys and the checks off, so a row stands for its table's shape alone. A row the character already has
 *  where the table keeps one a character is left as it is. */
function seedRow(database, table, values) {
  const row = { ...values };
  for (const column of database.prepare(`PRAGMA table_info(${JSON.stringify(table)})`).all()) {
    if (column.name in row) continue;
    // a state of its own too, so no default (an 'open' listing) makes the row business still open
    const filled = column.pk || (column.notnull && column.dflt_value == null) || column.name === 'state' || column.name === 'status';
    if (filled) row[column.name] = /INT|REAL/i.test(column.type) ? ++serial : `seed${++serial}`;
  }
  const names = Object.keys(row);
  database.exec('PRAGMA foreign_keys = OFF');
  database.exec('PRAGMA ignore_check_constraints = ON');
  try {
    database.prepare(`INSERT OR IGNORE INTO ${table} (${names.join(', ')}) VALUES (${names.map(() => '?').join(', ')})`).run(...names.map((name) => row[name]));
  } finally {
    database.exec('PRAGMA ignore_check_constraints = OFF');
    database.exec('PRAGMA foreign_keys = ON');
  }
}

const countWhere = (database, table, conditions) => {
  const names = Object.keys(conditions);
  return database.prepare(`SELECT COUNT(*) AS n FROM ${table} WHERE ${names.map((name) => `${name} = ?`).join(' AND ')}`).get(...names.map((name) => conditions[name])).n;
};

test('every table that names a character is listed once: moved by its pairs, or kept with its reason', () => {
  const database = d1()._raw;
  const tables = database.prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'").all().map((entry) => entry.name);
  const columnsOf = (table) => database.prepare(`PRAGMA table_info(${JSON.stringify(table)})`).all().map((column) => column.name);
  const naming = new Set(['realm_characters', ...tables.filter((table) => columnsOf(table).some((column) => CHARACTER_COLUMN_RE.test(column)))]);
  const moved = new Set(TRANSFER_MOVES.map(([table]) => table));
  const kept = new Set(Object.keys(TRANSFER_STAYS));
  assert.deepEqual([...naming].filter((table) => !moved.has(table) && !kept.has(table)), [], 'a table that names a character is listed in TRANSFER_MOVES or TRANSFER_STAYS');
  assert.deepEqual([...moved].filter((table) => kept.has(table)), [], 'no table is both moved and kept');
  assert.deepEqual([...moved, ...kept].filter((table) => !naming.has(table)), [], 'no listed table is gone or names no character');
  for (const table of moved) {
    const columns = columnsOf(table);
    const paired = TRANSFER_MOVES.filter((pair) => pair[0] === table);
    for (const [, accountColumn, characterColumn] of paired) assert.ok(columns.includes(accountColumn) && columns.includes(characterColumn), `${table}: ${accountColumn}, ${characterColumn}`);
    const unpaired = columns.filter((column) => CHARACTER_COLUMN_RE.test(column) && !paired.some((pair) => pair[2] === column));
    assert.deepEqual(unpaired, CHARACTER_ONLY_COLUMNS[table] ?? [], `${table}: a character column with an account beside it is a pair in TRANSFER_MOVES`);
  }
  assert.equal(STAFF_ROUTES.has(CHARACTER_TRANSFER_PATH), true, 'the door is a staff door');
});

test("every account name kept beside a moved row takes the new account's name, as a rename would write it", () => {
  const moved = new Set(TRANSFER_MOVES.map(([table]) => table));
  const named = TRANSFER_NAMES.map(([table, nameColumn]) => `${table}.${nameColumn}`);
  const besideMoved = NAME_COPIES.filter(([table, , scope]) => moved.has(table) && scope).map(([table, nameColumn]) => `${table}.${nameColumn}`);
  assert.deepEqual([...named].sort(), [...besideMoved].sort());
  for (const [table, , accountColumn, characterColumn] of TRANSFER_NAMES) {
    assert.ok(TRANSFER_MOVES.some((pair) => pair[0] === table && pair[1] === accountColumn && pair[2] === characterColumn), `${table}: the name sits beside a moved pair`);
  }
});

test("a Moderator is refused and written down; an unknown account or character is named so", async () => {
  const service = await stand();
  const refused = await service.staff(CHARACTER_TRANSFER_PATH, { id: service.character, to: 'Taker' }, service.moderator.session);
  assert.deepEqual([refused.status, refused.body], [403, { error: 'staff-admin' }]);
  assert.equal((await service.admin({ id: service.character, to: 'Nobody' })).body.error, 'no-player');
  assert.equal((await service.admin({ id: 'r00000000000000000000', to: 'Taker' })).body.error, 'no-realm-character');
  assert.equal(service.row().player, service.giver.id, 'nothing moved');
});

test('the preview changes nothing and counts every pair; the transfer moves each one, leaves the account records, and the saves follow', async () => {
  const service = await stand();
  const { database, giver, taker, character } = service;
  const other = 'r0000000000000000beef';
  // gold held for the character and goods it has not collected are open business, so the seeded rows are settled
  const settled = { market_gold: { gold: 0 }, market_deliveries: { collected: 1 } };
  for (const [table, accountColumn, characterColumn] of TRANSFER_MOVES) {
    seedRow(database, table, { [accountColumn]: giver.id, [characterColumn]: character, ...settled[table] });
    seedRow(database, table, { [accountColumn]: giver.id, [characterColumn]: other, ...settled[table] });
  }
  seedRow(database, 'serpent_kills', { account: giver.id, char_id: character });
  seedRow(database, 'motherlode_strikes', { player: giver.id, char_id: character });
  seedRow(database, 'realm_census', { player: giver.id, char_id: 'offline-one' });
  seedRow(database, 'discord_links', { player_id: giver.id, char_id: character });
  database.prepare('UPDATE homes SET owner_name = ? WHERE player = ? AND char_id = ?').run('Giver', giver.id, character);
  seedRow(database, 'homes', { player: giver.id, char_id: character, owner_name: 'The Lantern Guild', guild_id: 'guild-hall-1' });
  const before = service.row();
  const saveBefore = recordOf(service.env, character);
  // a seeded row can write another by a trigger (a guild store's ledger line), so another character's rows are counted
  const othersBefore = TRANSFER_MOVES.map(([table, accountColumn, characterColumn]) => countWhere(database, table, { [accountColumn]: giver.id, [characterColumn]: other }));

  const preview = await service.admin({ id: character, to: 'Taker' });
  assert.equal(preview.status, 200, JSON.stringify(preview.body));
  assert.deepEqual(preview.body.refusals, []);
  assert.deepEqual([preview.body.from.id, preview.body.to.id, preview.body.to.characters, preview.body.to.most], [giver.id, taker.id, 0, REALM_CHARACTERS_MAX]);
  for (const [table] of TRANSFER_MOVES) assert.ok(preview.body.moves[table] >= TRANSFER_MOVES.filter((pair) => pair[0] === table).length, table);
  assert.deepEqual(service.row(), before, 'a preview moves nothing');

  const done = await service.admin({ id: character, to: 'Taker', seq: before.seq, note: 'The player asked to move it to their new account.', confirm: true });
  assert.equal(done.status, 200, JSON.stringify(done.body));
  assert.deepEqual([done.body.ok, done.body.from, done.body.to], [true, giver.id, taker.id]);
  TRANSFER_MOVES.forEach(([table, accountColumn, characterColumn], index) => {
    assert.equal(countWhere(database, table, { [accountColumn]: giver.id, [characterColumn]: character }), 0, `${table}: nothing left on the old account`);
    assert.ok(countWhere(database, table, { [accountColumn]: taker.id, [characterColumn]: character }) >= 1, `${table}: moved`);
    assert.ok(othersBefore[index] >= 1, `${table}: another character's row was seeded`);
    assert.equal(countWhere(database, table, { [accountColumn]: giver.id, [characterColumn]: other }), othersBefore[index], `${table}: another character's row stays`);
  });
  assert.equal(countWhere(database, 'serpent_kills', { account: giver.id, char_id: character }), 1, "an account's record stays");
  assert.equal(countWhere(database, 'motherlode_strikes', { player: giver.id, char_id: character }), 1);
  assert.equal(countWhere(database, 'realm_census', { player: giver.id }), 1, 'the offline census stays');
  assert.equal(database.prepare('SELECT char_id FROM discord_links WHERE player_id = ?').get(giver.id).char_id, null, "the old account's Discord card forgets it");
  assert.deepEqual([...new Set(database.prepare('SELECT owner_name FROM homes WHERE char_id = ? AND guild_id IS NULL').all(character).map((home) => home.owner_name))], ['Taker']);
  assert.equal(database.prepare('SELECT owner_name, player FROM homes WHERE guild_id = ?').get('guild-hall-1').owner_name, 'The Lantern Guild', 'a guild hall keeps its guild name');
  assert.deepEqual([...new Set(database.prepare('SELECT name FROM guild_members WHERE char_id = ?').all(character).map((member) => member.name))], ['Taker']);
  assert.notEqual(database.prepare('SELECT name FROM guild_members WHERE char_id = ?').get(other).name, 'Taker', "another character's place keeps its name");

  const after = service.row();
  assert.deepEqual([after.player, after.seq, after.lease], [taker.id, before.seq, null]);
  assert.ok(after.obj.startsWith(`${realmPrefix(taker.id)}${character}/`), 'the save sits in the new folder');
  assert.deepEqual(recordOf(service.env, character), saveBefore, 'the same save');
  assert.deepEqual([...service.env.SAVES._map.keys()].filter((key) => key.startsWith(`${realmPrefix(giver.id)}${character}/`)), [], 'no save is left in the old folder');
  const [audit] = service.audits('character-transfer');
  assert.deepEqual([audit.outcome, audit.target, audit.detail.to, audit.detail.char], ['ok', giver.id, taker.id, character]);
  assert.equal(countWhere(database, 'realm_findings', { player: taker.id, char_id: character, kind: 'staff' }), 1, 'a finding on the character says it moved');
});

test("the new account plays the character and the old cannot; crafted pieces it carries become the new account's", async () => {
  const service = await stand();
  const { database, giver, taker, character } = service;
  const carried = 'a1a1a1a1a1a1a1a1';
  const elsewhere = 'b2b2b2b2b2b2b2b2';
  const sibling = (await seatRealm(service.env, giver.secret, 'Sibling')).id;
  for (const [provenance, holder] of [[carried, character], [elsewhere, sibling]]) {
    database.prepare(`INSERT INTO products (provenance, owner, char_id, recipe, template, material, quality, seed, record, made_at)
      VALUES (?, ?, ?, 'longsword', 120, 5, 2, 1, '{}', 1)`).run(provenance, giver.id, character);
    database.prepare("INSERT INTO item_uids (uid, player, char_id, seen_seq, state, fp, at) VALUES (?, ?, ?, 1, 'held', '120:5', 1)").run(provenance, giver.id, holder);
  }
  assert.deepEqual((await service.roster(giver)).sort(), [character, sibling].sort());
  const done = await service.admin({ id: character, to: taker.id, seq: service.row().seq, note: 'Moved on request.', confirm: true });
  assert.equal(done.status, 200, JSON.stringify(done.body));
  assert.equal(database.prepare('SELECT owner FROM products WHERE provenance = ?').get(carried).owner, taker.id, 'a piece it carries');
  assert.equal(database.prepare('SELECT owner FROM products WHERE provenance = ?').get(elsewhere).owner, giver.id, 'a piece it made that another of the account carries stays');
  assert.deepEqual(await service.roster(giver), [sibling]);
  assert.deepEqual(await service.roster(taker), [character]);

  assert.notEqual(await service.checkpoint(giver, character, freshSave({ name: 'Wanderer', characterId: character })), 200, 'the old account cannot write it');
  const joined = await worker.fetch(new Request('https://accounts.invalid/v1/realm/join', {
    method: 'POST', headers: { 'content-type': 'application/json', authorization: `Bearer ${taker.secret}` }, body: JSON.stringify({ id: character }),
  }), service.env);
  assert.equal(joined.status, 200, 'the new account joins it');
  const record = recordOf(service.env, character);
  assert.equal(await service.checkpoint(taker, character, { ...record, goldPieces: record.goldPieces }), 200, 'and saves it');
  assert.ok(service.row().obj.startsWith(`${realmPrefix(taker.id)}${character}/`));
});

test('each refusal holds, is listed by the preview and written down, and moves nothing', async () => {
  const service = await stand();
  const { database, giver, taker, character } = service;
  const act = (more = {}) => service.admin({ id: character, to: 'Taker', seq: service.row().seq, note: 'A note.', confirm: true, ...more });
  const refusedWith = async (word, more = {}) => {
    const preview = await service.admin({ id: character, to: more.to ?? 'Taker' });
    assert.ok(preview.body.refusals.includes(word), `${word}: ${JSON.stringify(preview.body.refusals)}`);
    const answer = await act(more);
    assert.deepEqual([answer.status, answer.body.error], [409, word], word);
    assert.equal(service.row().player, giver.id, `${word}: nothing moved`);
  };

  assert.equal((await act({ note: '' })).body.error, 'staff-note');
  assert.equal((await act({ seq: service.row().seq - 1 })).body.error, 'seq');
  await refusedWith('transfer-same', { to: 'Giver' });

  const guest = await service.guest();
  const asGuest = await service.admin({ id: character, to: guest.id });
  assert.ok(asGuest.body.refusals.includes('transfer-guest'));

  database.prepare('UPDATE players SET banned_until = ? WHERE id = ?').run(nowSeconds() + 3600, taker.id);
  await refusedWith('transfer-banned');
  database.prepare('UPDATE players SET banned_until = 0 WHERE id = ?').run(taker.id);

  for (let index = 0; index < REALM_CHARACTERS_MAX; index++) {
    database.prepare('INSERT INTO realm_characters (id, player, name, created_at, updated_at) VALUES (?, ?, ?, 1, 1)').run(`r${String(index).padStart(20, 'c')}`, taker.id, `Full ${index}`);
  }
  await refusedWith('too-many-characters');
  database.prepare("DELETE FROM realm_characters WHERE player = ? AND name LIKE 'Full %'").run(taker.id);

  database.prepare("UPDATE realm_characters SET lineage_id = 'fam-abc-123456', person_id = 1 WHERE id = ?").run(character);
  await refusedWith('transfer-lineage');
  database.prepare('UPDATE realm_characters SET lineage_id = NULL, person_id = NULL WHERE id = ?').run(character);

  seedRow(database, 'realm_trades', { sid: 'trade-sid-1', a_player: giver.id, a_char: character, state: 'waiting', created_at: nowSeconds() });
  await refusedWith('trade-open');
  database.prepare('DELETE FROM realm_trades').run();

  seedRow(database, 'market_gold', { player: giver.id, char_id: character, gold: 25 });
  await refusedWith('realm-market-open');
  database.prepare('DELETE FROM market_gold').run();

  seedRow(database, 'card_stakes', { player: giver.id, char_id: character, status: 'held' });
  await refusedWith('cards-held');
  database.prepare('DELETE FROM card_stakes').run();

  seedRow(database, 'realm_wed_halves', { sid: 'union-sid-1', player: giver.id, char_id: character, partner: taker.id, partner_char: 'r1111111111111111111a' });
  await refusedWith('transfer-union');
  database.prepare('DELETE FROM realm_wed_halves').run();

  database.prepare('UPDATE realm_characters SET dead_at = ? WHERE id = ?').run(nowSeconds(), character);
  await refusedWith('dead');
  database.prepare('UPDATE realm_characters SET dead_at = NULL WHERE id = ?').run(character);

  const failed = service.audits('character-transfer').filter((row) => row.outcome === 'failed').map((row) => row.detail.error);
  assert.ok(['staff-note', 'seq', 'transfer-same', 'too-many-characters', 'dead'].every((word) => failed.includes(word)), JSON.stringify(failed));
  const moved = await act();
  assert.equal(moved.status, 200, JSON.stringify(moved.body));
});

test('a character in play moves too: its lease ends, so the old tab can never save it again', async () => {
  const service = await stand();
  const { giver, taker, character } = service;
  assert.ok(service.row().lease, 'seated and in play');
  const preview = await service.admin({ id: character, to: 'Taker' });
  assert.equal(preview.body.character.playing, true);
  const done = await service.admin({ id: character, to: 'Taker', seq: service.row().seq, note: 'Moved on request.', confirm: true });
  assert.deepEqual([done.status, done.body.playing], [200, true]);
  assert.deepEqual([service.row().player, service.row().lease], [taker.id, null]);
  assert.notEqual(await service.checkpoint(giver, character, freshSave({ name: 'Wanderer', characterId: character })), 200);
});
