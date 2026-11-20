// The guild window's Ranks page, the guildmaster's (names editable, the grid ticked), from the same fake book as
// test/net/guild/guildranks_window.test.js. Only the page's own column is shown (`?all` shows the whole window): the
// window's chrome is socialPanel.js's, not this page's. The same view is built in dfo-ui-panes' `panes` example.
import { GUILD_RANK_NAMES, guildPowersOf } from '/src/net/guild/guildLaw.js';
import { GuildBook } from '/src/net/guild/guildBook.js';
import { setArmsDoor, _resetArmsBook } from '/src/net/guild/guildArmsBook.js';
import { createSocialPanel } from '/src/ui/socialPanel.js';
import { SocialState } from '/src/net/social.js';
import { injectEnhancedStyle, injectEnhancedFonts } from '/src/ui/enhanced/enhancedStyle.js';

const powers = Object.fromEntries(Object.entries(guildPowersOf(null, 4)).map(([p, r]) => [p, [...r]]));
const guild = {
  id: 'g0123456789', name: 'The Hand', tag: 'HND', ranks: [...GUILD_RANK_NAMES], treasury: 30_000, foundedAt: 1_790_000_000,
  rank: 0, marks: 5_000,
  members: [
    { member: 'm1', name: 'Aldric', rank: 0, joinedAt: 1, you: true },
    { member: 'm2', name: 'Mara', rank: 3, joinedAt: 2, you: false },
  ],
  invites: [], ledger: [], hall: null, heraldry: null, powers,
  vault: { used: 1, max: 50, me: { level: 'withdraw', limit: 0, granted: false, taken: 0 } }, logo: null, logoReview: null,
};

export async function mount(params) {
  injectEnhancedStyle(document); // the Plus kit and its faces, as the game lays them at boot
  injectEnhancedFonts(document);
  document.body.style.background = '#000';
  const door = {
    mine: async () => ({ ok: true, data: { guild } }),
    invites: async () => ({ ok: true, data: { invites: [], requests: [] } }),
  };
  _resetArmsBook();
  setArmsDoor(door);
  const book = new GuildBook({
    door, character: () => 'rabc', wallet: () => ({ gold: () => 0, pay() {}, credit() {} }),
    pack: { items: () => [], reach: () => true }, realm: { act: async ({ call }) => call(7) },
  });
  const panel = createSocialPanel({ social: new SocialState({ acct: 'a' }), guild: book, doc: document, win: window, overlay: () => false, touch: false });
  panel.openGuild('ranks');
  for (let i = 0; i < 6; i++) {
    await new Promise((r) => setTimeout(r, 10));
    panel.render();
  }
  if (!('all' in (params ?? {}))) {
    const s = document.createElement('style');
    s.textContent = '.dfsocial, .dfsocial * { visibility: hidden; } .dfguild-main, .dfguild-main * { visibility: visible; }';
    document.head.append(s);
  }
  const main = document.querySelector('.dfguild-main');
  // ?grid: the column scrolled so the permission grid's card stands at its top
  if ('grid' in (params ?? {})) main?.querySelectorAll('.dfguild-card')[1]?.scrollIntoView({ block: 'start' });
  const r = main?.getBoundingClientRect();
  console.error(`dfguild-main ${r?.x} ${r?.y} ${r?.width} ${r?.height} scroll ${main?.scrollHeight}`);
  await document.fonts?.ready;
}
