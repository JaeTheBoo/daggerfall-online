// @ts-check
// The Music pane: every song the game has and where it plays it, the player's own songs, and the game's moments. The
// player gives any song tag sets to play in, takes a game song out of a place, plays a song of theirs in place of a
// game song, or adds songs of their own. It is all kept in this browser and heard at once. It wears the Replacements
// pane's look: tabs on top, a tab's list on the left, the picked song or moment on the right.

import { t } from '../systems/textManager.js';
import { music } from '../systems/music.js';
import { MUSIC_EXTENSIONS } from '../systems/musicReplacement.js';
import {
  LOOP_TIMES_DEFAULT,
  LOOP_TIMES_MAX,
  OWN_SONG_MAX_BYTES,
  OWN_SONG_PREFIX,
  SONG_TAG_SETS_MAX,
  addOwnSong,
  onPlayerMusicChange,
  readPlayerMusic,
  removeOwnSong,
  resetPlayerMusic,
  resetSong,
  setPlaceWithheld,
  setSongLoop,
  setSongReplacement,
  setSongTags,
} from '../systems/song/playerMusicStore.js';
import { GAME_SONGS, gamePlacesOfSong, gameSongsOfMoment, momentsOfSong, regionNamed } from '../systems/song/musicCatalog.js';
import { MOMENT_SONGS, madeMomentSongs } from '../systems/song/musicMoments.js';
import { INTRO_MOMENT } from '../systems/song/playerMusicRows.js';
import {
  CLIMATE_TAGS,
  ENEMY_TAGS,
  MODE_TAGS,
  MUSIC_TAG_LEVELS,
  SPECIAL_TAGS,
  TIME_TAGS,
  TYPE_TAGS,
  WEATHER_TAGS,
  normaliseTags,
  tagsKey,
} from '../systems/song/musicTags.js';
import { REGION_NAMES } from '../formats/mapsTables.js';
import { tuneName, tuneOfSong } from '../systems/musicBox.js';
import { injectReplacementsStyle } from './replacementsPane.js';
import { levelWord, momentWord, tagSetWords, valueWord } from './musicWords.js';

/** @typedef {import('../systems/song/playerMusicStore.js').PlayerMusic} PlayerMusic */
/** @typedef {import('../systems/song/playerMusicStore.js').OwnSong} OwnSong */
/** @typedef {import('../systems/song/musicTags.js').MusicTags} MusicTags */
/** A song a field offers: its name in play and the words the field suggests, no two alike.
 *  @typedef {{ song: string, words: string }} SongChoice */
/** A tag set being made: its song, the values picked at each button level, and the regions and places typed.
 *  @typedef {{ song: string, picked: Record<string, string[]>, regions: string, locations: string }} TagDraft */

/** The pane's tabs: the game's songs, the player's own, and the game's moments. */
const MUSIC_TABS = Object.freeze(['songs', 'own', 'moments']);
/** The tabs' words, each one literal call so the catalog of strings reads them off the source. */
const TAB_TITLES = Object.freeze({
  songs: () => t('menu.music.tab.songs', 'Game songs'),
  own: () => t('menu.music.tab.own', 'Your songs'),
  moments: () => t('menu.music.tab.moments', 'Moments'),
});
/** The levels the tag editor offers as buttons, each with its values; a region and a location are typed. */
const BUTTON_LEVELS = Object.freeze({
  weather: WEATHER_TAGS,
  time: TIME_TAGS,
  climate: CLIMATE_TAGS,
  type: TYPE_TAGS,
  enemies: ENEMY_TAGS,
  mode: MODE_TAGS,
});
/** What separates typed names. */
const NAME_SEPARATOR = ',';
/** Bytes in a megabyte, for the largest song file's words. */
const MEGABYTE = 1024 * 1024;
/** The region names the region field suggests. */
const REGION_LIST_ID = 'music-region-names';
/** The songs a song field suggests; one field is drawn at a time. */
const SONG_LIST_ID = 'music-song-choices';
/** @type {PlayerMusic} */
const NO_MUSIC = Object.freeze({ songs: [], tags: {}, withheld: [], replacements: {}, looping: [] });

/** @typedef {import('../systems/song/musicPlaylists.js').SongLoop} SongLoop */
/** Where a loop's number of times stands in its words, so the field for it can stand there. */
const TIMES_MARK = '\uE000';
/** A loop's endings, each with its words around the number of times. */
const LOOP_ENDING_WORDS = Object.freeze({
  /** @param {string} times @param {number} count */
  fade: (times, count) =>
    t('menu.music.fadeAfter', 'Fade out after {times} {count, plural, one {loop} other {loops}}', { times, count }),
  /** @param {string} times @param {number} count */
  end: (times, count) =>
    t('menu.music.endAfter', 'End after {times} {count, plural, one {loop} other {loops}}', { times, count }),
});

/** Why a file was refused, in words. */
const REFUSAL_WORDS = Object.freeze({
  kind: () =>
    t('menu.music.refused.kind', 'The game plays these kinds of sound file: {kinds}.', {
      kinds: MUSIC_EXTENSIONS.map((extension) => extension.toUpperCase()).join(', '),
    }),
  empty: () => t('menu.music.refused.empty', 'That file is empty.'),
  size: () =>
    t('menu.music.refused.size', 'That file is too large. A song file can be {megabytes} MB at most.', {
      megabytes: OWN_SONG_MAX_BYTES / MEGABYTE,
    }),
});

