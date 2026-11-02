// @ts-check
// THE STAFF PHONE PAGE (staff/index.html): Claude's reports, read-only, for staff away from the Staff Panel. It signs in
// through the same doors as the panel: name, password and this phone's own Ed25519 key, registered once with an invite
// code from the Team page. The private half is made non-extractable and kept in IndexedDB, so no script can read it out.
// The session lives in sessionStorage only. Every player's words are put on the page as text, never as markup.
import {
  STAFF_SERVICE, SESSION_HEADER, PHONE_PAGE, REFRESH_MS, REPORT_KIND_WORDS, riskOf, factLines, staffWords, nextTs, b64url, reportOrder, ago, actionWords, phoneWords,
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
  let pair = await keyStep('readonly', (entry) => entry.get('pair'));
  if (!pair) {
    let made;
    try { made = await crypto.subtle.generateKey({ name: 'Ed25519' }, false, ['sign', 'verify']); } catch { throw new PhoneError('no-crypto'); }
    await keyStep('readwrite', (entry) => entry.add(made, 'pair')).catch(() => {});
    pair = await keyStep('readonly', (entry) => entry.get('pair'));
  }
  return { pair, pub: b64url(await crypto.subtle.exportKey('raw', pair.publicKey)) };
}

/** @param {'login'|'enroll'} what @param {string} handle */
async function proof(what, handle) {
  const { pair, pub } = await phoneKey();
  const stamp = nextTs(Date.now() / 1000, Number(store(localStorage, LAST_TS)));
  store(localStorage, LAST_TS, String(stamp));
  const sig = await crypto.subtle.sign({ name: 'Ed25519' }, pair.privateKey, new TextEncoder().encode(staffWords(what, handle, stamp)));
  return { pub, ts: stamp, sig: b64url(sig) };
}

