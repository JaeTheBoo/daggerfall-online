// @ts-check
// The presses of a station's page (ui/professions/profPages.js), kept so the finished-pieces window can make the same
// again. The page draws its buttons anew after every act, so a press is found again by its name, never by the button
// that was pressed.

/**
 * Keeps `button`, its `onclick` already set, as the press `name` of a station, and notes when it is pressed.
 * @param {any} state the station's page state @param {string} name @param {HTMLButtonElement} button
 */
export function keepPress(state, name, button) {
  const act = button.onclick;
  button.onclick = (event) => {
    state.pressed = name;
    return act?.call(button, event);
  };
  state.presses = { ...state.presses, [name]: button };
}

/** Lets a station's presses go. @param {any} state */
export function dropPresses(state) {
  state.pressed = null;
  state.presses = {};
}

/** What the window needs of the press to repeat. @typedef {object} PressAgain
 * @property {() => string} words what the press says now
 * @property {() => boolean} canRun whether the page offers it now
 * @property {() => void} run
 * @property {() => HTMLElement | null} button where the focus goes back to
 */

/** The station's last press, to be made again, or null where it can only be made once. @param {any} state
 *  @returns {PressAgain | null} */
export function pressAgain(state) {
  const name = state.pressed;
  if (!name) return null;
  const drawn = () => {
    const button = /** @type {HTMLButtonElement | undefined} */ (state.presses?.[name]);
    return button && button.isConnected !== false ? button : null;
  };
  return {
    words: () => drawn()?.textContent ?? '',
    canRun: () => drawn()?.disabled === false,
    run: () => drawn()?.click(),
    button: drawn,
  };
}
