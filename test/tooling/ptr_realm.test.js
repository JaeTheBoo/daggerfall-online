// A test realm's copy of the desktop app (app/lib/realm.cjs): its own name and folder, a launcher that signs the
// player in with Discord before Play (app/lib/realmSignIn.cjs), and a game read from the realm's own host and kept on
// disk (app/lib/realmGame.cjs). The modules run here as they are; the shell's wiring and the launcher's page are held
// by source, since they run in Electron.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, readFileSync, rmSync, existsSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { createHash } from 'node:crypto';
import { createRequire } from 'node:module';
import { ACCEPTED } from '../../src/net/legalLaw.js';
import { SESSION_KEY, SERVICE_KEY } from '../../src/net/accountClient.js';

const require = createRequire(import.meta.url);
const R = require('../../app/lib/realm.cjs');
const G = require('../../app/lib/realmGame.cjs');
const S = require('../../app/lib/realmSignIn.cjs');
/** The presses a realm's launcher adds to the main launcher's own. */
const REALM_ACTS = ['realm-sign-in', 'realm-open', 'realm-again', 'realm-sign-out'];
const rd = (/** @type {string} */ f) => readFileSync(new URL(`../../${f}`, import.meta.url), 'utf8');

const memory = () => {
  const kept = new Map();
  return { getItem: (/** @type {string} */ k) => (kept.has(k) ? kept.get(k) : null), setItem: (/** @type {string} */ k, /** @type {string} */ v) => void kept.set(k, String(v)), removeItem: (/** @type {string} */ k) => void kept.delete(k), kept };
};
const json = (/** @type {any} */ body, status = 200) => ({ ok: status >= 200 && status < 300, status, json: async () => body });

test('realm: the main app is no realm, and the PTR is one by its packed name or an unpacked run\'s word', () => {
  assert.equal(R.realmOf({ env: {}, pkg: {} }), null);
  assert.equal(R.realmOf({ env: { DAGGER_REALM: 'nowhere' } }), null);
  assert.equal(R.realmOf({ env: { DAGGER_REALM: 'constructor' } }), null);
  const ptr = R.realmOf({ env: {}, pkg: { dfoRealm: 'ptr' } });
  assert.equal(ptr, R.realmOf({ env: { DAGGER_REALM: 'ptr' } }));
  assert.equal(ptr.title, 'Public Test Realm');
  assert.equal(ptr.userData, 'DFO Online PTR', 'a folder of its own: no save, setting or session shared with the main app');
  assert.ok(!rd('app/main.cjs').includes(`'${ptr.userData}'`), 'and never the folder the main app is pinned to');
  for (const at of [ptr.page, ptr.service, ...Object.values(ptr.links)]) assert.match(at, /^https:\/\/[a-z0-9.-]+(\/[a-z0-9/._-]*)?$/);
  const said = new URL(R.gameUrl(ptr));
  assert.equal(`${said.protocol}//${said.host}${said.pathname}`, 'dagger://game/play/index.html');
  assert.deepEqual([said.searchParams.get('server'), said.searchParams.get('gs'), said.searchParams.get('charhome')], [ptr.relay, ptr.gameServer, '1']);
  // the two keys the shell writes are the game's own, and the versions it sends are read from the game's own law
  assert.equal(R.SERVICE_KEY, SERVICE_KEY);
  assert.equal(S.SESSION_KEY, SESSION_KEY);
  assert.deepEqual(R.acceptedOf(rd('src/net/legalLaw.js')), { ...ACCEPTED });
  assert.equal(R.acceptedOf('export const TERMS_VERSION = \'2026-01-01\';'), null, 'one version alone is none');
});

