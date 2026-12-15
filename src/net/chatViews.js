// @ts-check
// THE CHAT'S TABS ARE THE PLAYER'S OWN. A channel (net/chat.js CHAT_TABS) is where a line is said and heard; a tab is a
// view the player makes over the channels: a name, and the kinds of line it shows. One tab, Global, shows every kind
// until the player changes it. Pure and DOM-free: the panel (ui/chatPanel.js) draws what this answers, and the tabs are
// kept on the device (`chatTabs`, `chatTabActive` in systems/uiPrefs.js).
//
// Not a DFU member: Daggerfall Unity has no chat.
import { CHAT_KEEP, CHAT_PEEK, CHAT_FADE_MS, STAFF_TAB_ID, PM_TAB_ID } from './chat.js';
import { textCaught } from './nameFilter.js';
import { t } from '../systems/textManager.js';

/** The kinds of line a tab can show, in the order its options list them: each channel's id, private lines among them,
 *  then 'system' for the lines the game says on every channel (a notice, the server's red line, the Dungeon Master). */
export const CHAT_VIEW_KINDS = Object.freeze(['world', 'region', 'trade', 'lfg', 'guild', 'party', 'local', 'lang', PM_TAB_ID, 'system']);

/** A kind's name, as a tab's options and the channel picker show it. Read when it is shown, in the player's language. */
export function chatKindLabel(kind) {
  switch (kind) {
    case 'world': return t('net.chat.kind.world', 'World');
    case 'region': return t('net.chat.kind.region', 'Region');
    case 'trade': return t('net.chat.kind.trade', 'Trade');
    case 'lfg': return t('net.chat.kind.lfg', 'LFG');
    case 'guild': return t('net.chat.kind.guild', 'Guild');
    case 'party': return t('net.chat.kind.party', 'Party');
    case 'local': return t('net.chat.kind.local', 'Local');
    case 'lang': return t('net.chat.kind.lang', 'Language');
    case PM_TAB_ID: return t('net.chat.kind.pm', 'Private messages');
    case 'system': return t('net.chat.kind.system', 'System messages');
    case STAFF_TAB_ID: return t('net.chat.kind.staff', 'Staff');
    default: return String(kind ?? '');
  }
}

/** The channel the player types in, as the picker beside the field names it: the player a private line goes to, or the
 *  channel's own name. @param {{ id: string, place?: string|null }} channel a log's tab (net/chat.js) */
export const talkLabel = (channel) => (channel.id === PM_TAB_ID && channel.place ? channel.place : chatKindLabel(channel.id));

/** Who a channel reaches, a hover away, with the place a moving channel stands in (the Region's region, the
 *  language's name). @param {{ place?: string|null, hint?: string }} channel a log's tab (net/chat.js) */
export const chatTabTitle = (channel) => (channel.place ? `${channel.place} - ${channel.hint ?? ''}` : (channel.hint ?? ''));

/** The default tab's id. */
export const GLOBAL_VIEW_ID = 'global';
/** The longest name a tab may have, in characters - the bar holds several tabs in a box as narrow as 352 px. */
export const CHAT_VIEW_NAME_MAX = 16;
/** The most tabs a player may keep: past this the bar is a scroll of names nobody reads. */
export const CHAT_VIEWS_MAX = 8;
/** The longest stored id read back; an id is this module's own (`newViewId`), so anything longer is not one. */
const VIEW_ID_MAX = 24;

/** @typedef {{ id: string, name: string, kinds: string[] }} ChatView */

/** The Global tab's own name, in the player's language. */
const globalName = () => t('net.chat.global', 'Global');
/** The tab every player starts with: Global, showing every kind. */
export const globalView = () => ({ id: GLOBAL_VIEW_ID, name: globalName(), kinds: [...CHAT_VIEW_KINDS] });

/** A tab's name as it is kept: runs of white space made one, trimmed, and cut to CHAT_VIEW_NAME_MAX. */
export const cleanViewName = (name) => String(name ?? '').replace(/\s+/g, ' ').trim().slice(0, CHAT_VIEW_NAME_MAX);

/** Why a tab cannot take `name`, or null when it can: a name is human input, filtered as every name in the game is,
 *  though only its maker sees it. */
export function viewNameRefusal(name) {
  const clean = cleanViewName(name);
  if (!clean) return t('net.chat.tabNameEmpty', 'Give the tab a name.');
  const word = textCaught(clean);
  return word ? t('net.chat.tabNameCaught', 'That name reads as "{word}". Pick another.', { word }) : null;
}

/** The kinds a tab shows, as kept: the known ones, in CHAT_VIEW_KINDS's order, each once. */
export const cleanViewKinds = (kinds) => CHAT_VIEW_KINDS.filter((kind) => Array.isArray(kinds) && kinds.includes(kind));

/**
 * The tabs from what the device kept (`getPref('chatTabs')`). Null, never set, is the one Global tab; an empty list is
 * no tabs, which a player who deleted them all chose. A row that cannot be read (no id, a second use of an id, no name)
 * is dropped, and past CHAT_VIEWS_MAX the rest are. The Global tab kept with no name of its own wears its own, read in
 * the player's language now.
 * @param {unknown} stored
 * @returns {ChatView[]}
 */
