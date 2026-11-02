// The staff phone page (staff/index.html, src/tools/staffPhone.js): its signed words and constants match the service's,
// a phone key enrols with a Team invite and then signs in alone, its session reads Claude's reports (Moderators only the
// chat reports), the list order and words, and the page puts players' words on the page as text only.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { standService } from '../accountDb.mjs';
import { staffWords as serviceWords, STAFF_SESSION_HEADER } from '../../server-account/src/staff.js';
import { CLAUDE_PAGE } from '../../server-account/src/staffClaude.js';
import { DEFAULT_ACCOUNT_SERVICE } from '../../src/net/accountClient.js';
import {
  STAFF_SERVICE, SESSION_HEADER, PHONE_PAGE, riskOf, factLines, FACT_LINES, staffWords, handleLc, nextTs, b64url, reportOrder, ago, actionWords, phoneWords,
} from '../../src/tools/staffPhoneLaw.js';

const { subtle } = globalThis.crypto;
const PASSWORD = 'a good long one';
const nowS = () => Math.floor(Date.now() / 1000);

test('the phone signs what the service checks, and asks the same service', () => {
  for (const h of ['SirMcMobdon', '  Asynian ', 'kpblca_1']) for (const what of ['login', 'enroll']) assert.equal(staffWords(what, h, 1700000000), serviceWords(what, handleLc(h), 1700000000));
  assert.equal(STAFF_SERVICE, DEFAULT_ACCOUNT_SERVICE);
  assert.equal(SESSION_HEADER, STAFF_SESSION_HEADER);
  assert.ok(PHONE_PAGE <= CLAUDE_PAGE);
  assert.equal(nextTs(100.7, 0), 100);
  assert.equal(nextTs(100, 100), 101);
  assert.equal(b64url(new Uint8Array([251, 255, 0])), Buffer.from([251, 255, 0]).toString('base64url'));
});

test('reports read open first, urgent first, newest first; words for acts and refusals', () => {
  const rows = [
    { id: 1, status: 'accepted', urgency: 'urgent', createdAt: 50 },
    { id: 2, status: 'pending', urgency: 'normal', createdAt: 40 },
    { id: 3, status: 'pending', urgency: 'urgent', createdAt: 10 },
    { id: 4, status: 'pending', urgency: 'normal', createdAt: 45 },
  ];
  assert.deepEqual(reportOrder(rows).map((r) => r.id), [3, 4, 2, 1]);
  assert.deepEqual(rows.map((r) => r.id), [1, 2, 3, 4]);
  const scored = [
    { id: 5, status: 'pending', urgency: 'normal', createdAt: 99, evidence: { risk: 30 } },
    { id: 6, status: 'pending', urgency: 'normal', createdAt: 1, evidence: { risk: 65 } },
    { id: 7, status: 'pending', urgency: 'normal', createdAt: 50, evidence: {} },
  ];
  assert.deepEqual(reportOrder(scored).map((r) => r.id), [6, 5, 7]);
  assert.equal(riskOf({ evidence: { risk: 101 } }), null);
  assert.equal(riskOf({ evidence: { risk: 0 } }), 0);
  assert.deepEqual(factLines({ windowDays: 7, farmer: true, feeders: [{ id: 'P2', freeTrades: 3, signs: ['night', 'even'] }], none: null }), [
    ['window days', '7'], ['farmer', 'yes'], ['feeders #1 id', 'P2'], ['feeders #1 free trades', '3'], ['feeders #1 signs', 'night, even'],
  ]);
  assert.equal(factLines({ many: Array.from({ length: 99 }, (_, i) => ({ i })) }).length, FACT_LINES);
  assert.deepEqual(factLines(undefined), []);
  assert.equal(ago(100, 130), 'just now');
  assert.equal(ago(0, 7200), '2 h ago');
  assert.equal(actionWords({ act: 'mute', args: { minutes: 60 } }), 'Suggests: mute 60 min');
  assert.equal(actionWords(null), null);
  assert.match(phoneWords('staff-login'), /invite code/);
  assert.equal(phoneWords('odd'), 'The service refused (odd).');
});