/** The pane's state between draws: the open tab, the row picked on each tab, the filter and a tag set being made. */
const paneState = {
  tab: MUSIC_TABS[0],
  pickedByTab: /** @type {Record<string, string>} */ ({}),
  filter: '',
  /** @type {TagDraft | null} */
  draft: null,
};
/** The pane drawn now: its frame's standing parts and the player's music as last read. */
const view = {
  root: /** @type {HTMLElement | null} */ (null),
  tabs: /** @type {Map<string, HTMLButtonElement>} */ (new Map()),
  rows: /** @type {HTMLElement | null} */ (null),
  box: /** @type {HTMLElement | null} */ (null),
  note: /** @type {HTMLElement | null} */ (null),
  reset: /** @type {HTMLButtonElement | null} */ (null),
  filter: /** @type {HTMLInputElement | null} */ (null),
  /** @type {PlayerMusic} */
  music: NO_MUSIC,
};
/** The song a preview plays and what was playing before it, given back when the preview stops. */
let preview = /** @type {{ song: string, before: { song: string, loop: boolean, exact: boolean } | null } | null} */ (null);
let stopListening = /** @type {(() => void) | null} */ (null);
/** The menu's Yes/No card (`lines` and what Yes does), or null to ask nothing. */
let askYesNo = /** @type {((lines: string[], onYes: () => void) => void) | null} */ (null);
let readSequence = 0;

/**
 * An element with a class and its text.
 * @param {string} tag
 * @param {string | null} [className]
 * @param {string | null} [text]
 * @returns {any}
 */
function element(tag, className = null, text = null) {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (text !== null) node.textContent = text;
  return node;
}

/**
 * A button that runs `onClick`; a failed save is said in the note.
 * @param {string} className
 * @param {string} text
 * @param {() => unknown} onClick
 * @param {string | null} [act]  its data-act, which the tests find it by
 * @returns {HTMLButtonElement}
 */
function button(className, text, onClick, act = null) {
  const node = element('button', className, text);
  node.type = 'button';
  if (act) node.dataset.act = act;
  node.onclick = () => runAction(onClick);
  return node;
}

/** Run what a control does at once; a failed save is said in the note. @param {() => unknown} action */
function runAction(action) {
  try {
    const result = action();
    if (result instanceof Promise) result.catch(saveFailed);
  } catch (e) {
    saveFailed(e);
  }
}

/** Say in the note that a change could not be kept. @param {any} e */
function saveFailed(e) {
  console.warn('[music] the change could not be kept:', e?.message ?? e);
  showNote(t('menu.music.failed', 'That could not be saved. Try again.'), true);
}

const section = (/** @type {string} */ text) => element('h4', 'repl-section', text);
const line = (/** @type {string} */ text) => element('p', 'repl-caption', text);
/** @param {...Node} nodes */
function actRow(...nodes) {
  const row = element('div', 'repl-file-row');
  row.append(...nodes);
  return row;
}

/**
 * A hidden file input for a song file, handing the chosen file on.
 * @param {(file: File) => void} onFile
 * @returns {HTMLInputElement}
 */
function songFileInput(onFile) {
  const input = element('input');
  input.type = 'file';
  input.accept = MUSIC_EXTENSIONS.map((extension) => `.${extension}`).join(',');
  input.hidden = true;
  input.onchange = () => {
    const file = input.files?.[0] ?? null;
    input.value = '';
    if (file) onFile(file);
  };
  return input;
}

/**
 * The pane, into `body`. `ask` is the menu's Yes/No card (ui/enhanced/enhancedMenu.js askCard).
 * @param {HTMLElement} body
 * @param {{ ask?: ((lines: string[], onYes: () => void) => void) | null }} [options]
 * @returns {Promise<void>}  settles once the player's music is read and drawn
 */
export function drawMusicPane(body, { ask = null } = {}) {
  askYesNo = ask;
  injectReplacementsStyle();
  injectMusicStyle();
  const root = element('div', 'repl music');
  body.append(root);
  buildFrame(root);
  stopListening?.();
  stopListening = onPlayerMusicChange(() => {
    if (root.isConnected) readAndPaint();
    else releaseMusicPane();
  });
  return readAndPaint();
}

/** The menu's unmount: Listen gives the music back, and the store's listener goes with the menu. */
export function releaseMusicPane() {
  stopPreview();
  paneState.draft = null;
  stopListening?.();
  stopListening = null;
}