test('realm game: a file is asked for once a build, a hashed file once, a page every time, and a kept file is served with the host away', async () => {
  const root = mkdtempSync(join(tmpdir(), 'ptr-game-'));
  try {
    const page = (/** @type {string} */ tag) => `<!doctype html><meta name="build-tag" content="${tag}"><script type="module" src="../assets/main-Cvyn5cZv.js"></script>`;
    /** @type {Record<string, { body: string, etag: string, type: string }>} */
    const host = {
      'play/index.html': { body: page('aaaaaaaaaaaa'), etag: '"p1"', type: 'text/html; charset=utf-8' },
      'assets/main-Cvyn5cZv.js': { body: 'export const a = 1;', etag: '"a1"', type: 'text/javascript' },
      'locales/en.json': { body: '{"a":1}', etag: '"l1"', type: 'application/json' },
      'art/a b.png': { body: 'png', etag: '"i1"', type: 'image/png' },
    };
    /** @type {{ url: string, mark: string | null }[]} */
    let asked = [];
    let down = false;
    const fetch = async (/** @type {string} */ url, /** @type {any} */ init) => {
      asked.push({ url, mark: init?.headers?.['If-None-Match'] ?? null });
      if (down) throw new Error('offline');
      const rel = decodeURIComponent(url.replace('https://realm.test/', ''));
      const f = host[rel];
      if (!f) return { ok: false, status: 404, headers: { get: () => null }, arrayBuffer: async () => new ArrayBuffer(0) };
      if (init?.headers?.['If-None-Match'] === f.etag) return { ok: false, status: 304, headers: { get: () => null }, arrayBuffer: async () => new ArrayBuffer(0) };
      return { ok: true, status: 200, headers: { get: (/** @type {string} */ h) => (h === 'etag' ? f.etag : h === 'content-type' ? f.type : null) }, arrayBuffer: async () => new TextEncoder().encode(f.body).buffer };
    };
    const open = () => G.createRealmGame({ root, base: 'https://realm.test', fetch: /** @type {any} */ (fetch), timeout: () => undefined });
    const text = (/** @type {any} */ r) => readFileSync(r.file, 'utf8');
    let game = open();
    assert.equal(game.tag(), null);
    const first = await game.respond('play/index.html');
    assert.deepEqual([text(first), first.type, game.tag()], [host['play/index.html'].body, 'text/html; charset=utf-8', 'aaaaaaaaaaaa']);
    assert.equal(text(await game.respond('play')), host['play/index.html'].body, 'a folder serves its index');
    for (const rel of ['assets/main-Cvyn5cZv.js', 'locales/en.json', 'art/a b.png']) assert.equal(text(await game.respond(rel)), host[rel].body, rel);
    assert.equal(asked.at(-1)?.url, 'https://realm.test/art/a%20b.png');
    // twice at once is one ask
    asked = [];
    host['data/x.bin'] = { body: 'x', etag: '"x1"', type: 'application/octet-stream' };
    await Promise.all([game.respond('data/x.bin'), game.respond('data/x.bin')]);
    assert.equal(asked.length, 1);
    // the build's own files are not asked for again; the page is, with the host's mark
    asked = [];
    for (const rel of ['assets/main-Cvyn5cZv.js', 'locales/en.json', 'data/x.bin']) await game.respond(rel);
    assert.deepEqual(asked, []);
    await game.respond('play/index.html');
    assert.deepEqual(asked, [{ url: 'https://realm.test/play/index.html', mark: '"p1"' }]);
    // a new build: the page names it, a hashed file stays, a changed file is fetched, an unchanged one is not sent twice
    game.flush();
    game = open();
    assert.equal(game.tag(), 'aaaaaaaaaaaa', 'the index is kept between runs');
    host['play/index.html'] = { body: page('bbbbbbbbbbbb'), etag: '"p2"', type: 'text/html; charset=utf-8' };
    host['locales/en.json'] = { body: '{"a":2}', etag: '"l2"', type: 'application/json' };
    asked = [];
    assert.equal(text(await game.respond('play/index.html')), host['play/index.html'].body);
    assert.equal(game.tag(), 'bbbbbbbbbbbb');
    assert.equal(text(await game.respond('assets/main-Cvyn5cZv.js')), 'export const a = 1;');
    assert.equal(text(await game.respond('locales/en.json')), '{"a":2}');
    assert.equal(text(await game.respond('data/x.bin')), 'x');
    assert.deepEqual(asked.map((a) => `${a.url.replace('https://realm.test/', '')} ${a.mark}`), ['play/index.html "p1"', 'locales/en.json "l1"', 'data/x.bin "x1"']);
    asked = [];
    await game.respond('data/x.bin');
    assert.deepEqual(asked, [], 'and once marked of the new build it is not asked for again');
    // the host away: what is kept is served, and a file never kept is not
    down = true;
    assert.equal(text(await game.respond('play/index.html')), host['play/index.html'].body);
    assert.equal(text(await game.respond('locales/en.json')), '{"a":2}');
    assert.deepEqual(await game.respond('data/never.bin'), { status: 502 });
    down = false;
    assert.deepEqual(await game.respond('data/gone.bin'), { status: 404 });
    // a path that would leave the folder, or that a disk would not take, is refused before anything is asked
    asked = [];
    for (const bad of ['', '../x', 'a/../../x', 'a/./x', 'a\\x', 'c:/x', 'a/con', 'a/x.', 'a/ x ', `a/${'x'.repeat(400)}`]) {
      assert.equal(G.relOk(bad), false, bad);
      assert.deepEqual(await game.respond(bad), { status: 400 }, bad);
    }
    assert.deepEqual(asked, []);
    assert.equal(G.buildTagOf('<meta content="0e01b35636aa" name="build-tag">'), '0e01b35636aa');
    assert.equal(G.buildTagOf('<meta name="build-tag" content="not a tag">'), null);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test('realm sign-in: a press begins one sign-in, the session Discord gives is kept where the game keeps it, and a refusal is said', async () => {
  const storage = memory();
  /** @type {{ path: string, body: any, auth: string | null }[]} */
  const calls = [];
  /** @type {((path: string, body: any) => any)} */
  let service = () => json({ error: 'server' }, 500);
  const fetch = async (/** @type {string} */ url, /** @type {any} */ init) => {
    const path = url.replace('https://accounts.test', '');
    const body = init.body ? JSON.parse(init.body) : null;
    calls.push({ path, body, auth: init.headers.authorization ?? null });
    return service(path, body);
  };
  const via = { fetch: /** @type {any} */ (fetch), base: 'https://accounts.test' };
  /** @type {string[]} */
  const opened = [];
  let draws = 0;
  const listening = standInListener();
  const sign = S.createRealmSign({ via, storage, title: 'Public Test Realm', label: 'DFO Online PTR (Windows)', accepted: async () => ({ ...ACCEPTED }), open: (url) => void opened.push(url), changed: () => void (draws += 1), wait: async () => {}, listen: listening.listen });

  // nobody signed in: the button, and the two documents for a computer new to the realm
  await sign.start();
  assert.deepEqual(sign.view(), { title: 'Public Test Realm', stage: 'out', name: '', said: '', tone: '', ticks: true, canOpen: false });
  assert.equal(sign.signedIn(), false);
  await sign.signIn(false);
  assert.deepEqual([sign.view().stage, sign.view().said, calls.length], ['out', S.refusalText('terms-unaccepted'), 0], 'unticked, nothing is asked');

  // ticked: the service is asked with the hash of a word this computer made and the loopback address the launcher
  // listens on; only Discord's own address is opened, and the session is collected once the browser comes back there
  const PASS = 'p'.repeat(32);
  service = (path, body) => {
    if (path === S.DISCORD_START_PATH) return json({ url: 'https://discord.com/oauth2/authorize?client_id=1&state=s1', state: 's1' });
    if (path === S.DISCORD_FINISH_PATH) {
      assert.equal(createHash('sha256').update(body.verifier).digest('base64url'), calls.find((c) => c.path === S.DISCORD_START_PATH)?.body.challenge);
      return body.pass === PASS ? json({ id: 'a1', name: 'McKay', kind: 'linked', sessionId: 'x1', secret: 'word' }) : json({ error: 'discord-state' }, 404);
    }
    return json({ error: 'server' }, 500);
  };
  const signing = sign.signIn(true);
  await listening.comeBack(PASS);
  await signing;
  assert.deepEqual(calls[0].body && Object.keys(calls[0].body).sort(), ['back', 'challenge', 'privacy', 'terms']);
  assert.deepEqual([calls[0].body.terms, calls[0].body.privacy, calls[0].body.back], [ACCEPTED.terms, ACCEPTED.privacy, listening.back]);
  assert.deepEqual(opened, ['https://discord.com/oauth2/authorize?client_id=1&state=s1']);
  assert.deepEqual(calls.filter((c) => c.path === S.DISCORD_FINISH_PATH).map((c) => [c.body.state, c.body.label, c.body.pass]), [['s1', 'DFO Online PTR (Windows)', PASS]], 'asked once, with the pass');
  assert.equal(listening.open(), 0, 'the listener is let go');
  assert.deepEqual([sign.view().stage, sign.view().name, sign.signedIn()], ['in', 'McKay', true]);
  assert.deepEqual(JSON.parse(storage.kept.get(SESSION_KEY)), { id: 'a1', name: 'McKay', kind: 'linked', sessionId: 'x1', secret: 'word' });
  assert.equal(storage.kept.get(S.DISCORD_KNOWN_KEY), '1');
  assert.ok(draws > 0);

  // the next start shows the kept session to the service; a yes is in, with what the service calls the account now
  service = (path) => (path === '/v1/account' ? json({ account: { name: 'McKay the Second' } }) : json({ error: 'server' }, 500));
  calls.length = 0;
  await sign.start();
  assert.deepEqual([calls[0].path, calls[0].auth, sign.view().stage, sign.view().name], ['/v1/account', 'Bearer word', 'in', 'McKay the Second']);
  // a service that is not reached keeps the session: the game asks again when it starts
  service = () => { throw new Error('offline'); };
  await sign.start();
  assert.deepEqual([sign.view().stage, sign.view().said, storage.kept.has(SESSION_KEY)], ['in', S.refusalText('offline'), true]);
  // a no forgets the session and says why; a device that signed in before is not asked for its ticks again
  service = () => json({ error: 'auth' }, 401);
  await sign.start();
  assert.deepEqual(sign.view(), { title: 'Public Test Realm', stage: 'out', name: '', said: S.refusalText('auth'), tone: 'bad', ticks: false, canOpen: false });
  assert.equal(storage.kept.has(SESSION_KEY), false);

  // Discord's refusals are the service's words, said; an address that is not Discord's is never opened
  opened.length = 0;
  service = (path) => (path === S.DISCORD_START_PATH ? json({ url: 'https://discord.example/authorize?x=1', state: 's2' }) : json({}));
  await sign.signIn(true);
  assert.deepEqual([opened, sign.view().stage, sign.view().said], [[], 'out', S.refusalText('server')]);
  service = (path) => (path === S.DISCORD_START_PATH ? json({ url: 'https://discord.com/oauth2/authorize?x=1', state: 's3' }) : json({ error: 'discord-role' }, 403));
  const refused = sign.signIn(true);
  await listening.comeBack(PASS);
  await refused;
  assert.deepEqual([opened.length, sign.view().stage, sign.view().said, sign.view().tone], [1, 'out', 'That Discord account has no role that opens this realm.', 'bad']);
  service = (path) => (path === S.DISCORD_START_PATH ? json({ error: 'discord-terms' }, 400) : json({}));
  await sign.signIn(true);
  assert.equal(sign.view().ticks, true, 'a Discord account new to the realm is shown the two documents');
  assert.equal(S.refusalText('never-heard-of-it'), S.refusalText('server'));
  for (const word of S.GATE_REFUSALS) assert.notEqual(S.refusalText(word), '', word);
});

/**
 * A stand-in for the launcher's loopback listener (app/lib/discordBack.cjs): `comeBack(pass)` plays the browser Discord
 * sent back, with the state the launcher expects; `open()` counts the listeners not yet let go.
 */
function standInListener() {
  /** @type {any[]} */
  const made = [];
  const back = 'http://127.0.0.1:40000/discord';
  const listen = async () => {
    /** @type {(value: any) => void} */
    let settle = () => {};
    const listener = { back, expected: '', closed: false, received: new Promise((done) => { settle = done; }), expect: (state) => { listener.expected = state; }, close: () => { listener.closed = true; settle(null); }, settle: (value) => settle(value) };
    made.push(listener);
    return listener;
  };
  /** @param {string} pass */
  const comeBack = async (pass) => {
    while (!made.at(-1)?.expected) await new Promise((go) => setImmediate(go));
    const listener = made.at(-1);
    listener.settle({ state: listener.expected, pass });
  };
  return { listen, comeBack, back, open: () => made.filter((listener) => !listener.closed).length };
}

test('realm sign-in: Start again lets a wait go, and Sign out forgets the session and tells the service', async () => {
  const storage = memory();
  /** @type {string[]} */
  const paths = [];
  /** @type {(() => void)[]} */
  const held = [];
  const fetch = async (/** @type {string} */ url) => {
    const path = url.replace('https://accounts.test', '');
    paths.push(path);
    if (path === S.DISCORD_START_PATH) return json({ url: 'https://discord.com/oauth2/authorize?x=1', state: 's' });
    if (path === S.DISCORD_FINISH_PATH) return json({ pending: true });
    if (path === '/v1/account') return json({ account: { name: 'McKay' } });
    return json({ ok: true });
  };
  /** @type {string[]} */
  const opened = [];
  const listening = standInListener();
  const sign = S.createRealmSign({ via: { fetch: /** @type {any} */ (fetch), base: 'https://accounts.test' }, storage, title: 'T', accepted: async () => null, open: (url) => void opened.push(url), changed: () => {}, wait: () => new Promise((go) => held.push(() => go(undefined))), listen: listening.listen });
  storage.setItem(S.DISCORD_KNOWN_KEY, '1');
  await sign.start();
  const waiting = sign.signIn(false);
  while (!opened.length) await new Promise((go) => setImmediate(go));
  assert.deepEqual([sign.view().stage, sign.view().canOpen, opened.length], ['waiting', true, 1]);
  sign.openAgain();
  assert.equal(opened.length, 2, 'Discord\'s page again, for a tab that was closed');
  sign.again();
  assert.deepEqual([sign.view().stage, sign.view().said], ['out', '']);
  assert.equal(listening.open(), 0, 'Start again lets the listener go');
  await waiting;
  assert.equal(sign.view().stage, 'out', 'the wait that was let go changes nothing when it ends');
  assert.equal(paths.includes(S.DISCORD_FINISH_PATH), false);

  S.keepSession(storage, { id: 'a', name: 'McKay', kind: 'linked', sessionId: 'x', secret: 'word' });
  await sign.start();
  assert.equal(sign.signedIn(), true);
  await sign.signOut();
  assert.deepEqual([sign.view().stage, storage.kept.has(SESSION_KEY), paths.at(-1)], ['out', false, '/v1/auth/logout']);
});

test('realm: the shell wires a realm in by seams that leave the main app as it was', () => {
  const main = rd('app/main.cjs');
  assert.match(main, /const REALM = realmOf\(\{ pkg: require\('\.\/package\.json'\) \}\);\n(\/\/[^\n]*\n)+const realmUpdatesOff = !!process\.env\.DAGGER_NO_UPDATE_CHECK;\nif \(REALM\) process\.env\.DAGGER_NO_UPDATE_CHECK = '1';/, 'a realm\'s copy asks the release host nothing, and its own updater keeps the player\'s word');
  // a copy with no entrance updates from its own feed too, beside its launcher
  assert.match(main, /\n {2}if \(REALM\) startRealmUpdate\(\(\) => BrowserWindow\.getFocusedWindow\(\) \?\? BrowserWindow\.getAllWindows\(\)\[0\] \?\? null\);\n {2}openFirstWindow\(\);/);
  // a realm's copy keeps its launcher, which signs the player in, unless it is started with --play
  assert.match(main, /const direct = directPlay\(process\.argv, loadConfig\(\), \{ realm: !!REALM \}\);/);
  assert.match(main, /\napp\.setPath\('userData', userDataFolder\(\{ appData: app\.getPath\('appData'\), env: process\.env, realm: REALM \}\)\);\n/);
  assert.match(rd('app/lib/userDataFolder.cjs'), /if \(env\.DAGGER_USER_DATA\) return env\.DAGGER_USER_DATA;\n {2}return path\.join\(appData, realm \? realm\.userData : USER_DATA_FOLDER\);/, 'a realm\'s own folder, unless a probe names one');
  assert.match(main, /const realmGame = REALM && isSingleInstance\n/);
  assert.match(main, /\n {2}if \(realmGame\) return realmGame\.respond\(rel\)\.then\(realmAnswer\);\n {2}const store = servingStore \?\? gameStore;/, 'after the player\'s own ARENA2 folder, before any bundled game');
  assert.match(main, /const launcherPageOf = \(rel\) => \(REALM && rel === 'index\.html' \? REALM\.launcher : rel\);/, 'the realm\'s page stands at the launcher\'s one address');
  assert.match(main, /\n {2}if \(REALM\) await win\.loadURL\(gameUrl\(REALM\)\);\n {2}else \{\n/, 'the realm\'s game, told the realm\'s addresses');
  // the realm's two modules ask through one door, each handed the one address it may ask
  assert.match(main, /base: REALM\.page, fetch: askThrough\(net\) \}\)/);
  assert.match(main, /via: \{ fetch: askThrough\(net\), base: REALM\.service \},/);
  assert.equal((main.match(/askThrough\(net\)/g) ?? []).length, 2);
  assert.match(main, /const \{ action, arg \} = msg \?\? \{\};\n {2}if \(realmSign && !realmHears\(action, arg\)\) return;\n/, 'a realm\'s presses are heard first');
  assert.match(main, /else return action !== 'play' \|\| realmSign\.signedIn\(\);/, 'and Play is not heard before the sign-in');
  for (const act of REALM_ACTS) assert.ok(main.includes(`action === '${act}') realmSign.`), act);
  assert.ok(main.includes('storage.setItem(SERVICE_KEY, REALM.service)'), 'the game is told the realm\'s account service where it keeps its settings');
  // the pack: the realm's name, an id and a folder of its own, no bundled game, and the game's own legal law beside the modules
  const pack = JSON.parse(rd('app/ptr.builder.json'));
  const live = JSON.parse(rd('app/package.json')).build;
  assert.equal(pack.extraMetadata.dfoRealm, 'ptr');
  assert.notEqual(pack.appId, live.appId);
  assert.notEqual(pack.productName, live.productName);
  // its updates come from a feed of its own: never the provider the main app's updater reads (ptr_site.test.js)
  assert.deepEqual(pack.publish, [{ provider: 'generic', url: 'https://beta.daggerfalljs.dev/client' }], 'the folder the realm\'s page server keeps beside its page, where no release of the main app is');
  const ptr = R.realmOf({ env: { DAGGER_REALM: 'ptr' } });
  assert.equal(new URL(pack.publish[0].url).origin, ptr.page, 'the host its game comes from');
  // signed in by its launcher, through the shell's way back from Discord: no website stands between it and its realm
  assert.deepEqual(['entrance' in ptr, 'siteHosts' in ptr, ptr.launcher, ptr.links.realmSite], [false, false, 'ptr.html', `${ptr.page}/`]);
  assert.notDeepEqual(pack.publish, live.publish);
  assert.ok(!pack.files.includes('dist/**') && !pack.files.includes('game-seed.json'));
  assert.deepEqual(pack.files.find((/** @type {any} */ f) => typeof f === 'object'), { from: '../src/net', to: 'lib', filter: ['legalLaw.js'] });
});

test('realm: the PTR launcher\'s page runs nothing but its own files, and wears the realm\'s name over one Discord button', () => {
  const html = rd('app/launcher/ptr.html');
  const live = rd('app/launcher/index.html');
  const csp = /<meta http-equiv="Content-Security-Policy" content="([^"]+)">/;
  assert.equal(csp.exec(html)?.[1], csp.exec(live)?.[1], 'the main launcher\'s own fence');
  assert.doesNotMatch(html, /<script(?![^>]*\bsrc=)|\son[a-z]+=|\sstyle=|<style|https?:\/\//i, 'no inline code, no inline style, no remote address');
  for (const m of html.matchAll(/\b(?:src|href)="([^"]+)"/g)) assert.ok(existsSync(new URL(`../../app/launcher/${m[1]}`, import.meta.url)), m[1]);
  assert.match(html, /<h1 id="title">Public Test Realm<\/h1>/);
  assert.match(html, /<button id="discord" class="btn discord" type="button" disabled>[\s\S]*<span>Sign in with Discord<\/span>\s*<\/button>/);
  const names = [...html.matchAll(/data-open="([^"]+)"/g)].map((m) => m[1]);
  const links = { ...R.REALMS.ptr.links, discord: 'the main launcher\'s own' };
  for (const name of names) assert.ok(Object.hasOwn(links, name), `a link the shell names: ${name}`);
  const css = rd('app/launcher/ptr.css');
  assert.doesNotMatch(css, /url\((?!fonts\/|data:font\/woff2)/, 'the faces on disk, and nothing fetched');
  for (const f of css.matchAll(/url\((fonts\/[^)]+)\)/g)) assert.ok(existsSync(new URL(`../../app/launcher/${f[1]}`, import.meta.url)), f[1]);
  assert.deepEqual(readdirSync(new URL('../../app/launcher/ptr-art/', import.meta.url)).sort(), ['hero-back.png', 'hero-far.png', 'hero-glow.png', 'hero-mid.png', 'hero-near.png', 'hero-ship.png', 'hero-spark-a.png', 'hero-spark-b.png', 'logo-mark.png']);
  // the page's script speaks only through the bridge, in the words the shell hears
  const js = rd('app/launcher/ptr.js');
  assert.doesNotMatch(js, /innerHTML|insertAdjacentHTML|outerHTML|fetch\(|XMLHttpRequest|eval\(/);
  const main = rd('app/main.cjs');
  for (const m of [...html.matchAll(/data-act="([^"]+)"/g), ...js.matchAll(/bridge\.act\('([^']+)'/g)]) assert.ok(REALM_ACTS.includes(m[1]) || main.includes(`case '${m[1]}':`), `an action the shell names: ${m[1]}`);
});
