// @ts-check
// The song's stage on the HUD: the songbook, opened with the instrument's ninth key, the note lane while a song is
// played, and a word when a song near the player has a part free for the instrument held. Each note falls to the line
// in its key's column and is pressed as it reaches it. The lane is drawn the way the player last played
// (systems/instruments/noteKeys.js): four arrow columns, a square for a plain arrow and a round for Shift with it, or
// eight number columns. The songbook takes the keys while it is open (instrumentPlay.js setInstrumentMenu): the arrows
// move its pick and the right arrow plays it, 1 to 8 choose a row, the ninth key turns the page and the tenth closes it.
import { t } from '../systems/textManager.js';
import { SKILL_NAMES } from '../systems/skills.js';
import { PIXEL_FONT_CSS, PIXEL_TEXT_SHADOW } from './pixelifyFive.js';
import { FRAME_TONES } from './enhanced/enhancedFrame.js';
import { techniqueKeyWord } from './techniqueKeyWord.js';
import {
  NOTE_ACTIONS, SONGBOOK_ACTION, STOP_ACTION, SONGBOOK_KEY, STOP_KEY, setInstrumentMenu, startPerformance, setInstrumentKeyWords,
} from '../systems/instruments/instrumentPlay.js';
import { laneNotes, performanceQuality, performanceEndMs, soloStartMs, joinBar } from '../systems/instruments/performance.js';
import { songOf, songSeconds } from '../systems/instruments/songScores.js';
import { SONG_BUFFS } from '../systems/instruments/songBuffs.js';
import { songsKnown } from '../systems/instruments/songbook.js';
import { NOTES } from '../systems/instruments/instrumentVoices.js';
import { noteLayout, laneColumns, laneOf, ARROW_GLYPHS } from '../systems/instruments/noteKeys.js';

const STYLE_ID = 'song-stage-style';
// the songbook's and the stop's keys as the player has bound them, for every word that names them (a pad's buttons too)
setInstrumentKeyWords(() => ({ book: techniqueKeyWord(SONGBOOK_ACTION), stop: techniqueKeyWord(STOP_ACTION) }));
/** Rows a page of the songbook. */
export const SONGBOOK_ROWS = 8;
/** The lane's height and a column's width, CSS pixels at HUD scale 1: an arrow's column is wider, as it holds two kinds
 *  of mark. */
export const LANE_H = 150;
export const COLUMN_W = 26;
export const ARROW_COLUMN_W = 36;