/** @param {HTMLElement} root */
function buildFrame(root) {
  const top = element('div', 'repl-top');
  const strip = element('div', 'repl-tabs');
  strip.setAttribute('role', 'tablist');
  const tabs = new Map();
  for (const tab of MUSIC_TABS) {
    const tabButton = button('repl-tab', TAB_TITLES[/** @type {keyof typeof TAB_TITLES} */ (tab)](), () => switchTab(tab));
    tabButton.setAttribute('role', 'tab');
    tabButton.dataset.tab = tab;
    tabs.set(tab, tabButton);
    strip.append(tabButton);
  }
  const input = songFileInput((file) => addSong(file));
  const add = button('act repl-load', t('menu.music.add', 'Add a song'), () => input.click(), 'add-song');
  const reset = button('act repl-load', t('menu.music.reset', 'Reset all'), askReset, 'reset');
  const tools = element('div', 'repl-tools');
  tools.append(add, reset);
  top.append(strip, tools, input);
  const note = element('p', 'repl-note');
  note.hidden = true;
  const filter = element('input', 'repl-filter');
  filter.type = 'search';
  filter.placeholder = t('menu.repl.filter', 'Filter');
  filter.setAttribute('aria-label', t('menu.repl.filterLabel', 'Filter the list'));
  filter.value = paneState.filter;
  filter.oninput = () => {
    paneState.filter = filter.value;
    paintList();
  };
  const rows = element('div', 'repl-rows');
  const list = element('div', 'repl-list');
  list.append(filter, rows);
  const box = element('div', 'repl-main');
  const columns = element('div', 'repl-body');
  columns.append(list, box);
  const legend = element('p', 'repl-legend', t('menu.music.legend', 'Green marks a song or moment you changed.'));
  root.append(top, note, columns, legend, regionList());
  Object.assign(view, { root, tabs, rows, box, note, reset, filter });
}

/** The region names the region field suggests. */
function regionList() {
  const names = element('datalist');
  names.id = REGION_LIST_ID;
  for (const name of REGION_NAMES) names.append(Object.assign(element('option'), { value: name }));
  return names;
}

/** Read the player's music and draw the pane from it; a later read wins. */
async function readAndPaint() {
  const sequence = ++readSequence;
  const kept = await readPlayerMusic().catch(() => NO_MUSIC);
  if (sequence !== readSequence || !view.root?.isConnected) return;
  view.music = kept;
  paintTabs();
  paintList();
  paintBox();
  const keptNothing = !kept.songs.length && !Object.keys(kept.tags).length && !Object.keys(kept.replacements).length;
  if (view.reset) view.reset.disabled = keptNothing && !kept.withheld.length && !kept.looping.length;
}

/** @param {string} tab */
function switchTab(tab) {
  stopPreview();
  paneState.tab = tab;
  paneState.draft = null;
  paintTabs();
  paintList();
  paintBox();
}

function paintTabs() {
  for (const [tab, tabButton] of view.tabs) {
    const open = tab === paneState.tab;
    tabButton.classList.toggle('on', open);
    tabButton.setAttribute('aria-selected', String(open));
  }
}

/** The player's own songs, oldest first. */
const ownSongs = () => view.music.songs;
/** @param {string} song @returns {OwnSong | null} the player's song playing in place of a game song */
const replacementOf = (song) => view.music.songs.find((own) => own.name === view.music.replacements[song]) ?? null;
/** @param {string} song */
const tagSetsOf = (song) => view.music.tags[song] ?? [];
/** @param {string} song @param {string} place  was the song taken out of the place? */
const isWithheld = (song, place) => view.music.withheld.some((entry) => entry.song === song && entry.place === place);
/** @param {string} song  did the player change it: tags, a place taken out, or a song of theirs in its place? */
const isChanged = (song) =>
  tagSetsOf(song).length > 0 || view.music.withheld.some((entry) => entry.song === song) || !!replacementOf(song);
/** @param {string} moment  the songs the player tagged for a moment */
const songsForMoment = (moment) =>
  Object.keys(view.music.tags).filter((song) => tagSetsOf(song).some((tags) => tags.special === moment));
/** @param {string} song  a game song as the list names it: the music box's name for its tune, then the archive's */
function gameSongWords(song) {
  const tune = tuneOfSong(song);
  return tune ? `${tuneName(tune)} (${song})` : song;
}
/** @param {string} song  a song's title: the player's for their own, the list's name for the game's */
const songTitle = (song) => view.music.songs.find((own) => own.name === song)?.title ?? gameSongWords(song);

/** The open tab's rows: each one's id, words and whether the player changed it. */
function listEntries() {
  if (paneState.tab === 'own') return ownSongs().map((song) => ({ id: song.name, words: song.title, changed: true }));
  if (paneState.tab === 'moments')
    return SPECIAL_TAGS.map((moment) => ({
      id: moment,
      words: momentWord(moment),
      changed: songsForMoment(moment).length > 0,
    }));
  return GAME_SONGS.map((song) => ({ id: song, words: gameSongWords(song), changed: isChanged(song) }));
}

/** The row picked on the open tab, or its first when the picked one is gone. */
function pickedId() {
  const entries = listEntries();
  const kept = entries.find((entry) => entry.id === paneState.pickedByTab[paneState.tab]);
  const picked = kept?.id ?? entries[0]?.id ?? null;
  if (picked) paneState.pickedByTab[paneState.tab] = picked;
  return picked;
}

/** @param {string} id */
function pick(id) {
  stopPreview();
  paneState.pickedByTab[paneState.tab] = id;
  paneState.draft = null;
  paintList();
  paintBox();
}

