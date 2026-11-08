// THE MUTES TAB (server-account/src/staffCases.js /v1/staff/mutes), driven through the real
// Worker on the node:sqlite database (test/accountDb.mjs): every mute and unmute in the record, every account's, newest
// first, with who did it and why; the panel's Mute and the game's /mute keeping the reason typed; the cursor; the doors;
// and the read on migration 0214's index.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { standService } from '../accountDb.mjs';
import { staffWords, STAFF_SESSION_HEADER } from '../../server-account/src/staff.js';
import { CASE_ROUTES, CASES_PAGE } from '../../server-account/src/staffCases.js';
import { STAFF_ROUTES } from '../../server-account/src/service.js';

const { subtle } = globalThis.crypto;
const enc = new TextEncoder();
const nowS = () => Math.floor(Date.now() / 1000);
const PASSWORD = 'a good long one';
const b64url = (bytes) => Buffer.from(bytes).toString('base64url');

async function extensionKey() {
  const pair = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const pub = b64url(new Uint8Array(await subtle.exportKey('raw', pair.publicKey)));
  let last = 0;
  const proof = async (what, handle, ts = Math.max(nowS(), last + 1)) => {
    last = Math.max(last, ts);
    const sig = b64url(new Uint8Array(await subtle.sign({ name: 'Ed25519' }, pair.privateKey, enc.encode(staffWords(what, handle.toLowerCase(), ts)))));
    return { pub, ts, sig };
  };
  return { pub, proof };
}

/** The Worker with the panel set up: chief (an Admin and owner) and Asynian (a Moderator) signed in. `player(handle, cols)`
 *  lays an account in by hand (a handle, or a guest's name with `handle: null`), its ban among `cols`. */
async function stand() {
  const chiefKey = await extensionKey();
  const s = await standService({ DEVELOPER_HANDLES: 'SirMcMobdon', MODERATOR_HANDLES: 'Asynian', OWNER_HANDLES: 'SirMcMobdon', OWNER_KEYS: `SirMcMobdon:${chiefKey.pub}` });
  const staff = async (path, body = {}, token = null) => {
    const res = await s.fetch(`https://accounts.invalid${path}`, {
      method: 'POST', headers: { 'content-type': 'application/json', 'cf-connecting-ip': '203.0.113.1', ...(token ? { [STAFF_SESSION_HEADER]: token } : {}) }, body: JSON.stringify(body),
    });
    return { status: res.status, body: await res.json().catch(() => null) };
  };
  const game = {};
  for (const h of ['SirMcMobdon', 'Asynian']) game[h] = await s.registered(h);
  const chief = (await staff('/v1/staff/login', { handle: 'SirMcMobdon', password: PASSWORD, ...(await chiefKey.proof('login', 'SirMcMobdon')) })).body;
  const inv = await staff('/v1/staff/invite', { handle: 'Asynian' }, chief.session);
  const key = await extensionKey();
  const asy = (await staff('/v1/staff/enroll', { handle: 'Asynian', password: PASSWORD, invite: inv.body.invite, ...(await key.proof('enroll', 'Asynian')) })).body;
  assert.ok(asy.session && chief.session);
  const raw = s.env.DB._raw;
  let n = 0;
  const player = (handle, cols = {}) => {
    const row = { id: `pb${String(++n).padStart(6, '0')}`, guest_name: `Guest ${n}`, handle, handle_lc: handle?.toLowerCase() ?? null, created_at: 1, last_seen: 1, ...cols };
    raw.prepare(`INSERT INTO players (${Object.keys(row).join(', ')}) VALUES (${Object.keys(row).map(() => '?').join(', ')})`).run(...Object.values(row));
    return row;
  };
  const idOf = (h) => raw.prepare('SELECT id FROM players WHERE handle = ?').get(h).id;
  const audits = (act) => raw.prepare('SELECT detail, role FROM staff_audit WHERE act = ? ORDER BY id').all(act).map((r) => ({ ...r }));
  return { ...s, raw, staff, chief, asy, game, player, idOf, audits };
}


const mutes = async (s, body = {}, token = s.asy.session) => {
  const r = await s.staff('/v1/staff/mutes', body, token);
  assert.equal(r.status, 200, JSON.stringify(r.body));
  return r.body;
};

test('STAFF-MUTES: the door is listed among the staff panel\'s and opens to a staff session alone', async () => {
  assert.ok(CASE_ROUTES.includes('/v1/staff/mutes') && STAFF_ROUTES.has('/v1/staff/mutes'));
  const s = await stand();
  assert.deepEqual([(await s.staff('/v1/staff/mutes', {})).status, (await s.staff('/v1/staff/mutes', {}, s.game.Asynian.secret)).status], [401, 401], 'no session; a game secret is none');
  assert.deepEqual((await mutes(s)).mutes, [], 'nothing on record');
});

