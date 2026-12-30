// @ts-check
// The world's door to a realm character's home (systems/realmHome.js). By default the boot joins, and the page
// writes its own save, unless the service refuses the join ('home': the homes' door refuses a tab where homes run).
// Then, or at once under the page's switch, the boot says hello to the character's home on the relay, and the
// session sends its checkpoints there. A page in its home never joins a character a home holds, since a join takes a
// new lease and fences the home. A tab's save the door refuses boots the page again through the home.
import {
  openRealmBoot as joinBoot, createRealmSession as joinSession, readUnsent, realmBootSearch, realmRefusalText, REALM_RESTORED_TEXT,
  REALM_BOOT_SLOW_MS, realmBootBusyText,
} from '../systems/realmSaves.js';
import { openHomeBoot, stampIn, stampWord, defaultLater } from '../systems/realmHome.js';
import { BOOT_DOOR_KEYS } from '../systems/online/onlineLane.js';
import { releaseUnloadGuard } from '../systems/unloadGuard.js';
import { tabStorage } from '../systems/appStorage.js';
import { createRollTracker as rollTracker, rollDoorLent } from '../net/npcRollTracker.js';
import { relayUrl } from '../net/wire.js';
import { DEFAULT_SERVER } from '../net/online.js';
import { firstRealmServer } from '../net/realmHosts.js';
import { getPref } from '../systems/uiPrefs.js';
import { pageParam } from '../systems/pageQuery.js';
import { setLoadingLine, loadingLineNow } from '../ui/loadingScreen.js';
import { t } from '../systems/textManager.js';
import { playerEntity } from '../characters/playerEntity.js';
import { applyServerFields } from '../systems/serverFields.js';
import { setActHome } from '../systems/realmActs.js';
import { setCraftDoor } from '../systems/item/craftDoor.js';
import { craftServed, craftPresses } from '../systems/item/craftAsk.js';
import { setGainHome, goldPlaced, gainLeft } from '../systems/gainGate.js';
import { setPackHome, packTold, packLeft, packChanged } from '../systems/packWatch.js';
import { setLoiterHome, loiterLeft } from '../systems/loiterHome.js';
import { setSpawnHome, spawnLeft } from '../systems/spawnHome.js';
import { setSheetsServed } from '../systems/sheetServed.js';
import { sheetTold } from '../systems/musicBox.js';
import { setSheetHome, sheetLeft } from '../systems/sheetWatch.js';
import { setPortalHome, portalLeft } from '../systems/portalSay.js';
import { setQuestHome, questLeft } from '../systems/questHome.js';
import { setSpoilHome, spoilLeft } from '../systems/spoilHome.js';
import { lootTributeTold } from '../systems/loot/lootPowers.js';
import { setStockHome, stockLeft } from '../systems/stockLists.js';
import { setTakeHome } from '../systems/takeWords.js';
import { piecesLaidIn } from '../net/realm/questKeptPieces.js';
import { tellHeldWaits, forgetHeldWaits } from '../systems/heldWaits.js';
import { openCurseBookDoor } from '../systems/spell/curseBookAsk.js';
import { placeChange } from '../net/realm/homeChange.js';
import { setDeathHome, deathHomeLeft, deathChangeTold } from '../systems/deathPenalty.js';
import { heldSentenceTold } from './courtHeld.js';
import { setPracticeHome } from '../systems/practiceDoor.js';
import { setHomeClaims } from '../systems/homeClaims.js';
import { askLessons } from '../systems/trainAct.js';
import { setSoulHome, soulTold } from '../systems/soulHome.js';
import { conjureTold } from '../systems/createItemAsk.js';
import { identifyTold } from '../systems/identifyAsk.js';
import { servedPiecesAdded } from '../net/realm/servedPieceLaw.js';

/** The page's switch: `?charhome=1` on the boot's address boots through the home first. The beta's page sets it
 *  beside its relay. */
export const CHAR_HOME_PARAM = 'charhome';
export const charHomeOn = (/** @type {BootParams} */ params) => params?.get?.(CHAR_HOME_PARAM) === '1';

/** The relay this page plays on, as the world's sessions name it: the page's link (`?server=`), else the player's
 *  Relay setting, where either names a realm's own relay or one on this machine (net/realmHosts.js); else the main
 *  realm's. The relay is handed the player's sign-in, so an address a link names elsewhere is never joined. */
export const realmRelayOf = (/** @type {BootParams} */ params) =>
  relayUrl(firstRealmServer([params.get('server'), getPref('onlineServer')], 'relay') ?? DEFAULT_SERVER);

/** What the boot reads its switch and its relay from: the page's query, or a URLSearchParams a caller hands it.
 *  @typedef {{ get: (name: string) => string | null }} BootParams */
/** @returns {BootParams} */
const bootParams = () => ({ get: (name) => pageParam(name) });
/** @typedef {{ params?: BootParams, WS?: any, words?: { now: () => any, say: (text: string) => void, back: (was: any) => void }, tab?: any,
 *   loading?: { line: (text: string) => void } | null, later?: (fn: () => void, ms: number) => (() => void) }} BootOptions */

