// The staff page's Give Aurum on the account service (server-account/src/staffAurum.js), driven through the real Worker
// on the node:sqlite database every account pin stands on (test/accountDb.mjs): an Admin's door alone, shown before it
// gives, refused for a guest, a bad amount or one past the bounds, and given once however often the same press is sent,
// each confirmed gift written in the staff audit log.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { standService } from '../accountDb.mjs';
import { staffWords, staffActs, STAFF_SESSION_HEADER, STAFF_STATUS } from '../../server-account/src/staff.js';
import { STAFF_ROUTES } from '../../server-account/src/service.js';
import { AURUM_GIVE_ROUTES, AURUM_GIVE_MOST, AURUM_STAFF_KIND } from '../../server-account/src/staffAurum.js';
import { grantsOpening } from '../../server-account/src/staffAccess.js';
import { aurumRow, balanceOfRow } from '../../server-account/src/aurum.js';
import { AURUM_MAX } from '../../src/net/aurumLaw.js';
import { STAFF_GRANTS, STAFF_POSITIONS, grantsOfPositions } from '../../src/net/staffGrants.js';

const { subtle } = globalThis.crypto;
const encoder = new TextEncoder();
const nowSeconds = () => Math.floor(Date.now() / 1000);
const PASSWORD = 'a good long one';
const GIVE = '/v1/staff/aurum/give';
const base64url = (bytes) => Buffer.from(bytes).toString('base64url');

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

/** The Worker with Chief (an Admin) and Asynian (a Moderator) signed in on the staff panel, and Buyer, a player. */
async function stand() {
  const chiefKey = await extensionKey();
  const service = await standService({ DEVELOPER_HANDLES: 'SirMcMobdon', MODERATOR_HANDLES: 'Asynian', OWNER_HANDLES: 'SirMcMobdon', OWNER_KEYS: `SirMcMobdon:${chiefKey.pub}` });
  const database = service.env.DB._raw;
  const staff = async (path, body = {}, token = null) => {
    const response = await service.fetch(`https://accounts.invalid${path}`, {
      method: 'POST',
      headers: { 'content-type': 'application/json', 'cf-connecting-ip': '203.0.113.9', ...(token ? { [STAFF_SESSION_HEADER]: token } : {}) },
      body: JSON.stringify(body),
    });
    return { status: response.status, body: await response.json().catch(() => null) };
  };
  const chiefAccount = await service.registered('SirMcMobdon');
  await service.registered('Asynian');
  const buyer = await service.registered('Buyer');
  const chief = (await staff('/v1/staff/login', { handle: 'SirMcMobdon', password: PASSWORD, ...(await chiefKey.proof('login', 'SirMcMobdon')) })).body;
  const invite = await staff('/v1/staff/invite', { handle: 'Asynian' }, chief.session);
  const moderatorKey = await extensionKey();
  const moderator = (await staff('/v1/staff/enroll', { handle: 'Asynian', password: PASSWORD, invite: invite.body.invite, ...(await moderatorKey.proof('enroll', 'Asynian')) })).body;
  assert.ok(chief.session && moderator.session && moderator.role === 'moderator');
  const admin = (body) => staff(GIVE, body, chief.session);
  const balance = async (id) => balanceOfRow(await aurumRow(service.env.DB, id));
  const lines = (id) => database.prepare('SELECT kind, ref, amount FROM aurum_ledger WHERE account = ? ORDER BY rowid').all(id).map((row) => ({ ...row }));
  const audits = () => database.prepare("SELECT target, detail, outcome FROM staff_audit WHERE act = 'aurum-give' ORDER BY id").all()
    .map((entry) => ({ ...entry, detail: entry.detail ? JSON.parse(entry.detail) : null }));
  return { ...service, database, staff, admin, moderator, chiefId: chiefAccount.id, buyer, balance, lines, audits };
}

test("Give Aurum is a staff door, shows before it acts, and only an Admin's: no position's grants open it", () => {
  for (const route of AURUM_GIVE_ROUTES) assert.ok(STAFF_ROUTES.has(route), route);
  assert.ok(STAFF_GRANTS.includes('give-aurum'));
  assert.deepEqual(grantsOpening(GIVE, {}), ['give-aurum']);
  for (const position of Object.keys(STAFF_POSITIONS)) assert.ok(!grantsOfPositions([position]).includes('give-aurum'), position);
  assert.equal(staffActs(GIVE, { amount: 5 }), false, 'a preview changes nothing');
  assert.equal(staffActs(GIVE, { amount: 5, confirm: true }), true, 'a confirmed gift acts');
  assert.deepEqual([STAFF_STATUS['aurum-guest'], STAFF_STATUS['aurum-most']], [409, 400]);
});

