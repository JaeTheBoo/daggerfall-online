// @ts-check
// The Music pane: every song the game has and where it plays it, the player's own songs, and the game's moments. The
// player gives any song tag sets to play in, takes a game song out of its places, plays a file of theirs in place of a
// game song, or adds songs of their own. It is all kept in this browser and heard at once. It wears the Replacements
// pane's look: tabs on top, a tab's list on the left, the picked song or moment on the right.

import { t } from '../systems/textManager.js';
import { music } from '../systems/music.js';
import { MUSIC_EXTENSIONS } from '../systems/musicReplacement.js';
import {
  OWN_SONG_MAX_BYTES,
  OWN_SONG_PREFIX,
  SONG_TAG_SETS_MAX,
  addOwnSong,
  onPlayerMusicChange,
  readPlayerMusic,
  removeOwnSong,
  removeReplacement,
  resetPlayerMusic,
  setSongTags,
  setSongWithheld,
} from '../systems/song/playerMusicStore.js';
import { GAME_SONGS, gamePlacesOfSong, gameSongsOfMoment, momentsOfSong, regionNamed } from '../systems/song/musicCatalog.js';
import { madeMomentSongs } from '../systems/song/musicMoments.js';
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
} from '../systems/song/musicTags.js';
import { REGION_NAMES } from '../formats/mapsTables.js';
import { tuneName, tuneOfSong } from '../systems/musicBox.js';
import { injectReplacementsStyle } from './replacementsPane.js';
import { levelWord, momentWord, tagSetWords, valueWord } from './musicWords.js';

/** @typedef {import('../systems/song/playerMusicStore.js').PlayerMusic} PlayerMusic */
/** @typedef {import('../systems/song/playerMusicStore.js').OwnSong} OwnSong */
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
/** @type {PlayerMusic} */
const NO_MUSIC = Object.freeze({ songs: [], tags: {}, withheld: [] });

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
  /** @type {PlayerMusic} */
  music: NO_MUSIC,
};
/** The song a preview plays and what was playing before it, given back when the preview stops. */
let preview = /** @type {{ song: string, before: { song: string | null, loop: boolean } } | null} */ (null);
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
  node.onclick = () => {
    try {
      const result = onClick();
      if (result instanceof Promise) result.catch(saveFailed);
    } catch (e) {
      saveFailed(e);
    }
  };
  return node;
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

/** The menu's unmount: the preview gives the music back, and the store's listener goes with the menu. */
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
  Object.assign(view, { root, tabs, rows, box, note, reset });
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
  if (view.reset) view.reset.disabled = !kept.songs.length && !Object.keys(kept.tags).length && !kept.withheld.length;
}

