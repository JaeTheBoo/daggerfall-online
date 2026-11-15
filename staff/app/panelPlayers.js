// @ts-check
// Players: find an account, and its card. The card is the account's profile, its record and its notes as the service
// answers them, and a row of the things staff do to one account, each a tool with the account already filled in.
import { make, fill, say } from './panelDom.js';
import { answerNode, tableNode, ID_RE } from './panelRender.js';
import { refusalText } from './panelApi.js';
import { toolLink, toolOf, mayUse } from './panelTools.js';
import { recordNode } from './panelReports.js';

/** The tools a card offers, in the order staff reach for them: the path, and the button's words. */
export const CARD_TOOLS = Object.freeze([
  ['/v1/staff/message', 'Message on screen'],
  ['/v1/staff/notes/add', 'Add a note'],
  ['/v1/staff/watch/add', 'Watch'],
  ['/v1/staff/watch/remove', 'Stop watching'],
  ['/v1/staff/freeze', 'Freeze'],
  ['/v1/staff/unfreeze', 'Unfreeze'],
  ['/v1/staff/talk', 'Staff chat'],
  ['/v1/staff/player/devices', 'Devices'],
  ['/v1/staff/player/signout', 'Sign out everywhere'],
  ['/v1/staff/player/rename', 'Rename'],
  ['/v1/staff/trade-hold', 'Hold trades'],
  ['/v1/staff/trade-unhold', 'Release trades'],
  ['/v1/staff/gains', 'Gains'],
  ['/v1/staff/evidence', 'Evidence'],
  ['/v1/staff/item/give', 'Give an item'],
  ['/v1/staff/item/take', 'Take an item'],
]);

/**
 * Find accounts by the start of a name. The address fills the box. It is searched for, or the card of an account id
 * it names is opened, by itself only when `own` says a link of the panel led here. Any other way in waits for a press.
 * @param {{ call: (path: string, body?: object) => Promise<any>, go: (hash: string) => void }} ctx @param {Record<string, string>} query
 * @param {boolean} [own] whether the panel's own link led here
 */
export function playersView(ctx, query, own = false) {
  const out = make('div');
  const said = make('p', { class: 'said' });
  const box = make('input', { class: 'input', type: 'search', value: query.q ?? '', placeholder: 'A name, or an account id', 'aria-label': 'Find a player', autocomplete: 'off', spellcheck: 'false' });
  const load = async (/** @type {string} */ from = '') => {
    const asked = box.value.trim();
    if (ID_RE.test(asked)) return ctx.go(`#/player/${asked}`);
    say(said, 'Asking.');
    const answer = await ctx.call('/v1/staff/players', { q: asked, ...(from ? { from } : {}) });
    if (!answer.ok) return say(said, refusalText(answer), 'bad');
    const { players, next } = answer.data;
    say(said, players.length ? '' : 'Nobody by that name.');
    const table = players.length ? tableNode(players, { open: (row) => `#/player/${row.id ?? row.target}` }) : null;
    return fill(out, table, next ? make('button', { class: 'btn', type: 'button', onclick: () => load(next) }, 'More') : null);
  };
  if (query.q && own) load();
  else if (query.q) say(said, 'Press Find to ask.');
  return make('div', null, make('h1', null, 'Players'),
    make('form', { class: 'row', onsubmit: (/** @type {Event} */ event) => {
      event.preventDefault();
      load();
    } }, make('div', { class: 'grow' }, box), make('button', { class: 'btn primary', type: 'submit' }, 'Find')),
    said, out);
}

/** The profile's tabs, as the service names them (server-account/src/staffPlayers.js). */
export const PROFILE_TABS = Object.freeze(['overview', 'skills', 'equipment', 'inventories', 'market', 'trades', 'economy', 'history']);

/**
 * The profile: the account's summary, and one tab of it at a time. A tab's button carries the count and the level
 * of what staff should look at in it.
 * @param {{ call: (path: string, body?: object) => Promise<any> }} ctx @param {string} target @param {any} opened the profile as first read
 */
