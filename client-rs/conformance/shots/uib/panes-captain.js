// The Captain page (ui/captainPage.js) in a 640px detail column with plain makers for the menu's kit: level 4 with
// stars to spend, two crowns (one refusing favours), a contract and two log lines. The Rust page is the classic page
// kit's (as the Holdings Stable page is), so the two differ in dress by design; the same model is in the `panes` example.
import { drawCaptainPage } from '/src/ui/captainPage.js';
import { setHoldingsProvider } from '/src/ui/holdingsPages.js';
import { injectEnhancedStyle } from '/src/ui/enhanced/enhancedStyle.js';

export const MODEL = {
  stars: { level: 4, xp: 2500, next: 4000, points: 3, set: 1 },
  crowns: [
    { crown: 'Daggerfall', ruler: 'King Gothryd', standing: 60, notoriety: 0, rank: { rank: 2, at: 50, title: 'Privateer' },
      perks: { yard: 0.1, pay: 0.15, offers: 1, marque: true } },
    { crown: 'Sentinel', ruler: 'Queen Akorithi', standing: -20, notoriety: 90, rank: { rank: 0, at: -Infinity, title: 'Unsworn' }, perks: null },
  ],
  marque: null,
  contracts: [{ title: 'Escort to Wayrest', state: '2 days left', done: false, line: 'Keep the Fair Wind afloat.' }],
  charts: [],
  log: [['Ships sunk', '4'], ['Distance sailed', '212 leagues']],
};

export async function mount() {
  injectEnhancedStyle(document);
  setHoldingsProvider({ captain: { model: () => MODEL, openStars: () => {} } });
  const el = (tag, cls, text) => {
    const n = document.createElement(tag);
    if (cls) n.className = cls;
    if (text != null) n.textContent = text;
    return n;
  };
  const divider = (text) => el('h3', 'px-divider', text);
  const detail = el('div', 'px-detail');
  detail.style.cssText = 'position:absolute;left:30px;top:20px;width:640px';
  document.body.append(detail);
  drawCaptainPage(detail, () => {}, { el, divider });
  await document.fonts?.ready;
}
