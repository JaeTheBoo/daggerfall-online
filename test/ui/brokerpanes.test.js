// A press in a window's list leaves the list where the player scrolled it: the windows of the Broker's shape
// (ui/brokerPanes.js), and the windows that draw their scrolled pane again on every press (ui/domRepaint.js).
import { byClass } from '../chargenDom.mjs'; // the suite's minimal DOM (its side effect: the globals)
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createBrokerPanes } from '../../src/ui/brokerPanes.js';
import { mountReforgeWindow } from '../../src/ui/reforgeWindow.js';
import { mountBrokerWindow } from '../../src/ui/brokerWindow.js';
import { mountWyrdWindow } from '../../src/ui/wyrdWindow.js';
import { BROKER_CSS, CARD_APART_SCREEN } from '../../src/ui/enhanced/enhancedPlusStyle.js';
import { openPlusPadBinds, closePlusPadBinds } from '../../src/ui/plus/plusPadBinds.js';
import { openEgStartPanel } from '../../src/ui/eliteGates/egStartPanel.js';
import { mountEnhancedTavern } from '../../src/ui/enhanced/enhancedTavern.js';
import { brokerStock, BROKER_DAY_MS } from '../../src/systems/sigil/sigilBroker.js';
import { applyRarity, SOCKET_EMPTY } from '../../src/systems/loot/lootRarity.js';
import { weaponOfMaterial } from '../../src/combat/enemyEquipment.js';
import { seededRng } from '../../src/systems/wind/wind.js';

globalThis.window ??= globalThis;

const ROW_HEIGHT = 60;
const CARD_HEIGHT = 300;
const PRESS = { stopPropagation() {}, preventDefault() {} };

const one = (root, className) => {
  const found = byClass(root, className);
  assert.equal(found.length, 1, `one .${className}`);
  return found[0];
};

// The sheet's two questions of a screen: whether the window is one column, and whether a box has room beside it.
const PHONE = { isOneColumn: true, isCardApart: false };
const SMALL = { isOneColumn: false, isCardApart: false };
const WIDE = { isOneColumn: false, isCardApart: true };

/** Runs `check` on a screen, and gives the page back its own answer after. `check` is handed `turnTo`, which makes the
 *  screen another one and tells those who listen to a question whose answer changed. */
const onScreen = (screen, check) => {
  const before = globalThis.matchMedia;
  const mediaOf = (name) => {
    const listeners = [];
    return { matches: screen[name], listeners, addEventListener: (_type, listener) => listeners.push(listener), removeEventListener() {} };
  };
  const media = { isOneColumn: mediaOf('isOneColumn'), isCardApart: mediaOf('isCardApart') };
  const turnTo = (next) => {
    const changed = Object.keys(media).filter((name) => media[name].matches !== next[name]);
    for (const name of changed) media[name].matches = next[name];
    for (const name of changed) for (const listener of media[name].listeners) listener();
  };
  globalThis.matchMedia = (query) => (query === CARD_APART_SCREEN ? media.isCardApart : media.isOneColumn);
  const host = document.createElement('div');
  document.body.append(host);
  try {
    return check(host, turnTo);
  } finally {
    host.remove();
    document.activeElement = null;
    globalThis.matchMedia = before;
  }
};

/** Makes a pane forget its scroll as a browser does when the page is measured while the pane stands empty. */
const measuredMidDraw = (pane) => {
  let top = 0;
  Object.defineProperty(pane, 'scrollTop', { configurable: true, get: () => top, set: (value) => (top = value) });
  const append = pane.append.bind(pane);
  pane.append = (...nodes) => {
    if (!pane.children.length) top = 0;
    append(...nodes);
  };
};

/** Gives every child of a list the place a browser would: rows of one height, and the card's pane taller. */
const laidOut = (list) => {
  const { prototype } = list.constructor;
  Object.defineProperty(prototype, 'offsetTop', {
    configurable: true,
    get() {
      const before = this.parentNode.children.slice(0, this.parentNode.children.indexOf(this));
      return before.reduce((sum, node) => sum + (node.className === 'broker-side' ? CARD_HEIGHT : ROW_HEIGHT), 0);
    },
  });
  return () => delete prototype.offsetTop;
};