function paintList() {
  if (!view.rows) return;
  const wanted = paneState.filter.trim().toLowerCase();
  const picked = pickedId();
  const rows = listEntries()
    .filter((entry) => !wanted || entry.words.toLowerCase().includes(wanted))
    .map((entry) => {
      const marks = `${entry.changed ? ' own' : ''}${entry.id === picked ? ' on' : ''}`;
      const row = button(`repl-item${marks}`, entry.words, () => pick(entry.id));
      row.dataset.item = entry.id;
      return row;
    });
  if (rows.length) return view.rows.replaceChildren(...rows);
  const empty =
    paneState.tab === 'own' && !ownSongs().length
      ? t('menu.music.noOwn', 'You have added no songs yet.')
      : t('menu.music.noMatch', 'Nothing matches the filter.');
  view.rows.replaceChildren(line(empty));
}

function paintBox() {
  if (!view.box) return;
  const id = pickedId();
  if (!id) return view.box.replaceChildren();
  if (paneState.tab === 'moments') return view.box.replaceChildren(...momentBox(id));
  const own = view.music.songs.find((song) => song.name === id);
  view.box.replaceChildren(...(own ? ownSongBox(own) : gameSongBox(id)));
}

/** @param {string} title  the box's top */
function boxHead(title) {
  const head = element('div', 'repl-head');
  head.append(element('h3', 'repl-title', title));
  return head;
}

/**
 * Listen, which plays the song until Stop, and why it waits when the game's music has not loaded.
 * @param {string} song
 */
function listenRow(song) {
  const listen = button('act music-listen', '', () => togglePreview(song), 'listen');
  listen.dataset.song = song;
  paintListenButton(listen);
  const row = actRow(listen);
  if (!music.enabled) row.append(element('span', 'music-hint', notLoadedWords()));
  return row;
}

const notLoadedWords = () => t('menu.music.notLoaded', 'Songs play here once the game has loaded its music.');

/** @param {string} song */
function gameSongBox(song) {
  const parts = [boxHead(gameSongWords(song)), listenRow(song), section(t('menu.music.gamePlaces', 'Where the game plays it'))];
  const shown = new Set();
  for (const place of gamePlacesOfSong(song)) {
    const words = tagSetWords(place);
    shown.add(words);
    parts.push(placeRow(song, place, words));
  }
  // a made score's moment plays it with no tag set to take it out of
  for (const words of momentsOfSong(song).map(momentWord)) {
    if (!shown.has(words)) parts.push(line(words));
    shown.add(words);
  }
  if (!shown.size) parts.push(line(t('menu.music.neverPlayed', 'The game does not play this song on its own.')));
  return [...parts, ...tagSection(song), ...replaceSection(song), resetRow(song)];
}

/**
 * One place the game plays a song, with Take out, or Put back once it was taken out.
 * @param {string} song
 * @param {MusicTags} place
 * @param {string} words
 */
function placeRow(song, place, words) {
  const key = tagsKey(place);
  const out = isWithheld(song, key);
  const label = out ? t('menu.music.takenOut', 'Taken out: {place}', { place: words }) : words;
  const toggleWords = out ? t('menu.music.putBack', 'Put back') : t('menu.music.takeOut', 'Take out');
  const toggle = button('act', toggleWords, () => setPlaceWithheld(song, key, !out), 'withhold');
  toggle.dataset.place = key;
  return actRow(element('span', `music-set-words${out ? ' music-out' : ''}`, label), toggle);
}

/**
 * How a song loops in one of its tag sets: Loop this song, and under it the two ways a loop stops, one at most.
 * @param {string} song
 * @param {string} place  the tag set by its key
 */
function loopRows(song, place) {
  const loop = view.music.looping.find((kept) => kept.song === song && kept.place === place) ?? null;
  const words = t('menu.music.loop', 'Loop this song');
  const loops = tickBox('loop', words, !!loop, (ticked) =>
    setSongLoop(song, place, ticked ? { ending: null, times: LOOP_TIMES_DEFAULT } : null),
  );
  const rows = element('div', 'music-loops');
  rows.dataset.place = place;
  rows.append(actRow(loops), endingRow(song, place, loop, 'fade'), endingRow(song, place, loop, 'end'));
  return rows;
}

/**
 * One way a loop stops after a number of times, with the field for the number where its words name it. Ticking it
 * unticks the other; both wait for Loop this song.
 * @param {string} song
 * @param {string} place
 * @param {SongLoop | null} loop
 * @param {'fade' | 'end'} ending
 */
function endingRow(song, place, loop, ending) {
  const times = loop?.times ?? LOOP_TIMES_DEFAULT;
  const wordsOf = LOOP_ENDING_WORDS[ending];
  const [before, after = ''] = wordsOf(TIMES_MARK, times).split(TIMES_MARK);
  const box = tickBox(`loop-${ending}`, before.trim(), loop?.ending === ending, (ticked) =>
    setSongLoop(song, place, { ending: ticked ? ending : null, times }),
  );
  const field = element('select', 'music-times');
  for (let count = 1; count <= LOOP_TIMES_MAX; count++)
    field.append(Object.assign(element('option', null, String(count)), { value: String(count) }));
  field.value = String(times);
  field.dataset.act = `${ending}-times`;
  field.setAttribute('aria-label', wordsOf(String(times), times));
  field.disabled = loop?.ending !== ending;
  field.onchange = () => runAction(() => setSongLoop(song, place, { ending, times: Number(field.value) }));
  if (!loop) box.querySelector('input').disabled = true;
  const row = actRow(box, field, element('span', 'music-set-words', after.trim()));
  row.classList.add('music-ending');
  return row;
}

