// @ts-check
// The Buffs box switch: whether the status widget's buffs share one box (ui/enhanced/statusBox.js), and its row on the
// Interface settings. The choice is on a shelf of its own: systems/uiPrefs.js is part of the relay's bundle, and what
// one screen draws is no reason to deploy the relay.
import { appStorage } from '../../systems/appStorage.js';
import { t } from '../../systems/textManager.js';
import { element } from '../domElement.js';

/** The row's id on the settings map (`port:buffsBox`). */
export const BUFFS_BOX_OPTION = 'buffsBox';
/** Where the choice is kept. Only Off is written: nothing there is On, how the game ships. */
export const BUFFS_BOX_KEY = 'dagger.buffsBox.v1';
const OFF = 'off';

/** The choice as last read, or null before the first read: the HUD asks many times a second. @type {boolean|null} */
let isOn = null;

/** Whether the buffs share a box. Without it every effect is a tile in one list. */
export function isBuffsBoxOn() {
  if (isOn === null) {
    try {
      isOn = appStorage()?.getItem(BUFFS_BOX_KEY) !== OFF;
    } catch (error) {
      console.warn('[buffs box] the stored choice is unreadable; the box is on', error);
      isOn = true;
    }
  }
  return isOn;
}

/** Turns the box on or off; the HUD takes it on its next frame. @param {boolean} on */
export function setBuffsBoxOn(on) {
  isOn = on;
  try {
    if (on) appStorage()?.removeItem(BUFFS_BOX_KEY);
    else appStorage()?.setItem(BUFFS_BOX_KEY, OFF);
  } catch (error) {
    console.warn('[buffs box] the choice could not be saved', error);
  }
}

/** The Buffs box row. @param {() => void} repaintScreen draws the settings screen again */
export function buffsBoxRow(repaintScreen) {
  const on = isBuffsBoxOn();
  const flip = () => {
    setBuffsBoxOn(!on);
    repaintScreen();
  };
  const main = element('button', 'row-main');
  main.append(
    element('div', 'row-name', t('menu.hud.buffsBox', 'Buffs box')),
    element(
      'div',
      'row-note',
      t(
        'menu.hud.buffsBoxNote',
        'Your buffs share one box on the HUD: point at it with the mouse free, or tap it, to see them all. Those about to end also show beside it. Off lists every buff and debuff.',
      ),
    ),
  );
  main.onclick = flip;
  const button = element(
    'button',
    on ? 'act rowact primary' : 'act rowact',
    on ? t('menu.toggle.on', 'On') : t('menu.toggle.off', 'Off'),
  );
  button.setAttribute('aria-pressed', String(on));
  button.onclick = flip;
  const controlBox = element('div', 'ctl');
  controlBox.append(button, element('span', 'tier live'));
  const row = element('div', 'row');
  row.dataset.opt = BUFFS_BOX_OPTION;
  row.append(main, controlBox);
  return row;
}

/** Reads the choice from the store again. */
export function _forgetBuffsBoxForTests() {
  isOn = null;
}