const rarePieces = (count) =>
  Array.from({ length: count }, (_, index) => {
    const piece = weaponOfMaterial(113 + (index % 8), 1 + (index % 5));
    applyRarity(piece, 'rare', seededRng(100 + index));
    piece.isIdentified = true;
    piece.name = `Piece ${index}`;
    return piece;
  });

const mountReforge = (host, count = 40, deps = {}) => {
  const items = rarePieces(count);
  return mountReforgeWindow(host, {
    items: () => items,
    payer: () => ({ items }),
    gold: () => 0,
    reforge: () => ({ ok: false, reason: 'shards' }),
    salvage: () => ({ ok: false }),
    picture: () => null,
    nameOf: (piece) => piece.name,
    ...deps,
  });
};
const goToPage = (host, page) =>
  byClass(host, 'reforge-tab')
    .find((tab) => tab.dataset.page === page)
    .onclick(PRESS);

test('BROKER-PANES the Reforge: an item clicked far down the list leaves the list where it was, though the page is measured mid-draw; its card stands in a pane of its own, at its top for another item and kept for the same one (mutants: the list drawn unheld; another item\'s card left scrolled)', () => {
  onScreen(WIDE, (host) => {
    const view = mountReforge(host);
    const list = one(host, 'broker-offers');
    const side = one(host, 'broker-side');
    measuredMidDraw(list);
    list.scrollTop = 900;
    side.scrollTop = 120;
    byClass(list, 'broker-offer')[20].onclick();
    assert.equal(list.scrollTop, 900, 'the rows stand where the player left them');
    assert.equal(one(host, 'broker-card').parentNode, side, 'the card is beside the rows, not at the head of them');
    assert.equal(one(side, 'broker-card').children[0].textContent, 'Piece 20');
    assert.equal(side.scrollTop, 0, 'another item\'s card is read from its top');
    side.scrollTop = 80;
    view.repaint();
    assert.equal(side.scrollTop, 80, 'the same item\'s card is left alone');
    assert.equal(list.scrollTop, 900);
    view.unmount();
  });
});

test('BROKER-PANES another page of the Reforge starts at its top (mutants: the page\'s scroll carried over)', () => {
  onScreen(WIDE, (host) => {
    const view = mountReforge(host);
    const list = one(host, 'broker-offers');
    list.scrollTop = 900;
    byClass(host, 'reforge-tab').find((tab) => tab.dataset.page === 'salvage').onclick(PRESS);
    assert.equal(list.scrollTop, 0);
    view.unmount();
  });
});

test('BROKER-PANES the row pressed keeps the keyboard\'s focus; a press whose word may change never hands it to another row\'s (mutants: the rows unkeyed)', () => {
  onScreen(WIDE, (host) => {
    const view = mountReforge(host);
    byClass(host, 'broker-offer')[7].focus();
    byClass(host, 'broker-offer')[7].onclick();
    assert.equal(document.activeElement, byClass(host, 'broker-offer')[7]);
    byClass(host, 'reforge-tab').find((tab) => tab.dataset.page === 'salvage').onclick(PRESS);
    const salvage = byClass(host, 'broker-buy').filter((button) => button.textContent === 'Salvage')[5];
    salvage.focus();
    salvage.onclick(PRESS);
    assert.ok(byClass(host, 'broker-buy').some((button) => button.textContent === 'Break it'), 'the press asks first');
    assert.notEqual(document.activeElement?.textContent, 'Salvage', 'no other row\'s press is under the keys');
    view.unmount();
  });
});

