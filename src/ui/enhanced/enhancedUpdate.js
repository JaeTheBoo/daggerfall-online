// @ts-check
// The Update button: a plaque at the top right, shown only while an update is downloaded and ready to put in place
// (systems/updateReady.js). On the front door it stands left of the profile mark; over a game, at the end of the pause
// face's row of marks. One press saves the game, then the page reloads or the app restarts onto the update.
import { t } from '../../systems/textManager.js';
import { applyReadyUpdate, onReadyUpdate, readyUpdate } from '../../systems/updateReady.js';
import { anchorSeason } from './enhancedSeason.js';
import { OUTSET } from './enhancedFrame.js';

/** The clear space the door keeps between two framed plaques, px. */
export const PLAQUE_CLEAR = 14;
/** The plaque's gap from the mark beside it, box to box: the clear space, and each frame reaching OUTSET past its box. */
export const UPDATE_GAP = PLAQUE_CLEAR + 2 * OUTSET;
/** The gap the pause face keeps between its own marks (enhancedSeason.js anchorSeason's). */
const MARK_GAP = 10;

/**
 * @typedef {import('../../systems/updateReady.js').ReadyUpdate} ReadyUpdate
 * @typedef {'saving'|'held'|'unsaved'|'going'} PressStatus
 */

/** @param {ReadyUpdate} update  whether putting it in place restarts the app rather than reloading the page */
const restarts = (update) => update.kind === 'code' || update.kind === 'installer';

/** The plaque's name. */
export const updateNameText = () => t('update.name', 'Update');

/**
 * The line under the name while the update waits: its version where the app names one, else that a new one is ready.
 * @param {ReadyUpdate} update
 */
export const updateReadyLine = (update) =>
  update.version
    ? t('update.readyVersion', '{version} is ready', { version: update.version })
    : t('update.readyNew', 'New version ready');

/**
 * What a press does, on the pointer's tooltip.
 * @param {ReadyUpdate} update
 */
export const updateTipText = (update) =>
  restarts(update)
    ? t('update.tipRestart', 'Saves your game, then restarts the app on the new version.')
    : t('update.tipReload', 'Saves your game, then reloads it on the new version.');

/**
 * The line under the name once pressed.
 * @param {PressStatus} status
 * @param {ReadyUpdate} update
 */
export function updateStatusLine(status, update) {
  if (status === 'saving') return t('update.saving', 'Saving');
  if (status === 'held') return t('update.held', 'Not during a fight');
  if (status === 'unsaved') return t('update.unsaved', 'Cannot save here');
  return restarts(update) ? t('update.restarting', 'Restarting') : t('update.reloading', 'Reloading');
}

/**
 * Why a press did nothing, on the tooltip; null where the press went ahead.
 * @param {PressStatus} status
 */
export function updateRefusalTip(status) {
  if (status === 'held') return t('update.heldTip', 'You cannot update during a fight or a death. Press Update again after it.');
  if (status === 'unsaved') return t('update.unsavedTip', 'The game cannot save here. Go where you can save, then press Update.');
  return null;
}

/**
 * The plaque itself: its name and the line under it, in a button.
 * @param {Document} doc
 * @param {ReadyUpdate} update
 * @param {() => void} onPress
 */
export function updatePlaque(doc, update, onPress) {
  const button = doc.createElement('button');
  button.type = 'button';
  button.className = 'px-update';
  button.title = updateTipText(update);
  const name = doc.createElement('span');
  name.className = 'px-updatename';
  name.textContent = updateNameText();
  const line = doc.createElement('span');
  line.className = 'px-updateline';
  line.textContent = updateReadyLine(update);
  button.append(name, line);
  button.addEventListener('click', () => onPress());
  return button;
}

/**
 * Stand the plaque on a face while an update is ready, and take it away when none is: drawn now and whenever the
 * ready update changes, without redrawing the face. `chain` the marks between it and the profile mark (the pause
 * face's); `inert` while a window covers the face. Answers { plaque, stop }; stop lets the face's teardown go.
 * @param {any} home  the face's root, holding its .px-profile
 * @param {{ chain?: any[], inert?: boolean, doc?: Document }} [opts]
 */
export function showUpdatePlaque(home, { chain = [], inert = false, doc = home.ownerDocument ?? globalThis.document } = {}) {
  /** @type {HTMLButtonElement|null} */
  let plaque = null;
  /** @type {(() => void) | null} */
  let unanchor = null;
  /** @param {ReadyUpdate} update @param {PressStatus|null} status */
  const say = (update, status) => {
    if (!plaque) return;
    const line = plaque.querySelector('.px-updateline');
    if (line) line.textContent = status ? updateStatusLine(status, update) : updateReadyLine(update);
    plaque.title = (status && updateRefusalTip(status)) || updateTipText(update);
    plaque.disabled = status === 'saving' || status === 'going';
  };
  const press = async () => {
    const update = readyUpdate();
    if (!update) return;
    say(update, 'saving');
    const outcome = await applyReadyUpdate();
    say(update, outcome === 'none' ? null : outcome);
  };
  /** @param {ReadyUpdate|null} update */
  const draw = (update) => {
    unanchor?.();
    unanchor = null;
    plaque?.remove();
    plaque = null;
    if (!update) return;
    plaque = updatePlaque(doc, update, press);
    if (inert) plaque.setAttribute('inert', '');
    home.append(plaque);
    unanchor = anchorSeason(plaque, chain, home.querySelector?.('.px-profile'), home, MARK_GAP, UPDATE_GAP);
  };
  const unlisten = onReadyUpdate(draw);
  draw(readyUpdate());
  return {
    plaque: () => plaque,
    stop() {
      unlisten();
      unanchor?.();
      unanchor = null;
    },
  };
}
