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
import { VAULT_RENOWN_PATH } from '../../src/net/realm/vaultWire.js';
import { renownKillXp } from '../../src/net/renown.js';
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