test('BROKER-PANES on a phone the card opens under the row pressed, and that row stays under the finger as the last card closes above it (mutants: the row pulled up; the card left under the whole list)', () => {
  onScreen(PHONE, (host) => {
    const view = mountReforge(host);
    const list = one(host, 'broker-offers');
    const restore = laidOut(list);
    try {
      byClass(list, 'broker-offer')[2].onclick();
      list.scrollTop = 700;
      const onScreenAt = (index) => byClass(list, 'broker-offer')[index].offsetTop - list.scrollTop;
      const before = onScreenAt(15);
      byClass(list, 'broker-offer')[15].onclick();
      assert.equal(onScreenAt(15), before, 'the row has not moved');
      assert.equal(list.children[16], one(host, 'broker-side'), 'its card is the next thing under it');
      assert.equal(one(host, 'broker-card').children[0].textContent, 'Piece 15');
    } finally {
      restore();
    }
    view.unmount();
  });
});

test('BROKER-PANES the piece picked on the Reforge, Imprint and Sockets pages stands whole in a box beside the window, and the box shows the next one pressed (mutants: the card left in the window; the box on every page)', () => {
  onScreen(WIDE, (host) => {
    const items = rarePieces(6);
    for (const piece of items) piece.sockets = [SOCKET_EMPTY];
    const view = mountReforge(host, 0, { items: () => items, payer: () => ({ items, imprintCharges: {} }) });
    const shell = one(host, 'reforge-shell');
    const box = one(host, 'broker-apart');
    assert.deepEqual(shell.children, [byClass(host, 'broker-win')[0], box], 'the window, then its box');
    for (const page of ['reforge', 'imprint', 'sockets']) {
      goToPage(host, page);
      assert.equal(one(host, 'broker-card').parentNode.parentNode, box, page);
      byClass(one(host, 'broker-offers'), 'broker-offer')[4].onclick();
      assert.equal(one(box, 'broker-card').children[0].textContent, 'Piece 4', page);
      assert.equal(box.getAttribute('aria-label'), 'Piece 4', 'the box is named for its piece');
      assert.equal(one(host, 'broker-body').children.length, 1, 'the rows have the window to themselves');
    }
    for (const page of ['salvage', 'codex', 'scry', 'imbue']) {
      goToPage(host, page);
      assert.equal(box.children.length, 0, `no box on ${page}`);
    }
    goToPage(host, 'codex');
    byClass(host, 'codex-row')[0].onclick();
    assert.equal(one(host, 'codex-card').parentNode.parentNode, one(host, 'broker-body'), 'the Codex keeps its card');
    view.unmount();
  });
});

test('BROKER-PANES the window makes room for the box only while a card is in it, and stands alone in the middle without one (mutants: the room always kept; never made)', () => {
  onScreen(WIDE, (host, turnTo) => {
    const items = rarePieces(6);
    for (const piece of items) piece.sockets = [SOCKET_EMPTY];
    const view = mountReforge(host, 0, { items: () => items, payer: () => ({ items, imprintCharges: {} }) });
    const isBesideBox = () => one(host, 'reforge-shell').className.split(' ').includes('card-apart');
    for (const page of ['reforge', 'salvage', 'imprint', 'codex', 'sockets', 'scry', 'reforge', 'imbue']) {
      goToPage(host, page);
      assert.equal(isBesideBox(), ['reforge', 'imprint', 'sockets'].includes(page), page);
    }
    goToPage(host, 'reforge');
    byClass(host, 'broker-offer')[4].onclick();
    assert.ok(isBesideBox(), 'another piece moves nothing');
    turnTo(SMALL);
    assert.ok(!isBesideBox(), 'no room on the screen');
    turnTo(WIDE);
    assert.ok(isBesideBox());
    items.length = 0;
    view.repaint();
    assert.ok(!isBesideBox(), 'no piece to pick, no box');
    view.unmount();
  });
});

test('BROKER-PANES the box keeps its scroll as the same piece is drawn again, and opens the next piece at its top (mutants: the window\'s body alone held)', () => {
  onScreen(WIDE, (host) => {
    const view = mountReforge(host);
    const side = one(one(host, 'broker-apart'), 'broker-side');
    measuredMidDraw(side);
    side.scrollTop = 140;
    view.repaint();
    assert.equal(side.scrollTop, 140);
    byClass(host, 'broker-offer')[3].onclick();
    assert.equal(side.scrollTop, 0);
    view.unmount();
  });
});

