// @ts-check
// The world's door to a realm character's home (systems/realmHome.js). By default the boot joins, and the page
// writes its own save, unless the service refuses the join ('home': the homes' door refuses a tab where homes run).
// Then, or at once under the page's switch, the boot says hello to the character's home on the relay, and the
// session sends its checkpoints there. A page in its home never joins a character a home holds, since a join takes a
// new lease and fences the home. A tab's save the door refuses boots the page again through the home.
import { openRealmBoot as joinBoot, createRealmSession as joinSession, readUnsent, realmBootSearch } from '../systems/realmSaves.js';
import { openHomeBoot, stampIn, stampWord } from '../systems/realmHome.js';
import { BOOT_DOOR_KEYS } from '../systems/online/onlineLane.js';
import { releaseUnloadGuard } from '../systems/unloadGuard.js';
import { createRollTracker as rollTracker, rollDoorLent } from '../net/npcRollTracker.js';
import { relayUrl } from '../net/wire.js';
import { DEFAULT_SERVER } from '../net/online.js';
import { getPref } from '../systems/uiPrefs.js';
import { setLoadingLine, loadingLineNow } from '../ui/loadingScreen.js';
import { t } from '../systems/textManager.js';
import { playerEntity } from '../characters/playerEntity.js';
import { applyServerFields } from '../systems/serverFields.js';
import { setActHome } from '../systems/realmActs.js';

/** The page's switch: `?charhome=1` on the boot's address boots through the home first. The beta's page sets it
 *  beside its relay. */
export const CHAR_HOME_PARAM = 'charhome';
export const charHomeOn = (/** @type {URLSearchParams} */ params) => params?.get?.(CHAR_HOME_PARAM) === '1';

/** The relay this page plays on, as the world's sessions name it. */
export const realmRelayOf = (/** @type {URLSearchParams} */ params) =>
  relayUrl(params.get('server') || getPref('onlineServer') || DEFAULT_SERVER);

const bootParams = () => new URLSearchParams(globalThis.location?.search ?? '');

/** The home boots this page made, by the lease each answers, until the world asks for its session; then the sessions,
 *  by the same name, for the Roll. A home's boot names its lease after the page, so no join's lease is ever one. */
const homeBoots = new Map();
const homeSessions = new Map();
/** The join boots this page made, by lease: a home's stamp on the record's save each builds on, or null. The tab's
 *  device copy carries it, so a boot through the home can tell the copy continues the save the home holds. */
const joinBases = new Map();

/** The loading screen's line while the boot's token waits in the sign-in line, with its place when the line told it. */
export const homeLineText = (/** @type {any} */ position) => (Number.isSafeInteger(position) && position > 0
  ? t('realm.home.inLinePlace', 'Many players are signing in. You are number {n} in line.', { n: position })
  : t('realm.home.inLine', 'Many players are signing in. You are in line.'));

/** Where a boot says it is in line: the loading screen's line, and the window's title, which is all a page with no
 *  loading screen shows. Each is read first, so the boot gives it back once let in. */
export const bootWords = {
  now: () => ({ line: loadingLineNow(), title: globalThis.document?.title }),
  say(/** @type {string} */ text) { setLoadingLine(text); if (globalThis.document) globalThis.document.title = text; },
  back(/** @type {any} */ was) {
    setLoadingLine(was.line);
    if (globalThis.document && typeof was.title === 'string') globalThis.document.title = was.title;
  },
};

/**
 * The realm character's boot: through its home when the switch is on, else the join, and the home after all when the
 * service refuses the join for one ('home'). Both answer the one shape (realmSaves.js openRealmBoot); the home's adds
 * `home(o)`, the session over its open socket. While its token waits in the sign-in line, the boot says so (`words`),
 * then gives the screen back.
 * @param {{ io: any, id: string }} at
 * @param {{ params?: URLSearchParams, WS?: any, words?: { now: () => any, say: (text: string) => void, back: (was: any) => void } }} [o]
 */
export async function openRealmBoot({ io, id }, { params = bootParams(), WS = globalThis.WebSocket, words = bootWords } = {}) {
  if (!charHomeOn(params)) {
    const joined = await joinBoot({ io, id });
    // a played copy builds on what its own record says; the record's save, on its own stamp
    if (joined.ok) joinBases.set(joined.lease, joined.restored ? readUnsent(io?.storage, id)?.base ?? null : stampWord(stampIn(null, joined.snap)));
    if (joined.ok || joined.error !== 'home') return joined;
  }
  /** @type {any} */
  let before = null;
  const onLine = (/** @type {any} */ r) => {
    if (r) { before ??= words.now(); words.say(homeLineText(r.position)); } else if (before != null) { words.back(before); before = null; }
  };
  const boot = await openHomeBoot({ io, id, relay: realmRelayOf(params), WS, onLine });
  if (boot.ok) homeBoots.set(/** @type {any} */ (boot).lease, boot);
  return boot;
}

/** The page boots again through the character's home: the same character, with the page's switch on. */
export function bootThroughHome(/** @type {string} */ id, { location: at = globalThis.location } = {}) {
  const p = new URLSearchParams(realmBootSearch(at.search, id, BOOT_DOOR_KEYS));
  p.set(CHAR_HOME_PARAM, '1');
  releaseUnloadGuard();
  at.replace(`${at.pathname}?${p}`);
}

/**
 * The world's session over the booted character: the home's, over the socket its boot opened, for a home's boot; else
 * the realm session (realmSaves.js createRealmSession) under the join's lease. A home's session judges the realm acts
 * (systems/realmActs.js) and writes the server's fields into the player as the home tells them. A join's session the
 * homes' door refuses (`home`) ends quietly, and the page boots again through the home, which plays its device copy.
 * @param {any} o
 * @param {{ entity?: any, toHome?: (id: string) => void }} [at]
 */
export function createRealmSession(o, { entity = playerEntity, toHome = bootThroughHome } = {}) {
  const boot = homeBoots.get(o?.lease);
  if (!boot) {
    setActHome(null);
    const base = joinBases.get(o?.lease) ?? null;
    joinBases.delete(o?.lease);
    const onLost = (/** @type {string} */ why) => (why === 'home' ? toHome(o.id) : o.onLost?.(why));
    return joinSession({ ...o, base, onLost });
  }
  homeBoots.delete(o.lease);
  const s = boot.home({ onLost: o.onLost });
  s.onServerFields = (/** @type {Record<string, unknown>} */ set) => { applyServerFields(entity, set); };
  setActHome(s);
  homeSessions.set(o.lease, s);
  return s;
}

/**
 * The Roll (net/npcRollTracker.js createRollTracker). Over a home's session, its calls that name the lease borrow the
 * home's.
 * @param {any} o
 */
export function createRollTracker(o) {
  const s = homeSessions.get(o?.lease?.());
  return rollTracker(s ? { ...o, io: rollDoorLent(o.io, s.borrow) } : o);
}