test('a phone key enrols once with an invite, then signs in alone, reads Claude reports and handles a player', async () => {
  const ownerPair = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const ownerPub = b64url(await subtle.exportKey('raw', ownerPair.publicKey));
  const s = await standService({
    DEVELOPER_HANDLES: 'SirMcMobdon,Claude', MODERATOR_HANDLES: 'Asynian', OWNER_HANDLES: 'SirMcMobdon', OWNER_KEYS: `SirMcMobdon:${ownerPub}`,
    CLAUDE_STAFF: 'off', CLAUDE_STAFF_HANDLE: 'Claude', CLAUDE_ORDER_HANDLES: 'SirMcMobdon',
  });
  const call = async (path, body = {}, token = null) => {
    const res = await s.fetch(`https://accounts.invalid${path}`, {
      method: 'POST', headers: { 'content-type': 'application/json', 'cf-connecting-ip': '203.0.113.9', ...(token ? { [SESSION_HEADER]: token } : {}) }, body: JSON.stringify(body),
    });
    return { status: res.status, body: await res.json().catch(() => null) };
  };
  // the phone's own pair, made non-extractable as the page makes it
  const phone = async () => {
    const pair = await subtle.generateKey({ name: 'Ed25519' }, false, ['sign', 'verify']);
    const pub = b64url(await subtle.exportKey('raw', pair.publicKey));
    let last = 0;
    return async (what, handle) => {
      const ts = (last = nextTs(nowS(), last));
      return { pub, ts, sig: b64url(await subtle.sign({ name: 'Ed25519' }, pair.privateKey, new TextEncoder().encode(staffWords(what, handle, ts)))) };
    };
  };
  for (const h of ['SirMcMobdon', 'Asynian']) await s.registered(h);
  await s.registered('Troll');
  const ownerTs = nowS();
  const ownerSig = b64url(await subtle.sign({ name: 'Ed25519' }, ownerPair.privateKey, new TextEncoder().encode(serviceWords('login', 'sirmcmobdon', ownerTs))));
  const owner = (await call('/v1/staff/login', { handle: 'SirMcMobdon', password: PASSWORD, pub: ownerPub, ts: ownerTs, sig: ownerSig })).body.session;
  assert.ok(owner);

  const raw = s.env.DB._raw;
  const subject = raw.prepare("SELECT id FROM players WHERE handle = 'Troll'").get().id;
  raw.prepare("INSERT INTO claude_suggestions (kind, subject, urgency, summary, evidence, created_at, status) VALUES ('report', ?, 'urgent', 'Insults in world chat.', '{}', ?, 'pending')").run(subject, nowS());
  raw.prepare("INSERT INTO claude_suggestions (kind, subject, urgency, summary, evidence, created_at, status) VALUES ('bot-ring', ?, 'normal', 'Gold sent free by three farmers.', '{}', ?, 'pending')").run(subject, nowS());

  for (const [handle, sees] of [['SirMcMobdon', 2], ['Asynian', 1]]) {
    const proof = await phone();
    // a new phone with no invite is refused
    assert.equal((await call('/v1/staff/login', { handle, password: PASSWORD, ...(await proof('login', handle)) })).body.error, 'staff-login');
    const invite = (await call('/v1/staff/invite', { handle }, owner)).body.invite;
    const enrolled = await call('/v1/staff/enroll', { handle, password: PASSWORD, invite, label: 'phone', ...(await proof('enroll', handle)) });
    assert.equal(enrolled.status, 200, JSON.stringify(enrolled.body));
    // after that, the name, the password and the phone's key alone
    const again = await call('/v1/staff/login', { handle, password: PASSWORD, ...(await proof('login', handle)) });
    assert.equal(again.status, 200);
    const list = await call('/v1/staff/claude/list', { limit: PHONE_PAGE, status: 'pending' }, again.body.session);
    assert.equal(list.status, 200);
    assert.equal(list.body.suggestions.length, sees, `${handle} sees ${sees}`);
    assert.equal(list.body.suggestions[0].name, 'Troll');
    // the player view: found by name, opened, and handled at once through the panel's own door
    const search = await call('/v1/staff/players', { q: 'Tro', ban: 'all' }, again.body.session);
    if (handle === 'Asynian') {
      // the player view is an Admin's, as on the panel: a Moderator is told so, in words
      assert.equal(search.body.error, 'staff-admin');
      await call('/v1/staff/logout', {}, again.body.session);
      continue;
    }
    assert.equal(search.status, 200, JSON.stringify(search.body));
    const found = search.body.players;
    assert.equal(found[0].handle, 'Troll');
    const card = (await call('/v1/staff/player', { target: found[0].id }, again.body.session)).body.card;
    assert.equal(card.name, 'Troll');
    const muted = await call('/v1/staff/mute', { target: card.id, minutes: 30, click: crypto.randomUUID() }, again.body.session);
    assert.equal(muted.status, 200, JSON.stringify(muted.body));
    await call('/v1/staff/logout', {}, again.body.session);
    assert.equal((await call('/v1/staff/claude/list', {}, again.body.session)).body.error, 'staff-session');
  }
});

test('the page ships, and writes players\' words as text only', async () => {
  const input = Object.values((await import('../../vite.config.js')).default.build.rollupOptions.input);
  assert.ok(input.includes('staff/index.html'));
  const page = readFileSync(new URL('../../src/tools/staffPhone.js', import.meta.url), 'utf8');
  assert.doesNotMatch(page, /innerHTML|outerHTML|insertAdjacentHTML|document\.write/);
  // it acts only through the panel's own doors under the member's session: never a Claude decision or a signed order
  assert.doesNotMatch(page, /claude\/decide|staff\/order/);
  // every act it offers is a door the service has
  const { STAFF_ROUTES } = await import('../../server-account/src/service.js');
  for (const [, path] of page.matchAll(/path: '([^']+)'/g)) assert.ok(STAFF_ROUTES.has(path), path);
  const html = readFileSync(new URL('../../staff/index.html', import.meta.url), 'utf8');
  assert.match(html, /<meta name="robots" content="noindex, nofollow"/);
});