export function readViews(stored) {
  if (!Array.isArray(stored)) return [globalView()];
  const views = [];
  const ids = new Set();
  for (const row of stored) {
    if (views.length >= CHAT_VIEWS_MAX) break;
    const record = /** @type {any} */ (row);
    const id = typeof record?.id === 'string' ? record.id : '';
    const name = cleanViewName(record?.name) || (id === GLOBAL_VIEW_ID ? globalName() : '');
    if (!id || id.length > VIEW_ID_MAX || ids.has(id) || !name) continue;
    ids.add(id);
    views.push({ id, name, kinds: cleanViewKinds(record.kinds) });
  }
  return views;
}

/** The tabs as the device keeps them: plain rows, nothing else. The Global tab under its own name keeps none, so it
 *  follows the player's language. @param {ChatView[]} views */
export const storedViews = (views) =>
  views.map((view) => ({
    id: view.id,
    name: view.id === GLOBAL_VIEW_ID && view.name === globalName() ? '' : view.name,
    kinds: [...view.kinds],
  }));

/** An id no tab in `views` has: `tab` and the next number past the highest in use. @param {ChatView[]} views */
export function newViewId(views) {
  let highest = 0;
  for (const view of views) {
    const match = /^tab(\d+)$/.exec(view.id);
    if (match) highest = Math.max(highest, Number(match[1]));
  }
  return `tab${highest + 1}`;
}

/** The kind a line is for the tabs: a line the game said on every channel is 'system', any other the channel it was
 *  said on (its `tab`). */
export const lineKind = (line) => (line?.tab == null ? 'system' : String(line.tab));

/**
 * Whether `view` shows `line`. A tab shows the kinds it holds. Three lines show whatever the tab holds:
 * - the Staff thread's, so staff always reach the player;
 * - the player's own lines and the game's replies on `talk`, the channel the player types in, so a command answered
 *   or a line sent never vanishes from the tab in front of them;
 * - a channel's notice (a join, a refusal) on a tab that shows system messages.
 * @param {ChatView} view @param {any} line @param {string|null} talk
 */
export function viewShows(view, line, talk) {
  const kind = lineKind(line);
  if (kind === STAFF_TAB_ID || view.kinds.includes(kind)) return true;
  if (talk != null && kind === talk && (line.mine === true || line.system === true)) return true;
  return line.system === true && view.kinds.includes('system');
}

/**
 * The lines `view` shows, oldest first, at most `keep`: every channel's, each line once (a game notice is the same line
 * on every channel).
 * @param {ReadonlyArray<{ messages: any[] }>} channels the log's tabs (net/chat.js ChatLog.tabs)
 * @param {ChatView|null} view @param {string|null} talk @param {number} [keep]
 */
export function viewLines(channels, view, talk, keep = CHAT_KEEP) {
  if (!view) return [];
  const seen = new Set();
  const lines = [];
  for (const channel of channels) {
    for (const line of channel.messages) {
      if (seen.has(line.seq) || !viewShows(view, line, talk)) continue;
      seen.add(line.seq);
      lines.push(line);
    }
  }
  lines.sort((a, b) => a.seq - b.seq);
  return lines.length > keep ? lines.slice(-keep) : lines;
}

/** The lines of `lines` (oldest first) that arrived after `seenSeq` and were neither the player's own nor quiet (the
 *  join's greeting), newest first. */
export function unreadLines(lines, seenSeq) {
  const unread = [];
  for (let i = lines.length - 1; i >= 0 && lines[i].seq > seenSeq; i--) {
    if (!lines[i].mine && !lines[i].quiet) unread.push(lines[i]);
  }
  return unread;
}

/** How many of `lines` are unread past `seenSeq` (unreadLines), and how many of those name the player. */
export function unreadOf(lines, seenSeq) {
  const unread = unreadLines(lines, seenSeq);
  return { count: unread.length, pings: unread.filter((line) => line.ping).length };
}

/**
 * What stands over the world while the chat is shut: the last `count` lines younger than `fade` of the tab in front and
 * every line that names the player (it is said to them, whichever tab shows it), each with its alpha - 1 through three
 * quarters of the window, then down to 0.
 * @param {any[]} lines the tab in front's lines (viewLines) @param {ReadonlyArray<{ messages: any[] }>} channels
 */
export function viewPeek(lines, channels, now, { count = CHAT_PEEK, fade = CHAT_FADE_MS } = {}) {
  const heard = new Map();
  for (let i = Math.max(0, lines.length - count); i < lines.length; i++) heard.set(lines[i].seq, lines[i]);
  for (const channel of channels) {
    for (let i = Math.max(0, channel.messages.length - count); i < channel.messages.length; i++) {
      const line = channel.messages[i];
      if (line.ping) heard.set(line.seq, line);
    }
  }
  const hold = fade * 0.75;
  const shown = [];
  for (const line of [...heard.values()].sort((a, b) => a.seq - b.seq).slice(-count)) {
    const age = now - line.t;
    if (age >= fade) continue;
    shown.push({ line, alpha: age < hold ? 1 : Math.max(0, 1 - (age - hold) / (fade - hold)) });
  }
  return shown;
}

/** Whether any tab shows `kind` - a channel joined by choice (Trade, LFG) is joined while one does. @param {ChatView[]} views */
export const anyViewShows = (views, kind) => views.some((view) => view.kinds.includes(kind));