/**
 * A box to tick, with its words.
 * @param {string} act  its data-act, which the tests find it by
 * @param {string} words
 * @param {boolean} ticked
 * @param {(ticked: boolean) => unknown} onTick
 */
function tickBox(act, words, ticked, onTick) {
  const box = element('input', 'music-tick');
  box.type = 'checkbox';
  box.checked = ticked;
  box.dataset.act = act;
  box.onchange = () => runAction(() => onTick(box.checked));
  const label = element('label', 'music-tick-label');
  label.append(box, element('span', null, words));
  return label;
}

/** @param {string} song  Reset song, which asks first; there is nothing to reset until the player changes it */
function resetRow(song) {
  const reset = button('act', t('menu.music.resetSong', 'Reset song'), () => askResetSong(song), 'reset-song');
  reset.disabled = !isChanged(song);
  return actRow(reset);
}

/** @param {OwnSong} own */
function ownSongBox(own) {
  const remove = button('act', t('menu.music.remove', 'Remove song'), () => askRemove(own), 'remove-song');
  return [
    boxHead(own.title),
    line(t('menu.music.fileName', 'File: {name}', { name: own.fileName })),
    listenRow(own.name),
    ...tagSection(own.name),
    actRow(remove),
  ];
}

/**
 * A song's tag sets, each with Remove and how the song loops there, then Add tags or the editor. A moment's score loops
 * its songs itself.
 * @param {string} song
 */
function tagSection(song) {
  const sets = tagSetsOf(song);
  const parts = [section(t('menu.music.yourTags', 'Your tags'))];
  if (!sets.length && song.startsWith(OWN_SONG_PREFIX))
    parts.push(line(t('menu.music.noTagsOwn', 'Give it tags to hear it in the game.')));
  else if (!sets.length) parts.push(line(t('menu.music.noTags', 'You gave it no tags.')));
  sets.forEach((tags, index) => {
    const others = sets.filter((_, other) => other !== index);
    const remove = button('act', t('menu.music.removeTags', 'Remove'), () => setSongTags(song, others), 'remove-tags');
    parts.push(actRow(element('span', 'music-set-words', tagSetWords(tags)), remove));
    if (!(tags.special && tags.special in MOMENT_SONGS)) parts.push(loopRows(song, tagsKey(tags)));
  });
  if (paneState.draft?.song === song) return [...parts, tagEditor(paneState.draft)];
  const add = button('act', t('menu.music.addTags', 'Add tags'), () => openEditor(song), 'add-tags');
  add.disabled = sets.length >= SONG_TAG_SETS_MAX;
  return [...parts, actRow(add)];
}

/**
 * The player's song that plays in place of a game song, with Use the game's song; or a field to pick one.
 * @param {string} song
 */
function replaceSection(song) {
  const parts = [section(t('menu.music.replaceSection', 'A song of yours in its place'))];
  const replacement = replacementOf(song);
  if (replacement) {
    const useGame = button('act', t('menu.music.useGame', "Use the game's song"), () => setSongReplacement(song, null), 'use-game');
    const playsWords = t('menu.music.playsSong', '{name} plays in its place.', { name: replacement.title });
    return [...parts, line(playsWords), actRow(useGame)];
  }
  const choices = songChoices(ownSongs().map((own) => [own.name, own.title]));
  if (!choices.length) return [...parts, line(t('menu.music.momentAddFirst', 'Add a song of yours first.'))];
  const picker = songPicker({
    choices,
    label: t('menu.music.replacePick', 'A song of yours to play in its place'),
    words: t('menu.music.replaceSong', 'Replace'),
    act: 'replace',
    onPick: (own) => setSongReplacement(song, own),
  });
  return [...parts, picker];
}

/**
 * The songs a field offers, each with words of its own: a title two songs share takes a number after it.
 * @param {readonly (readonly [string, string])[]} songs  each song's name in play and its title
 * @returns {SongChoice[]}
 */
function songChoices(songs) {
  const timesSeen = new Map();
  return songs.map(([song, title]) => {
    const seen = (timesSeen.get(title) ?? 0) + 1;
    timesSeen.set(title, seen);
    return { song, words: seen > 1 ? `${title} (${seen})` : title };
  });
}

/**
 * The song typed in a field: by the words it suggests, or by the song's own name, in any case; or null.
 * @param {readonly SongChoice[]} choices
 * @param {string} typed
 * @returns {string | null}
 */
function choiceNamed(choices, typed) {
  const wanted = typed.trim().toLowerCase();
  const byWords = choices.find((choice) => choice.words.toLowerCase() === wanted);
  return (byWords ?? choices.find((choice) => choice.song.toLowerCase() === wanted))?.song ?? null;
}

