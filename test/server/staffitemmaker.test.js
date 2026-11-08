// The Staff Panel's item maker (server-account/src/staffItemMaker.js): Admins read the form's tables and
// make one piece for a player. A preview gives nothing; a confirmed make posts one item and writes one 'toybox-give'
// audit row (door 'panel'); a spec the law refuses is refused and audited; a session that is no staff gets no door.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { standService, T0 } from '../accountDb.mjs';
import { staffWords, STAFF_SESSION_HEADER } from '../../server-account/src/staff.js';
import { MAKER_ROUTES } from '../../server-account/src/staffItemMaker.js';
import { STAFF_ROUTES, ROUTES } from '../../server-account/src/service.js';
import { DEV_GRANT_ACT } from '../../server-account/src/devToybox.js';

const { subtle } = globalThis.crypto;
const enc = new TextEncoder();
const PASSWORD = 'a good long one';
const b64url = (bytes) => Buffer.from(bytes).toString('base64url');
const LONGSWORD = { template: 120, material: 7 };
const realNow = Date.now;
Date.now = () => T0 * 1000;
test.after(() => { Date.now = realNow; });

async function extensionKey() {
  const pair = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const pub = b64url(new Uint8Array(await subtle.exportKey('raw', pair.publicKey)));
  let last = 0;
  const proof = async (what, handle, ts = Math.max(T0, last + 1)) => {
    last = Math.max(last, ts);
    const sig = b64url(new Uint8Array(await subtle.sign({ name: 'Ed25519' }, pair.privateKey, enc.encode(staffWords(what, handle.toLowerCase(), ts)))));
    return { pub, ts, sig };
  };
  return { pub, proof };
}

async function stand() {
  const chiefKey = await extensionKey();
  const s = await standService({
    DEVELOPER_HANDLES: 'Lattymoy,SirMcMobdon', MODERATOR_HANDLES: 'Asynian', OWNER_HANDLES: 'Lattymoy,SirMcMobdon',
    OWNER_KEYS: `SirMcMobdon:${chiefKey.pub}`,
  });
  const staff = async (path, body = {}, token = null) => {
    const res = await s.fetch(`https://accounts.invalid${path}`, {
      method: 'POST', headers: { 'content-type': 'application/json', 'cf-connecting-ip': '203.0.113.1', ...(token ? { [STAFF_SESSION_HEADER]: token } : {}) }, body: JSON.stringify(body),
    });
    return { status: res.status, body: await res.json().catch(() => null) };
  };
  for (const h of ['SirMcMobdon', 'Asynian']) await s.registered(h);
  const troll = await s.registered('Troll');
  const chief = (await staff('/v1/staff/login', { handle: 'SirMcMobdon', password: PASSWORD, ...(await chiefKey.proof('login', 'SirMcMobdon')) })).body;
  const inv = await staff('/v1/staff/invite', { handle: 'Asynian' }, chief.session);
  const asyKey = await extensionKey();
  const mod = (await staff('/v1/staff/enroll', { handle: 'Asynian', password: PASSWORD, invite: inv.body.invite, ...(await asyKey.proof('enroll', 'Asynian')) })).body;
  assert.ok(mod.session, 'the Moderator signed in');
  const raw = s.env.DB._raw;
  const posts = () => raw.prepare('SELECT id, to_id, item FROM server_post').all();
  const audits = () => raw.prepare('SELECT role, act, target, outcome, detail FROM staff_audit WHERE act = ? ORDER BY id').all(DEV_GRANT_ACT).map((r) => ({ ...r, detail: JSON.parse(r.detail) }));
  return { ...s, staff, chief, mod, troll, posts, audits };
}

test('the maker\'s doors are staff doors behind a session, and a game session is no staff session', async () => {
  const s = await stand();
  for (const r of MAKER_ROUTES) {
    assert.ok(STAFF_ROUTES.has(r) && ROUTES.has(r), r);
    assert.equal((await s.staff(r, {})).status, 401, `${r}: no session`);
    assert.equal((await s.staff(r, {}, s.troll.secret)).status, 401, `${r}: a player is no staff`);
  }
  assert.equal(s.posts().length, 0);
});

test('the catalogue: the form\'s tables, for an Admin alone', async () => {
  const s = await stand();
  for (const token of [s.chief.session]) {
    const r = await s.staff('/v1/staff/maker/catalogue', {}, token);
    assert.equal(r.status, 200);
    const c = r.body;
    assert.deepEqual(c.sections.map((x) => x.id), ['weapons', 'armor', 'shields', 'jewellery', 'mens', 'womens']);
    assert.ok(c.materials.Weapons.length && c.materials.Armor.length);
    assert.ok(c.enchants.length && c.enchantMax > 0, 'the item maker\'s enchantments');
    assert.ok(c.curses.length && c.gems.length && c.legendaries.length && c.sets.length && c.stages.length);
    assert.deepEqual(c.sigil.partyMax, 8);
    assert.ok(c.pieces['Weapons:120'].legendaries.includes('wyrmbane'));
    assert.deepEqual(c.tiers, ['common', 'magic', 'rare', 'legendary', 'aetheric', 'gilded']);
    assert.ok(c.kinds.damage.ranges.legendary && c.bounds.nameMax > 0);
  }
  assert.equal(s.audits().length, 0, 'a read writes nothing');
});