/** A storage read or write that never throws (private tabs refuse storage). @param {Storage} shelf @param {string} key @param {string|null} [value] */
function store(shelf, key, value) {
  try {
    if (value === undefined) return shelf.getItem(key);
    if (value === null) shelf.removeItem(key); else shelf.setItem(key, value);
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
const byId = (id) => /** @type {HTMLElement} */ (document.getElementById(id));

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
  byId('reports').hidden = true;
  byId('signin').hidden = false;
  byId('signin-error').textContent = why;
  /** @type {HTMLInputElement} */ (byId('handle')).value = store(localStorage, HANDLE) ?? '';
}

/** @param {any} entry @param {number} nowS */
function card(entry, nowS) {
  const box = make('article', `card${entry.urgency === 'urgent' ? ' urgent' : ''}${entry.status !== 'pending' ? ' decided' : ''}`);
  const top = make('div', 'card-top');
  top.append(make('span', 'kind', /** @type {Record<string, string>} */ (REPORT_KIND_WORDS)[entry.kind] ?? entry.kind));
  if (entry.urgency === 'urgent') top.append(make('span', 'badge', 'Urgent'));
  const risk = riskOf(entry);
  if (risk !== null) top.append(make('span', 'risk', `Risk ${risk}`));
  if (entry.evidence?.facts?.farmer === true) top.append(make('span', 'risk', 'Scripted farmer'));
  top.append(make('span', 'when', ago(entry.createdAt, nowS)));
  box.append(top);
  box.append(make('div', 'who', entry.name || entry.subject));
  box.append(make('p', 'summary', entry.summary));
  const act = actionWords(entry.action);
  if (act) box.append(make('div', 'act', act));
  if (entry.status !== 'pending') box.append(make('div', 'status', `${entry.status === 'accepted' ? 'Accepted' : 'Dismissed'}${entry.decidedBy ? ` by ${entry.decidedBy}` : ''}`));
  const facts = factLines(entry.evidence?.facts);
  if (facts.length) {
    const box2 = /** @type {HTMLDetailsElement} */ (make('details', 'lines'));
    box2.open = true;
    box2.append(make('summary', '', `Facts (${facts.length})`));
    for (const [label, value] of facts) box2.append(make('div', 'line', `${label}: ${value}`));
    box.append(box2);
  }
  const lines = Array.isArray(entry.evidence?.lines) ? entry.evidence.lines : [];
  if (lines.length) {
    const more = make('details', 'lines');
    more.append(make('summary', '', `Chat lines (${lines.length})`));
    for (const line of lines) more.append(make('div', `line${line.target ? ' target' : ''}`, `${line.name ?? '?'}: ${line.text ?? ''}`));
    box.append(more);
  }
  const open = make('button', 'open-player', 'Open player');
  open.addEventListener('click', () => openPlayer(entry.subject));
  box.append(open);
  return box;
}

async function load() {
  const list = byId('list');
  byId('reports-error').textContent = '';
  byId('refresh').setAttribute('aria-busy', 'true');
  try {
    const reply = await call('/v1/staff/claude/list', { limit: PHONE_PAGE, ...(showing === 'pending' ? { status: 'pending' } : {}) });
    const nowS = Date.now() / 1000;
    const rows = reportOrder(reply.suggestions ?? []);
    list.replaceChildren(...rows.map((entry) => card(entry, nowS)));
    if (!rows.length) list.append(make('p', 'empty', showing === 'pending' ? 'No open reports from Claude.' : 'No reports from Claude yet.'));
    byId('updated').textContent = `Updated ${new Date().toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })}`;
  } catch (e) {
    const code = /** @type {any} */ (e)?.code;
    if (code === 'staff-session') return signedOut(phoneWords(code));
    byId('reports-error').textContent = /** @type {Error} */ (e).message;
  } finally {
    byId('refresh').removeAttribute('aria-busy');
  }
}

/** The risk list: the players most needing a look now, each with the findings behind their score. */
async function loadRisk() {
  const list = byId('risk-list');
  byId('risk-error').textContent = '';
  try {
    const reply = await call('/v1/staff/claude/risk', {});
    const nowS = Date.now() / 1000;
    list.replaceChildren(...(reply.players ?? []).map((/** @type {any} */ entry) => {
      const box = make('article', `card${entry.score >= 70 ? ' urgent' : ''}`);
      const top = make('div', 'card-top');
      top.append(make('span', 'risk', `Risk ${entry.score}`));
      if (entry.raisedAt) top.append(make('span', 'when', ago(entry.raisedAt, nowS)));
      box.append(top, make('div', 'who', entry.name || entry.sub));
      for (const finding of entry.findings ?? []) {
        const more = /** @type {HTMLDetailsElement} */ (make('details', 'lines'));
        more.open = true;
        more.append(make('summary', '', `${/** @type {Record<string, string>} */ (REPORT_KIND_WORDS)[finding.kind] ?? finding.kind}${finding.at ? `, ${ago(finding.at, nowS)}` : ''}`));
        if (finding.summary) more.append(make('div', 'line', finding.summary));
        for (const [label, value] of factLines(finding.facts)) more.append(make('div', 'line', `${label}: ${value}`));
        box.append(more);
      }
      const open = make('button', 'open-player', 'Open player');
      open.addEventListener('click', () => openPlayer(entry.sub));
      box.append(open);
      return box;
    }));
    if (!reply.players?.length) list.append(make('p', 'empty', 'No player has a risk score now.'));
  } catch (error) { failed(error, 'risk-error'); }
}

/** Shows one view of the signed-in page: the reports, the risk list, the player search, or one player. @param {'reports'|'risk'|'players'|'player'} view */
function show(view) {
  byId('view-reports').hidden = view !== 'reports';
  byId('view-risk').hidden = view !== 'risk';
  if (view === 'risk') loadRisk();
  byId('view-players').hidden = view !== 'players';
  byId('view-player').hidden = view !== 'player';
  for (const button of document.querySelectorAll('[data-view]')) button.setAttribute('aria-pressed', String(/** @type {HTMLElement} */ (button).dataset.view === (view === 'player' ? 'players' : view)));
  window.scrollTo(0, 0);
}

/** @param {string} query */
async function searchPlayers(query) {
  const list = byId('player-list');
  byId('players-error').textContent = '';
  try {
    const reply = await call('/v1/staff/players', { q: query, ban: 'all' });
    list.replaceChildren(...(reply.players ?? []).map((/** @type {any} */ found) => {
      const row = make('button', 'player-row');
      row.append(make('span', 'who', found.handle), make('span', 'tags', playerTags(found).join(' · ')));
      row.addEventListener('click', () => openPlayer(found.id));
      return row;
    }));
    if (!reply.players?.length) list.append(make('p', 'empty', 'No player has that name.'));
  } catch (e) { failed(e, 'players-error'); }
}

/** @param {any} found */
const playerTags = (found) => [found.online ? 'Online' : 'Offline', ...(found.muted ? ['Muted'] : []), ...(found.banned ? ['Banned'] : []), ...(found.frozen ? ['Frozen'] : [])];

/** A refusal shown where it belongs; an ended session goes back to sign-in. @param {any} e @param {string} where */
function failed(e, where) {
  if (e?.code === 'staff-session') return signedOut(phoneWords(e.code));
  byId(where).textContent = e?.message ?? String(e);
}

/** @type {string|null} */
let playerId = null;

/** One player's card and the acts that handle them now. @param {string} id */
async function openPlayer(id) {
  playerId = id;
  show('player');
  const box = byId('player-card');
  box.replaceChildren(make('p', 'empty', 'Loading...'));
  byId('player-error').textContent = '';
  try {
    const reply = await call('/v1/staff/player', { target: id });
    const who = reply.card ?? {};
    // the profile card names no characters; the search row for the same account does
    if (who.handle) who.characters = ((await call('/v1/staff/players', { q: who.handle, ban: 'all' }).catch(() => null))?.players ?? []).find((/** @type {any} */ each) => each.id === who.id)?.characters?.filter((/** @type {any} */ each) => !each.dead) ?? [];
    box.replaceChildren(
      make('div', 'who big', who.name ?? who.handle ?? id),
      make('div', 'tags', playerTags(who).join(' · ')),
      make('div', 'act', `Level ${who.level ?? '?'} · ${who.hours ?? 0} h played · ${who.strikes ?? 0} strikes`),
      ...(who.holds ?? []).map((/** @type {any} */ hold) => make('div', 'act', `Trade hold on ${hold.name}`)),
    );
    byId('player-acts').replaceChildren(...ACTS.filter((act) => act.when(who)).map((act) => {
      const b = make('button', act.cls ?? '', act.label);
      b.addEventListener('click', () => runAct(act, who));
      return b;
    }));
  } catch (e) { box.replaceChildren(); failed(e, 'player-error'); }
}

/** A whole number the staff member types, or null when they cancel or type nonsense. @param {string} question @param {string} start */
const askNumber = (question, start) => {
  const typed = window.prompt(question, start);
  if (typed === null) return null;
  const n = Number(typed.trim());
  return Number.isSafeInteger(n) && n >= 0 ? n : null;
};

/** @typedef {{ label: string, cls?: string, when: (c: any) => boolean, body: (c: any) => object|null, path: string, ask?: (c: any) => string }} Act */
/** @type {Act[]} */
const ACTS = [
  { label: 'Mute', path: '/v1/staff/mute', when: (who) => !who.muted,
    body: (who) => { const minutes = askNumber('Mute for how many minutes? (up to 10080)', '60'); return minutes ? { target: who.id, minutes: minutes, click: crypto.randomUUID() } : null; } },
  { label: 'Unmute', path: '/v1/staff/mute', when: (who) => who.muted, body: (who) => ({ target: who.id, minutes: 0, click: crypto.randomUUID() }), ask: (who) => `Unmute ${who.name}?` },
  { label: 'Freeze', cls: 'danger', path: '/v1/staff/freeze', when: (who) => !who.frozen,
    body: (who) => {
      const minutes = askNumber('Freeze for how many minutes? (up to 10080)', '60');
      const reason = minutes ? window.prompt('Reason for the freeze?', '') : null;
      return minutes && reason ? { target: who.id, minutes: minutes, reason } : null;
    } },
  { label: 'Unfreeze', path: '/v1/staff/unfreeze', when: (who) => who.frozen, body: (who) => ({ target: who.id }), ask: (who) => `Unfreeze ${who.name}?` },
  { label: 'Trade hold', cls: 'danger', path: '/v1/staff/trade-hold', when: () => true,
    body: (who) => { const note = window.prompt(`Trade hold every character of ${who.name}? Note (optional):`, ''); return note === null ? null : { target: who.id, note }; } },
  { label: 'Ban', cls: 'danger', path: '/v1/staff/ban', when: (who) => !who.banned,
    body: (who) => {
      const days = askNumber('Ban for how many days? (1 to 365, 0 = for good)', '7');
      const reason = days !== null ? window.prompt('Reason for the ban?', '') : null;
      return days !== null && reason ? { target: who.id, days: days, reason, click: crypto.randomUUID() } : null;
    } },
  { label: 'Unban', path: '/v1/staff/unban', when: (who) => who.banned, body: (who) => ({ target: who.id }), ask: (who) => `Unban ${who.name}?` },
  { label: 'Rename account', path: '/v1/staff/player/rename', when: (who) => !!who.handle,
    body: (who) => { const to = window.prompt(`New account name for ${who.name}:`, who.handle ?? ''); return to && to !== who.handle ? { target: who.id, to } : null; } },
  { label: 'Rename character', path: '/v1/staff/player/rename', when: (who) => (who.characters ?? []).length > 0,
    body: (who) => {
      const list = who.characters.map((/** @type {any} */ each, /** @type {number} */ index) => `${index + 1}. ${each.name}`).join('\n');
      const pick = who.characters.length === 1 ? 1 : askNumber(`Which character?\n${list}`, '1');
      const char = pick ? who.characters[pick - 1] : null;
      const to = char ? window.prompt(`New name for ${char.name}:`, char.name) : null;
      return char && to && to !== char.name ? { target: who.id, char: char.id, to } : null;
    } },
  { label: 'Sign out everywhere', path: '/v1/staff/player/signout', when: (who) => !!who.handle, body: (who) => ({ target: who.id }), ask: (who) => `Sign ${who.name} out of every game session?` },
  { label: 'Message', path: '/v1/staff/message', when: () => true,
    body: (who) => { const text = window.prompt(`Message to ${who.name}:`, ''); return text ? { target: who.id, text } : null; } },
  { label: 'Watch', path: '/v1/staff/watch/add', when: () => true, body: (who) => ({ target: who.id }) },
];

/** @param {Act} act @param {any} who */
async function runAct(act, who) {
  byId('player-error').textContent = '';
  if (act.ask && !window.confirm(act.ask(who))) return;
  const body = act.body(who);
  if (!body) return;
  try {
    await call(act.path, body);
    byId('player-error').textContent = '';
    byId('player-done').textContent = `${act.label}: done.`;
    await openPlayer(who.id);
  } catch (e) { byId('player-done').textContent = ''; failed(e, 'player-error'); }
}

function signedIn() {
  byId('signin').hidden = true;
  byId('reports').hidden = false;
  byId('me').textContent = store(localStorage, HANDLE) ?? '';
  show('reports');
  load();
  if (timer) clearInterval(timer);
  timer = setInterval(() => { if (document.visibilityState === 'visible') load(); }, REFRESH_MS);
}

function start() {
  byId('signin-form').addEventListener('submit', async (event) => {
    event.preventDefault();
    const handle = /** @type {HTMLInputElement} */ (byId('handle')).value.trim();
    const passwordField = /** @type {HTMLInputElement} */ (byId('password'));
    const invite = /** @type {HTMLInputElement} */ (byId('invite')).value.trim();
    const go = /** @type {HTMLButtonElement} */ (byId('go'));
    byId('signin-error').textContent = '';
    go.disabled = true;
    try {
      const reply = invite
        ? await call('/v1/staff/enroll', { handle, password: passwordField.value, invite, label: 'phone', ...(await proof('enroll', handle)) })
        : await call('/v1/staff/login', { handle, password: passwordField.value, ...(await proof('login', handle)) });
      store(sessionStorage, SESSION, reply.session);
      store(localStorage, HANDLE, reply.handle ?? handle);
      passwordField.value = '';
      /** @type {HTMLInputElement} */ (byId('invite')).value = '';
      signedIn();
    } catch (e) {
      byId('signin-error').textContent = /** @type {Error} */ (e).message;
    } finally {
      go.disabled = false;
    }
  });

  byId('refresh').addEventListener('click', () => load());
  for (const tab of document.querySelectorAll('[data-view]')) tab.addEventListener('click', () => show(/** @type {any} */ (/** @type {HTMLElement} */ (tab).dataset.view)));
  byId('player-search').addEventListener('submit', (event) => {
    event.preventDefault();
    const query = /** @type {HTMLInputElement} */ (byId('player-q')).value.trim();
    if (query) searchPlayers(query);
  });
  byId('player-back').addEventListener('click', () => show('players'));
  byId('player-reload').addEventListener('click', () => { if (playerId) openPlayer(playerId); });
  for (const tab of document.querySelectorAll('[data-show]')) {
    tab.addEventListener('click', () => {
      showing = /** @type {HTMLElement} */ (tab).dataset.show ?? 'pending';
      for (const button of document.querySelectorAll('[data-show]')) button.setAttribute('aria-pressed', String(button === tab));
      load();
    });
  }
  byId('signout').addEventListener('click', async () => {
    try { await call('/v1/staff/logout', {}); } catch { /* the session ends here either way */ }
    store(sessionStorage, SESSION, null);
    signedOut();
  });
  document.addEventListener('visibilitychange', () => { if (document.visibilityState === 'visible' && !byId('reports').hidden) load(); });

  if (store(sessionStorage, SESSION)) signedIn(); else signedOut();
}

// only in a browser: node's module-load smoke imports this file too
if (globalThis.document) start();
