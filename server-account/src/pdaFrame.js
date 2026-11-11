// @ts-check
// The PDA's frame: the screens it has, the header each screen wears, the menu that moves between them, and the words a
// refusal is said in. The router (pdaRouter.js) wires each screen to its module; this file knows only their names, so
// a module may draw its screen in the frame without importing the router.
import {
  container,
  text,
  divider,
  select,
  rows,
  button,
  STYLE,
  ACCENT,
  md,
  when,
  line,
  section,
  reply,
} from './pdaUi.js';

/**
 * Every screen, in the menu's order. `staff` screens show to staff alone; `open` screens need no link.
 * @type {ReadonlyArray<{ key: string, label: string, hint: string, staff?: boolean, open?: boolean }>}
 */
export const SCREENS = Object.freeze([
  { key: 'home', label: 'Home', hint: 'Your character at a glance' },
  { key: 'mail', label: 'Mail', hint: 'Letters and the developers’ post' },
  { key: 'friends', label: 'Friends', hint: 'Who is online, and your requests' },
  { key: 'guild', label: 'Guild', hint: 'Members, ranks, the board and invites' },
  { key: 'market', label: 'Market', hint: 'Search, buy and sell from your Stores' },
  { key: 'events', label: 'World events', hint: 'What is coming, and reminders', open: true },
  { key: 'map', label: 'Map', hint: 'Tamriel and the events on it', open: true },
  { key: 'exp', label: 'Expeditions', hint: 'Send your revenants out' },
  { key: 'polls', label: 'Polls', hint: 'Vote on what comes next', open: true },
  { key: 'feedback', label: 'Feedback', hint: 'Ideas, bugs and your reports' },
  { key: 'settings', label: 'Settings', hint: 'Messages, profile, character, unlink' },
  { key: 'staff', label: 'Staff desk', hint: 'Cases, players, polls, feedback', staff: true },
]);
export const SCREEN_KEYS = Object.freeze(SCREENS.map((s) => s.key));
/** A screen's row in the table, or null. */
export const screenOf = (/** @type {string} */ key) => SCREENS.find((s) => s.key === key) ?? null;

/** The words a refusal is said in. A module may pass its own beside these. */
export const REFUSALS = Object.freeze({
  'not-linked': 'Link your DFO account first.',
  'discord-needs-account': 'Register your account in the game first. A guest account cannot be linked.',
  'discord-rate': 'Too many tries. Wait a few minutes, then try again.',
  'bad-code': 'That code is wrong or has expired. Ask the game for a new one.',
  banned: 'Your account is banned.',
  frozen: 'Your account is on hold. Contact the staff.',
  muted: 'You are muted and cannot send that now.',
  'not-staff': 'That is for the staff.',
  'no-character': 'You have no online character yet. Make one in the game.',
  'in-game': 'Finish that in the game. It changes your character.',
  rate: 'Slow down a little, then try again.',
  gone: 'That is no longer there.',
  closed: 'That is closed.',
  down: 'Discord did not answer. Try again in a minute.',
});
/** One refusal in words. @param {string} error @param {Record<string, string>} [own] */
export const refusalText = (error, own = {}) =>
  own[error] ?? /** @type {Record<string, string>} */ (REFUSALS)[error] ?? `That did not work (${line(error, 40)}).`;

/** The line under the header: the character the PDA acts as. @param {any} who */
export function characterLine(who) {
  const c = who?.character;
  if (!c) return who?.player ? `-# ${md(who.name)} · no online character yet` : '-# Not linked';
  const s = c.summary ?? {};
  const bits = [
    s.level ? `Level ${s.level}` : '',
    [s.race, s.className].filter(Boolean).map((x) => md(x, 30)).join(' '),
    s.region ? md(s.region, 40) : '',
  ].filter(Boolean);
  return `-# ${md(c.name, 40)}${bits.length ? ` · ${bits.join(' · ')}` : ''}`;
}

/** The menu at the foot of every screen, the screen shown chosen. @param {string} current @param {any} who */
export function navMenu(current, who) {
  const staff = !!who?.staff;
  return select(
    'pda:nav',
    SCREENS.filter((s) => !s.staff || staff).map((s) => ({
      label: s.label,
      value: s.key,
      description: s.hint,
      default: s.key === current,
    })),
    { placeholder: 'Go to…' },
  );
}

/**
 * A screen in the frame: header, the character line, the body, the actions, the menu.
 * @param {any} who @param {string} key @param {any[]} bodyParts @param {{ actions?: any[], title?: string, accent?: number, nav?: boolean }} [o]
 */
export function frame(who, key, bodyParts, { actions = [], title, accent, nav = true } = {}) {
  const s = screenOf(key);
  return [
    container(
      [
        text(`### ◆ DFO PDA › ${title ?? s?.label ?? 'PDA'}\n${characterLine(who)}`),
        divider(),
        ...bodyParts,
        ...(actions.length ? [divider(), ...rows(actions)] : []),
        ...(nav ? [divider(), navMenu(key, who)] : []),
      ],
      accent ?? (s?.staff ? ACCENT.STAFF : Number(who?.link?.pda_theme) || ACCENT.PDA), // a theme bought with expedition points
    ),
  ];
}

/** The screen an unlinked user meets: what linking is, and the button that takes the code. */
export function linkScreen(/** @type {string} */ why = '') {
  return [
    container([
      text('### ◆ DFO PDA › Link your account'),
      divider(),
      ...(why ? [text(why)] : []),
      text(
        [
          'Link your DFO Online account to use the PDA.',
          '1. In the game, open **Account** and press **Link Discord**.',
          '2. Press **Enter code** below and type the code the game shows.',
          '-# The code works once and lasts ten minutes. You can unlink at any time.',
        ].join('\n'),
      ),
      divider(),
      ...rows([button('Enter code', 'pda:link:code', { style: STYLE.PRIMARY }), button('World events', 'pda:events')]),
    ]),
  ];
}

/** A refusal drawn as its own small screen, with a way back. */
export function refusalScreen(/** @type {any} */ who, /** @type {string} */ words, back = 'home') {
  return frame(who, back, [text(words)], { accent: ACCENT.WARN, actions: [button('Back', `pda:${back}`)] });
}

/** A private answer of a refusal, for a press on a public card (a poll, the Terminal). */
export const refusalNote = (/** @type {string} */ words) =>
  reply([container([text(words)], ACCENT.WARN)]);

/** The Terminal: the pinned card every player opens the PDA from. Its words change with TERMINAL_VERSION. */
export const TERMINAL_VERSION = 1;
export function terminalCard() {
  return [
    container([
      text('## ◆ DFO Online Terminal'),
      text(
        [
          'Your DFO Online PDA, inside Discord. Read and send letters, run your guild, trade from your Stores, send revenants on expeditions, vote in polls and send feedback.',
          '-# Only you see your PDA. Link your account once to begin.',
        ].join('\n'),
      ),
      divider(),
      section(['**Open your PDA**', '-# Everything in one place.'], button('Open PDA', 'open:home', { style: STYLE.PRIMARY })),
      section(['**World events**', '-# What is coming, and when.'], button('Events', 'open:events')),
      section(['**Polls**', '-# Have your say.'], button('Polls', 'open:polls')),
      section(['**Feedback**', '-# Ideas, bugs and balance.'], button('Feedback', 'open:feedback')),
      divider(),
      ...rows([button('Link account', 'open:link', { style: STYLE.SUCCESS })]),
    ]),
  ];
}

/** A short "as of" line for a screen that shows live numbers. */
export const asOf = (/** @type {number} */ nowS) => `-# As of ${when(nowS, 't')}`;
