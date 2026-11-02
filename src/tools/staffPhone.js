// @ts-check
// THE STAFF PHONE PAGE (staff/index.html): Claude's reports, read-only, for staff away from the Staff Panel. It signs in
// through the same doors as the panel: name, password and this phone's own Ed25519 key, registered once with an invite
// code from the Team page. The private half is made non-extractable and kept in IndexedDB, so no script can read it out.
// The session lives in sessionStorage only. Every player's words are put on the page as text, never as markup.
import {
  STAFF_SERVICE, SESSION_HEADER, PHONE_PAGE, REFRESH_MS, KIND_WORDS, riskOf, staffWords, nextTs, b64url, reportOrder, ago, actionWords, phoneWords,
} from './staffPhoneLaw.js';

const { crypto, sessionStorage } = globalThis;
const KEY_DB = 'dfo-staff-phone-key';
const LAST_TS = 'dfoStaffPhoneLastTs';
const SESSION = 'dfoStaffPhoneSession';
const HANDLE = 'dfoStaffPhoneHandle';

class PhoneError extends Error {
  /** @param {string} code */
  constructor(code) { super(phoneWords(code)); this.code = code; }
}

/** @param {'readonly'|'readwrite'} mode @param {(s: IDBObjectStore) => IDBRequest} fn */
const keyStep = (mode, fn) => new Promise((ok, no) => {
  const open = indexedDB.open(KEY_DB, 1);
  open.onupgradeneeded = () => open.result.createObjectStore('keys');
  open.onerror = () => no(open.error);
  open.onsuccess = () => {
    const req = fn(open.result.transaction('keys', mode).objectStore('keys'));
    req.onsuccess = () => { open.result.close(); ok(req.result); };
    req.onerror = (e) => { e.preventDefault(); open.result.close(); no(req.error); };
  };
});

/** This phone's key pair, made once. */
async function phoneKey() {
  if (!crypto?.subtle) throw new PhoneError('no-crypto');
  let pair = await keyStep('readonly', (s) => s.get('pair'));
  if (!pair) {
    let made;
    try { made = await crypto.subtle.generateKey({ name: 'Ed25519' }, false, ['sign', 'verify']); } catch { throw new PhoneError('no-crypto'); }
    await keyStep('readwrite', (s) => s.add(made, 'pair')).catch(() => {});
    pair = await keyStep('readonly', (s) => s.get('pair'));
  }
  return { pair, pub: b64url(await crypto.subtle.exportKey('raw', pair.publicKey)) };
}

/** @param {'login'|'enroll'} what @param {string} handle */
async function proof(what, handle) {
  const { pair, pub } = await phoneKey();
  const ts = nextTs(Date.now() / 1000, Number(store(localStorage, LAST_TS)));
  store(localStorage, LAST_TS, String(ts));
  const sig = await crypto.subtle.sign({ name: 'Ed25519' }, pair.privateKey, new TextEncoder().encode(staffWords(what, handle, ts)));
  return { pub, ts, sig: b64url(sig) };
}

/** A storage read or write that never throws (private tabs refuse storage). @param {Storage} s @param {string} k @param {string|null} [v] */
function store(s, k, v) {
  try {
    if (v === undefined) return s.getItem(k);
    if (v === null) s.removeItem(k); else s.setItem(k, v);
  } catch { /* not kept */ }
  return null;
}

/** @param {string} path @param {object} body */
async function call(path, body = {}) {
  const session = store(sessionStorage, SESSION);
  let res;
  try {
    res = await fetch(STAFF_SERVICE + path, {
      method: 'POST',
      headers: { 'content-type': 'application/json', ...(session ? { [SESSION_HEADER]: session } : {}) },
      body: JSON.stringify(body),
      credentials: 'omit',
    });
  } catch { throw new PhoneError('network'); }
  const data = await res.json().catch(() => null);
  if (!res.ok) {
    if (data?.error === 'staff-session') store(sessionStorage, SESSION, null);
    throw new PhoneError(data?.error ?? (res.status === 404 ? 'not-found' : `http-${res.status}`));
  }
  return data;
}

/** @param {string} id */
const el = (id) => /** @type {HTMLElement} */ (document.getElementById(id));

/** @param {string} tag @param {string} [cls] @param {string} [text] */
function make(tag, cls, text) {
  const node = document.createElement(tag);
  if (cls) node.className = cls;
  if (text != null) node.textContent = text;
  return node;
}

let showing = 'pending';
/** @type {ReturnType<typeof setInterval>|null} */
let timer = null;

function signedOut(/** @type {string} */ why = '') {
  if (timer) clearInterval(timer);
  timer = null;
  el('reports').hidden = true;
  el('signin').hidden = false;
  el('signin-error').textContent = why;
  /** @type {HTMLInputElement} */ (el('handle')).value = store(localStorage, HANDLE) ?? '';
}

