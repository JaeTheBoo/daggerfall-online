// @ts-check
// A craft's own window: its rank and experience, a tab for each station it is worked at, and the page of the one chosen.
// It opens over the page that asked for it, or over the game where the player stands at a station. A good that a craft
// takes turns it to the page where that good is made, and the way back leads to the craft again.
import { professionName } from '../../net/professionLaw.js';
import { t } from '../../systems/textManager.js';
import { element } from '../domElement.js';
import { repaintKeepingScroll } from '../domRepaint.js';
import { injectEnhancedFonts, injectEnhancedStyle } from '../enhanced/enhancedStyle.js';
import { pxDivider, pxMeter } from '../enhanced/pixelParts.js';
import { ignoreHeldPresses } from '../heldPresses.js';
import { holdPage } from '../holdPage.js';
import { eventMeans, isTextEntryTarget } from '../input.js';
import { listenWindowKeys } from '../windowStack.js';
import {
  craftStations,
  drawStation,
  drawStoresBar,
  forgetStationWords,
  openingStationOf,
  profActUnderWay,
  professionsProvider,
  readStale,
  setDownProfAct,
  showGood,
  trackHeader,
} from './profPages.js';
import { stationWindowOpen } from './stationWindow.js';

/**
 * What a craft's window is opened with. `station` is the one its tabs open on. `under` stands in the page it opens over,
 * null over the game, and `owner` is the window of the stack that its keys answer to. `go` opens a page of the pause
 * window and `door` another window, each once this one is down. `onClosed` hears whether the player closed it.
 * @typedef {{ craft: string, station?: string | null, under?: HTMLElement | null, owner?: any,
 *   go: (page: string) => void, door: (open: () => any) => void, onClosed?: (isBack: boolean) => void }} CraftWindowSetup
 */

/** The window that stands, or null. @type {{ close: (isBack?: boolean) => void } | null} */
let standing = null;

/** Whether a craft's window stands: the page under it leaves the keys to it. */
export const craftWindowOpen = () => standing !== null;

/** Lets the pointer go, so that it can press the window. */
function freePointer() {
  if (document.pointerLockElement) document.exitPointerLock?.();
}

/** Gives the focus back to what opened a window, or to what was drawn in its place since.
 *  @param {Element | null} opener @param {HTMLElement | null} page */
function refocus(opener, page) {
  const key = opener?.getAttribute?.('data-focus');
  const again = opener?.isConnected || !key ? opener : page?.querySelector?.(`[data-focus="${key}"]`);
  /** @type {HTMLElement | null | undefined} */ (again)?.focus?.({ preventScroll: true });
}

/**
 * Opens a craft's window, in place of one that stands.
 * @param {CraftWindowSetup} setup
 * @returns {{ close: () => void }} closes it without a word to the player's own way back
 */