/** The home boots this page made, by the lease each answers, until the world asks for its session; then the sessions,
 *  by the same name, for the Roll. A home's boot names its lease after the page, so no join's lease is ever one. */
const homeBoots = new Map();
const homeSessions = new Map();
/** The join boots this page made, by lease: a home's stamp on the record's save each builds on, or null. The tab's
 *  device copy carries it, so a boot through the home can tell the copy continues the save the home holds. */
const joinBases = new Map();

/** The tab's word, across the reload, that its next boot is the hand-off: a tab's save the homes' door sent home. */
const HANDED_KEY = 'dagger.realm.handed';
/** Whether the tab's word names `id`. It is read once. */
function takeHanded(/** @type {any} */ tab, /** @type {string} */ id) {
  try {
    const was = tab?.getItem?.(HANDED_KEY) ?? null;
    if (was != null) tab.removeItem(HANDED_KEY);
    return was === id;
  } catch { return false; }
}
/** The line once the world stands, for a boot that played the device's copy of a save the realm never took. After the
 *  hand-off it is the realm's own word, since the player never left. */
export const realmRestoredText = (/** @type {any} */ boot) => (boot?.handed ? realmRefusalText('home') : REALM_RESTORED_TEXT);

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
 * The realm character's boot: the join, or its home when the switch is on or the service refuses the join for one
 * ('home'). Both answer one shape (realmSaves.js openRealmBoot); the home's adds `home(o)`, the session over its open
 * socket. In the sign-in line the boot says its place (`words`), then gives the screen back. Outside it, `loading`, the
 * world's loading screen, says the servers have issues while an answer is slow. The hand-off's boot says so (`handed`).
 * @param {{ io: any, id: string }} at @param {BootOptions} [o]
 */
export async function openRealmBoot({ io, id }, {
  params = bootParams(), WS = globalThis.WebSocket, words = bootWords, tab = tabStorage(), loading = null, later = defaultLater,
} = {}) {
  const handed = takeHanded(tab, id);
  if (!charHomeOn(params)) {
    const joined = await joinBoot({ io, id, slowTimer: later }, loading);
    // a played copy builds on what its own record says; the record's save, on its own stamp
    if (joined.ok) joinBases.set(joined.lease, joined.restored ? readUnsent(io?.storage, id)?.base ?? null : stampWord(stampIn(null, joined.snap)));
    if (joined.ok || joined.error !== 'home') return joined;
  }
  /** @type {any} */
  let before = null;
  const sayBusyWhenSlow = () => later(() => { loading?.line(realmBootBusyText()); }, REALM_BOOT_SLOW_MS);
  let stopSlow = sayBusyWhenSlow();
  const onLine = (/** @type {any} */ r) => {
    stopSlow();
    if (r) { before ??= words.now(); words.say(homeLineText(r.position)); return; }
    if (before != null) { words.back(before); before = null; }
    stopSlow = sayBusyWhenSlow();
  };
  const boot = await openHomeBoot({ io, id, relay: realmRelayOf(params), WS, onLine }).finally(() => stopSlow());
  if (boot.ok) homeBoots.set(/** @type {any} */ (boot).lease, boot);
  if (boot.ok && handed) /** @type {any} */ (boot).handed = true;
  return boot;
}

/** The page boots again through the character's home: the same character, with the page's switch on. The tab keeps
 *  word of it for that boot. */
export function reloadThroughHome(/** @type {string} */ id, { location: at = globalThis.location, tab = tabStorage() } = {}) {
  releaseUnloadGuard();
  try { tab?.setItem?.(HANDED_KEY, id); } catch { /* the boot says the restore's own line */ }
  at.replace(`${at.pathname}${realmBootSearch(at.search, id, [...BOOT_DOOR_KEYS, CHAR_HOME_PARAM])}&${CHAR_HOME_PARAM}=1`);
}

/**
 * The world's session over the booted character: the home's, over the socket its boot opened, for a home's boot; else
 * the realm session (realmSaves.js createRealmSession) under the join's lease. A home's session judges the realm acts
 * (systems/realmActs.js) and writes the server's fields into the player as the home tells them. A join's session the
 * homes' door refuses (`home`) ends quietly and boots again through the home to play its copy, unless the page leaves.
 * @param {any} o
 * @param {{ entity?: any, toHome?: (id: string) => void }} [at]
 */
