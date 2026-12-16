// A realm character's page booted through its home as the world's host boots it (src/scenes/realmHomeHost.js), over
// the real home, vault and account service: the page's session, its entity, and the game server's events told to the
// home. The sockets and the home's storage are fakes.
import assert from 'node:assert/strict';
import worker from '../server-account/src/index.js';
import { _resetVaultKey } from '../server-account/src/vault.js';
import { Character, _resetHomeKey } from '../server/src/characterHome.js';
import { CHAR_HOME_PREFIX } from '../src/net/realm/charHome.js';
import { openRealmBoot as hostBoot, createRealmSession as hostSession } from '../src/scenes/realmHomeHost.js';
import { standService } from './accountDb.mjs';
import { REALM_HOSTS } from '../src/net/realmHosts.js';
import { freshSave } from './realmSeat.mjs';

const P = '0011223344556677';
const RELAY = `wss://${REALM_HOSTS.beta.relay}`;   // the page joins only a realm's own relay (net/realmHosts.js)
export const ticks = async (n = 30) => {
  for (let i = 0; i < n; i++) await new Promise((r) => setImmediate(r));
};
export const until = async (/** @type {() => boolean} */ done) => {
  for (let i = 0; i < 200 && !done(); i++) await ticks();
};

/** A realm character's page booted through its home, as the host boots it: its session, its entity and its home. */
export async function pageOver(t, claims = 'log', save = {}) {
  _resetVaultKey();
  _resetHomeKey();
  const KEY = 'vault-key-for-the-toll-pins';
  const S = await standService({ VAULT_KEY: KEY });
  const pub = Buffer.from(new Uint8Array(await globalThis.crypto.subtle.exportKey('raw', S.identityPublic))).toString('base64url');
  S.env.IDENTITY_PUBLIC_KEY = pub;
  const homes = new Map();
  const env = {
    CHAR_HOME: 'on',
    VAULT_KEY: KEY,
    IDENTITY_PUBLIC_KEY: pub,
    ACCOUNTS: { fetch: async (req) => worker.fetch(req, S.env) },
    CHARACTERS: { idFromName: (n) => n, get: (n) => ({ fetch: (req, init) => homes.get(n).fetch(new Request(req, init)) }) },
    ...(claims ? { CLAIMS: claims } : {}),
  };
  const who = await S.seated('Aldric', { save: freshSave({ name: 'Aldric', goldPieces: 100, ...save }) });
  const id = who.character;
  const store = new Map();
  const state = {
    sockets: /** @type {any[]} */ ([]),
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
    getWebSockets: () => state.sockets.filter((s) => !s.closed),
  };
  const home = new Character(state, env);
  homes.set(id, home);
  class PageSocket {
    constructor(url) {
      assert.equal(url, `${RELAY}${CHAR_HOME_PREFIX}${id}`);
      this.onopen = this.onmessage = this.onclose = this.onerror = null;
      this.done = false;
      this.chain = Promise.resolve();
      let att = { id, hello: false };
      const page = this;
      this.server = {
        closed: null,
        send: (s) => setImmediate(() => !page.done && page.onmessage?.({ data: s })),
        close: (code, why) => {
          page.server.closed = { code, why };
          setImmediate(() => page._closed(code, why));
        },
        serializeAttachment: (a) => {
          att = structuredClone(a);
        },
        deserializeAttachment: () => att,
      };
      state.sockets.push(this.server);
      setImmediate(() => this.onopen?.());
    }
    send(raw) {
      if (this.done) throw new Error('closed');
      this.chain = this.chain.then(() => home.webSocketMessage(this.server, raw));
    }
    close(code = 1000, reason = '') {
      if (this.server.closed) return;
      this.server.closed = { code, why: reason };
      this.chain = this.chain.then(() => home.webSocketClose(this.server));
      setImmediate(() => this._closed(code, reason));
    }
    _closed(code, reason) {
      if (this.done) return;
      this.done = true;
      this.onclose?.({ code, reason });
    }
  }
  const memStore = () => {
    const m = new Map();
    return { getItem: (k) => (m.has(k) ? m.get(k) : null), setItem: (k, v) => void m.set(k, String(v)), removeItem: (k) => void m.delete(k), key: (i) => [...m.keys()][i] ?? null, get length() { return m.size; } };
  };
  const io = { fetch: (u, i) => worker.fetch(new Request(u, i), S.env), base: 'https://accounts.invalid', secret: who.secret, storage: memStore(), player: who.id };
  const boot = await hostBoot({ io, id }, { params: new URLSearchParams(`charhome=1&server=${RELAY}`), WS: PageSocket, tab: memStore(), words: { now: () => null, say: () => {}, back: () => {} } });
  assert.equal(boot.ok, true, JSON.stringify(boot));
  const entity = { goldPieces: 100, items: [], raceId: 1, gender: 0, ...save };
  /** @type {string[]} */
  const lost = [];
  const s = hostSession({ io, id, lease: boot.lease, seq: boot.seq, onLost: (w) => lost.push(w) }, { entity, toHome: () => {} });
  t.after(async () => {
    await s.leave({ keepalive: true });
    await ticks();
  });
  await until(() => !!home.held?.owned);
  let seq = 0;
  /** The game server tells the home what it saw (events, or their kinds), and the page hears what the home tells. */
  const told = async (/** @type {...any} */ evs) => {
    await home._events(P, evs.map((ev) => ({ ...(typeof ev === 'string' ? { k: ev } : ev), s: ++seq, ci: id })));
    await ticks();
  };
  return { home, s, entity, told, lost, id };
}