/**
 * A field that suggests songs as the player types, and a button that hands the typed song on. Enter presses it.
 * @param {{ choices: readonly SongChoice[], label: string, words: string, act: string,
 *   onPick: (song: string) => unknown }} options
 */
function songPicker({ choices, label, words, act, onPick }) {
  const field = element('input', 'repl-filter music-song-field');
  field.type = 'text';
  field.placeholder = t('menu.music.songHint', 'Type a song name');
  field.setAttribute('aria-label', label);
  field.setAttribute('list', SONG_LIST_ID);
  field.dataset.act = `${act}-field`;
  const suggestions = element('datalist');
  suggestions.id = SONG_LIST_ID;
  for (const choice of choices) suggestions.append(Object.assign(element('option'), { value: choice.words }));
  const refusal = element('p', 'repl-refusal');
  refusal.hidden = true;
  const pickTyped = () => {
    if (!field.value.trim()) return refuse(refusal, t('menu.music.typeSong', 'Type or pick a song first.'));
    const song = choiceNamed(choices, field.value);
    if (!song) return refuse(refusal, t('menu.music.noSong', 'No song is called {name}.', { name: field.value.trim() }));
    return onPick(song);
  };
  const go = button('act', words, pickTyped, act);
  field.onkeydown = (/** @type {KeyboardEvent} */ event) => {
    if (event.key !== 'Enter') return;
    event.preventDefault();
    event.stopPropagation();
    go.click();
  };
  const picker = element('div', 'music-picker');
  picker.append(actRow(field, go), refusal, suggestions);
  return picker;
}

/** @param {string} moment */
function momentBox(moment) {
  const parts = [boxHead(momentWord(moment)), section(t('menu.music.momentGame', "The game's songs"))];
  if (moment === INTRO_MOMENT)
    parts.push(line(t('menu.music.introTheme', "The film's own theme. Only a song file of yours can play in its place.")));
  for (const song of gameSongsOfMoment(moment)) parts.push(songLink(song));
  parts.push(section(t('menu.music.momentYours', 'Your songs for it')));
  const tagged = songsForMoment(moment);
  if (!tagged.length) parts.push(line(t('menu.music.momentNone', "None yet: the game's songs play.")));
  for (const song of tagged) {
    const others = tagSetsOf(song).filter((tags) => tags.special !== moment);
    const remove = button('act', t('menu.music.removeTags', 'Remove'), () => setSongTags(song, others), 'moment-remove');
    parts.push(actRow(songLink(song), remove));
  }
  return [...parts, momentAdder(moment, tagged)];
}

/** @param {string} song  its name, which opens it on its own tab */
function songLink(song) {
  const link = button('music-song-link', songTitle(song), () => openSong(song), 'open-song');
  link.dataset.song = song;
  return link;
}

/**
 * Open a song on its tab, Your songs for the player's own and Game songs for the game's, with a filter that hid it
 * cleared and its row scrolled into sight.
 * @param {string} song
 */
function openSong(song) {
  stopPreview();
  paneState.tab = view.music.songs.some((own) => own.name === song) ? 'own' : 'songs';
  paneState.pickedByTab[paneState.tab] = song;
  paneState.draft = null;
  paneState.filter = '';
  if (view.filter) view.filter.value = '';
  paintTabs();
  paintList();
  paintBox();
  const rows = /** @type {HTMLElement[]} */ ([...(view.rows?.querySelectorAll('.repl-item') ?? [])]);
  rows.find((row) => row.dataset.item === song)?.scrollIntoView?.({ block: 'nearest' });
}

/**
 * A field to type a song for a moment, and Add. The intro plays only a file of the player's own.
 * @param {string} moment
 * @param {string[]} tagged
 */
function momentAdder(moment, tagged) {
  /** @type {(readonly [string, string])[]} */
  const gameSongs = moment === INTRO_MOMENT ? [] : GAME_SONGS.map((song) => [song, gameSongWords(song)]);
  /** @type {(readonly [string, string])[]} */
  const ownChoices = ownSongs().map((song) => [song.name, song.title]);
  const choices = songChoices([...ownChoices, ...gameSongs].filter(([song]) => !tagged.includes(song)));
  if (!choices.length) return line(t('menu.music.momentAddFirst', 'Add a song of yours first.'));
  return songPicker({
    choices,
    label: t('menu.music.momentPick', 'A song for this moment'),
    words: t('menu.music.momentAdd', 'Add'),
    act: 'moment-add',
    onPick: (song) => addToMoment(moment, song),
  });
}

/**
 * @param {string} moment
 * @param {string} song
 */
async function addToMoment(moment, song) {
  const sets = tagSetsOf(song);
  if (sets.length >= SONG_TAG_SETS_MAX)
    return showNote(t('menu.music.tooManySets', 'That song has as many tag sets as it can keep.'), true);
  await setSongTags(song, [...sets, { special: moment }]);
}

/** @param {string} song */
function openEditor(song) {
  paneState.draft = { song, picked: {}, regions: '', locations: '' };
  paintBox();
}

/**
 * The tag editor: a row for each level of the ladder, then Save and Cancel.
 * @param {TagDraft} draft
 */