export function createRealmSession(o, { entity = playerEntity, toHome = reloadThroughHome } = {}) {
  const boot = homeBoots.get(o?.lease);
  // a session starts with every held wait open, and only a home tells one
  forgetHeldWaits();
  if (!boot) {
    setActHome(null);
    setGainHome(null);
    setPackHome(null);
    setLoiterHome(null);
    setSpawnHome(null);
    setSheetsServed(false);
    setSheetHome(null);
    setPortalHome(null);
    setQuestHome(null);
    setSpoilHome(null);
    setStockHome(null);
    setPracticeHome(false);
    openCurseBookDoor(null);
    setTakeHome(null);
    setDeathHome(null);
    const base = joinBases.get(o?.lease) ?? null;
    joinBases.delete(o?.lease);
    let leaving = false;
    const onLost = (/** @type {string} */ why) => (why !== 'home' ? o.onLost?.(why) : leaving ? undefined : toHome(o.id));
    const s = joinSession({ ...o, base, onLost });
    const leave = s.leave;
    s.leave = (/** @type {any} */ a) => { leaving = true; return leave(a); };
    return s;
  }
  homeBoots.delete(o.lease);
  const s = boot.home({ onLost: o.onLost });
  s.onServerFields = (/** @type {Record<string, unknown>} */ set) => { applyServerFields(entity, set); };
  s.onHeldWaits = (/** @type {unknown} */ w) => { tellHeldWaits(w); };
  // a sentence the home passed on a trial the page left: the court's exit on the page's stores, then the home's standing
  s.onSentenced = (/** @type {any} */ f) => { if (heldSentenceTold(entity, f) && f.set && typeof f.set === 'object') applyServerFields(entity, f.set); };
  // what the home did to the save, placed as the home placed it
  s.onChange = (/** @type {any} */ ch) => { placeChange(entity, ch); };
  // the waits the boot's ready told, counted from now: the load only makes the page wait longer than the home
  tellHeldWaits(boot.waits);
  // the pieces the home told the page to give up, and the watch that asks for the ones that arrive (packWatch.js)
  const placed = s.onChange;
  s.onChange = (/** @type {any} */ ch) => {
    placed(ch);
    // gold the home's change moved is no payment of the page's (gainGate.js goldRead)
    goldPlaced((Number.isSafeInteger(ch?.c) ? ch.c : 0) + (Number.isSafeInteger(ch?.p) ? ch.p : 0));
    if (ch?.x || ch?.b) packChanged(entity, ch);
    // a quest's piece the home kept for its steps, laid now they are on its record
    if (ch?.a && piecesLaidIn(entity, ch)) packTold();
    // a piece the server made, a conjured one: the home minted it, and the page adds it (servedPieceLaw.js)
    if (ch?.m && servedPiecesAdded(entity, ch)) packTold();
    // a death's toll the home took, or a Resurrect's give-back: the page says the home's word (deathPenalty.js)
    deathChangeTold(ch);
    // a kill's Tribute the home paid: the page says the home's word (lootPowers.js)
    lootTributeTold(ch);
  };
  setActHome(s, entity);
  // the pack's and the Reforge's crafts are asked of the realm while acts go through the home (craftAsk.js)
  setCraftDoor({ served: craftServed, presses: craftPresses });
  setGainHome(s, entity);
  setPackHome(s, entity);
  setLoiterHome(s);
  // what each put-in into the Stores took out of the saved pack, signed by the home (takeWords.js)
  setTakeHome(s);
  // the character's own gathering nodes, rolled by its home and asked at once (spawnHome.js)
  setSpawnHome(s);
  // the pieces worn and the effects on the character, told as the character's pace moves (sheetWatch.js)
  setSheetHome(s, entity);
  // a portal the character opens is told as it opens (portalSay.js)
  setPortalHome(s);
  // a quest's items are minted on the home's seed, and a quest taken or ended is told (questHome.js)
  setQuestHome(boot.claims === 'on' || boot.claims === 'log' ? s : null, boot.qs);
  // a receipt's spoils are rolled by the server and shown as the home answers them (spoilHome.js)
  setSpoilHome(boot.claims === 'on' || boot.claims === 'log' ? s : null, boot.claims);
  // a home that holds no rules stocks nothing: the page rolls its shelves as it always did (stockLists.js)
  setStockHome(boot.claims === 'on' || boot.claims === 'log' ? s : null, entity);
  // a home that holds the rules takes a death's toll off the purse it holds, and the page takes none of its own
  setDeathHome(boot.claims === 'on' || boot.claims === 'log' ? s : null);
  // the mode itself, for what changes only where the home refuses (homeClaims.js)
  setHomeClaims(s, boot.claims);
  // a home that holds the rules fills the gem a held foe's soul goes to, and the page says its word (soulHome.js)
  setSoulHome(boot.claims === 'on' || boot.claims === 'log');
  // and it rolls the sheet music a kill drops (server/src/homeSheets.js): the page rolls none, and says its word
  setSheetsServed(boot.claims === 'on' || boot.claims === 'log');
  s.onServed = (/** @type {any} */ f) => { soulTold(f) || conjureTold(f, entity) || identifyTold(f) || sheetTold(f, entity); };
  // the watch and the gate end with their session, once its last save has gone
  const left = s.leave;
  s.leave = (/** @type {any} */ a) => Promise.resolve(left.call(s, a)).finally(() => { gainLeft(s); packLeft(s); loiterLeft(s); spawnLeft(s); sheetLeft(s); portalLeft(s); questLeft(s); stockLeft(s); deathHomeLeft(s); });
  const leftSpoils = s.leave;
  s.leave = (/** @type {any} */ a) => Promise.resolve(leftSpoils.call(s, a)).finally(() => { spoilLeft(s); setSoulHome(false); });
  setPracticeHome(true);
  // a quest's lesson the last session could not take is asked of this one
  askLessons(entity, true);
  openCurseBookDoor(entity);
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
