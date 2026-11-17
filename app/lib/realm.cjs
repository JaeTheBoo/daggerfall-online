// The realm a copy of the app plays. Null is the main game: the bundled build, its updates from the release host, and
// the main servers. A named realm is a build of the same shell made for one test realm: its own name and its own
// folder, so it sits beside the main app and shares nothing with it, its own launcher page, and the realm's own
// addresses. The game it plays is the one the realm's host serves (lib/realmGame.cjs), so it is always the build the
// realm's servers seat.
'use strict';

const REALMS = Object.freeze({
  ptr: Object.freeze({
    id: 'ptr',
    title: 'Public Test Realm',
    product: 'DFO Online PTR',
    /** The folder under appData: never the main app's, so saves, settings and the session stay apart. */
    userData: 'DFO Online PTR',
    /** The launcher's page, beside the main one (app/launcher/). */
    launcher: 'ptr.html',
    /** The realm's website, where its players sign in: the app's window opens its entrance, which goes on to the
     *  game once the player is signed in (lib/realmSite.cjs). The hosts are the only ones the window shows. */
    entrance: 'https://www.daggerfallonline.com/enter/?to=play',
    siteHosts: Object.freeze(['www.daggerfallonline.com', 'daggerfallonline.com']),
    /** Where the realm's game is served, its account service, its relay and its game server. */
    page: 'https://beta.daggerfalljs.dev',
    service: 'https://beta-accounts.daggerfalljs.dev',
    relay: 'wss://beta-relay.daggerfalljs.dev',
    gameServer: 'wss://beta-gs.daggerfalljs.dev',
    /** The links its launcher may open, by name. */
    links: Object.freeze({
      realmSite: 'https://www.daggerfallonline.com/',
      terms: 'https://daggerfalljs.dev/terms/',
      privacy: 'https://daggerfalljs.dev/privacy/',
    }),
  }),
});

/** Where the game keeps the account service's address (src/net/accountClient.js SERVICE_KEY). */
const SERVICE_KEY = 'dagger.account.service';

/**
 * The realm this copy plays, or null: the name the build was packed with (package.json `dfoRealm`), or the one an
 * unpacked run names in DAGGER_REALM. A name that is no realm's is the main game.
 * @param {{ env?: Record<string, string | undefined>, pkg?: any }} [from]
 */
function realmOf({ env = process.env, pkg = null } = {}) {
  const name = pkg?.dfoRealm ?? env.DAGGER_REALM ?? null;
  return typeof name === 'string' && Object.hasOwn(REALMS, name) ? REALMS[name] : null;
}

/** The address the game's window loads for a realm: the play page, told the realm's relay and game server. */
function gameUrl(realm) {
  const said = new URLSearchParams({ server: realm.relay, gs: realm.gameServer, charhome: '1' });
  return `dagger://game/play/index.html?${said}`;
}

/**
 * The documents' versions a new account agrees to, read from the game's own law (src/net/legalLaw.js) as text: the
 * shell is not a module of the game, and it must never hold a copy of the versions. Null where either is not found.
 * @param {string} law the file's text
 */
function acceptedOf(law) {
  const of = (name) => new RegExp(`^export const ${name}_VERSION = '(\\d{4}-\\d{2}-\\d{2})';`, 'm').exec(String(law))?.[1] ?? null;
  const terms = of('TERMS');
  const privacy = of('PRIVACY');
  return terms && privacy ? { terms, privacy } : null;
}

/**
 * The one door a realm's modules ask their hosts through: the shell's own network stack, handed to each with the
 * one address it may ask (the realm's page for its game, the realm's account service for its sign-in).
 * @param {{ fetch: (url: string, init?: any) => Promise<any> }} net Electron's `net`
 */
const askThrough = (net) => (url, init) => net.fetch(url, init);

module.exports = { REALMS, SERVICE_KEY, realmOf, gameUrl, acceptedOf, askThrough };