export const SONG_STAGE_CSS = `
.song-stage { position: fixed; left: 50%; bottom: calc(118px + env(safe-area-inset-bottom, 0px)); z-index: 6; pointer-events: none;
  transform: translateX(-50%) scale(var(--hud-scale, 1)); transform-origin: center bottom; ${PIXEL_FONT_CSS}
  color: #e9e4d9; text-shadow: ${PIXEL_TEXT_SHADOW}; }
.song-panel { box-sizing: border-box; width: min(300px, calc((100vw - 32px) / var(--hud-scale, 1))); padding: 7px 10px 8px;
  background: rgba(20,16,12,0.82); border: 2px solid ${FRAME_TONES.brassLo}; }
.song-panel[hidden], .song-lane-wrap[hidden], .song-word[hidden] { display: none; }
.song-title { font-size: 11px; letter-spacing: 0.16em; text-transform: uppercase; color: ${FRAME_TONES.brassHi}; margin-bottom: 4px; }
.song-row { display: flex; flex-wrap: wrap; column-gap: 8px; align-items: baseline; padding: 3px 0; border-top: 1px solid rgba(163,152,128,0.22); pointer-events: auto; cursor: pointer; }
.song-row.picked { background: rgba(243,207,134,0.16); outline: 1px solid rgba(243,207,134,0.55); }
.song-row:first-of-type { border-top: 0; }
.song-row kbd { flex: none; min-width: 16px; font: inherit; font-size: 12px; color: #f3cf86; }
.song-row .name { flex: 1 1 auto; min-width: 0; font-size: 14px; color: #fff; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.song-row .what { flex: 1 0 100%; padding-left: 24px; font-size: 11px; color: #b7ae97; }   /* under the title: beside it, the buff's words left the title a few letters */
.song-row.join .name { color: #9fe8b4; }
.song-foot { font-size: 11px; color: #9a9486; margin-top: 4px; }
.song-lane-wrap { display: flex; flex-direction: column; align-items: center; gap: 4px; }
.song-head { font-size: 12px; color: #f3cf86; white-space: nowrap; }
.song-lane { position: relative; height: ${LANE_H}px; display: flex; overflow: hidden; background: rgba(12,10,8,0.55); border: 1px solid rgba(163,152,128,0.5); }
.song-keys { display: flex; padding: 0 1px; }
.song-keys > span { width: var(--song-col-w, ${COLUMN_W}px); text-align: center; font-size: 11px; color: #c9c0a8; }
.song-col { position: relative; box-sizing: border-box; width: var(--song-col-w, ${COLUMN_W}px); border-left: 1px solid rgba(163,152,128,0.18); }
.song-col[hidden], .song-keys > span[hidden] { display: none; }
.song-col:first-child { border-left: 0; }
.song-col.hit { background: rgba(243,207,134,0.22); }
.song-col.great { background: rgba(159,232,180,0.28); }
.song-line { position: absolute; left: 0; right: 0; bottom: 10px; height: 2px; background: #f3cf86; opacity: 0.8; }
.song-note { position: absolute; left: 4px; right: 4px; min-height: 8px; border-radius: 2px; background: #e9e4d9; will-change: transform; }
.song-note.round { left: 50%; right: auto; width: 16px; min-height: 16px; margin-left: -8px; border-radius: 8px; background: #a9d4f0; box-shadow: inset 0 0 0 2px rgba(20,16,12,0.45); }
.song-note.square { box-shadow: inset 0 0 0 1px rgba(20,16,12,0.45); }
.song-note.m2 { background: #9fe8b4; }
.song-note.m1 { background: #f3cf86; }
.song-note.m-1 { background: #8a3d32; opacity: 0.6; }
.song-bar { width: 100%; height: 3px; background: rgba(255,255,255,0.12); }
.song-bar > i { display: block; height: 100%; background: #f3cf86; }
.song-word { font-size: 13px; padding: 4px 8px; background: rgba(20,16,12,0.7); white-space: nowrap; }
.song-legend { font-size: 10px; color: #9a9486; white-space: nowrap; }
.song-legend b { display: inline-block; width: 8px; height: 8px; margin: 0 3px 0 6px; vertical-align: -1px; background: #e9e4d9; }
.song-legend b.round { border-radius: 4px; background: #a9d4f0; }
@media (prefers-reduced-motion: reduce) { .song-col.hit, .song-col.great { background: none; } }
`;

/** A song's buff in words: its skills and its comforts. */
export function songBuffWords(/** @type {string} */ key) {
  const b = /** @type {any} */ (SONG_BUFFS)[key];
  if (!b) return '';
  const out = Object.entries(b.skills ?? {}).map(([id, plus]) => `${SKILL_NAMES[Number(id)]} +${plus}`);
  if (b.fatigueLess) out.push(t('song.buff.fatigue', 'Tire {n}% slower', { n: b.fatigueLess }));
  if (b.fallLess) out.push(t('song.buff.fall', 'Falls hurt {n}% less', { n: b.fallLess }));
  if (b.coldDegrees) out.push(t('song.buff.cold', 'Cold felt less'));
  if (b.heatDegrees) out.push(t('song.buff.heat', 'Heat felt less'));
  if (b.dry) out.push(t('song.buff.dry', 'Rain soaks less'));
  if (b.warmth) out.push(t('song.buff.warmth', 'Warmer'));
  if (b.weightMult) out.push(t('song.buff.carry', 'Carry {n}% more', { n: Math.round(b.weightMult * 100) }));
  return out.join(', ');
}