test('a Moderator is refused and written down, and an unsigned call is turned away', async () => {
  const service = await stand();
  const refused = await service.staff(GIVE, { target: service.buyer.id, amount: 5 }, service.moderator.session);
  assert.deepEqual([refused.status, refused.body], [403, { error: 'staff-admin' }]);
  assert.equal((await service.staff(GIVE, { target: service.buyer.id, amount: 5 })).status, 401);
  assert.equal(await service.balance(service.buyer.id), 0);
});

test('the preview names the account and the balance before and after, and gives nothing', async () => {
  const service = await stand();
  const preview = await service.admin({ target: service.buyer.id, amount: 500 });
  assert.equal(preview.status, 200, JSON.stringify(preview.body));
  assert.deepEqual(preview.body, { preview: true, account: { id: service.buyer.id, name: 'Buyer' }, amount: 500, balance: 0, after: 500, most: AURUM_GIVE_MOST });
  assert.deepEqual([service.lines(service.buyer.id), service.audits()], [[], []]);
});

test('a bad amount, a guest, an account not there, or a gift past the bounds is refused, and a preview is not written down', async () => {
  const service = await stand();
  const target = service.buyer.id;
  for (const amount of [0, -1, 1.5, '5', null]) {
    assert.deepEqual(await service.admin({ target, amount }), { status: 400, body: { error: 'bad-amount' } }, String(amount));
  }
  assert.deepEqual(await service.admin({ target, amount: AURUM_GIVE_MOST + 1 }), { status: 400, body: { error: 'aurum-most' } });
  const guest = await service.guest();
  assert.deepEqual(await service.admin({ target: guest.id, amount: 5 }), { status: 409, body: { error: 'aurum-guest' } });
  assert.equal((await service.admin({ target: 'nobody-at-all', amount: 5 })).body.error, 'no-player');
  // a balance near the most an account holds takes no gift past it
  service.database.prepare('INSERT INTO aurum_ledger (account, kind, ref, amount, day, at) VALUES (?, ?, ?, ?, 0, 0)').run(target, 'test', 'near-most', AURUM_MAX - 10);
  assert.deepEqual(await service.admin({ target, amount: 11 }), { status: 400, body: { error: 'aurum-most' } });
  assert.equal((await service.admin({ target, amount: 10 })).body.after, AURUM_MAX);
  assert.deepEqual(service.audits(), []);
});

test('a confirmed gift needs a note and a one-time id, and a refused one is written down as failed', async () => {
  const service = await stand();
  const target = service.buyer.id;
  assert.deepEqual(await service.admin({ target, amount: 50, confirm: true, click: 'press-0001' }), { status: 400, body: { error: 'staff-note' } });
  assert.deepEqual(await service.admin({ target, amount: 50, confirm: true, note: 'apology' }), { status: 400, body: { error: 'bad-click' } });
  assert.deepEqual(await service.admin({ target, amount: 50, confirm: true, note: 'apology', click: 'x' }), { status: 400, body: { error: 'bad-click' } });
  assert.deepEqual(service.audits().map((row) => [row.target, row.outcome, row.detail.error]), [[target, 'failed', 'staff-note'], [target, 'failed', 'bad-click'], [target, 'failed', 'bad-click']]);
  assert.equal(await service.balance(target), 0);
});

test('a gift is one ledger line of its own kind with its audit row, and the same press sent again gives nothing more', async () => {
  const service = await stand();
  const target = service.buyer.id;
  const body = { target, amount: 750, confirm: true, note: 'the outage', click: 'press-0001' };
  const given = await service.admin(body);
  assert.equal(given.status, 200, JSON.stringify(given.body));
  assert.deepEqual(given.body, { ok: true, given: 750, again: false, balance: 750 });
  assert.deepEqual(service.lines(target), [{ kind: AURUM_STAFF_KIND, ref: `${service.chiefId}:press-0001`, amount: 750 }]);
  const again = await service.admin(body);
  assert.deepEqual(again.body, { ok: true, given: 0, again: true, balance: 750 });
  assert.equal(service.lines(target).length, 1);
  const rows = service.audits();
  assert.deepEqual(rows.map((row) => [row.target, row.outcome]), [[target, 'ok'], [target, 'failed']], 'the second press is written as having changed nothing');
  assert.deepEqual([rows[0].detail.amount, rows[0].detail.note, rows[0].detail.was], [750, 'the outage', 0]);
  // a new press is a new gift
  assert.deepEqual((await service.admin({ ...body, amount: 250, click: 'press-0002' })).body, { ok: true, given: 250, again: false, balance: 1000 });
  assert.equal(await service.balance(target), 1000);
});