export function profileNode(ctx, target, opened) {
  const body = make('div');
  const bar = make('div', { class: 'row' });
  const show = async (/** @type {string} */ tab, /** @type {any} */ data) => {
    for (const button of bar.children) button.setAttribute('aria-pressed', String(button.getAttribute('data-tab') === tab));
    if (data) return fill(body, answerNode(data));
    fill(body, make('p', { class: 'note' }, 'Asking.'));
    const answer = await ctx.call('/v1/staff/player', { target, tab });
    return fill(body, answer.ok ? answerNode(answer.data.data) : make('p', { class: 'said bad' }, refusalText(answer)));
  };
  bar.append(...PROFILE_TABS.map((tab) => {
    const badge = opened.badges?.[tab];
    return make('button', { class: 'btn small', type: 'button', 'data-tab': tab, onclick: () => show(tab, null) }, tab,
      badge?.count ? make('span', { class: `chip ${badge.level ?? ''}`, title: Array.isArray(badge.why) ? badge.why.join(', ') : String(badge.why ?? '') }, String(badge.count)) : null);
  }));
  show(opened.tab ?? opened.first ?? 'overview', opened.data);
  return make('div', null, opened.card ? answerNode(opened.card) : null, make('h3', null, 'Profile tabs'), bar, body);
}

/**
 * One account's card. The profile is an Admin's to read, so it is asked only for a member who may: a Moderator's
 * card is the record and the notes, and asks for nothing the service would write down as refused.
 * @param {{ call: (path: string, body?: object) => Promise<any>, session: () => any }} ctx @param {string} target
 */
export function playerView(ctx, target) {
  const root = make('div');
  if (!ID_RE.test(target)) return fill(root, make('p', { class: 'said bad' }, 'That is not an account id.'));
  const tools = CARD_TOOLS.filter(([path]) => {
    const tool = toolOf(path);
    return tool && mayUse(tool, ctx.session());
  });
  const profileTool = toolOf('/v1/staff/player');
  const reads = !!profileTool && mayUse(profileTool, ctx.session());
  const load = async () => {
    const [profile, record, notes] = await Promise.all([reads ? ctx.call('/v1/staff/player', { target }) : null, ctx.call('/v1/staff/strikes', { target }), ctx.call('/v1/staff/notes', { target })]);
    const name = record.ok ? record.data.record.name : profile?.ok ? (profile.data.card?.name ?? target) : target;
    const chips = profile?.ok ? ['banned', 'muted', 'frozen'].filter((key) => profile.data.card?.[key] === true).map((key) => make('span', { class: 'chip high' }, key)) : [];
    const profileCard = !profile
      ? make('p', { class: 'note' }, 'The profile is for Admins.')
      : profile.ok ? profileNode(ctx, target, profile.data) : make('p', { class: 'said bad' }, refusalText(profile));
    fill(root,
      make('p', null, make('a', { href: '#/players' }, 'Players'), ` / ${name}`),
      make('h1', null, name, ' ', ...chips),
      make('p', { class: 'mono note' }, target),
      make('div', { class: 'card' }, make('div', { class: 'row' },
        make('a', { class: 'btn primary', href: `#/case/${target}` }, 'Mute or ban'),
        make('a', { class: 'btn', href: `#/eyes?sub=${target}` }, 'Eyes'),
        ...tools.map(([path, words]) => make('a', { class: `btn${toolOf(path)?.danger ? ' danger' : ''}`, href: toolLink(path, { target }) }, words)))),
      make('div', { class: 'cols' },
        make('div', null,
          make('div', { class: 'card' }, make('h2', null, 'Profile'), profileCard)),
        make('div', null,
          make('div', { class: 'card' }, make('h2', null, 'Record'), record.ok ? recordNode(record.data.record) : make('p', { class: 'said bad' }, refusalText(record))),
          make('div', { class: 'card' }, make('h2', null, 'Notes'), notes.ok ? (notes.data.notes?.length ? answerNode({ notes: notes.data.notes }) : make('p', { class: 'note' }, 'No notes.')) : make('p', { class: 'said bad' }, refusalText(notes))))));
  };
  load();
  return root;
}
