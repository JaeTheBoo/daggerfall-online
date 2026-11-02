// @ts-check
// THE STAFF PHONE PAGE (staff/index.html): Claude's reports, read-only, for staff away from the Staff Panel. It signs in
// through the same doors as the panel: name, password and this phone's own Ed25519 key, registered once with an invite
// code from the Team page. The private half is made non-extractable and kept in IndexedDB, so no script can read it out.
// The session lives in sessionStorage only. Every player's words are put on the page as text, never as markup.
import {
  STAFF_SERVICE, SESSION_HEADER, PHONE_PAGE, REFRESH_MS, KIND_WORDS, riskOf, factLines, staffWords, nextTs, b64url, reportOrder, ago, actionWords, phoneWords,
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
  const facts = factLines(s.evidence?.facts);
  if (facts.length) {
    const box2 = /** @type {HTMLDetailsElement} */ (make('details', 'lines'));
    box2.open = true;
    box2.append(make('summary', '', `Facts (${facts.length})`));
    for (const [label, value] of facts) box2.append(make('div', 'line', `${label}: ${value}`));
    box.append(box2);
  }
  const lines = Array.isArray(s.evidence?.lines) ? s.evidence.lines : [];
  if (lines.length) {
    const more = make('details', 'lines');
    more.append(make('summary', '', `Chat lines (${lines.length})`));
    for (const line of lines) more.append(make('div', `line${line.target ? ' target' : ''}`, `${line.name ?? '?'}: ${line.text ?? ''}`));
    box.append(more);
  }
  const open = make('button', 'open-player', 'Open player');
  open.addEventListener('click', () => openPlayer(s.subject));
  box.append(open);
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

/** Shows one view of the signed-in page: the reports, the player search, or one player. @param {'reports'|'players'|'player'} view */
function show(view) {
  el('view-reports').hidden = view !== 'reports';
  el('view-players').hidden = view !== 'players';
  el('view-player').hidden = view !== 'player';
  for (const t of document.querySelectorAll('[data-view]')) t.setAttribute('aria-pressed', String(/** @type {HTMLElement} */ (t).dataset.view === (view === 'player' ? 'players' : view)));
  window.scrollTo(0, 0);
}

/** @param {string} q */
async function searchPlayers(q) {
  const list = el('player-list');
  el('players-error').textContent = '';
  try {
    const r = await call('/v1/staff/players', { q, ban: 'all' });
    list.replaceChildren(...(r.players ?? []).map((/** @type {any} */ p) => {
      const row = make('button', 'player-row');
      row.append(make('span', 'who', p.handle), make('span', 'tags', playerTags(p).join(' · ')));
      row.addEventListener('click', () => openPlayer(p.id));
      return row;
    }));
    if (!r.players?.length) list.append(make('p', 'empty', 'No player has that name.'));
  } catch (e) { failed(e, 'players-error'); }
}

/** @param {any} p */
const playerTags = (p) => [p.online ? 'Online' : 'Offline', ...(p.muted ? ['Muted'] : []), ...(p.banned ? ['Banned'] : []), ...(p.frozen ? ['Frozen'] : [])];

/** A refusal shown where it belongs; an ended session goes back to sign-in. @param {any} e @param {string} where */
function failed(e, where) {
  if (e?.code === 'staff-session') return signedOut(phoneWords(e.code));
  el(where).textContent = e?.message ?? String(e);
}

/** @type {string|null} */
let playerId = null;

/** One player's card and the acts that handle them now. @param {string} id */
async function openPlayer(id) {
  playerId = id;
  show('player');
  const box = el('player-card');
  box.replaceChildren(make('p', 'empty', 'Loading...'));
  el('player-error').textContent = '';
  try {
    const r = await call('/v1/staff/player', { target: id });
    const c = r.card ?? {};
    box.replaceChildren(
      make('div', 'who big', c.name ?? c.handle ?? id),
      make('div', 'tags', playerTags(c).join(' · ')),
      make('div', 'act', `Level ${c.level ?? '?'} · ${c.hours ?? 0} h played · ${c.strikes ?? 0} strikes`),
      ...(c.holds ?? []).map((/** @type {any} */ h) => make('div', 'act', `Trade hold on ${h.name}`)),
    );
    el('player-acts').replaceChildren(...ACTS.filter((a) => a.when(c)).map((a) => {
      const b = make('button', a.cls ?? '', a.label);
      b.addEventListener('click', () => runAct(a, c));
      return b;
    }));
  } catch (e) { box.replaceChildren(); failed(e, 'player-error'); }
}

/** A whole number the staff member types, or null when they cancel or type nonsense. @param {string} q @param {string} d */
const askNumber = (q, d) => {
  const v = window.prompt(q, d);
  if (v === null) return null;
  const n = Number(v.trim());
  return Number.isSafeInteger(n) && n >= 0 ? n : null;
};

/** @typedef {{ label: string, cls?: string, when: (c: any) => boolean, body: (c: any) => object|null, path: string, ask?: (c: any) => string }} Act */
/** @type {Act[]} */
const ACTS = [
  { label: 'Mute', path: '/v1/staff/mute', when: (c) => !c.muted,
    body: (c) => { const m = askNumber('Mute for how many minutes? (up to 10080)', '60'); return m ? { target: c.id, minutes: m, click: crypto.randomUUID() } : null; } },
  { label: 'Unmute', path: '/v1/staff/mute', when: (c) => c.muted, body: (c) => ({ target: c.id, minutes: 0, click: crypto.randomUUID() }), ask: (c) => `Unmute ${c.name}?` },
  { label: 'Freeze', cls: 'danger', path: '/v1/staff/freeze', when: (c) => !c.frozen,
    body: (c) => {
      const m = askNumber('Freeze for how many minutes? (up to 10080)', '60');
      const reason = m ? window.prompt('Reason for the freeze?', '') : null;
      return m && reason ? { target: c.id, minutes: m, reason } : null;
    } },
  { label: 'Unfreeze', path: '/v1/staff/unfreeze', when: (c) => c.frozen, body: (c) => ({ target: c.id }), ask: (c) => `Unfreeze ${c.name}?` },
  { label: 'Trade hold', cls: 'danger', path: '/v1/staff/trade-hold', when: () => true,
    body: (c) => { const note = window.prompt(`Trade hold every character of ${c.name}? Note (optional):`, ''); return note === null ? null : { target: c.id, note }; } },
  { label: 'Ban', cls: 'danger', path: '/v1/staff/ban', when: (c) => !c.banned,
    body: (c) => {
      const d = askNumber('Ban for how many days? (1 to 365, 0 = for good)', '7');
      const reason = d !== null ? window.prompt('Reason for the ban?', '') : null;
      return d !== null && reason ? { target: c.id, days: d, reason, click: crypto.randomUUID() } : null;
    } },
  { label: 'Unban', path: '/v1/staff/unban', when: (c) => c.banned, body: (c) => ({ target: c.id }), ask: (c) => `Unban ${c.name}?` },
  { label: 'Sign out everywhere', path: '/v1/staff/player/signout', when: (c) => !!c.handle, body: (c) => ({ target: c.id }), ask: (c) => `Sign ${c.name} out of every game session?` },
  { label: 'Message', path: '/v1/staff/message', when: () => true,
    body: (c) => { const text = window.prompt(`Message to ${c.name}:`, ''); return text ? { target: c.id, text } : null; } },
  { label: 'Watch', path: '/v1/staff/watch/add', when: () => true, body: (c) => ({ target: c.id }) },
];

/** @param {Act} a @param {any} c */
async function runAct(a, c) {
  el('player-error').textContent = '';
  if (a.ask && !window.confirm(a.ask(c))) return;
  const body = a.body(c);
  if (!body) return;
  try {
    await call(a.path, body);
    el('player-error').textContent = '';
    el('player-done').textContent = `${a.label}: done.`;
    await openPlayer(c.id);
  } catch (e) { el('player-done').textContent = ''; failed(e, 'player-error'); }
}

function signedIn() {
  el('signin').hidden = true;
  el('reports').hidden = false;
  el('me').textContent = store(localStorage, HANDLE) ?? '';
  show('reports');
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
  for (const tab of document.querySelectorAll('[data-view]')) tab.addEventListener('click', () => show(/** @type {any} */ (/** @type {HTMLElement} */ (tab).dataset.view)));
  el('player-search').addEventListener('submit', (ev) => {
    ev.preventDefault();
    const q = /** @type {HTMLInputElement} */ (el('player-q')).value.trim();
    if (q) searchPlayers(q);
  });
  el('player-back').addEventListener('click', () => show('players'));
  el('player-reload').addEventListener('click', () => { if (playerId) openPlayer(playerId); });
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
