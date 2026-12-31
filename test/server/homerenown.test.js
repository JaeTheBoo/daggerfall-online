// Renown under `ownMode` `skills:server` (server-account/src/renownServed.js, server/src/homeSkills.js renownKills):
// the home tells the vault the level of each foe the game server credited its character with killing, the account
// service prices each kill against the Renown its own track holds, and the page's report credits nothing. Under page,
// as before, the page's report is the Renown and the kills are only counted. Over the real vault and the real service;
// the home's object state and its sockets are fakes of the runtime's calls (test/skillHome.mjs).
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { vaultAsk } from '../../server/src/characterHome.js';
import { holdAllSkills } from '../../src/net/realm/saveOwners.js';
import { VAULT_RENOWN_PATH, VAULT_RENOWN_KILLS_MAX } from '../../src/net/realm/vaultWire.js';
import { renownKillXp, renownPartyXp, renownForXp, RENOWN_XP_HOUR_MAX, RENOWN_XP_REPORT_MAX, RENOWN_XP_MAX, RENOWN_PARTY_COUNT_MAX } from '../../src/net/renown.js';
import { renownAnswer } from '../../src/net/renownTracker.js';
import { ownModesOf } from '../../src/net/realm/ownedFields.js';
import { skillsModeOf } from '../../server-account/src/renownServed.js';
import { stood } from '../skillHome.mjs';
import { EVENT_ROLE_PACK } from '../../src/net/eventKillLaw.js';
import { staffEventKey } from '../../src/net/staffEvent/staffEventLaw.js';
import { worldRoom } from '../../src/net/wire.js';

const RID = '0123456789abcdef';
const waitFor = async (/** @type {() => boolean} */ ok, n = 200) => {
  for (let i = 0; i < n && !ok(); i++) await new Promise((r) => setTimeout(r, 10));
  return ok();
};

/** A home and a service under `relay` and `service`'s modes, a character held, and the way to read its Renown. */
async function heldUnder(relay, service) {
  const at = await stood(relay);
  if (service) at.S.env.OWN_MODE = service;
  const a = await at.player('Aldric');
  const { home } = await at.hello(a);
  const xp = () => at.S.env.DB._raw.prepare('SELECT xp FROM renown_tracks WHERE player = ? AND char_id = ?').get(a.id, a.character)?.xp ?? 0;
  const warned = [];
  const was = console.warn;
  console.warn = (...w) => warned.push(w.join(' '));
  return { ...at, a, home, xp, warned, done: () => (console.warn = was) };
}

test('skills:server: the game server\'s kills give the Renown, priced by the service against its own track, and the page\'s number credits nothing (mutants: the kills never told; the page\'s report credited; a served answer read as capped)', async (t) => {
  t.after(() => holdAllSkills(false));
  const h = await heldUnder('skills:server', 'skills:server');
  t.after(h.done);
  // a world event's foe that fell to no seat's blow is told for the seat that asked for it (`nb`): it pays nothing,
  // as its page counts it no kill
  const unstruck = { e: staffEventKey('ab12cd34ef'), r: EVENT_ROLE_PACK, q: worldRoom(207, 213), a: 'acct-x', h: 40, w: [], nb: 1 };
  const r = await h.post([{ ci: h.a.character, k: 'kill', t: 3, l: 5 }, { ci: h.a.character, k: 'kill', t: 3, l: 40 }, { ci: h.a.character, k: 'kill', t: 3, l: 30, ...unstruck }]);
  assert.equal(r.body.applied, 3);
  const want = renownKillXp(5, 1) + renownKillXp(40, 1);
  assert.ok(await waitFor(() => h.xp() === want), `the kills' Renown, read against Renown 1: ${h.xp()} of ${want}\n${h.warned.join('\n')}`);
  // the page reports a thousand: none of it counts, and its answer is the track as the server holds it
  const rep = await h.S.call('/v1/renown/xp', { character: h.a.character, xp: 1000, rid: RID }, h.a.secret);
  assert.equal(rep.status, 200, JSON.stringify(rep.body));
  assert.deepEqual([rep.body.credited, rep.body.xp, rep.body.served, h.xp()], [0, want, true, want]);
  assert.equal(renownAnswer(rep.body, 1000).capped, false, 'not the hour\'s bound');
  assert.equal(renownAnswer(rep.body, 1000).xp, want, 'the bar shows the server\'s count');
});

