// @ts-check
// What a try for a socket uses up, on the Sockets and the Socket Kits tabs: the gem's kind and the ore are the player's to
// choose, and the rest is said.
import { SOCKET_ORES } from '../../../net/socketLaw.js';
import { GEM_IDS } from '../../../systems/loot/gemGrades.js';
import { t } from '../../../systems/textManager.js';
import { gemTile } from './gemTile.js';
import { tryGemKey } from './socketPicks.js';

/** What the two tabs are drawn with: `held` is how many of a good the station may use, `canPress` whether the bench
 *  takes a press now, its goods aside, and `wake` is told when a late picture or answer lands.
 *  @typedef {{ el: Function, state: any, provider: any, rank: number, isLapidary: boolean, canPress: boolean,
 *    held: (key: string) => number, openTab: (tab: string) => void, rerender: () => void, wake: () => void,
 *    goodsRow: (box: HTMLElement, goods: readonly { key: string, n: number }[], title: string) => void }} SocketPage */

/** A row of goods to choose one from. @param {HTMLElement} box @param {SocketPage} page @param {string} title
 *  @param {readonly { key: string, isOn: boolean, pick: () => void }[]} choices @param {boolean} [isNamed] */
function choiceTiles(box, page, title, choices, isNamed = false) {
  const row = page.el('div', `socket-choices${isNamed ? ' named' : ''}`);
  for (const { key, isOn, pick } of choices) {
    const count = page.held(key);
    row.append(gemTile(key, page, { count, isOn, isDisabled: count === 0 && !isOn, isNamed, pick }));
  }
  box.append(page.el('b', 'gem-head', title), row);
}

/**
 * Draws the choices and what the try uses up.
 * @param {HTMLElement} box @param {SocketPage} page
 * @param {{ attempt: Readonly<import('../../../net/socketLaw.js').SocketTry>, chosen: ReturnType<typeof import('./socketPicks.js').chosenGoods>,
 *   picks: import('./socketPicks.js').SocketPicks, title: string }} what
 */
export function drawTryGoods(box, page, { attempt, chosen, picks, title }) {
  /** @param {Partial<import('./socketPicks.js').SocketPicks>} change */
  const pick = (change) => () => {
    Object.assign(picks, change);
    page.rerender();
  };
  choiceTiles(
    box,
    page,
    t('prof.sockets.gem', 'Gem to use up, of any kind'),
    GEM_IDS.map((kind) => ({ key: tryGemKey(attempt, kind), isOn: kind === chosen.kind, pick: pick({ kind }) })),
  );
  if (attempt.ore)
    choiceTiles(
      box,
      page,
      t('prof.sockets.ore', 'Ore to use up'),
      SOCKET_ORES.map((ore) => ({ key: ore, isOn: ore === chosen.ore, pick: pick({ ore }) })),
      true,
    );
  page.goodsRow(box, chosen.goods, title);
}