test('BROKER-PANES a screen with no room for a box, and a window whose pages pick no piece, keep the card in the window (mutants: the room unasked)', () => {
  onScreen(SMALL, (host) => {
    const view = mountReforge(host);
    assert.equal(one(host, 'broker-apart').children.length, 0);
    assert.equal(one(host, 'broker-side').parentNode, one(host, 'broker-body'));
    view.unmount();
  });
  onScreen(WIDE, (host) => {
    for (const pages of [['codex'], ['lift']]) {
      const view = mountReforge(host, 2, { pages });
      assert.equal(byClass(host, 'broker-apart').length, 0, `${pages} alone`);
      assert.ok(!one(host, 'reforge-shell').className.includes('card-apart'), 'and keeps the middle of the screen');
      view.unmount();
    }
  });
});

test('BROKER-PANES a window made smaller brings the box\'s card back into it, and one made bigger puts it out again (mutants: the size unheard)', () => {
  onScreen(WIDE, (host, turnTo) => {
    const view = mountReforge(host);
    const box = one(host, 'broker-apart');
    const side = one(host, 'broker-side');
    turnTo(SMALL);
    assert.equal(side.parentNode, one(host, 'broker-body'));
    turnTo(PHONE);
    assert.equal(side.parentNode, one(host, 'broker-offers'));
    assert.equal(side.getAttribute('role'), 'listitem');
    turnTo(WIDE);
    assert.equal(side.parentNode, box);
    assert.equal(side.getAttribute('role'), undefined, 'a row of the list no more');
    view.unmount();
  });
});

test('BROKER-PANES a phone turned on its side moves the card beside the rows, and back under its row (mutants: the turn unheard)', () => {
  onScreen(PHONE, (host, turnTo) => {
    const body = document.createElement('div');
    const list = document.createElement('ul');
    host.append(body);
    const panes = createBrokerPanes(body, list);
    panes.repaint(() => {
      for (const className of ['broker-offer', 'broker-offer on']) {
        const row = document.createElement('li');
        row.className = className;
        list.append(row);
      }
      panes.side.append(document.createElement('div'));
      panes.shows('rows', 'second');
    });
    assert.equal(panes.side.parentNode, list);
    turnTo(WIDE);
    assert.equal(panes.side.parentNode, body, 'this window has no box: the card is in it on a wide screen too');
    turnTo(PHONE);
    assert.equal(list.children[2], panes.side);
  });
});

test('BROKER-PANES the Broker and the Wyrd move nothing on a phone\'s press: the card is never scrolled to (mutants: the card brought to the top of the view)', () => {
  const scrolledTo = [];
  const { prototype } = document.body.constructor;
  const before = prototype.scrollIntoView;
  prototype.scrollIntoView = function scrollIntoView() {
    scrolledTo.push(this.className);
  };
  try {
    onScreen(PHONE, (host) => {
      const day = 20000;
      const stock = brokerStock(day);
      const view = mountBrokerWindow(host, {
        stock: () => stock,
        day: () => day,
        now: () => day * BROKER_DAY_MS,
        items: () => [],
        bought: () => [],
        buy: () => ({ ok: false, reason: 'stones' }),
        picture: () => null,
        nameOf: (piece) => piece.name,
      });
      byClass(host, 'broker-offer')[3].onclick();
      assert.equal(one(host, 'broker-card').parentNode.className, 'broker-side');
      view.unmount();
    });
    onScreen(PHONE, (host) => {
      const view = mountWyrdWindow(host, {
        state: () => ({ cakes: 10, wares: [], given: 3, taken: 0 }),
        worn: () => null,
        shut: () => null,
        lastDay: () => '7 November',
        night: () => false,
        itemOf: () => null,
        nameOf: (piece) => piece?.name ?? '?',
        buy: async () => ({ ok: true, text: '' }),
        wear: async () => ({ ok: true, text: '' }),
      });
      const row = byClass(host, 'broker-insig')[0];
      row.onclick();
      assert.equal(one(host, 'broker-card').parentNode.className, 'broker-side');
      view.unmount();
    });
  } finally {
    if (before) prototype.scrollIntoView = before;
    else delete prototype.scrollIntoView;
  }
  assert.deepEqual(scrolledTo, []);
});

