// The online talk screens (crate dfo-ui-social: chat, social, party, companions), run through the JS that owns each
// rule: the chat's size laws, tags and search (net/chat.js), /help's lines, the friends and party words
// (net/social.js, ui/socialPanel.js), the party HUD's words and bars (ui/partyPanel.js) and the companions' rest
// words. Numbers and our own strings only; game text is never recorded.
import { register } from 'node:module';
import { existsSync } from 'node:fs';

if (!existsSync(new URL('../../../src/firstVisitPins.js', import.meta.url))) {
  register(
    'data:text/javascript,' +
      encodeURIComponent(
        `export async function resolve(s, c, next) {
          if (s.endsWith('/firstVisitPins.js')) return { url: 'data:text/javascript,export const FIRST_VISIT_PINS = {};', shortCircuit: true };
          return next(s, c);
        }`,
      ),
  );
}

const IDS = ['', 'a', 'acct-1', 'peer:xyz', 'été', '\u{1F600}x', 'a'.repeat(40)];
const NAMES = ['Ada', 'adamant', 'Bo', 'Player10', 'Player9', 'bob', 'Bob', 'zed'];

export default async function () {
  const chatPanel = await import('../../../src/ui/chatPanel.js');
  const chat = await import('../../../src/net/chat.js');
  const cmds = await import('../../../src/net/chatCommands.js');
  const roster = await import('../../../src/net/roster.js');
  const social = await import('../../../src/net/social.js');
  const socialPanel = await import('../../../src/ui/socialPanel.js');
  const party = await import('../../../src/ui/partyPanel.js');
  const mail = await import('../../../src/net/mail.js');
  const cmp = await import('../../../src/ui/companionRoster.js');
  const tags = IDS.map((id) => [id, chat.tagOf(id)]);
  const queries = ['ada', '  ADA ', '#', `#${chat.tagOf('acct-1').slice(0, 2)}`, 'o', 'x'.repeat(40)];
  const found = [];
  for (const q of queries) for (const n of NAMES) found.push([n, 'acct-1', q, chat.playerFound(n, 'acct-1', q)]);
  const lines = [];
  for (const q of ['ada', '#', 'bo'])
    for (const l of [
      { name: 'Bo', id: 'acct-2', text: 'hi Ada' },
      { name: 'Ada', id: 'acct-1', text: 'yo' },
      { name: '', id: '', text: 'ada', system: true },
    ])
      lines.push([l.name, l.id, l.text, !!l.system, q, chat.lineFound(l, q)]);
  return {
    chat: {
      base: chatPanel.CHAT_WIDTH_BASE,
      scaleMin: chatPanel.CHAT_SCALE_MIN,
      scaleMax: chatPanel.CHAT_SCALE_MAX,
      listMin: chatPanel.CHAT_LIST_MIN,
      listMaxVh: chatPanel.CHAT_LIST_MAX_VH,
      socialW: chatPanel.SOCIAL_PANEL_WIDTH,
      scaleFor: [0, 300, 352, 440, 600, 792, 1000].map((w) => [w, chatPanel.chatScaleFor(w)]),
      fit: [[0, null], [800, null], [839, null], [840, null], [1280, 792], [1200, 352]].map(([v, w]) => [v, w, chatPanel.chatFit(v, w)]),
      tags,
      findQuery: queries.map((q) => [q, chat.findQuery(q)]),
      found,
      lines,
      rosterTitle: [[0, 'Online'], [12, 'Party']].map(([n, l]) => [n, l, roster.rosterTitle(n, l)]),
      tabs: chat.CHAT_TABS.map((t) => [t.id, t.label, t.hint]),
      help: cmds.helpLines(),
      greeting: cmds.CHAT_GREETING_TEXT,
    },
    social: {
      inviteLeft: [-5, 0, 1, 999, 11200, 59999, 60000, 118000, 3600000].map((ms) => [ms, socialPanel.inviteLeftText(ms)]),
      lastOnline: [[true, null, 0], [false, null, 0], [false, 0, 30000], [false, 0, 300000], [false, 0, 7200000], [false, 0, 30 * 3600000], [false, 0, 5 * 86400000], [false, 0, 40 * 86400000], [false, 0, 400 * 86400000], [false, 1000, 0]]
        .map(([on, seen, now]) => [on, seen, now, social.lastOnlineText(on, seen, now)]),
      pose: [
        null,
        { h: 49.5, hm: 60, loc: ' Daggerfall ' },
        { h: 10, hm: 20, loc: '', cl: 12 },
        { h: 0.4, hm: 0.5 },
      ].map((p) => [p, socialPanel.partyPoseText(p)]),
      order: socialPanel
        .friendOrder(NAMES.map((name, i) => ({ name, acct: `a${i % 3}`, online: i % 4 === 1 })))
        .map((r) => [r.name, r.acct, r.online]),
      reply: ['Hello', 'Re: Hello', 'RE: re:Hello', 'x'.repeat(70)].map((s) => [s, mail.replySubject(s)]),
      texts: {
        noFriends: socialPanel.NO_FRIENDS_TEXT,
        noParty: socialPanel.NO_PARTY_TEXT,
        tryAgain: socialPanel.TRY_AGAIN_TEXT,
        noLetters: socialPanel.NO_LETTERS_TEXT,
        signedOut: socialPanel.LETTERS_SIGNED_OUT_TEXT,
        looking: socialPanel.LETTERS_LOOKING_TEXT,
        kept: socialPanel.LETTER_KEPT_NOTE,
        makeLeader: socialPanel.MAKE_LEADER_TEXT,
      },
    },
    party: {
      faceW: party.FACE_BOX_W,
      faceH: party.FACE_BOX_H,
      hpBelow: party.HP_DIGITS_BELOW,
      blank: party.VITALS_BLANK,
      place: [null, {}, { loc: 'Wayrest' }, { in: 1 }, { loc: 'Wayrest', in: 2 }, { loc: '  ', in: 0 }].map((p) => [p, party.placeText(p)]),
      bars: [[1, 3], [5, 0], [90, 60], [-1, 10], [0.005, 1], [NaN, 3]].map(([v, m]) => [v, m, party.barPercent(v, m)]),
      vitals: [[49.5, 60], [-3, 10], [10.4, 20.6]].map(([v, m]) => [v, m, party.vitalsText(v, m)]),
    },
    companions: {
      rest: [[100, 50], [300, 50], [50, 50], [111, 50], [171, 50]].map(([u, n]) => [u, n, cmp.restWords(u, n)]),
    },
  };
}
