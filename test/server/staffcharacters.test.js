// The staff page's Characters tab on the account service: its reads and acts (server-account/src/staffCharacters.js) and
// a piece's Hold, Release and Revoke (server-account/src/staffRealm.js), driven through the real Worker on the
// node:sqlite database every account pin stands on (test/accountDb.mjs) with R2 beside it (test/realmSeat.mjs): every
// door an Admin's and a Moderator refused, the list in play now and the rest, one character's record and trends, its
// pieces named, a piece held until released and put back unequipped, one revoked for good, a purse lowered and an
// account's silver taken, never below nothing.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { standService } from '../accountDb.mjs';
import { seatRealm, freshSave, recordOf } from '../realmSeat.mjs';
import { staffWords, STAFF_SESSION_HEADER } from '../../server-account/src/staff.js';
import { REALM_ROUTES, HOLD_KEPT_UNTIL } from '../../server-account/src/staffRealm.js';
import { CHARACTER_ROUTES, CHARACTERS_PAGE, MARKS_STAFF_KIND, namedPiece, locationOf } from '../../server-account/src/staffCharacters.js';
import { foundOf, HOLD_HISTORY_MAX } from '../../server-account/src/staffCharacterHolds.js';
import { LAW_FADE_S } from '../../server-account/src/verdict.js';
import { STRIKES_FOR_TIMED } from '../../server-account/src/judge.js';
import { STAFF_ROUTES } from '../../server-account/src/service.js';
import { runCron, CRON_HOUR, HOUR_JOBS } from '../../server-account/src/cron.js';
import { SEIZED } from '../../server-account/src/ledger.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { applyRarity } from '../../src/systems/loot/lootRarity.js';
import { renownForXp } from '../../src/net/renown.js';
import { utcDay } from '../../src/net/marksLaw.js';
import { seeded } from '../honestItems.mjs';
import worker from '../../server-account/src/index.js';

const { subtle } = globalThis.crypto;
const encoder = new TextEncoder();
const nowSeconds = () => Math.floor(Date.now() / 1000);
const PASSWORD = 'a good long one';
const base64url = (bytes) => Buffer.from(bytes).toString('base64url');
const PIECE_ROUTES = ['/v1/staff/item/hold', '/v1/staff/item/release', '/v1/staff/item/revoke'];
/** A Rare dagger with its ledger id (systems/item/itemIds.js: a valuable piece's key). */
const piece = (uid, seed = 11) => ({ ...applyRarity(createWeapon(113, 1, seeded(7)), 'rare', seeded(seed)), uid });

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