/** @param {any} s @param {number} nowS */
function card(s, nowS) {
  const box = make('article', `card${s.urgency === 'urgent' ? ' urgent' : ''}${s.status !== 'pending' ? ' decided' : ''}`);
  const top = make('div', 'card-top');
  top.append(make('span', 'kind', /** @type {Record<string, string>} */ (KIND_WORDS)[s.kind] ?? s.kind));
  if (s.urgency === 'urgent') top.append(make('span', 'badge', 'Urgent'));
  const risk = riskOf(s);
  if (risk !== null) top.append(make('span', 'risk', `Risk ${risk}`));
  if (s.evidence?.facts?.farmer === true) top.append(make('span', 'risk', 'Scripted farmer'));
  top.append(make('span', 'when', ago(s.createdAt, nowS)));
  box.append(top);
  box.append(make('div', 'who', s.name || s.subject));
  box.append(make('p', 'summary', s.summary));
  const act = actionWords(s.action);
  if (act) box.append(make('div', 'act', act));
  if (s.status !== 'pending') box.append(make('div', 'status', `${s.status === 'accepted' ? 'Accepted' : 'Dismissed'}${s.decidedBy ? ` by ${s.decidedBy}` : ''}`));
  const lines = Array.isArray(s.evidence?.lines) ? s.evidence.lines : [];
  if (lines.length) {
    const more = make('details', 'lines');
    more.append(make('summary', '', `Chat lines (${lines.length})`));
    for (const line of lines) more.append(make('div', `line${line.target ? ' target' : ''}`, `${line.name ?? '?'}: ${line.text ?? ''}`));
    box.append(more);
  }
  return box;
}

async function load() {
  const list = el('list');
  el('reports-error').textContent = '';
  el('refresh').setAttribute('aria-busy', 'true');
  try {
    const r = await call('/v1/staff/claude/list', { limit: PHONE_PAGE, ...(showing === 'pending' ? { status: 'pending' } : {}) });
    const nowS = Date.now() / 1000;
    const rows = reportOrder(r.suggestions ?? []);
    list.replaceChildren(...rows.map((s) => card(s, nowS)));
    if (!rows.length) list.append(make('p', 'empty', showing === 'pending' ? 'No open reports from Claude.' : 'No reports from Claude yet.'));
    el('updated').textContent = `Updated ${new Date().toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })}`;
  } catch (e) {
    const code = /** @type {any} */ (e)?.code;
    if (code === 'staff-session') return signedOut(phoneWords(code));
    el('reports-error').textContent = /** @type {Error} */ (e).message;
  } finally {
    el('refresh').removeAttribute('aria-busy');
  }
}

function signedIn() {
  el('signin').hidden = true;
  el('reports').hidden = false;
  el('me').textContent = store(localStorage, HANDLE) ?? '';
  load();
  if (timer) clearInterval(timer);
  timer = setInterval(() => { if (document.visibilityState === 'visible') load(); }, REFRESH_MS);
}

function start() {
  el('signin-form').addEventListener('submit', async (ev) => {
    ev.preventDefault();
    const handle = /** @type {HTMLInputElement} */ (el('handle')).value.trim();
    const pw = /** @type {HTMLInputElement} */ (el('password'));
    const invite = /** @type {HTMLInputElement} */ (el('invite')).value.trim();
    const go = /** @type {HTMLButtonElement} */ (el('go'));
    el('signin-error').textContent = '';
    go.disabled = true;
    try {
      const r = invite
        ? await call('/v1/staff/enroll', { handle, password: pw.value, invite, label: 'phone', ...(await proof('enroll', handle)) })
        : await call('/v1/staff/login', { handle, password: pw.value, ...(await proof('login', handle)) });
      store(sessionStorage, SESSION, r.session);
      store(localStorage, HANDLE, r.handle ?? handle);
      pw.value = '';
      /** @type {HTMLInputElement} */ (el('invite')).value = '';
      signedIn();
    } catch (e) {
      el('signin-error').textContent = /** @type {Error} */ (e).message;
    } finally {
      go.disabled = false;
    }
  });

  el('refresh').addEventListener('click', () => load());
  for (const tab of document.querySelectorAll('[data-show]')) {
    tab.addEventListener('click', () => {
      showing = /** @type {HTMLElement} */ (tab).dataset.show ?? 'pending';
      for (const t of document.querySelectorAll('[data-show]')) t.setAttribute('aria-pressed', String(t === tab));
      load();
    });
  }
  el('signout').addEventListener('click', async () => {
    try { await call('/v1/staff/logout', {}); } catch { /* the session ends here either way */ }
    store(sessionStorage, SESSION, null);
    signedOut();
  });
  document.addEventListener('visibilitychange', () => { if (document.visibilityState === 'visible' && !el('reports').hidden) load(); });

  if (store(sessionStorage, SESSION)) signedIn(); else signedOut();
}

// only in a browser: node's module-load smoke imports this file too
if (globalThis.document) start();