/** A part's name, in the player's language. */
export const partName = (/** @type {string} */ part) =>
  ({
    lute: t('instruments.part.lute', 'Lute'),
    flute: t('instruments.part.flute', 'Flute'),
    recorder: t('instruments.part.recorder', 'Recorder'),
    tambourine: t('instruments.part.tambourine', 'Tambourine'),
  })[part] ?? part;

/**
 * The songbook's rows for an instrument of kind `kind`: each song near with its part free first, then every song known.
 * Each row `{ join, key, title, what, start(nowMs) }`, `start` answering whether the song began. Pure but for `start`.
 * @param {{ kind: string, joinable: Array<{ song: string, startMs: number, fromBar: number }>, known: any[] }} o
 */
export function songbookRows({ kind, joinable, known }) {
  const rows = [];
  for (const j of joinable.slice(0, 3)) {
    const song = songOf(j.song);
    if (!song) continue;
    rows.push({
      join: true, key: song.key,
      title: t('song.book.join', 'Join {song}', { song: song.title }),
      what: partName(kind),
      // the bar it comes in at is the one the lane can still show whole when the row is chosen, not when the book opened
      start: (/** @type {number} */ nowMs) => {
        const bar = joinBar(song, j.startMs, nowMs);
        return bar >= 0 && startPerformance(song.key, j.startMs, bar);
      },
    });
  }
  for (const song of known) {
    rows.push({
      join: false, key: song.key, title: song.title, what: songBuffWords(song.key),
      start: (/** @type {number} */ nowMs) => startPerformance(song.key, soloStartMs(nowMs)),
    });
  }
  return rows;
}

/**
 * The stage, built on `doc`. `frame(o)` each frame: `perf` the song played (or null), `nowMs` the shared clock, `kind`
 * the instrument up (or null), `joinable` the songs near with a part free (liveMusic.js joinableSongs).
 * @param {{ doc?: Document, now?: () => number }} [o]
 */
