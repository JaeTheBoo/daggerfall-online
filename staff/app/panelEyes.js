// @ts-check
// Eyes: watch the game through one player's camera. The game runs in a frame of this page, or in a tab this page
// opened, with the bridge on; the panel tells its staff hook whom to follow, and mints each room's follow token on
// the staff session. The player and everyone near them see nothing.
import { make, say } from './panelDom.js';
import { ID_RE } from './panelRender.js';

/** The staff hook's version this panel knows (src/net/staffHook.js STAFF_HOOK_VERSION). */
export const HOOK_VERSION = 1;
/** How often a game page that has not answered is asked for its hook, ms. */
export const HOOK_ASK_MS = 3000;
/** Where the game is, from the panel's folder. */
export const GAME_URL = '../play/?staff=1';

/**
 * The eyes view. `sub` is the account the address names. Where a link of the panel itself led here (`own`), that
 * account is followed as soon as a game page answers. Any other way in shows the account and waits for Follow to
 * be pressed, so an address alone mints no follow token. Answers `{ node, leave }`.
 * @param {{ bridge: any, hide: (on: boolean) => Promise<boolean>, hidden: () => Promise<boolean|null> }} ctx @param {{ sub?: string }} query
 * @param {boolean} [own] whether the panel's own link led here
 */
export function eyesView({ bridge, hide, hidden }, query, own = false) {
  const said = make('p', { class: 'said', role: 'status' });
  if (!bridge) return { node: make('div', null, make('h1', null, 'Eyes'), make('p', { class: 'said bad' }, 'This browser has no channel between the panel and the game.')), leave() {} };
  const named = ID_RE.test(String(query.sub ?? '')) ? String(query.sub) : '';
  let want = own ? named : '';
  /** The game pages whose hook has answered. A page that loads again is a new game: it is asked, and told, again. */
  const ready = /** @type {Set<string>} */ (new Set());
  const target = make('input', { class: 'input mono', value: named, placeholder: 'Account id', 'aria-label': 'Account id to follow', spellcheck: 'false' });
  const follow = () => {
    if (!ID_RE.test(target.value.trim())) return say(said, 'That is not an account id.', 'bad');
    want = target.value.trim();
    if (!ready.size) return say(said, 'Waiting for the game to load. The follow starts when it answers.');
    for (const tab of ready) bridge.send({ dfoStaff: 'follow', sub: want }, tab);
    return say(said, 'Following. Their camera shows once the hub says where they are.', 'good');
  };
  const frame = make('iframe', { class: 'eyes', src: GAME_URL, title: 'The game, followed', allow: 'fullscreen; autoplay' });
  /** The game pages this view asked for: its frame, and any tab it opened. It speaks to these and no other. */
  const mine = new Set([bridge.frame(frame)]);
  const toMine = (/** @type {object} */ word) => {
    for (const tab of mine) bridge.send(word, tab);
  };
  const off = [
    bridge.on('bridge', (/** @type {any} */ word, /** @type {string} */ tab) => {
      if (!mine.has(tab)) return;
      ready.delete(tab);
      if (word.on) bridge.send({ dfoStaff: 'hook?' }, tab);
    }),
    bridge.on('hook', (/** @type {any} */ word, /** @type {string} */ tab) => {
      if (!mine.has(tab)) return undefined;
      if (word.v !== HOOK_VERSION) {
        ready.delete(tab);
        return say(said, `This game build's staff hook is version ${word.v}; the panel knows version ${HOOK_VERSION}. Update the panel.`, 'bad');
      }
      ready.add(tab);
      if (want) {
        bridge.send({ dfoStaff: 'follow', sub: want }, tab);
        return say(said, 'Following. Their camera shows once the hub says where they are.', 'good');
      }
      return say(said, named ? 'The game is ready. Press Follow to watch this player.' : 'The game is ready. Enter an account id, or pick Eyes on a player\'s card.');
    }),
    bridge.on('act', (/** @type {any} */ word, /** @type {string} */ tab) => {
      if (mine.has(tab) && word.act === 'follow' && ID_RE.test(String(word.sub))) target.value = word.sub;
    }),
  ];
  const hideButton = make('button', { class: 'btn', type: 'button' }, 'Hide me');
  const drawHide = async () => {
    const on = await hidden();
    hideButton.textContent = on ? 'Show myself' : 'Hide me';
    hideButton.onclick = async () => {
      if (await hide(!on)) bridge.send({ dfoStaff: 'relink' });
      drawHide();
    };
  };
  drawHide();
  say(said, 'Loading the game. It needs its game files on this browser, as any play does.');
  // the game's hook answers only once its world is up, so each page is asked until it does
  const ask = () => {
    for (const tab of mine) if (!ready.has(tab)) bridge.send({ dfoStaff: 'hook?' }, tab);
  };
  const asking = setInterval(ask, HOOK_ASK_MS);
  ask();
  return {
    node: make('div', null,
      make('h1', null, 'Eyes'),
      make('div', { class: 'row' },
        make('div', { class: 'grow' }, target),
        make('button', { class: 'btn primary', type: 'button', onclick: follow }, 'Follow'),
        make('button', { class: 'btn', type: 'button', onclick: () => {
          want = '';
          toMine({ dfoStaff: 'unlock' });
          say(said, 'Let go.');
        } }, 'Let go'),
        hideButton,
        make('button', { class: 'btn', type: 'button', onclick: () => {
          const tab = bridge.open(GAME_URL);
          if (tab) mine.add(tab);
          else say(said, 'The browser did not open a tab. Allow pop-ups for this site.', 'bad');
        } }, 'Open the game in a tab')),
      said, frame),
    leave() {
      clearInterval(asking);
      for (const stop of off) stop();
      toMine({ dfoStaff: 'unlock' });
      for (const tab of mine) if (tab.startsWith('frame-')) bridge.drop(tab);
    },
  };
}
