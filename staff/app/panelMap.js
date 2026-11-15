// @ts-check
// The region map: where the travellers of one region are, drawn as dots. It is the game's own staff map
// (src/net/staffMap.js) run by the panel, on a link that says hello only with a hidden token of the staff member's
// game account, so nobody in the region sees staff arrive. No game needs to be open.
import { make, fill, say } from './panelDom.js';

// The map runs on the game's own network code, which is most of what the panel would load. It is read only when the
// map is opened, so the sign-in page and every other view load without it.
const mapParts = async () => {
  const [staffMap, account, online] = await Promise.all([import('../../src/net/staffMap.js'), import('../../src/net/accountClient.js'), import('../../src/net/online.js')]);
  return { createStaffMap: staffMap.createStaffMap, accountTokenMinter: account.accountTokenMinter, storedSession: account.storedSession, relay: online.DEFAULT_SERVER };
};

/** What each state of the link means to staff, and the two states of the map's own loading. */
export const MAP_STATES = Object.freeze({
  off: 'Pick a region.',
  hide: 'Hide me is off, so the map link stays closed. Turn Hide me on.',
  open: '',
  connecting: 'Connecting.',
  closed: 'The link is closed. It tries again by itself.',
  error: 'The link could not be opened. Pick the region again.',
  loading: 'Loading the map.',
  failed: 'The map could not be loaded. Reload the page.',
});

/**
 * The box a list of marks fits in, with room around it, never smaller than `least` map pixels a side.
 * @param {{ px: number, py: number }[]} list @param {number} [least]
 */
export function boxOf(list, least = 24) {
  if (!list.length) return { x: 0, y: 0, w: least, h: least };
  const xs = list.map((mark) => mark.px);
  const ys = list.map((mark) => mark.py);
  const w = Math.max(least, Math.max(...xs) - Math.min(...xs) + 6);
  const h = Math.max(least, Math.max(...ys) - Math.min(...ys) + 6);
  return { x: (Math.min(...xs) + Math.max(...xs)) / 2 - w / 2, y: (Math.min(...ys) + Math.max(...ys)) / 2 - h / 2, w, h };
}

const SVG = 'http://www.w3.org/2000/svg';
const shape = (/** @type {string} */ tag, /** @type {Record<string, string|number>} */ attrs, /** @type {string} */ text = '') => {
  const node = document.createElementNS(SVG, tag);
  for (const [name, value] of Object.entries(attrs)) node.setAttribute(name, String(value));
  if (text) node.textContent = text;
  return node;
};

/** Draw the marks into an SVG. @param {Element} svg @param {any[]} list @param {(sub: string) => void} open */
export function drawMarks(svg, list, open) {
  const box = boxOf(list);
  svg.setAttribute('viewBox', `${box.x} ${box.y} ${box.w} ${box.h}`);
  const size = Math.max(box.w, box.h) / 90;
  svg.replaceChildren(
    ...list.flatMap((mark) => {
      const dot = shape('circle', { cx: mark.px, cy: mark.py, r: size, class: mark.road ? 'road' : '' });
      dot.append(shape('title', {}, `${mark.name} (${mark.way}${mark.ageS > 30 ? `, ${mark.ageS} s old` : ''})`));
      if (mark.sub) dot.addEventListener('click', () => open(mark.sub));
      return [dot, shape('text', { x: mark.px + size * 1.4, y: mark.py + size * 0.5, 'font-size': size * 2.2 }, mark.name)];
    }),
  );
}

/**
 * The map view. Answers `{ node, leave }`; `leave` closes the link. `parts` reads the map's code and `reload` loads
 * the page again: a pin stands in for each.
 * @param {{ storage: any, go: (hash: string) => void, hide: (on: boolean) => Promise<boolean>, Session?: any, parts?: typeof mapParts, reload?: () => void }} ctx
 */
export function mapView({ storage, go, hide, Session, parts = mapParts, reload = () => globalThis.location.reload() }) {
  const said = make('p', { class: 'said' }, MAP_STATES.loading);
  const count = make('span', { class: 'note' });
  const svg = shape('svg', { class: 'map', role: 'img', 'aria-label': 'Players in the region' });
  const bar = make('div', { class: 'row' });
  let left = false;
  let close = () => {};
  const start = async () => {
    const { createStaffMap, accountTokenMinter, storedSession, relay } = await parts();
    if (left) return undefined;
    if (!storedSession(storage)) {
      svg.remove();
      return say(said, 'Sign in to the game or the website on this browser as your staff account. The map uses that account\'s hidden link.', 'bad');
    }
    const minter = accountTokenMinter({ fetch: globalThis.fetch.bind(globalThis), storage });
    const hideOn = make('button', { class: 'btn', type: 'button', hidden: true, onclick: async () => {
      if (await hide(true)) map.relink();
    } }, 'Turn Hide me on');
    const map = createStaffMap({
      main: () => ({ url: relay, mintToken: minter }),
      post: (/** @type {any} */ answer) => {
        said.textContent = /** @type {Record<string, string>} */ (MAP_STATES)[answer.state] ?? String(answer.state);
        hideOn.hidden = answer.state !== 'hide';
        count.textContent = answer.state === 'open' ? `${answer.list.length} on the road or in the wild. A player indoors or in a dungeon sends no mark.` : '';
        drawMarks(svg, answer.list, (sub) => go(`#/player/${sub}`));
      },
      ...(Session ? { Session } : {}),
    });
    const pick = make('select', { class: 'input', 'aria-label': 'Region', onchange: (/** @type {any} */ event) => map.pick(event.target.value === '' ? null : Number(event.target.value)) },
      make('option', { value: '' }, 'Pick a region'),
      ...map.regions().map((/** @type {string} */ name, /** @type {number} */ i) => make('option', { value: i }, name)));
    const timer = setInterval(() => map.tick(), 250);
    close = () => {
      clearInterval(timer);
      map.pick(null);
    };
    fill(bar, make('div', { class: 'grow' }, pick), hideOn);
    return say(said, MAP_STATES.off);
  };
  // A browser keeps a module that failed to load as failed for as long as the page stands: opening the map again
  // would ask for nothing. Only the page loaded again reads the code anew, so the view offers that.
  start().catch(() => {
    if (left) return;
    say(said, MAP_STATES.failed, 'bad');
    fill(bar, make('button', { class: 'btn primary', type: 'button', onclick: () => reload() }, 'Reload the page'));
  });
  return {
    node: make('div', null, make('h1', null, 'Map'), bar, said, svg, fill(make('p'), count)),
    leave() {
      left = true;
      close();
    },
  };
}