test('STAFF-MUTES: every mute and unmute, newest first, with who did it, why and the case; bans left out', async () => {
  const s = await stand();
  const troll = s.player('Troll');
  const echo = s.player(null);
  const ins = (target, kind, actor, actorName, at, more = {}) => s.raw.prepare(
    'INSERT INTO mod_actions (target, kind, until, reason, actor, actor_name, case_id, at, void_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)',
  ).run(target, kind, more.until ?? null, more.reason ?? null, actor, actorName, more.caseId ?? null, at, more.voidAt ?? null);
  ins(troll.id, 'mute', 'auto:reports', 'auto:reports', 100, { until: 2000, reason: '3 reports: spam', caseId: 'c1', voidAt: 150 });
  ins(troll.id, 'unmute', 'x', 'Asynian', 150, { reason: 'case c1 dismissed' });
  ins(echo.id, 'ban', 'x', 'Asynian', 160, { until: 9000, reason: 'cheating' });
  ins(echo.id, 'mute', 'x', 'Asynian (staff panel)', 170, { until: 3000, reason: 'slurs' });
  const got = (await mutes(s)).mutes;
  assert.deepEqual(got.map((m) => [m.name, m.kind, m.by, m.reason, m.auto, m.voided, m.caseId]), [
    [echo.guest_name, 'mute', 'Asynian (staff panel)', 'slurs', false, false, null],
    [troll.handle, 'unmute', 'Asynian', 'case c1 dismissed', false, false, null],
    [troll.handle, 'mute', 'auto:reports', '3 reports: spam', true, true, 'c1'],
  ]);
  assert.equal((await mutes(s, {}, s.chief.session)).mutes.length, 3, 'an Admin reads the same');
});

test('STAFF-MUTES: the panel\'s Mute and the game\'s /mute keep the reason typed', async () => {
  const s = await stand();
  const troll = await s.registered('Troll');
  const echo = await s.registered('Echo');
  const panel = await s.staff('/v1/staff/mute', { target: troll.id, minutes: 30, reason: '  spamming   trade ', click: 'click-0001' }, s.asy.session);
  assert.equal(panel.status, 200, JSON.stringify(panel.body));
  assert.equal((await s.call('/v1/mod/mute', { target: echo.id, minutes: 60, reason: 'slurs in world chat' }, s.game.Asynian.secret)).status, 200);
  assert.equal((await s.call('/v1/mod/mute', { target: echo.id, minutes: 0 }, s.game.Asynian.secret)).status, 200);
  const got = (await mutes(s)).mutes;
  assert.deepEqual(got.map((m) => [m.name, m.kind, m.reason]), [['Echo', 'unmute', null], ['Echo', 'mute', 'slurs in world chat'], ['Troll', 'mute', 'spamming trade']]);
  assert.ok(got.every((m) => /Asynian/.test(m.by) && !m.auto));
  assert.ok(got[1].until > got[1].at);
});

test('STAFF-MUTES: the cursor walks every row once, on the index, and the read is audited once in ten minutes', async () => {
  const s = await stand();
  const troll = s.player('Troll');
  const n = CASES_PAGE * 2 + 3;
  const ins = s.raw.prepare("INSERT INTO mod_actions (target, kind, until, actor, actor_name, at) VALUES (?, 'mute', 1, 'x', 'Asynian', ?)");
  for (let i = 0; i < n; i++) ins.run(troll.id, 1000 + Math.floor(i / 2));   // two a second: the id breaks the tie
  const seen = [];
  let from = null;
  for (let i = 0; i < 10; i++) {
    const p = await mutes(s, from ? { from } : {});
    seen.push(...p.mutes.map((m) => m.id));
    from = p.next;
    if (!from) break;
  }
  assert.equal(seen.length, n);
  assert.equal(new Set(seen).size, n, 'no row twice');
  assert.deepEqual(seen, [...seen].sort((a, b) => b - a), 'newest first');
  assert.equal((await mutes(s, { from: 'nonsense' })).mutes.length, CASES_PAGE, 'a bad cursor is page one');
  const plan = s.raw.prepare("EXPLAIN QUERY PLAN SELECT a.id FROM mod_actions a WHERE a.kind IN ('mute', 'unmute') AND (a.at, a.id) < (?, ?) ORDER BY a.at DESC, a.id DESC LIMIT 5").all(2000, 99).map((r) => r.detail).join(' | ');
  assert.match(plan, /mod_actions_mutes/);
  assert.doesNotMatch(plan, /TEMP B-TREE/);
  assert.equal(s.audits('mutes-read').length, 1);
});