export function createSongStage({ doc = globalThis.document, now = () => Date.now() } = {}) {
  if (!doc?.body) return null;
  if (!doc.getElementById(STYLE_ID)) {
    const sheet = doc.createElement('style');
    sheet.id = STYLE_ID;
    sheet.textContent = SONG_STAGE_CSS;
    (doc.head ?? doc.body).append(sheet);
  }
  const make = (/** @type {string} */ tag, /** @type {string} */ cls, /** @type {any} */ parent = null) => {
    const n = doc.createElement(tag);
    n.className = cls;
    parent?.append(n);
    return n;
  };
  const root = make('div', 'song-stage', doc.body);
  const panel = make('div', 'song-panel', root);
  panel.hidden = true;
  const word = make('div', 'song-word', root);
  word.hidden = true;
  const laneWrap = make('div', 'song-lane-wrap', root);
  laneWrap.hidden = true;
  const head = make('div', 'song-head', laneWrap);
  const bar = make('div', 'song-bar', laneWrap);
  const barFill = make('i', '', bar);
  const lane = make('div', 'song-lane', laneWrap);
  // as many columns as the widest way has; the arrows' way shows its first four
  const cols = Array.from({ length: NOTES }, () => make('div', 'song-col', lane));
  make('div', 'song-line', lane);
  const keyRow = make('div', 'song-keys', laneWrap);
  const keys = Array.from({ length: NOTES }, () => make('span', '', keyRow));
  const legend = make('div', 'song-legend', laneWrap);
  /** @type {HTMLElement[]} */
  const pool = [];

  let open = false,
    page = 0,
    pick = 0,
    layoutDrawn = '',
    /** @type {any[]} */ rows = [],
    kindNow = /** @type {string | null} */ (null),
    joinNow = /** @type {any[]} */ ([]);

  /** The lane's columns, keys and legend for the way the player plays: drawn again only when that way changes. */
  function drawLayout(/** @type {string} */ layout) {
    if (layout === layoutDrawn) return;
    layoutDrawn = layout;
    const n = laneColumns(layout);
    lane.style.setProperty?.('--song-col-w', `${layout === 'arrows' ? ARROW_COLUMN_W : COLUMN_W}px`);
    keyRow.style.setProperty?.('--song-col-w', `${layout === 'arrows' ? ARROW_COLUMN_W : COLUMN_W}px`);
    cols.forEach((col, i) => (col.hidden = i >= n));
    keys.forEach((k, i) => (k.hidden = i >= n));
    legend.replaceChildren();
    if (layout !== 'arrows') return;
    const mark = (/** @type {string} */ shape, /** @type {string} */ words) => {
      make('b', shape, legend);
      make('span', '', legend).textContent = words;
    };
    mark('square', t('song.lane.plain', 'Arrow'));
    mark('round', t('song.lane.shift', 'Shift + arrow'));
  }
  /** The words under a column: an arrow, or a number key as bound. */
  function keyWordOf(/** @type {number} */ i, /** @type {string} */ layout) {
    return layout === 'arrows' ? ARROW_GLYPHS[i] : techniqueKeyWord(NOTE_ACTIONS[i]);
  }

  function drawPanel() {
    panel.replaceChildren();
    const pages = Math.max(1, Math.ceil(rows.length / SONGBOOK_ROWS));
    make('div', 'song-title', panel).textContent =
      pages > 1 ? t('song.book.titlePage', 'Songbook {n} of {of}', { n: page + 1, of: pages }) : t('song.book.title', 'Songbook');
    rows.slice(page * SONGBOOK_ROWS, (page + 1) * SONGBOOK_ROWS).forEach((entry, i) => {
      const row = make('div', `song-row${entry.join ? ' join' : ''}${i === pick ? ' picked' : ''}`, panel);
      make('kbd', '', row).textContent = techniqueKeyWord(NOTE_ACTIONS[i]);
      make('span', 'name', row).textContent = entry.title;
      make('span', 'what', row).textContent = entry.what;
      row.addEventListener('click', () => choose(i));
    });
    make('div', 'song-foot', panel).textContent = t('song.book.foot2', '{up}{down} pick, {go} plays. {next} next page. {close} closes.', {
      up: ARROW_GLYPHS[2],
      down: ARROW_GLYPHS[1],
      go: ARROW_GLYPHS[3],
      next: techniqueKeyWord(SONGBOOK_ACTION),
      close: techniqueKeyWord(STOP_ACTION),
    });
  }
  /** The rows on the page now. */
  const onPage = () => Math.max(0, Math.min(SONGBOOK_ROWS, rows.length - page * SONGBOOK_ROWS));
  function show(on) {
    open = on;
    panel.hidden = !on;
    if (on) {
      page = 0;
      pick = 0;
      rows = songbookRows({ kind: kindNow ?? '', joinable: joinNow, known: songsKnown() });
      drawPanel();
    }
  }
  function choose(/** @type {number} */ i) {
    const entry = rows[page * SONGBOOK_ROWS + i];
    if (!entry) return true;
    entry.start(now());
    show(false);
    return true;
  }
  setInstrumentMenu({
    open: () => open,
    nav(dir) {
      if (!open) return false;
      if (dir === 'choose') return choose(pick);
      if (dir === 'up' || dir === 'down') {
        // the pick walks the whole book, onto the next page past a page's last row and back past its first
        const total = rows.length;
        if (total) {
          const at = (page * SONGBOOK_ROWS + pick + (dir === 'up' ? total - 1 : 1)) % total;
          page = Math.floor(at / SONGBOOK_ROWS);
          pick = at % SONGBOOK_ROWS;
        }
      } else if (dir === 'back' && page > 0) {
        page--;
        pick = 0;
      } else if (dir === 'back') {
        show(false);   // back from the first page closes the book
        return true;
      } else return false;
      drawPanel();
      return true;
    },
    key(n) {
      if (!open) {
        if (n === SONGBOOK_KEY && kindNow) show(true);
        return n === SONGBOOK_KEY;
      }
      if (n === STOP_KEY) show(false);
      else if (n === SONGBOOK_KEY) {
        const pages = Math.ceil(rows.length / SONGBOOK_ROWS);
        if (pages > 1 && page + 1 < pages) {
          page++;
          pick = 0;
          drawPanel();
        } else show(false);
      } else choose(n - 1);
      return true;
    },
  });

  return {
    /** @param {{ perf: any, nowMs: number, kind: string | null, joinable: any[] }} o */
    frame({ perf, nowMs, kind, joinable }) {
      kindNow = kind;
      joinNow = joinable;
      if (!kind && open) show(false);
      if (perf && open) show(false);
      // the join word: a song near with my part free, and no song of mine
      const j = !perf && !open && kind ? joinable[0] : null;
      word.hidden = !j;
      if (j) {
        const txt = t('song.join.word', '{song} is playing. Press {key} to join.', {
          song: songOf(j.song)?.title ?? '',
          key: techniqueKeyWord(SONGBOOK_ACTION),
        });
        if (word.textContent !== txt) word.textContent = txt;
      }
      laneWrap.hidden = !perf;
      if (!perf) return;
      const layout = noteLayout();
      drawLayout(layout);
      keys.forEach((k, i) => {
        if (i >= laneColumns(layout)) return;
        const word = keyWordOf(i, layout);
        if (k.textContent !== word) k.textContent = word;
      });
      const toStart = (perf.startMs - nowMs) / 1000;
      const left = Math.max(0, (performanceEndMs(perf) - nowMs) / 1000);
      const heading =
        toStart > 0
          ? t('song.lane.soon', '{song} - {part}. Starts in {n}.', { song: perf.song.title, part: partName(perf.part), n: Math.ceil(toStart) })
          : t('song.lane.playing', '{song} - {part} - {q}%', {
              song: perf.song.title, part: partName(perf.part), q: Math.round(performanceQuality(perf) * 100),
            });
      if (head.textContent !== heading) head.textContent = heading;
      const width = `${Math.round(100 * Math.max(0, Math.min(1, 1 - left / songSeconds(perf.song))))}%`;
      if (barFill.style.width !== width) barFill.style.width = width;
      const notes = laneNotes(perf, nowMs);
      while (pool.length < notes.length) pool.push(make('div', 'song-note', null));
      const travel = LANE_H - 10;
      notes.forEach((n, i) => {
        const node = pool[i];
        const where = laneOf(n.key, layout);
        const col = cols[where.column];
        if (node.parentNode !== col) col.append(node);
        const tall = Math.max(where.shape === 'round' ? 16 : 8, n.held * travel * 0.9);
        node.className = `song-note ${where.shape} m${n.mark}`;
        node.style.height = `${tall.toFixed(0)}px`;
        node.style.transform = `translateY(${(n.down * travel - tall).toFixed(1)}px)`;
      });
      for (let i = notes.length; i < pool.length; i++) pool[i].remove();
      const hit = perf.lastHit;
      const fresh = hit && nowMs - hit.at < 140;
      const hitColumn = fresh ? laneOf(hit.key, layout).column : -1;
      cols.forEach((col, i) => {
        const cls = i === hitColumn ? `song-col ${hit.mark === 2 ? 'great' : 'hit'}` : 'song-col';
        if (col.className !== cls) col.className = cls;
      });
    },
    get open() {
      return open;
    },
    dispose() {
      setInstrumentMenu(null);
      root.remove();
    },
  };
}