test("skills:server: a kill pays its party's share and a foe fought for another's blow its Renown, and neither a report's nor the hour's bound weighs the server's kills (mutants: the party unpriced; the parties never told; the report's bound; the hour's bound)", async (t) => {
  t.after(() => holdAllSkills(false));
  const h = await heldUnder('skills:server', 'skills:server');
  t.after(h.done);
  const ci = h.a.character;
  const r = await h.post([{ ci, k: 'kill', t: 3, l: 5, p: 3 }, { ci, k: 'kill', t: 3, l: 4, as: 1, p: 2 }, { ci, k: 'kill', t: 3, l: 2 }]);
  assert.equal(r.body.applied, 3);
  const want = renownPartyXp(renownKillXp(5, 1), 3) + renownPartyXp(renownKillXp(4, 1), 2) + renownKillXp(2, 1);
  assert.ok(await waitFor(() => h.xp() === want), `the kills' Renown with their parties: ${h.xp()} of ${want}\n${h.warned.join('\n')}`);
  // a crowd's hard hour, told as the home tells it: each telling paid in full, past either bound
  const held = h.home.held;
  for (let n = 0; h.xp() <= RENOWN_XP_HOUR_MAX + RENOWN_XP_REPORT_MAX; n++) {
    const before = h.xp();
    const each = renownPartyXp(renownKillXp(30, renownForXp(before)), RENOWN_PARTY_COUNT_MAX);
    const l = new Array(VAULT_RENOWN_KILLS_MAX).fill(30);
    const body = { id: held.id, lease: held.lease, epoch: held.epoch, l, p: l.map(() => RENOWN_PARTY_COUNT_MAX), rid: n.toString(16).padStart(16, 'a') };
    const told = await vaultAsk(h.env, VAULT_RENOWN_PATH, body);
    assert.equal(told.credited, Math.min(each * l.length, RENOWN_XP_MAX - before), JSON.stringify(told));
    assert.ok(n < 20, 'the track grows');
  }
  assert.ok(h.xp() > RENOWN_XP_HOUR_MAX, "past the hour's bound");
  // the page's report is still answered with the track as the server holds it
  const rep = await h.S.call('/v1/renown/xp', { character: ci, xp: 1000, rid: RID }, h.a.secret);
  assert.deepEqual([rep.body.credited, rep.body.served, rep.body.xp], [0, true, h.xp()]);
  assert.deepEqual(await vaultAsk(h.env, VAULT_RENOWN_PATH, { id: held.id, lease: held.lease, epoch: held.epoch, l: [5, 5], p: [2], rid: 'fedcba9876543210' }), { error: 'body' });
});

test("skills:server: a foe of a grown pack pays its share of the Renown, after its party's part, and never less than one", async (t) => {
  t.after(() => holdAllSkills(false));
  const h = await heldUnder('skills:server', 'skills:server');
  t.after(h.done);
  const ci = h.a.character;
  const r = await h.post([{ ci, k: 'kill', t: 3, l: 5, ps: 750 }, { ci, k: 'kill', t: 3, l: 4, as: 1, p: 2, ps: 833 }, { ci, k: 'kill', t: 3, l: 1, ps: 1 }, { ci, k: 'kill', t: 3, l: 2 }]);
  assert.equal(r.body.applied, 4);
  const want = Math.round(renownKillXp(5, 1) * 0.75) + Math.round(renownPartyXp(renownKillXp(4, 1), 2) * 0.833) + 1 + renownKillXp(2, 1);
  assert.ok(await waitFor(() => h.xp() === want), `the kills' Renown, shared: ${h.xp()} of ${want}\n${h.warned.join('\n')}`);
  const held = h.home.held;
  const body = { id: held.id, lease: held.lease, epoch: held.epoch, l: [5, 5], rid: RID };
  for (const s of [[750], [750, 1001], [0, 750], 'x']) assert.deepEqual(await vaultAsk(h.env, VAULT_RENOWN_PATH, { ...body, s }), { error: 'body' }, JSON.stringify(s));
  assert.equal(h.xp(), want, 'shares that are not one a kill credit nothing');
});

test('skills:server: a telling under a checkout that no longer stands is refused, and one the service does not hold as the server\'s is not found (mutants: the lease unread)', async (t) => {
  t.after(() => holdAllSkills(false));
  const h = await heldUnder('skills:server', 'skills:server');
  t.after(h.done);
  const held = h.home.held;
  const body = { id: held.id, lease: 'f'.repeat(32), epoch: held.epoch, l: [5], rid: RID };
  assert.deepEqual(await vaultAsk(h.env, VAULT_RENOWN_PATH, body), { error: 'stale' });
  assert.deepEqual(await vaultAsk(h.env, VAULT_RENOWN_PATH, { ...body, lease: held.lease, l: [] }), { error: 'body' });
  assert.equal((await vaultAsk(h.env, VAULT_RENOWN_PATH, { ...body, lease: held.lease })).credited, renownKillXp(5, 1));
  assert.equal(h.xp(), renownKillXp(5, 1));
  h.S.env.OWN_MODE = '';
  assert.deepEqual(await vaultAsk(h.env, VAULT_RENOWN_PATH, { ...body, lease: held.lease, rid: 'fedcba9876543210' }), { error: 'not-found' });
});

test('page: the kills are only counted and the page\'s report is the Renown, as before; a relay under skills:server with a service under page credits the page\'s word alone', async (t) => {
  t.after(() => holdAllSkills(false));
  for (const relay of [undefined, 'skills:server']) {
    const h = await heldUnder(relay, undefined);
    await h.post([{ ci: h.a.character, k: 'kill', t: 3, l: 5 }]);
    await new Promise((r) => setTimeout(r, 100));
    assert.equal(h.xp(), 0, `${relay ?? 'page'}: no kill credited`);
    const rep = await h.S.call('/v1/renown/xp', { character: h.a.character, xp: 300, rid: RID }, h.a.secret);
    h.done();
    assert.deepEqual([rep.status, rep.body.credited, rep.body.served, h.xp()], [200, 300, undefined, 300]);
  }
});

test('the service reads the skills\' mode from OWN_MODE as the homes do (mutants: a bare server read as the skills\'; the last word not the one that stands)', () => {
  for (const text of ['', 'page', 'measure', 'server', 'skills:server', ' skills : server ', 'measure,skills:server', 'skills:server,measure', 'skills:server,skills:page', 'gold:server', 'skills:enforce', 'skills:server,gold:measure', undefined])
    assert.equal(skillsModeOf(text), ownModesOf(text).skills, String(text));
});
