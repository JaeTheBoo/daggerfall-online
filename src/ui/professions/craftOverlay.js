// @ts-check
// A craft's window over the game, in the shape a scene's overlay slot holds: opened by the station the player pressed.
import { mountEnhancedChunk } from '../enhanced/enhancedChunk.js';
import { STATION_TRACKS } from './craftHall.js';
import { resetProfPages } from './profPages.js';

/** Opens a station's craft over the game, and answers the overlay. The window is a chunk of its own, so the classic skin
 *  loads nothing of it until a station is pressed.
 *  @param {(overlay: any) => void} show puts the overlay in the scene's slot
 *  @param {keyof typeof STATION_TRACKS} station
 *  @param {{ actWith: (close: () => void) => (action: 'resume' | 'handoff') => void, openPage: (page: string) => void }} ways
 *    `actWith` answers the pause window's own act, over what takes this overlay down; `openPage` opens a page of the
 *    pause window in this overlay's place */
export function craftOverlay(show, station, { actWith, openPage }) {
  resetProfPages();
  let isDone = false;
  let view = /** @type {{ close: () => void } | null} */ (null);
  // where the notice stands if the window cannot load
  const notice = document.createElement('div');
  notice.setAttribute('data-dom-focus', '');
  document.body.append(notice);

  // `done` last: the scene empties its slot at once, and nothing of this may still be on the page then
  function finish() {
    view?.close();
    view = null;
    notice.remove();
    isDone = true;
  }
  const act = actWith(finish);

  // The window is an element over the canvas: it hears its own keys and presses, and draws itself.
  const overlay = {
    isChoiceWindow: true,
    get done() {
      return isDone;
    },
    input() {},
    click() {},
    wheel() {},
    tick() {},
    draw() {},
    dispose: finish,
  };
  show(overlay);

  mountEnhancedChunk({
    load: () => import('./craftWindow.js'),
    mount: ({ openCraftWindow }) => {
      view = openCraftWindow({
        craft: STATION_TRACKS[station],
        station,
        owner: overlay,
        go: (/** @type {string} */ page) => {
          act('handoff');
          openPage(page);
        },
        door: (/** @type {() => any} */ open) => {
          act('handoff');
          if (!open()) act('resume');
        },
        onClosed: (/** @type {boolean} */ isBack) => {
          if (isBack) act('resume');
        },
      });
    },
    alive: () => !isDone,
    host: notice,
    onDismiss: () => act('resume'),
    label: 'craft',
  });
  return overlay;
}