/** The Worker with the panel set up: Chief (an Admin) and Asynian (a Moderator) signed in through the panel's own login. */
async function stand() {
  const chiefKey = await extensionKey();
  const service = await standService({
    DEVELOPER_HANDLES: 'SirMcMobdon', MODERATOR_HANDLES: 'Asynian', OWNER_HANDLES: 'SirMcMobdon', OWNER_KEYS: `SirMcMobdon:${chiefKey.pub}`, MARKS_OPEN: 'on',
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
  assert.ok(chief.session && moderator.session && moderator.role === 'moderator');
  const admin = (path, body = {}) => staff(path, body, chief.session);
  /** A checkpoint under the character's lease, one on. */
  const put = async (who, id, save) => {
    const row = database.prepare('SELECT lease, seq FROM realm_characters WHERE id = ?').get(id);
    const response = await worker.fetch(new Request(`https://accounts.invalid/v1/realm/${id}/data`, {
      method: 'PUT',
      headers: { authorization: `Bearer ${who.secret}`, 'x-realm-lease': row.lease ?? '0'.repeat(32), 'x-realm-seq': String(row.seq + 1) },
      body: JSON.stringify(save),
    }), service.env);
    return { status: response.status, body: await response.json().catch(() => null) };
  };
  /** A registered account seated as a realm character, `save` checkpointed over its first. */
  const seat = async (handle, save = null) => {
    const who = await service.registered(handle);
    const seated = await seatRealm(service.env, who.secret, handle);
    if (save) assert.equal((await put(who, seated.id, save)).status, 200, `${handle}'s save lands`);
    return { who, id: seated.id };
  };
  const row = (id) => ({ ...database.prepare('SELECT * FROM realm_characters WHERE id = ?').get(id) });
  const audits = (act) => database.prepare('SELECT act, target, detail, outcome FROM staff_audit WHERE act = ? ORDER BY id').all(act)
    .map((entry) => ({ ...entry, detail: entry.detail ? JSON.parse(entry.detail) : null }));
  return { ...service, database, staff, admin, chief, moderator, put, seat, row, audits };
}

test("every Characters door is listed among the staff panel's and is an Admin's: a Moderator is refused and written down", async () => {
  for (const route of [...CHARACTER_ROUTES, ...PIECE_ROUTES]) assert.ok(STAFF_ROUTES.has(route), route);
  for (const route of PIECE_ROUTES) assert.ok(REALM_ROUTES.includes(route), route);
  const service = await stand();
  for (const route of [...CHARACTER_ROUTES, ...PIECE_ROUTES]) {
    const refused = await service.staff(route, { id: 'r00000000000000000000', target: 'x', amount: 1, note: 'n' }, service.moderator.session);
    assert.deepEqual([refused.status, refused.body], [403, { error: 'staff-admin' }], route);
    const unsigned = await service.staff(route, {});
    assert.equal(unsigned.status, 401, route);
  }
  assert.ok(service.database.prepare("SELECT COUNT(*) AS n FROM staff_audit WHERE act = 'refused' AND outcome = 'denied'").get().n >= CHARACTER_ROUTES.length);
});

test('the list: the characters in play now by default, every other with the toggle, a name search, and pages that miss none', async () => {
  const service = await stand();
  const playing = await service.seat('Runner');
  const resting = await service.seat('Sleeper');
  service.database.prepare('UPDATE realm_characters SET lease = NULL WHERE id = ?').run(resting.id);
  const now = await service.admin('/v1/staff/characters', {});
  assert.equal(now.status, 200, JSON.stringify(now.body));
  assert.deepEqual(now.body.characters.map((character) => character.name), ['Runner']);
  assert.deepEqual([now.body.characters[0].playing, now.body.characters[0].account.name, now.body.inactive, now.body.next], [true, 'Runner', false, null]);
  const rest = await service.admin('/v1/staff/characters', { inactive: true });
  assert.deepEqual(rest.body.characters.map((character) => [character.name, character.playing]), [['Sleeper', false]]);
  // how many play now, whatever the page lists: a seat past its lease time is no longer counted
  assert.deepEqual([now.body.inPlay, rest.body.inPlay, (await service.admin('/v1/staff/characters', { q: 'slee' })).body.inPlay], [1, 1, 1]);
  service.database.prepare('UPDATE realm_characters SET lease_at = 1 WHERE id = ?').run(playing.id);
  assert.equal((await service.admin('/v1/staff/characters', {})).body.inPlay, 0);
  service.database.prepare('UPDATE realm_characters SET lease_at = ? WHERE id = ?').run(Math.floor(Date.now() / 1000), playing.id);
  assert.deepEqual((await service.admin('/v1/staff/characters', { q: 'slee' })).body.characters.map((character) => character.id), [resting.id], 'a search finds one at rest with the toggle off');
  const searchedPlaying = (await service.admin('/v1/staff/characters', { inactive: true, q: 'runner' })).body;
  assert.deepEqual([searchedPlaying.searched, searchedPlaying.characters.map((character) => [character.id, character.playing])], [true, [[playing.id, true]]], 'and one in play with it on');
  assert.deepEqual((await service.admin('/v1/staff/characters', { q: '%' })).body.characters, [], 'a wildcard is a letter');
  void playing;

  const owner = service.row(resting.id).player;
  const insert = service.database.prepare('INSERT INTO realm_characters (id, player, name, seq, bytes, created_at, updated_at) VALUES (?, ?, ?, 1, 0, 1, ?)');
  for (let index = 0; index < CHARACTERS_PAGE + 5; index++) insert.run(`r${String(index).padStart(20, '0')}`, owner, `Old ${index}`, 1000 + index);
  const seen = [];
  let from = null;
  for (let page = 0; page < 4; page++) {
    const answer = await service.admin('/v1/staff/characters', { inactive: true, ...(from ? { from } : {}) });
    assert.equal(answer.status, 200);
    seen.push(...answer.body.characters);
    from = answer.body.next;
    if (!from) break;
  }
  assert.equal(seen.length, CHARACTERS_PAGE + 6, 'every resting character once');
  // the account's name lists every character on the account, whatever each is called, page after page
  const ofAccount = [];
  for (let page = 0, cursor = null; page < 4; page++) {
    const answer = await service.admin('/v1/staff/characters', { q: 'sleeper', ...(cursor ? { from: cursor } : {}) });
    ofAccount.push(...answer.body.characters);
    cursor = answer.body.next;
    if (!cursor) break;
  }
  assert.equal(ofAccount.length, CHARACTERS_PAGE + 6, "all of the account's characters");
  assert.ok(ofAccount.every((character) => character.account.id === owner) && ofAccount.some((character) => character.name.startsWith('Old ')));
  assert.equal(new Set(seen.map((character) => character.id)).size, seen.length);
  assert.ok(seen.every((character, index) => index === 0 || seen[index - 1].savedAt >= character.savedAt), 'saved most lately first');
});

test("one character's record: its account, levels, place, gold, renown, the account's silver and standing", async () => {
  const service = await stand();
  const save = freshSave({ name: 'Wanderer', goldPieces: 250, locationKey: 'world', world: { pixel: { x: 207, y: 213 } } });
  const wanderer = await service.seat('Wanderer', save);
  const owner = service.row(wanderer.id).player;
  service.database.prepare('INSERT OR REPLACE INTO renown_tracks (player, char_id, name, xp, created_at, updated_at) VALUES (?, ?, ?, ?, 1, 1)').run(owner, wanderer.id, 'Wanderer', 5000);
  service.database.prepare("INSERT INTO marks_ledger (src_kind, src_id, dst_kind, dst_id, kind, amount, day, at, actor, who, rid) VALUES ('mint', NULL, 'account', ?, 'find', 40, ?, ?, ?, NULL, 'seed-1')")
    .run(owner, utcDay(nowSeconds()), nowSeconds(), owner);
  const answer = await service.admin('/v1/staff/character', { id: wanderer.id });
  assert.equal(answer.status, 200, JSON.stringify(answer.body));
  const record = answer.body;
  assert.deepEqual([record.character.id, record.character.name, record.character.playing, record.character.dead], [wanderer.id, 'Wanderer', true, false]);
  assert.deepEqual([record.account.id, record.account.name], [owner, 'Wanderer']);
  assert.deepEqual(record.location, { pixel: { x: 207, y: 213 }, key: 'world', indoors: false, dungeon: false });
  assert.deepEqual([record.gold.purse, record.renown.xp, record.renown.level], [250, 5000, renownForXp(5000)]);
  assert.deepEqual(record.silver, { balance: 40, of: 'account' });
  assert.deepEqual([record.standing.strikes, record.standing.bannedUntil, record.saved], [0, 0, true]);
  assert.equal(service.audits('character-read').length, 1);
  assert.deepEqual(await service.admin('/v1/staff/character', { id: 'r99999999999999999999' }), { status: 404, body: { error: 'no-realm-character' } });
  assert.deepEqual(locationOf({ world: { pixel: { x: 99999, y: 3 } } }).pixel, null, 'a pixel past the world is none');
  assert.deepEqual(locationOf({ locationKey: 'dungeon:12' }), { pixel: null, key: 'dungeon:12', indoors: false, dungeon: true });
});

test("trends: the character's gold carried from hour to hour and its level, the account's renown and silver, each marked whose", async () => {
  const service = await stand();
  const tracked = await service.seat('Tracked');
  const owner = service.row(tracked.id).player;
  const hour = Math.floor(nowSeconds() / 3600) * 3600;
  const wealth = service.database.prepare('INSERT INTO realm_wealth_hours (char_id, hour, player, level, gain, loss, played_s, checkpoints, tally) VALUES (?, ?, ?, ?, 0, 0, 60, 1, ?)');
  wealth.run(tracked.id, hour - 40 * 86400, owner, 2, JSON.stringify({ g: 10 }));
  wealth.run(tracked.id, hour - 3 * 3600, owner, 3, null);
  wealth.run(tracked.id, hour - 2 * 3600, owner, 4, JSON.stringify({ g: 900 }));
  service.database.prepare("INSERT INTO progress_hours (player, stream, hour, amount, played_s, over, claims) VALUES (?, 'renown', ?, 120, 60, 0, 1)").run(owner, hour - 3600);
  service.database.prepare("INSERT INTO marks_ledger (src_kind, src_id, dst_kind, dst_id, kind, amount, day, at, actor, who, rid) VALUES ('mint', NULL, 'account', ?, 'find', 30, ?, ?, ?, NULL, 'seed-t')")
    .run(owner, utcDay(nowSeconds()), nowSeconds(), owner);
  const answer = await service.admin('/v1/staff/character/trends', { id: tracked.id, days: 7 });
  assert.equal(answer.status, 200, JSON.stringify(answer.body));
  // the seat's own first save wrote this hour's row too: 100 gold, its level as the judge read it
  assert.equal(answer.body.gold.of, 'character');
  assert.deepEqual(answer.body.gold.points, [[hour - 3 * 3600, 10], [hour - 2 * 3600, 900], [hour, 100]], 'the older gold carried in and over the hour that told none');
  assert.deepEqual(answer.body.level.points.slice(0, 2), [[hour - 3 * 3600, 3], [hour - 2 * 3600, 4]]);
  assert.deepEqual(answer.body.renown, { of: 'account', points: [[hour - 3600, 120]] });
  assert.deepEqual(answer.body.silver, { of: 'account', points: [[utcDay(nowSeconds()) * 86400, 30, 0]] });
  assert.equal((await service.admin('/v1/staff/character/trends', { id: tracked.id, days: 99 })).body.days, 7, 'past the bound is the default');
});

test('pieces: every piece named, one held until released and put back unequipped, the hold never swept, and only a hold released', async () => {
  const service = await stand();
  const worn = { ...piece('a1a1a1a1a1a1a1a1', 12), equipSlot: 'RightHand' };
  const holder = await service.seat('Holder', freshSave({ name: 'Holder', items: [piece('b2b2b2b2b2b2b2b2'), worn] }));
  const items = await service.admin('/v1/staff/character/items', { id: holder.id });
  assert.equal(items.status, 200, JSON.stringify(items.body));
  assert.equal(items.body.items.length, 2);
  const wornRow = items.body.items.find((row) => row.key === 'a1a1a1a1a1a1a1a1');
  assert.deepEqual([wornRow.slot, wornRow.li, wornRow.i, typeof wornRow.name], ['RightHand', 0, 1, 'string']);
  assert.ok(wornRow.materialName, 'a weapon names its material');
  assert.deepEqual(items.body.held, []);

  const seq = service.row(holder.id).seq;
  assert.deepEqual(await service.admin('/v1/staff/item/hold', { id: holder.id, at: [0, 1], seq, note: '' }), { status: 400, body: { error: 'staff-note' } });
  const held = await service.admin('/v1/staff/item/hold', { id: holder.id, at: [0, 1], seq, note: 'looks copied' });
  assert.equal(held.status, 200, JSON.stringify(held.body));
  assert.deepEqual([held.body.ok, held.body.until], [true, null]);
  assert.deepEqual(recordOf(service.env, holder.id).items.map((item) => item.uid), ['b2b2b2b2b2b2b2b2'], 'gone from the save, so unequipped');
  const evidence = service.database.prepare('SELECT until, state, reason, detail FROM staff_evidence WHERE id = ?').get(held.body.evidence);
  assert.deepEqual([evidence.until, evidence.state, evidence.reason, JSON.parse(evidence.detail).hold], [HOLD_KEPT_UNTIL, 'kept', 'other', true]);
  assert.deepEqual({ ...service.database.prepare('SELECT char_id, state FROM item_uids WHERE uid = ?').get('a1a1a1a1a1a1a1a1') }, { char_id: SEIZED, state: 'escrow' });
  const listed = await service.admin('/v1/staff/character/items', { id: holder.id });
  assert.deepEqual([listed.body.items.length, listed.body.held.map((row) => [row.evidence, row.key, row.note])], [1, [[held.body.evidence, 'a1a1a1a1a1a1a1a1', 'looks copied']]]);
  await runCron(service.env, { cron: CRON_HOUR, nowS: nowSeconds() + 400 * 86400, jobs: HOUR_JOBS.filter(([name]) => name === 'staff-evidence') });
  assert.ok(service.database.prepare('SELECT id FROM staff_evidence WHERE id = ?').get(held.body.evidence), 'no sweep takes a hold');

  const taken = await service.admin('/v1/staff/item/take', { id: holder.id, at: [0, 0], seq: service.row(holder.id).seq, confirm: true, reason: 'other', note: 'a plain removal' });
  assert.equal(taken.status, 200, JSON.stringify(taken.body));
  assert.deepEqual((await service.admin('/v1/staff/character/items', { id: holder.id })).body.held.map((row) => row.evidence), [held.body.evidence], 'a plain removal is no hold');
  assert.deepEqual(await service.admin('/v1/staff/item/release', { evidence: taken.body.evidence, note: 'n' }), { status: 404, body: { error: 'staff-evidence' } }, 'Release is a hold\'s alone');
  assert.deepEqual(await service.admin('/v1/staff/item/release', { evidence: held.body.evidence, note: '' }), { status: 400, body: { error: 'staff-note' } });
  const released = await service.admin('/v1/staff/item/release', { evidence: held.body.evidence, note: 'trail was clean' });
  assert.equal(released.status, 200, JSON.stringify(released.body));
  const back = recordOf(service.env, holder.id).items.find((item) => item.uid === 'a1a1a1a1a1a1a1a1');
  assert.ok(back && back.equipSlot === undefined, 'back in the pack, unequipped');
  assert.equal(service.database.prepare('SELECT state FROM staff_evidence WHERE id = ?').get(held.body.evidence).state, 'returned');
  assert.deepEqual(service.audits('item-hold').map((entry) => entry.outcome), ['failed', 'ok']);
  assert.deepEqual(service.audits('item-release').map((entry) => entry.outcome), ['failed', 'ok'], 'a piece no hold kept is refused before any row, as Put back refuses one');
});

test('revoke: shown first, then the piece removed for good - its row lapsed, no Put back, its ledger row taken by staff', async () => {
  const service = await stand();
  const revoked = await service.seat('Revoked', freshSave({ name: 'Revoked', items: [piece('c3c3c3c3c3c3c3c3')] }));
  const preview = await service.admin('/v1/staff/item/revoke', { id: revoked.id, at: [0, 0] });
  assert.equal(preview.status, 200, JSON.stringify(preview.body));
  assert.deepEqual([preview.body.key, preview.body.contested], ['c3c3c3c3c3c3c3c3', false]);
  assert.equal(recordOf(service.env, revoked.id).items.length, 1, 'a preview takes nothing');
  const done = await service.admin('/v1/staff/item/revoke', { id: revoked.id, at: [0, 0], seq: service.row(revoked.id).seq, confirm: true, note: 'duped for sure' });
  assert.equal(done.status, 200, JSON.stringify(done.body));
  assert.deepEqual([done.body.until, recordOf(service.env, revoked.id).items.length], [null, 0]);
  const evidence = service.database.prepare('SELECT until, detail FROM staff_evidence WHERE id = ?').get(done.body.evidence);
  assert.ok(evidence.until <= nowSeconds() && JSON.parse(evidence.detail).revoked === true);
  assert.deepEqual(await service.admin('/v1/staff/evidence/return', { id: done.body.evidence, note: 'oops' }), { status: 409, body: { error: 'staff-evidence-gone' } });
  assert.deepEqual(await service.admin('/v1/staff/item/release', { evidence: done.body.evidence, note: 'oops' }), { status: 404, body: { error: 'staff-evidence' } });
  assert.equal(service.database.prepare('SELECT char_id FROM item_uids WHERE uid = ?').get('c3c3c3c3c3c3c3c3').char_id, SEIZED);
  assert.deepEqual(service.audits('item-revoke').map((entry) => entry.outcome), ['ok']);
});

test("Remove gold lowers the purse through the record's own write, never below nothing, and Remove silver the account's Marks", async () => {
  const service = await stand();
  const purse = await service.seat('Purse', freshSave({ name: 'Purse', goldPieces: 100 }));
  const seq = service.row(purse.id).seq;
  assert.deepEqual(await service.admin('/v1/staff/character/gold', { id: purse.id, amount: 0, seq, note: 'n' }), { status: 400, body: { error: 'bad-amount' } });
  assert.deepEqual(await service.admin('/v1/staff/character/gold', { id: purse.id, amount: 30, seq: seq - 1, note: 'n' }), { status: 409, body: { error: 'seq' } });
  const first = await service.admin('/v1/staff/character/gold', { id: purse.id, amount: 30, seq, note: 'duped gold' });
  assert.equal(first.status, 200, JSON.stringify(first.body));
  assert.deepEqual([first.body.removed, first.body.purse, recordOf(service.env, purse.id).goldPieces], [30, 70, 70]);
  const second = await service.admin('/v1/staff/character/gold', { id: purse.id, amount: 500, seq: first.body.seq, note: 'the rest' });
  assert.deepEqual([second.body.removed, second.body.purse], [70, 0]);
  assert.deepEqual(await service.admin('/v1/staff/character/gold', { id: purse.id, amount: 5, seq: second.body.seq, note: 'n' }), { status: 409, body: { error: 'no-gold' } });
  const findings = service.database.prepare("SELECT detail FROM realm_findings WHERE char_id = ? AND kind = 'staff'").all(purse.id).map((row) => JSON.parse(row.detail));
  assert.deepEqual(findings.map((detail) => [detail.act, detail.removed]), [['gold-remove', 30], ['gold-remove', 70]]);
  assert.deepEqual(
    service.audits('gold-remove').filter((entry) => entry.outcome === 'ok').map((entry) => [entry.detail.removed, entry.detail.was, entry.detail.now]),
    [[30, 100, 70], [70, 70, 0]],
    "each removal's audit row, written with it",
  );

  const owner = service.row(purse.id).player;
  assert.deepEqual(await service.admin('/v1/staff/marks/remove', { target: owner, amount: 10, note: 'n' }), { status: 409, body: { error: 'marks-none' } });
  service.database.prepare("INSERT INTO marks_ledger (src_kind, src_id, dst_kind, dst_id, kind, amount, day, at, actor, who, rid) VALUES ('mint', NULL, 'account', ?, 'find', 50, ?, ?, ?, NULL, 'seed-m')")
    .run(owner, utcDay(nowSeconds()), nowSeconds(), owner);
  assert.deepEqual(await service.admin('/v1/staff/marks/remove', { target: owner, amount: 10 }), { status: 400, body: { error: 'staff-note' } });
  assert.deepEqual((await service.admin('/v1/staff/marks/remove', { target: owner, amount: 20, note: 'silver from a dupe' })).body, { ok: true, removed: 20, balance: 30 });
  assert.deepEqual((await service.admin('/v1/staff/marks/remove', { name: 'Purse', amount: 999, note: 'all of it' })).body, { ok: true, removed: 30, balance: 0 });
  assert.deepEqual(service.database.prepare('SELECT kind, src_id, dst_kind FROM marks_ledger WHERE kind = ? ORDER BY seq').all(MARKS_STAFF_KIND).map((line) => ({ ...line })),
    [{ kind: MARKS_STAFF_KIND, src_id: owner, dst_kind: 'burn' }, { kind: MARKS_STAFF_KIND, src_id: owner, dst_kind: 'burn' }]);
  assert.deepEqual(service.audits('marks-remove').map((entry) => [entry.outcome, entry.detail.removed ?? null]), [['failed', null], ['failed', null], ['ok', 20], ['ok', 30]]);
});

test("a piece's row names its material and enchantments in words", () => {
  const row = namedPiece({ group: 'Weapons', material: 1, ench: [[2, 5]] });
  assert.equal(row.materialName, 'Steel');
  assert.equal(row.enchantments.length, 1);
  assert.equal(row.enchantments[0].type, 2);
  assert.ok(typeof row.enchantments[0].name === 'string' && row.enchantments[0].name.length > 0);
  assert.equal(namedPiece({ group: 'Books', material: 1 }).materialName, null);
});

test("a character's trade hold: free, held by the law with what it found, held by staff with who and why, and lifted", async () => {
  const service = await stand();
  const holdsOf = async (id) => (await service.admin('/v1/staff/character/holds', { id })).body;
  const free = await service.seat('Trader');
  assert.deepEqual(await holdsOf(free.id), {
    character: { id: free.id, name: 'Trader' }, hold: null, law: { strikes: 0, strikesForTimed: STRIKES_FOR_TIMED, timedHolds: 0, forgottenAt: null }, copies: 0, history: [], historyDays: 90,
  });

  // a dagger written as a gem is a piece no honest client mints: the checkpoint itself holds the character
  const lawless = await service.seat('Lawless');
  const landed = await service.put(lawless.who, lawless.id, freshSave({ name: 'Lawless', items: [{ ...createWeapon(113, 1, seeded(7)), group: 'Gems' }] }));
  assert.equal(landed.body.tradeHeld, 'law');
  const byLaw = await holdsOf(lawless.id);
  assert.deepEqual([byLaw.hold.why, byLaw.hold.since, byLaw.hold.until, byLaw.hold.by], ['law', service.row(lawless.id).held_at, null, null]);
  assert.ok(byLaw.hold.found.length && byLaw.hold.found.every((found) => found.code && found.piece === 'Dagger'), JSON.stringify(byLaw.hold.found));
  assert.deepEqual([byLaw.law.strikes, byLaw.law.forgottenAt], [1, service.row(lawless.id).law_at + LAW_FADE_S]);
  assert.deepEqual(byLaw.history.map((line) => [line.act, line.found]), [['law', byLaw.hold.found]]);

  // a timed hold is told its end only while it runs, and never on a hold of staff's that stands over it
  const setUntil = (until) => service.database.prepare('UPDATE realm_characters SET held_until = ? WHERE id = ?').run(until, lawless.id);
  const later = nowSeconds() + 86_400;
  setUntil(later);
  assert.equal((await holdsOf(lawless.id)).hold.until, later);
  setUntil(nowSeconds() - 60);
  assert.equal((await holdsOf(lawless.id)).hold.until, null, 'one run out');
  setUntil(later);
  assert.equal((await service.admin('/v1/staff/trade-hold', { id: lawless.id, note: 'asked about it' })).status, 200);
  const byStaff = await holdsOf(lawless.id);
  assert.deepEqual([byStaff.hold.why, byStaff.hold.by, byStaff.hold.note, byStaff.hold.until, byStaff.hold.found], ['staff', 'SirMcMobdon', 'asked about it', null, []]);

  assert.equal((await service.admin('/v1/staff/trade-unhold', { id: lawless.id, note: 'a bug of ours' })).status, 200);
  const lifted = await holdsOf(lawless.id);
  assert.equal(lifted.hold, null);
  assert.equal(lifted.law.strikes, 0);
  assert.deepEqual(lifted.history.map((line) => [line.act, line.by ?? null, line.note ?? null]), [
    ['clear', 'SirMcMobdon', 'a bug of ours'], ['hold', 'SirMcMobdon', 'asked about it'], ['law', null, null],
  ]);
  assert.equal(service.audits('trade-hold-read').filter((entry) => entry.detail.char === lawless.id).length, 1, 'the read written once in its window');
});

test("the holds' history keeps only what laid or lifted a hold, newest first, and no more than it may", async () => {
  const service = await stand();
  const held = await service.seat('Historic');
  const owner = service.row(held.id).player;
  const write = (at, kind, detail) => service.database.prepare('INSERT INTO realm_findings (player, char_id, seq, at, law, kind, detail) VALUES (?, ?, 1, ?, 0, ?, ?)').run(owner, held.id, at, kind, JSON.stringify(detail));
  write(100, 'budget', { gain: 900, over: 250 });
  write(200, 'measure', { gain: 900, over: 250 });
  write(300, 'law', { count: 1, findings: [{ code: 'gold' }], excused: true });
  write(400, 'staff', { act: 'gold-remove', by: 'SirMcMobdon', note: 'n' });
  write(500, 'staff', { act: 'mend', by: 'SirMcMobdon', note: 'n', lifted: false });
  write(600, 'staff', { act: 'mend', by: 'SirMcMobdon', note: 'ticket', lifted: true });
  const { history } = (await service.admin('/v1/staff/character/holds', { id: held.id })).body;
  assert.deepEqual(history.map((line) => [line.at, line.act]), [[600, 'mend'], [100, 'budget']]);
  assert.equal(history[1].over, 250);
  for (let index = 0; index < HOLD_HISTORY_MAX + 3; index++) write(1000 + index, 'staff', { act: 'hold', by: 'SirMcMobdon', note: `n${index}` });
  const full = (await service.admin('/v1/staff/character/holds', { id: held.id })).body.history;
  assert.deepEqual([full.length, full[0].note], [HOLD_HISTORY_MAX, `n${HOLD_HISTORY_MAX + 2}`]);

  assert.deepEqual(foundOf([{ code: 'gold' }, { code: 'affixes', list: 0, at: 1, t: 113 }, { code: 'affixes', list: 0, at: 4, t: 113 }, { at: 2 }]), [
    { code: 'gold', piece: null, count: 1 }, { code: 'affixes', piece: 'Dagger', count: 2 },
  ]);
  assert.deepEqual(foundOf(null), []);
});