test('BROKER-PANES the sheet gives the rows and the card a scroll each, and one column puts the card in the rows\' own', () => {
  assert.match(BROKER_CSS, /\.broker-offers, \.broker-side \{ [^}]*min-height: 0; overflow-y: auto;/);
  assert.match(BROKER_CSS, /@media \(max-width: 720px\) \{[^@]*\.broker-side \{ flex: 0 0 auto; overflow: visible; \}/);
});

test('BROKER-PANES the sheet keeps the window still whatever the box holds: the box\'s height is no part of the window\'s row', () => {
  const start = BROKER_CSS.indexOf(`@media ${CARD_APART_SCREEN} {`);
  assert.ok(start > 0, 'laid only where there is room');
  const apart = BROKER_CSS.slice(start, BROKER_CSS.indexOf('\n}', start));
  assert.match(apart, /grid-template-rows: minmax\(0, 1fr\) auto minmax\(0, 1fr\);/);
  assert.match(apart, /\.card-apart > \.broker-win \{ grid-row: 2; grid-column: 2;/);
  assert.match(apart, /\.card-apart > \.broker-apart \{ grid-row: 2 \/ 4; grid-column: 3;[^}]*max-height: 100%;/);
  assert.match(BROKER_CSS, /\.broker-apart:empty \{ display: none; \}/);
});

test('BROKER-PANES the controller\'s bindings stay where the player scrolled them as a binding is pressed (mutants: the card drawn unheld)', () => {
  openPlusPadBinds();
  try {
    const card = () => one(document.body, 'pbind').children[0];
    const scrolled = card();
    scrolled.scrollTop = 240;
    byClass(scrolled, 'pb-key')[10].onclick(PRESS);
    assert.notEqual(card(), scrolled, 'the card is a new one');
    assert.equal(card().scrollTop, 240);
  } finally {
    closePlusPadBinds();
  }
});

test('BROKER-PANES the Elite Gates\' start panel stays where the player scrolled it as a start is pressed (mutants: the panel drawn unheld)', () => {
  const panel = openEgStartPanel({
    doc: Object.assign(document, { defaultView: globalThis }),
    keys: 3,
    me: 'a',
    members: [{ sub: 'a', name: 'Ana' }],
    starts: { a: [12, 8, 0] },
    mount: () => true,
    unmount: () => {},
    ask: () => {},
    onChoose: () => {},
    onCancel: () => {},
  });
  try {
    one(document.body, 'eg-k-body').scrollTop = 180;
    byClass(document.body, 'eg-k-tile')[1].dispatch('click', PRESS);
    assert.equal(one(document.body, 'eg-k-body').scrollTop, 180);
  } finally {
    panel.close?.();
  }
});

test('BROKER-PANES the tavern\'s food list stays where the player scrolled it as a dish is refused (mutants: the panel drawn unheld)', () => {
  const location = globalThis.location;
  globalThis.location = { search: '?skin=classic' };
  const host = document.createElement('div');
  document.body.append(host);
  const view = mountEnhancedTavern(host, {
    entity: { goldPieces: 0, items: [], survival: {} },
    rows: (id) => [{ text: `row ${id}`, center: true }],
    now: () => 23 * 60,
    mapId: () => 1,
    buildingKey: () => 2,
    buildingName: () => 'The Lamp',
    quality: () => 10,
    climateIndex: () => 232,
    endurance: () => 50,
    onExit: () => {},
  });
  try {
    byClass(host, 'tavern-act').find((button) => button.textContent === 'Food & drink').onclick();
    one(host, 'tavern-menu-list').scrollTop = 150;
    byClass(host, 'tavern-row')[0].onclick();
    assert.equal(one(host, 'tavern-menu-list').scrollTop, 150, 'the list is still open, and where it was');
  } finally {
    view?.unmount?.();
    host.remove();
    if (location === undefined) delete globalThis.location;
    else globalThis.location = location;
  }
});