function tagEditor(draft) {
  const form = element('div', 'music-editor');
  form.append(
    line(t('menu.music.editorHelp', 'Pick where the song plays. Where two of your sets match, the one with tags further down this list plays.')),
  );
  for (const level of MUSIC_TAG_LEVELS) {
    const row = element('div', 'music-level');
    const field = level === 'region' || level === 'location' ? nameField(draft, level) : levelButtons(draft, level);
    row.append(element('p', 'repl-label', levelWord(level)), field);
    form.append(row);
  }
  const refusal = element('p', 'repl-refusal');
  refusal.hidden = true;
  const save = button('act', t('menu.music.save', 'Save tags'), () => saveDraft(draft, refusal), 'save-tags');
  const cancel = button('act', t('menu.music.cancel', 'Cancel'), closeEditor, 'cancel-tags');
  form.append(refusal, actRow(save, cancel));
  return form;
}

function closeEditor() {
  paneState.draft = null;
  paintBox();
}

/**
 * A level's values as buttons that toggle.
 * @param {TagDraft} draft
 * @param {string} level
 */
function levelButtons(draft, level) {
  const strip = element('div', 'music-chips');
  for (const value of BUTTON_LEVELS[/** @type {keyof typeof BUTTON_LEVELS} */ (level)]) {
    const chip = button('music-chip', valueWord(level, value), () => {
      const picked = new Set(draft.picked[level] ?? []);
      if (picked.has(value)) picked.delete(value);
      else picked.add(value);
      draft.picked[level] = [...picked];
      paintChip(chip, picked.has(value));
    });
    chip.dataset.level = level;
    chip.dataset.value = value;
    paintChip(chip, (draft.picked[level] ?? []).includes(value));
    strip.append(chip);
  }
  return strip;
}

/**
 * @param {HTMLElement} chip
 * @param {boolean} on
 */
function paintChip(chip, on) {
  chip.classList.toggle('on', on);
  chip.setAttribute('aria-pressed', String(on));
}

/**
 * A field for typed names, a comma between two: regions as the map spells them, or places as the map shows them.
 * @param {TagDraft} draft
 * @param {'region' | 'location'} level
 */
function nameField(draft, level) {
  const input = element('input', 'repl-filter music-names');
  input.type = 'text';
  input.dataset.level = level;
  input.setAttribute('aria-label', levelWord(level));
  if (level === 'region') {
    input.value = draft.regions;
    input.placeholder = t('menu.music.regionHint', 'Hammerfell, Daggerfall');
    input.setAttribute('list', REGION_LIST_ID);
    input.oninput = () => (draft.regions = input.value);
  } else {
    input.value = draft.locations;
    input.placeholder = t('menu.music.locationHint', 'Daggerfall, Sentinel');
    input.oninput = () => (draft.locations = input.value);
  }
  return input;
}

/** @param {string} typed */
const splitNames = (typed) =>
  typed
    .split(NAME_SEPARATOR)
    .map((name) => name.trim())
    .filter(Boolean);

/**
 * Keep the tag set being made, or say why it cannot be kept.
 * @param {TagDraft} draft
 * @param {HTMLElement} refusal
 */
async function saveDraft(draft, refusal) {
  const regions = splitNames(draft.regions);
  const unknown = regions.find((name) => !regionNamed(name));
  if (unknown) return refuse(refusal, t('menu.music.noRegion', 'No region is called {name}.', { name: unknown }));
  const tags = normaliseTags({ ...draft.picked, region: regions.map(regionNamed), location: splitNames(draft.locations) });
  if (!tags) return refuse(refusal, t('menu.music.noTagsPicked', 'Pick or type at least one tag.'));
  paneState.draft = null;
  await setSongTags(draft.song, [...tagSetsOf(draft.song), tags]);
}

/**
 * @param {HTMLElement} refusal
 * @param {string} words
 */
function refuse(refusal, words) {
  refusal.textContent = words;
  refusal.hidden = false;
}

/**
 * Say what the last action did under the tabs, in red when it was refused.
 * @param {string} words
 * @param {boolean} refused
 */
function showNote(words, refused) {
  if (!view.note) return;
  view.note.textContent = words;
  view.note.classList.toggle('repl-refusal', refused);
  view.note.hidden = false;
}

/**
 * Keep a song file of the player's own, and show it on Your songs.
 * @param {File} file
 */
async function addSong(file) {
  const result = await addOwnSong(file);
  if ('refused' in result) return showNote(REFUSAL_WORDS[result.refused](), true);
  stopPreview();
  paneState.tab = 'own';
  paneState.pickedByTab.own = result.song.name;
  paneState.draft = null;
  showNote(t('menu.music.added', 'Added {name}. Give it tags to hear it in the game.', { name: result.song.title }), false);
  await readAndPaint();
}

function askReset() {
  if (!askYesNo) return resetPlayerMusic();
  const words = t('menu.music.resetAsk', 'This forgets every song you added and every change you made to the music. Are you sure?');
  askYesNo([words], () => void resetPlayerMusic());
  return null;
}

