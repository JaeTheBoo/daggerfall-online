// The event board standing at the left edge with one news (a star begun, with a line) and two rows, in the Plus dress:
// the Plus sheet and fonts (desk-plus.js), the board's own sheet and the kit's rules cut to it. The plate is built
// with the classes ui/eventBoard.js's build/drawNews/drawRows give it, so no world source is needed.
import { EVENT_BOARD_CSS, isEventBoardSelector } from '/src/ui/eventBoard.js';
import { frameCss, scopeRules } from '/src/ui/enhanced/enhancedFrame.js';
import { plusHost } from './desk-plus.js';

const el = (cls, text = '') => {
  const n = document.createElement('div');
  n.className = cls;
  if (text) n.textContent = text;
  return n;
};

export async function mount() {
  plusHost();
  document.body.style.background = '#2a2f24';
  for (const css of [EVENT_BOARD_CSS, scopeRules(frameCss(), isEventBoardSelector)]) {
    const st = document.createElement('style');
    st.textContent = css;
    document.head.append(st);
  }
  const root = el('evhud');
  root.style.top = '240px';
  const board = el('evboard');
  const news = el('evnews ev-star live');
  const top = el('evnews-top');
  top.append(el('evnews-title', 'Fallen star near Wayrest'), el('evnews-clock', '12:04 left'));
  const notes = el('evnews-notes');
  notes.append(el('evnews-note', 'The star still burns. Its guardians wake.'));
  news.append(el('evnews-kind', 'Starfall · Under way'), top, el('evnews-where', '4.2 km NE · Wayrest'), el('evnews-detail'), notes);
  const newsBox = el('evboard-news');
  newsBox.append(news);
  const rows = el('evboard-rows');
  for (const [kind, title, clock, live, where, detail] of [
    ['gate', "Dagon's Breach", 'in 4:30', false, '12 km W · Daggerfall', ''],
    ['raid', 'Orc raid on Sentinel', '9:12 left', true, '31 km S · Sentinel', 'Raiders: 14/40'],
  ]) {
    const row = el(`evrow ev-${kind}${live ? ' live' : ''}`);
    const t = el('evrow-top');
    t.append(el('evrow-title', title), el('evrow-clock', clock));
    row.append(t, el('evrow-where', where), el('evrow-detail', detail));
    rows.append(row);
  }
  board.append(el('evboard-title', 'World Events'), newsBox, rows, el('evboard-more', '1 more in Timers'));
  root.append(board);
  document.body.append(root);
  await document.fonts?.ready;
}