test('a preview gives nothing: the piece, its findings and who gets it', async () => {
  const s = await stand();
  const r = await s.staff('/v1/staff/maker/make', { to: 'Troll', spec: { ...LONGSWORD, name: 'Toy Blade' } }, s.chief.session);
  assert.equal(r.status, 200, JSON.stringify(r.body));
  assert.deepEqual([r.body.preview, r.body.lawful, r.body.name, r.body.to.name, r.body.to.self], [true, true, 'Toy Blade', 'Troll', false]);
  const bad = await s.staff('/v1/staff/maker/make', { to: 'Troll', spec: { ...LONGSWORD, enchantments: [{ type: 'ExtraSpellPts', param: 0 }, { type: 'PotentVs', param: 0 }, { type: 'RegensHealth', param: 0 }], bound: false } }, s.chief.session);
  assert.equal(bad.status, 200);
  assert.equal(bad.body.lawful, false);
  assert.ok(bad.body.findings.length, 'a preview says what the law finds');
  assert.equal((await s.staff('/v1/staff/maker/make', { to: 'Nobody', spec: LONGSWORD }, s.chief.session)).status, 404);
  assert.equal((await s.staff('/v1/staff/maker/make', { to: 'Troll', spec: { template: 78 } }, s.chief.session)).body.error, 'toybox-template');
  assert.equal(s.posts().length, 0, 'nothing posted');
  assert.equal(s.audits().length, 0, 'nothing audited');
});

test('a confirmed make posts one item and writes one audit row, for an Admin', async () => {
  const s = await stand();
  for (const [who, role] of [[s.chief, 'admin']]) {
    const before = s.posts().length;
    const spec = { ...LONGSWORD, special: [{ kind: 'legendary', id: 'wyrmbane' }], curse: { type: 25, param: 0 }, extra: { id: 'stat', param: 'agility', value: 14 } };
    const r = await s.staff('/v1/staff/maker/make', { to: 'Troll', spec, confirm: true, note: ' for  the contest ' }, who.session);
    assert.equal(r.status, 200, JSON.stringify(r.body));
    assert.deepEqual([r.body.ok, r.body.to.name, r.body.to.self, r.body.name], [true, 'Troll', false, 'Wyrmbane']);
    assert.equal(s.posts().length, before + 1, 'one item posted');
    const sent = s.posts().at(-1);
    assert.equal(sent.to_id, s.troll.id);
    assert.deepEqual(JSON.parse(sent.item).cursed, { type: 25, param: 0 });
    const rows = s.audits();
    assert.equal(rows.length, before + 1, 'one audit row');
    assert.deepEqual([rows.at(-1).role, rows.at(-1).outcome, rows.at(-1).target, rows.at(-1).detail.door, rows.at(-1).detail.note], [role, 'ok', s.troll.id, 'panel', 'for the contest']);
  }
});

test('a spec the law or the maker refuses is refused with its words, and audited as failed', async () => {
  const s = await stand();
  const heavy = { ...LONGSWORD, enchantments: [{ type: 'ExtraSpellPts', param: 0 }, { type: 'PotentVs', param: 0 }, { type: 'RegensHealth', param: 0 }] };
  const unlawful = await s.staff('/v1/staff/maker/make', { to: 'Troll', spec: heavy, confirm: true }, s.chief.session);
  assert.deepEqual([unlawful.status, unlawful.body.error], [400, 'toybox-unlawful']);
  assert.ok(unlawful.body.findings.includes('enchantments'), 'the findings travel with the refusal');
  const words = await s.staff('/v1/staff/maker/make', { to: 'Troll', spec: { ...LONGSWORD, exalted: true }, confirm: true }, s.chief.session);
  assert.deepEqual([words.status, words.body], [400, { error: 'toybox-curse' }]);
  const gone = await s.staff('/v1/staff/maker/make', { to: 'Nobody', spec: LONGSWORD, confirm: true }, s.chief.session);
  assert.deepEqual([gone.status, gone.body], [404, { error: 'no-player' }]);
  assert.equal(s.posts().length, 0, 'nothing posted');
  const rows = s.audits();
  assert.equal(rows.length, 3);
  assert.ok(rows.every((a) => a.outcome === 'failed' && a.detail.door === 'panel'));
  assert.deepEqual(rows.map((a) => a.detail.error), ['toybox-unlawful', 'toybox-curse', 'no-player']);
});

test('a make with a non-boolean confirm gives nothing; Damned and Exalted pieces are sent and audited', async () => {
  const s = await stand();
  const legend = { ...LONGSWORD, special: [{ kind: 'legendary', id: 'wyrmbane' }] };
  const loose = await s.staff('/v1/staff/maker/make', { to: 'Troll', spec: legend, confirm: 'true' }, s.chief.session);
  assert.deepEqual([loose.status, loose.body.error], [400, 'body']);
  assert.equal(s.posts().length, 0);
  for (const marks of [{ damned: true, extra: { id: 'stat', param: 'agility', value: 15 } }, { exalted: true, extra: { id: 'leech', value: 10 } }]) {
    const r = await s.staff('/v1/staff/maker/make', { to: 'Troll', spec: { ...legend, ...marks }, confirm: true }, s.chief.session);
    assert.equal(r.status, 200, JSON.stringify(r.body));
  }
  assert.equal(s.posts().length, 2);
  assert.equal(s.audits().length, 2);
});

test('a Moderator is refused both doors: making items is a developer\'s, and nothing is posted or audited', async () => {
  const s = await stand();
  for (const r of MAKER_ROUTES) {
    const res = await s.staff(r, { to: 'Troll', spec: LONGSWORD, confirm: true }, s.mod.session);
    assert.equal(res.body.error, 'staff-admin', r);
  }
  assert.equal(s.posts().length, 0);
  assert.equal(s.audits().length, 0);
});