/** @param {string} song */
function askResetSong(song) {
  if (!askYesNo) return resetSong(song);
  const words = t('menu.music.resetSongAsk', 'Forget every change you made to {song}?', { song: gameSongWords(song) });
  askYesNo([words], () => void resetSong(song));
  return null;
}

/** @param {OwnSong} own */
function askRemove(own) {
  if (!askYesNo) return removeOwnSong(own.name);
  askYesNo([t('menu.music.removeAsk', 'Remove {name} and its tags?', { name: own.title })], () => void removeOwnSong(own.name));
  return null;
}

/**
 * Listen to a song, or stop it when it is the one playing. Listen waits for the game's music to load, so it never
 * sounds over the intro film's theme.
 * @param {string} song
 */
function togglePreview(song) {
  if (preview?.song === song) stopPreview();
  else startPreview(song);
  paintListenButtons();
}

/** @param {string} song */
function startPreview(song) {
  const before = preview ? preview.before : music.request;
  if (!music.hasMadeSong(song)) {
    const made = madeMomentSongs().find((score) => score.name === song);
    if (made) music.registerSong(song, made);
  }
  preview = { song, before };
  if (music.playSong(song, { exact: true })) return;
  // no player yet: a song left waiting would start at the next click, long after the preview
  music.stop();
  preview = null;
  showNote(t('menu.music.cannotPlay', 'That song cannot be played now.'), true);
}

/** Stop the preview and give back the song that played before it, unless the game has moved the music on. */
function stopPreview() {
  if (!preview) return;
  const { song, before } = preview;
  preview = null;
  if (music.current !== song && music.current !== null) return;
  if (before) music.playSong(before.song, { exact: before.exact, loop: before.loop });
  else music.fadeOut();
}

function paintListenButtons() {
  const listens = /** @type {HTMLButtonElement[]} */ ([...(view.box?.querySelectorAll('.music-listen') ?? [])]);
  for (const listen of listens) paintListenButton(listen);
}

/** @param {HTMLButtonElement} listen */
function paintListenButton(listen) {
  const playing = preview?.song === listen.dataset.song;
  listen.textContent = playing ? t('menu.music.stop', 'Stop') : t('menu.music.listen', 'Listen');
  listen.disabled = !music.enabled;
}

const STYLE_ID = 'music-pane-style';
function injectMusicStyle(doc = document) {
  if (doc.getElementById(STYLE_ID)) return;
  const style = doc.createElement('style');
  style.id = STYLE_ID;
  style.textContent = MUSIC_CSS;
  doc.head.append(style);
}

/** What the Music pane adds to the Replacements pane's look: the tag editor's buttons and the tag sets' rows. */
const MUSIC_CSS = `
.music .repl-list { flex-basis: 220px; }
.music .repl-item { overflow-wrap: anywhere; }
.music-set-words { flex: 1; min-width: 0; font-size: 14px; color: #d8cfae; overflow-wrap: anywhere; }
.music-editor { border: 2px solid rgba(125,116,96,0.55); background: rgba(0,0,0,0.35); padding: 8px 10px; margin: 0 0 10px; }
.music-level { margin: 0 0 8px; }
.music-chips { display: flex; flex-wrap: wrap; gap: 6px; }
.music-chip { font: inherit; font-size: 14px; min-height: 36px; padding: 4px 10px; color: #d8cfae; cursor: pointer;
  background: rgba(0,0,0,0.45); border: 2px solid rgba(125,116,96,0.55); }
.music-chip.on { color: rgb(243,239,44); border-color: var(--brass, #b89a4e); }
.music-chip:focus-visible { outline: 2px solid rgba(243,239,44,0.6); outline-offset: -2px; }
.music-out { color: #9a917a; }
.music-hint { font-size: 13px; color: #a89f80; }
.music-picker { margin: 0 0 10px; }
.music-song-field { flex: 1; min-width: 0; margin: 0; }
.music-song-link { display: block; flex: 1; min-width: 0; margin: 0 0 6px; padding: 0; border: 0; background: none;
  font: inherit; font-size: 14px; color: #c5bda2; text-align: left; cursor: pointer; overflow-wrap: anywhere;
  text-decoration: underline; text-decoration-color: rgba(197,189,162,0.4); text-underline-offset: 3px; }
.music-song-link:hover, .music-song-link:focus-visible { color: rgb(243,239,44); text-decoration-color: currentColor; }
.repl-file-row .music-song-link { margin: 0; }
.music-loops { margin: 0 0 14px 14px; }
.music-loops .repl-file-row { margin: 0 0 6px; }
.music-ending { padding-left: 26px; }
.music-ending .music-set-words { flex: 0 1 auto; }
.music-tick-label { display: flex; align-items: center; gap: 8px; font-size: 14px; color: #d8cfae; cursor: pointer; }
.music-tick { width: 18px; height: 18px; margin: 0; accent-color: var(--brass, #b89a4e); cursor: pointer; }
.music-times { font: inherit; font-size: 14px; min-height: 32px; padding: 2px 6px; color: #d8cfae; cursor: pointer;
  background: #14120d; border: 2px solid rgba(125,116,96,0.55); }
.music-tick:disabled, .music-times:disabled { opacity: 0.45; cursor: default; }
`;
