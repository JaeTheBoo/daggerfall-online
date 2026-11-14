// A character's home over the real vault, as the skill pins and the play tour's skills drive it: the home's object
// state and its sockets are fakes of the runtime's calls (test/server/charhome_changes.test.js), the game server's
// events are sealed with a key of its own, and `mode` is the relay's `ownMode` the home reads.
import worker from '../server-account/src/index.js';
import { _resetVaultKey } from '../server-account/src/vault.js';
import { Character, gsEvDoor, _resetHomeKey } from '../server/src/characterHome.js';
import { framesOf, HOME_STAMP_FIELD, HOME_LAW_V } from '../src/net/realm/charHome.js';
import { sealGsEvs, GS_EV_PATH, GS_EV_SIG_HEADER } from '../src/net/gsEvLaw.js';
import { standService } from './accountDb.mjs';
import { freshSave } from './realmSeat.mjs';

const { subtle } = globalThis.crypto;
const KEY = 'vault-key-for-the-skill-pins';
const P = '0011223344556677';
const realNow = Date.now;
let skew = 0;
Date.now = () => realNow() + skew;

function fakeState() {
  const store = new Map();
  const sockets = [];
  return {
    store,
    sockets,
    storage: {
      get: async (k) => (Array.isArray(k) ? new Map(k.filter((x) => store.has(x)).map((x) => [x, structuredClone(store.get(x))])) : structuredClone(store.get(k))),
      put: async (k, v) => {
        if (typeof k === 'object') for (const [a, b] of Object.entries(k)) store.set(a, structuredClone(b));
        else store.set(k, structuredClone(v));
      },
      delete: async (k) => {
        for (const x of [k].flat()) store.delete(x);
      },
      deleteAll: async () => store.clear(),
      setAlarm: async () => {},
      deleteAlarm: async () => {},
    },
    acceptWebSocket: (ws) => sockets.push(ws),
    getWebSockets: () => sockets.filter((s) => !s.closed),
  };
}
function fakeSocket(state, id) {
  let att = { id, hello: false };
  const ws = {
    frames: [],
    closed: null,
    send: (s) => ws.frames.push(JSON.parse(s)),
    close: (code, why) => {
      ws.closed = { code, why };
    },
    serializeAttachment: (a) => {
      att = structuredClone(a);
    },
    deserializeAttachment: () => att,
    all: (t) => ws.frames.filter((f) => f.t === t),
    ready: () => JSON.parse(ws.frames.filter((f) => f.t === 'ready').map((f) => f.d).join('')),
  };
  state.sockets.push(ws);
  return ws;
}

/** The vault, a game server's key, and the relay's env with one home a character, under `ownMode` `mode`. */
export async function stood(mode) {
  _resetVaultKey();
  _resetHomeKey();
  skew = 0;
  const S = await standService({ VAULT_KEY: KEY });
  const pub = Buffer.from(new Uint8Array(await subtle.exportKey('raw', S.identityPublic))).toString('base64url');
  S.env.IDENTITY_PUBLIC_KEY = pub;
  const gs = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const homes = new Map();
  const env = {
    CHAR_HOME: 'on',
    VAULT_KEY: KEY,
    IDENTITY_PUBLIC_KEY: pub,
    GS_GRANT_PUBLIC_KEY: Buffer.from(new Uint8Array(await subtle.exportKey('raw', gs.publicKey))).toString('base64url'),
    GS_GRANT_AUDIENCE: 'beta',
    ACCOUNTS: { fetch: (req) => worker.fetch(req, S.env) },
    CHARACTERS: {
      idFromName: (n) => n,
      get: (n) => {
        if (!homes.has(n)) homes.set(n, { state: fakeState() });
        const at = homes.get(n);
        at.home ??= new Character(at.state, env);
        return { fetch: (req, init) => at.home.fetch(new Request(req, init)) };
      },
    },
    ...(mode ? { OWN_MODE: mode } : {}),
  };
  const player = async (handle) => {
    const who = await S.seated(handle, { save: freshSave({ name: handle }) });
    const tok = async () => {
      skew += 1000;
      return (await S.call('/v1/auth/token', { character: who.character, home: true }, who.secret)).body.token;
    };
    return { ...who, tok };
  };
  const hello = async (p) => {
    if (!homes.has(p.character)) homes.set(p.character, { state: fakeState() });
    const at = homes.get(p.character);
    at.home ??= new Character(at.state, env);
    const ws = fakeSocket(at.state, p.character);
    await at.home.webSocketMessage(ws, JSON.stringify({ t: 'hello', hv: HOME_LAW_V, tok: await p.tok() }));
    return { home: at.home, ws };
  };
  const ck = (home, ws, n, save, ca) =>
    Promise.all(
      framesOf({ t: 'ck', n, ...(ca === undefined ? {} : { ca }), summary: null }, JSON.stringify({ ...save, [HOME_STAMP_FIELD]: `${'ab'.repeat(8)}.${n}` })).map((f) =>
        home.webSocketMessage(ws, JSON.stringify(f)),
      ),
    );
  let s = 0;
  const post = async (evs) => {
    const sealed = await sealGsEvs(evs.map((ev) => ({ s: ++s, ...ev })), gs.privateKey, { subtle, nowMs: Date.now(), producer: P, audience: 'beta' });
    const res = await gsEvDoor(new Request(`https://relay${GS_EV_PATH}`, { method: 'POST', headers: { [GS_EV_SIG_HEADER]: sealed.sig }, body: sealed.body }), env);
    return { status: res.status, body: await res.json() };
  };
  return { S, env, player, hello, ck, post };
}

export const usesOf = (save, i) => save?.skillUses?.[i] ?? 0;
export const valueOf = (save, i) => save?.skills?.[i] ?? 0;
/** The save the home handed over, with both lists whole. */
export const sheetOf = (save) => ({ ...save, skills: Array.from({ length: 35 }, (_, i) => valueOf(save, i)), skillUses: Array.from({ length: 35 }, (_, i) => usesOf(save, i)) });
export const ownFrames = (ws) => ws.all('own').filter((f) => Number.isSafeInteger(f.n));