/** @param {string} tab */
function switchTab(tab) {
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

/** The player's songs of their own, not those playing in place of a game song. */
const ownSongs = () => view.music.songs.filter((song) => !song.replaces);
/** @param {string} song @returns {OwnSong | null} the file playing in place of a game song */
const replacementOf = (song) => view.music.songs.find((own) => own.replaces === song) ?? null;
/** @param {string} song */
const tagSetsOf = (song) => view.music.tags[song] ?? [];
/** @param {string} song  did the player change it: tags, a file in its place, or out of play? */
const isChanged = (song) => tagSetsOf(song).length > 0 || view.music.withheld.includes(song) || !!replacementOf(song);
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

/**
 * The box's top: the title, and Play for a song.
 * @param {string} title
 * @param {string | null} song
 */
function boxHead(title, song) {
  const head = element('div', 'repl-head');
  head.append(element('h3', 'repl-title', title));
  if (song) {
    const play = button('act music-play', '', () => togglePreview(song), 'play');
    play.dataset.song = song;
    paintPlayButton(play);
    head.append(play);
  }
  return head;
}

/** @param {string} song */
function gameSongBox(song) {
  const places = gamePlacesOfSong(song);
  const placeWords = new Set([...places.map(tagSetWords), ...momentsOfSong(song).map(momentWord)]);
  const parts = [boxHead(gameSongWords(song), song), section(t('menu.music.gamePlaces', 'Where the game plays it'))];
  if (!placeWords.size) parts.push(line(t('menu.music.neverPlayed', 'The game does not play this song on its own.')));
  for (const words of placeWords) parts.push(line(words));
  if (places.length) {
    const withheld = view.music.withheld.includes(song);
    if (withheld) parts.push(line(t('menu.music.withheld', 'You took this song out of these places.')));
    const words = withheld ? t('menu.music.putBack', 'Put back') : t('menu.music.withhold', 'Take out of these places');
    parts.push(actRow(button('act', words, () => setSongWithheld(song, !withheld), 'withhold')));
  }
  return [...parts, ...tagSection(song), ...fileSection(song)];
}

/** @param {OwnSong} own */
function ownSongBox(own) {
  const remove = button('act', t('menu.music.remove', 'Remove song'), () => askRemove(own), 'remove-song');
  return [
    boxHead(own.title, own.name),
    line(t('menu.music.fileName', 'File: {name}', { name: own.fileName })),
    ...tagSection(own.name),
    actRow(remove),
  ];
}

/**
 * A song's tag sets, each with Remove, then Add tags or the editor.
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
  });
  if (paneState.draft?.song === song) return [...parts, tagEditor(paneState.draft)];
  const add = button('act', t('menu.music.addTags', 'Add tags'), () => openEditor(song), 'add-tags');
  add.disabled = sets.length >= SONG_TAG_SETS_MAX;
  return [...parts, actRow(add)];
}

/**
 * A game song's file: the player's file in its place, or Replace with a file.
 * @param {string} song
 */
function fileSection(song) {
  const replacement = replacementOf(song);
  const parts = [section(t('menu.music.fileSection', 'Your file'))];
  if (replacement) {
    const name = replacement.fileName;
    const useGame = button('act', t('menu.music.useGame', "Use the game's song"), () => removeReplacement(song), 'use-game');
    return [...parts, line(t('menu.music.playsFile', 'Your file {name} plays in its place.', { name })), actRow(useGame)];
  }
  const input = songFileInput((file) => addSong(file, song));
  return [...parts, actRow(button('act', t('menu.music.replace', 'Replace with a file'), () => input.click(), 'replace'), input)];
}

/** @param {string} moment */
function momentBox(moment) {
  const parts = [boxHead(momentWord(moment), null), section(t('menu.music.momentGame', "The game's songs"))];
  if (moment === INTRO_MOMENT)
    parts.push(line(t('menu.music.introTheme', "The film's own theme. Only a song file of yours can play in its place.")));
  for (const song of gameSongsOfMoment(moment)) parts.push(line(gameSongWords(song)));
  parts.push(section(t('menu.music.momentYours', 'Your songs for it')));
  const tagged = songsForMoment(moment);
  if (!tagged.length) parts.push(line(t('menu.music.momentNone', "None yet: the game's songs play.")));
  for (const song of tagged) {
    const others = tagSetsOf(song).filter((tags) => tags.special !== moment);
    const remove = button('act', t('menu.music.removeTags', 'Remove'), () => setSongTags(song, others), 'moment-remove');
    parts.push(actRow(element('span', 'music-set-words', songTitle(song)), remove));
  }
  return [...parts, momentAdder(moment, tagged)];
}

/**
 * A choice of a song for a moment and Add. The intro plays only a file of the player's own.
 * @param {string} moment
 * @param {string[]} tagged
 */
function momentAdder(moment, tagged) {
  const gameSongs = moment === INTRO_MOMENT ? [] : GAME_SONGS.map((song) => [song, gameSongWords(song)]);
  const choices = [...ownSongs().map((song) => [song.name, song.title]), ...gameSongs].filter(
    ([song]) => !tagged.includes(song),
  );
  if (!choices.length) return line(t('menu.music.momentAddFirst', 'Add a song of yours first.'));
  const select = element('select', 'repl-metal-select');
  select.setAttribute('aria-label', t('menu.music.momentPick', 'A song for this moment'));
  for (const [song, title] of choices) select.append(Object.assign(element('option', null, title), { value: song }));
  const add = button('act', t('menu.music.momentAdd', 'Add'), () => addToMoment(moment, select.value), 'moment-add');
  return actRow(select, add);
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
 * Keep a song file: one of the player's own, or one in place of a game song.
 * @param {File} file
 * @param {string | null} [replaces]
 */
async function addSong(file, replaces = null) {
  const result = await addOwnSong(file, { replaces });
  if ('refused' in result) return showNote(REFUSAL_WORDS[result.refused](), true);
  if (replaces) return showNote(t('menu.music.replaced', '{name} now plays in place of {song}.', { name: file.name, song: replaces }), false);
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

/** @param {OwnSong} own */
function askRemove(own) {
  if (!askYesNo) return removeOwnSong(own.name);
  askYesNo([t('menu.music.removeAsk', 'Remove {name} and its tags?', { name: own.title })], () => void removeOwnSong(own.name));
  return null;
}

/**
 * Play a song, or stop it when it is the one playing. Play waits for the game's music to load, so it never sounds
 * over the intro film's theme.
 * @param {string} song
 */
function togglePreview(song) {
  if (preview?.song === song) stopPreview();
  else startPreview(song);
  paintPlayButtons();
}

/** @param {string} song */
function startPreview(song) {
  const before = preview?.before ?? { song: music.current, loop: music.looping };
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
  if (before.song) music.playSong(before.song, { exact: true, loop: before.loop });
  else music.fadeOut();
}

function paintPlayButtons() {
  const plays = /** @type {HTMLButtonElement[]} */ ([...(view.box?.querySelectorAll('.music-play') ?? [])]);
  for (const play of plays) paintPlayButton(play);
}

/** @param {HTMLButtonElement} play */
function paintPlayButton(play) {
  const playing = preview?.song === play.dataset.song;
  play.textContent = playing ? t('menu.music.stop', 'Stop') : t('menu.repl.play', 'Play');
  play.disabled = !music.enabled;
  play.title = music.enabled ? '' : t('menu.music.notLoaded', 'Songs play here once the game has loaded its music.');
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
`;
