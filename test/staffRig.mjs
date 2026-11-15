// The account service with the staff panel set up, for pins that act as staff: an owner and Admin (`chief`), two
// Moderators (`asy`, `tab`) signed in on device keys of their own, and two players. The relay's door is recorded.
import assert from 'node:assert/strict';
import { standService } from './accountDb.mjs';
import { staffWords, STAFF_SESSION_HEADER } from '../server-account/src/staff.js';
import { SAFE_LAW_PATH } from '../src/net/wire.js';

const { subtle } = globalThis.crypto;
const enc = new TextEncoder();
const nowS = () => Math.floor(Date.now() / 1000);
export const STAFF_PASSWORD = 'a good long one';
export const RELAY_DOOR = 'https://relay.example' + SAFE_LAW_PATH;
const b64url = (bytes) => Buffer.from(bytes).toString('base64url');

/** A staff device's key: its public half, and a proof of each login or enrolment, each newer than the last. */
export async function staffDeviceKey() {
  const pair = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const pub = b64url(new Uint8Array(await subtle.exportKey('raw', pair.publicKey)));
  let last = 0;
  const proof = async (what, handle, ts = Math.max(nowS(), last + 1)) => {
    last = Math.max(last, ts);
    const sig = b64url(new Uint8Array(await subtle.sign({ name: 'Ed25519' }, pair.privateKey, enc.encode(staffWords(what, handle.toLowerCase(), ts)))));
    return { pub, ts, sig };
  };
  return { pub, pair, proof };
}

/** Stand the service with its staff. `restore()` puts the real `fetch` back: call it when the pin ends. */
export async function standStaff(extra = {}) {
  const chiefKey = await staffDeviceKey();
  const stood = await standService({
    DEVELOPER_HANDLES: 'Lattymoy,SirMcMobdon', MODERATOR_HANDLES: 'Asynian,Tabbyvish', OWNER_HANDLES: 'Lattymoy,SirMcMobdon',
    OWNER_KEYS: `SirMcMobdon:${chiefKey.pub}`, RELAY_LAW_URL: RELAY_DOOR, ...extra,
  });
  const door = { pushed: [], say: [200, { ok: true, n: 1, old: 0 }], other: null };
  const real = globalThis.fetch;
  globalThis.fetch = async (url, init) => {
    if (String(url) === RELAY_DOOR) {
      door.pushed.push(JSON.parse(init.body).order);
      return Response.json(door.say[1], { status: door.say[0] });
    }
    return door.other ? door.other(url, init) : real(url, init);
  };
  const staff = async (path, body = {}, token = null) => {
    const res = await stood.fetch(`https://accounts.invalid${path}`, {
      method: 'POST',
      headers: { 'content-type': 'application/json', 'cf-connecting-ip': '203.0.113.1', ...(token ? { [STAFF_SESSION_HEADER]: token } : {}) },
      body: JSON.stringify(body),
    });
    return { status: res.status, body: await res.json().catch(() => null) };
  };
  for (const handle of ['SirMcMobdon', 'Asynian', 'Tabbyvish']) await stood.registered(handle);
  const troll = await stood.registered('Troll');
  const sylvia = await stood.registered('Sylvia');
  const raw = stood.env.DB._raw;
  const chief = (await staff('/v1/staff/login', { handle: 'SirMcMobdon', password: STAFF_PASSWORD, ...(await chiefKey.proof('login', 'SirMcMobdon')) })).body;
  const enrol = async (handle) => {
    const invite = await staff('/v1/staff/invite', { handle }, chief.session);
    const key = await staffDeviceKey();
    const made = await staff('/v1/staff/enroll', { handle, password: STAFF_PASSWORD, invite: invite.body.invite, ...(await key.proof('enroll', handle)) });
    assert.equal(made.status, 200, JSON.stringify(made.body));
    return { ...made.body, key };
  };
  const asy = await enrol('Asynian');
  const tab = await enrol('Tabbyvish');
  const idOf = (handle) => raw.prepare('SELECT id FROM players WHERE handle = ?').get(handle).id;
  const audits = (act) => raw.prepare('SELECT * FROM staff_audit WHERE act = ? ORDER BY id').all(act);
  return { ...stood, raw, staff, chief, chiefKey, asy, tab, troll, sylvia, idOf, audits, door, restore: () => { globalThis.fetch = real; } };
}