export function openCraftWindow({ craft: opened, station = null, under = null, owner = null, go, door, onClosed }) {
  standing?.close();
  injectEnhancedStyle();
  injectEnhancedFonts();
  forgetStationWords();

  const opener = document.activeElement;
  let craft = opened;
  let chosen = station;
  /** The pages it turned from for a good, the last one last: each its craft and station, what was made there, and what
   *  puts the page turned to back as it was.
   *  @type {{ craft: string, station: string | null, making: string, putBack: () => void }[]} */
  let trail = [];
  /** The craft's rank and experience, over the page. @type {HTMLElement | null} */
  let track = null;
  const box = element('div', 'px-home px-over craft-win');
  box.setAttribute('role', 'dialog');
  box.setAttribute('aria-modal', 'true');
  box.setAttribute('data-dom-focus', '');
  const frame = element('div', 'px-win px-craftwin');
  for (const corner of ['tl', 'tr', 'bl', 'br']) frame.append(element('span', `px-gem px-corner px-${corner}`));
  const card = element('div', 'px-body px-sys');
  card.tabIndex = -1;
  frame.append(card);
  box.append(frame);
  ignoreHeldPresses(box);

  let letPageGo = () => {};
  /** @param {boolean} [isBack] whether the player closed it, rather than a door or its page */
  function close(isBack = false) {
    if (standing !== mine) return;
    standing = null;
    setDownProfAct();
    unlisten();
    document.removeEventListener('pointerlockchange', freePointer);
    box.remove();
    letPageGo();
    onClosed?.(isBack);
    if (isBack) refocus(opener, under);
  }
  const mine = { close };

  const kit = {
    el: element,
    divider: pxDivider,
    meter: pxMeter,
    go: (/** @type {string} */ page) => {
      close();
      go(page);
    },
    door: (/** @type {() => any} */ open) => {
      close();
      door(open);
    },
    openGood,
    changed,
  };

  /** Turns to the page where a good is made. @param {import('./goodsMade.js').GoodWanted} good */
  function openGood({ key, need, making }) {
    const shown = showGood(key, need);
    if (!shown) return;
    trail.push({ craft, station: chosen, making, putBack: shown.putBack });
    turnTo(shown.craft, shown.station);
  }

  /** Turns back to the page it last turned from. */
  function turnBack() {
    const left = trail.pop();
    if (!left) return;
    setDownProfAct();
    left.putBack();
    turnTo(left.craft, left.station);
  }

  /** Shows a station's page with the thing picked on it in view. @param {string} toCraft @param {string | null} toStation */
  function turnTo(toCraft, toStation) {
    craft = toCraft;
    chosen = toStation;
    render();
    card.querySelector?.('.prof-craft')?.scrollIntoView?.({ block: 'start' });
  }

  /** Draws the window again, with what was scrolled and what had the focus kept. */
  function render() {
    if (standing !== mine) return;
    const hadFocus = card.contains(document.activeElement);
    repaintKeepingScroll(card, paint, { focus: true });
    keepFocus(hadFocus);
  }

  /** Brings what stands over a page up to date, for a page that changed a part of itself and was not drawn again.
   *  @param {boolean} hadFocus whether the page had the focus before it changed */
  function changed(hadFocus) {
    const host = professionsProvider();
    if (standing !== mine || !host) return;
    readStale(host.book, render);
    const trackNow = trackHeader(kit, host.book, craft);
    track?.replaceWith(trackNow);
    track = trackNow;
    keepFocus(hadFocus);
  }

  /** Takes the focus back to the window where the control that had it is gone or shut. @param {boolean} hadFocus */
  function keepFocus(hadFocus) {
    const focused = /** @type {HTMLButtonElement | null} */ (document.activeElement);
    if (hadFocus && (!card.contains(focused) || focused?.disabled)) card.focus({ preventScroll: true });
  }

  function paint() {
    const host = professionsProvider();
    if (!host) return;
    readStale(host.book, render);
    const stations = craftStations(craft);
    if (!stations.some(({ id }) => id === chosen)) chosen = openingStationOf(craft);

    box.setAttribute('aria-label', professionName(craft));
    const head = element('div', 'craft-head');
    const leave = element('button', 'px-winclose craft-close', '×');
    leave.type = 'button';
    leave.setAttribute('data-focus', 'craft-close');
    leave.setAttribute('aria-label', t('prof.made.close', 'Close'));
    leave.onclick = () => close(true);
    track = trackHeader(kit, host.book, craft);
    head.append(track, leave);

    const page = element('div', 'px-qdetail prof-detail craft-body');
    page.setAttribute('data-scroll-key', chosen ?? '');
    card.replaceChildren(head);
    if (trail.length) card.append(wayBack());
    if (stations.length > 1) card.append(stationTabs(stations));
    card.append(page);
    drawStoresBar(page, render, kit);
    if (chosen) drawStation(chosen, page, render, kit);
  }

  /** The button that leads back to the craft a good was wanted for. */
  function wayBack() {
    const { making, craft: from } = trail[trail.length - 1];
    const button = element(
      'button',
      'act craft-back',
      t('prof.goods.back', 'Back to {name}', { name: making || professionName(from) }),
    );
    button.type = 'button';
    button.setAttribute('data-focus', 'craft-back');
    button.onclick = turnBack;
    return button;
  }

  /** A tab for each station of the craft, the ones worked from here lit. @param {ReturnType<typeof craftStations>} stations */
  function stationTabs(stations) {
    const tabs = element('div', 'px-tabs craft-tabs');
    tabs.setAttribute('role', 'tablist');
    for (const { id, name, icon, isHere } of stations) {
      const tab = element('button', `craft-tab${id === chosen ? ' on' : ''}${isHere ? '' : ' away'}`, name);
      tab.type = 'button';
      tab.setAttribute('role', 'tab');
      tab.setAttribute('aria-selected', String(id === chosen));
      tab.setAttribute('data-dficon', icon);
      tab.setAttribute('data-focus', `craft-tab-${id}`);
      tab.onclick = () => {
        if (id === chosen) return;
        setDownProfAct();
        trail = [];
        chosen = id;
        render();
      };
      tabs.append(tab);
    }
    return tabs;
  }

  /** One step back: a piece of work under way is set down first, then a page turned to for a good is left, and only then
   *  does the window close. */
  function back() {
    if (setDownProfAct()) render();
    else if (trail.length) turnBack();
    else close(true);
  }

  // The press arms and the release acts, so a key held as the window opens never closes it.
  let armed = /** @type {string | null} */ (null);
  const disarm = () => {
    armed = null;
  };
  /** @param {KeyboardEvent} event */
  function onKey(event) {
    if (stationWindowOpen()) return disarm();
    if (event.type === 'keyup') {
      const isRelease = armed !== null && event.code === armed;
      disarm();
      if (!isRelease) return;
      event.preventDefault();
      event.stopPropagation();
      back();
      return;
    }
    const isEscape = event.key === 'Escape';
    if (isTextEntryTarget(event.target) && !isEscape) return;
    if (!isEscape && !eventMeans(event, 'Escape')) return;
    event.preventDefault();
    event.stopPropagation();
    if (event.repeat) return;
    if (isTextEntryTarget(event.target)) /** @type {HTMLElement} */ (event.target).blur();
    else armed = event.code;
  }
  const unlisten = listenWindowKeys(owner, onKey, { types: ['keydown', 'keyup'], onCovered: disarm });

  let isPressBeside = false;
  box.addEventListener('pointerdown', (event) => {
    isPressBeside = event.target === box;
  });
  box.addEventListener('click', (event) => {
    if (event.target === box && isPressBeside && !profActUnderWay()) close(true);
  });

  standing = mine;
  document.body.append(box);
  letPageGo = holdPage(under, close);
  document.addEventListener('pointerlockchange', freePointer);
  freePointer();
  render();
  card.focus({ preventScroll: true });
  return { close: () => close() };
}
