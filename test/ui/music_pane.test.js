// The Music pane, driven as a player drives it: the game's songs and where the game plays each, tags made in the
// editor and refused when they name nothing, a song taken out of play and put back, a song file added, one put in
// place of a game song, songs given to the game's moments, Reset all, and Play giving the music back when it stops.
import '../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

import { drawMusicPane, releaseMusicPane } from '../../src/ui/musicPane.js';
import { readPlayerMusic, setSongTags, usePlayerMusicStore } from '../../src/systems/song/playerMusicStore.js';
import { GAME_SONGS } from '../../src/systems/song/musicCatalog.js';
import { playlistForPlace } from '../../src/systems/song/musicPlaylists.js';
import { playerSongInstead } from '../../src/systems/song/playerSongs.js';
import { SEA_SONGS } from '../../src/systems/soundscape/seaScore.js';
import { music } from '../../src/systems/music.js';
import { SYSTEM_PANES, HOME_LINKS } from '../../src/ui/enhanced/enhancedMenu.js';
import { songFile, freshPlayerMusic } from '../playerMusicFixtures.mjs';

/** The pane's answers land over a few turns of the event loop. */
const settle = async () => {
  for (let turn = 0; turn < 40; turn++) await new Promise((resolve) => setImmediate(resolve));
};
const text = (node) => node?.textContent ?? '';
/** The buttons that do `act`, by their data-act. */
const acts = (root, act) => root.querySelectorAll('button').filter((button) => button.dataset.act === act);
const act = (root, act_) => acts(root, act_)[0] ?? null;
const box = (root) => root.querySelector('.repl-main');
const rowFor = (root, id) => root.querySelectorAll('.repl-item').find((row) => row.dataset.item === id) ?? null;
const tab = (root, id) => root.querySelectorAll('.repl-tab').find((button) => button.dataset.tab === id);
const fileInputs = (root) => root.querySelectorAll('input').filter((input) => input.type === 'file');
/** Hand a file to a file input, as the picker does. */
const choose = (input, file) => {
  input.files = [file];
  input.onchange();
};
/** Type into a field, as a player does. */
const type = (input, words) => {
  input.value = words;
  input.oninput();
};

/** The pane drawn over a fresh store on its first tab (it keeps the tab it was left on), with a Yes/No card that
 *  answers Yes and remembers what it asked. */
async function openPane() {
  await freshPlayerMusic();
  const asked = [];
  const body = document.createElement('div');
  document.body.replaceChildren(body);
  await drawMusicPane(body, { ask: (lines, onYes) => (asked.push(lines), onYes()) });
  await settle();
  const root = body.querySelector('.music');
  tab(root, 'songs').click();
  return { root, asked };
}

test.after(() => {
  releaseMusicPane();
  usePlayerMusicStore(null);
});

test('the game songs: every one listed, where the game plays it, and a song it never plays on its own said so', async () => {
  const { root } = await openPane();
  assert.deepEqual(
    root.querySelectorAll('.repl-tab').map((button) => button.dataset.tab),
    ['songs', 'own', 'moments'],
  );
  assert.equal(root.querySelectorAll('.repl-item').length, GAME_SONGS.length);
  assert.equal(text(rowFor(root, 'GDAY___D.HMI')), 'Day 1 (GDAY___D.HMI)', "named by the music box's tune");
  type(root.querySelector('.repl-filter'), 'tavern');
  const tavernRows = root.querySelectorAll('.repl-item');
  assert.ok(tavernRows.length > 0 && tavernRows.every((row) => /tavern/i.test(text(row))), 'the filter keeps what it names');
  type(root.querySelector('.repl-filter'), '');
  rowFor(root, 'GDAY___D.HMI').click();
  assert.match(text(box(root)), /Where the game plays it/);
  assert.match(text(box(root)), /Town, Wilderness \/ Day \/ Sunny|Sunny \/ Day \/ Town, Wilderness/);
  const unplayed = GAME_SONGS.find((song) => song === '5STRONG.HMI');
  rowFor(root, unplayed).click();
  assert.match(text(box(root)), /Title screen/, 'a moment plays it');
  rowFor(root, 'GATEWAR1.HMI').click();
  assert.match(text(box(root)), /Dagon's Breach/);
  assert.equal(act(root, 'withhold'), null, 'a moment song has no place of the tags to leave');
});

test('tags made in the editor are kept, mark the song green, and play the song where they match', async () => {
  const { root } = await openPane();
  rowFor(root, '02.HMI').click();
  act(root, 'add-tags').click();
  const chip = (level, value) =>
    root.querySelectorAll('.music-chip').find((button) => button.dataset.level === level && button.dataset.value === value);
  chip('climate', 'mountain').click();
  chip('type', 'dungeonInterior').click();
  chip('enemies', 'daedra').click();
  chip('enemies', 'daedra').click();
  chip('enemies', 'undead').click();
  assert.equal(chip('enemies', 'daedra').getAttribute('aria-pressed'), 'false', 'a second press lets go');
  type(root.querySelectorAll('.music-names').find((input) => input.dataset.level === 'region'), ' hammerfell ');
  act(root, 'save-tags').click();
  await settle();
  const kept = await readPlayerMusic();
  assert.deepEqual(kept.tags['02.HMI'], [
    { region: ['Hammerfell'], climate: ['mountain'], type: ['dungeonInterior'], enemies: ['undead'] },
  ]);
  assert.ok(rowFor(root, '02.HMI').classList.contains('own'), 'green: the player changed it');
  assert.match(text(box(root)), /Hammerfell \/ Mountain \/ Dungeon \/ Undead/);
  const crypt = { region: ['Antiphyllos', 'Hammerfell'], climate: 'mountain', type: 'dungeonInterior', enemies: 'undead' };
  assert.deepEqual(playlistForPlace(crypt), { playlist: ['02.HMI'], layer: 'player' });
  act(root, 'remove-tags').click();
  await settle();
  assert.equal((await readPlayerMusic()).tags['02.HMI'], undefined, 'Remove takes the set away');
});

test('the editor refuses a region no map has, and a set that names nothing', async () => {
  const { root } = await openPane();
  rowFor(root, '02.HMI').click();
  act(root, 'add-tags').click();
  const region = root.querySelectorAll('.music-names').find((input) => input.dataset.level === 'region');
  type(region, 'Hammerfell, Atlantis');
  act(root, 'save-tags').click();
  await settle();
  assert.match(text(root.querySelector('.repl-refusal')), /No region is called Atlantis/);
  type(region, '');
  act(root, 'save-tags').click();
  await settle();
  assert.match(text(root.querySelector('.repl-refusal')), /at least one tag/);
  assert.deepEqual((await readPlayerMusic()).tags, {});
  act(root, 'cancel-tags').click();
  assert.equal(root.querySelector('.music-editor'), null);
});

test('a game song taken out of its places, and put back', async () => {
  const { root } = await openPane();
  rowFor(root, 'GDAY___D.HMI').click();
  act(root, 'withhold').click();
  await settle();
  assert.deepEqual((await readPlayerMusic()).withheld, ['GDAY___D.HMI']);
  assert.ok(rowFor(root, 'GDAY___D.HMI').classList.contains('own'), 'green: the player changed it');
  assert.match(text(box(root)), /You took this song out of these places/);
  act(root, 'withhold').click();
  await settle();
  assert.deepEqual((await readPlayerMusic()).withheld, []);
});

test('a song file: a wrong kind refused in red, a right one kept on Your songs, and removed after asking', async () => {
  const { root, asked } = await openPane();
  const [addInput] = fileInputs(root);
  choose(addInput, songFile('notes.txt'));
  await settle();
  assert.match(text(root.querySelector('.repl-note')), /OGG, MP3, M4A, FLAC, WAV/);
  assert.ok(root.querySelector('.repl-note').classList.contains('repl-refusal'));
  choose(addInput, songFile('Battle Hymn.ogg'));
  await settle();
  assert.ok(tab(root, 'own').classList.contains('on'), 'it opens on the song');
  assert.match(text(root.querySelector('.repl-note')), /Added Battle Hymn/);
  assert.match(text(box(root)), /Give it tags to hear it in the game/);
  const [song] = (await readPlayerMusic()).songs;
  assert.ok(rowFor(root, song.name));
  act(root, 'remove-song').click();
  await settle();
  assert.match(asked.at(-1)[0], /Remove Battle Hymn/);
  assert.deepEqual((await readPlayerMusic()).songs, []);
  assert.match(text(root.querySelector('.repl-rows')), /You have added no songs yet/);
});

test("a file in place of a game song, and the game's song again", async () => {
  const { root } = await openPane();
  rowFor(root, '03.HMI').click();
  choose(fileInputs(root).at(-1), songFile('my title.mp3'));
  await settle();
  assert.match(text(box(root)), /Your file my title\.mp3 plays in its place/);
  assert.equal((await readPlayerMusic()).songs[0].replaces, '03.HMI');
  act(root, 'use-game').click();
  await settle();
  assert.deepEqual((await readPlayerMusic()).songs, []);
  assert.ok(act(root, 'replace'));
});

test("the moments: a song given to one plays for its songs, the intro takes only a file of the player's own", async () => {
  const { root } = await openPane();
  choose(fileInputs(root)[0], songFile('shanty.ogg'));
  await settle();
  const [own] = (await readPlayerMusic()).songs;
  tab(root, 'moments').click();
  rowFor(root, 'sea').click();
  assert.match(text(box(root)), /SEACALM\.HMI/);
  const select = box(root).querySelector('select');
  assert.equal(select.children[0].value, own.name, "the player's songs first");
  select.value = own.name;
  act(root, 'moment-add').click();
  await settle();
  assert.deepEqual((await readPlayerMusic()).tags[own.name], [{ special: 'sea' }]);
  assert.equal(playerSongInstead(SEA_SONGS.calm), own.name);
  assert.ok(rowFor(root, 'sea').classList.contains('own'));
  rowFor(root, 'intro').click();
  const introChoices = box(root).querySelector('select').children.map((option) => option.value);
  assert.deepEqual(introChoices, [own.name], 'no game song can play over the film');
  rowFor(root, 'sea').click();
  act(root, 'moment-remove').click();
  await settle();
  assert.equal(playerSongInstead(SEA_SONGS.calm), SEA_SONGS.calm);
});

test('Reset all asks, then forgets everything the player kept', async () => {
  const { root, asked } = await openPane();
  assert.equal(act(root, 'reset').disabled, true, 'nothing to forget yet');
  await setSongTags('02.HMI', [{ mode: ['combat'] }]);
  await settle();
  assert.equal(act(root, 'reset').disabled, false);
  act(root, 'reset').click();
  await settle();
  assert.match(asked.at(-1)[0], /Are you sure/);
  assert.deepEqual(await readPlayerMusic(), { songs: [], tags: {}, withheld: [] });
});

test('Play: off until the music has loaded; then the song asked as it is, and Stop gives back what played', async (t) => {
  const played = [];
  t.mock.method(music, 'playSong', (name, options) => (played.push([name, options]), true));
  t.mock.method(music, 'fadeOut', () => played.push(['fade out']));
  const { root } = await openPane();
  rowFor(root, '02.HMI').click();
  assert.equal(root.querySelector('.music-play').disabled, true);
  const wasEnabled = music.enabled;
  const wasCurrent = music._current;
  const wasLoop = music._loop;
  music.enabled = true;
  music._current = 'TAVERN.HMI';
  music._loop = false;
  try {
    rowFor(root, 'GATEWAR1.HMI').click();
    root.querySelector('.music-play').click();
    await settle();
    assert.deepEqual(played.at(-1), ['GATEWAR1.HMI', { exact: true }]);
    assert.ok(music.hasMadeSong('GATEWAR1.HMI'), 'a made song is made for its preview');
    assert.equal(text(root.querySelector('.music-play')), 'Stop');
    music._current = 'GATEWAR1.HMI';
    root.querySelector('.music-play').click();
    await settle();
    assert.deepEqual(played.at(-1), ['TAVERN.HMI', { exact: true, loop: false }], 'the song before, as it played');
    music._current = 'TAVERN.HMI';
    root.querySelector('.music-play').click();
    music._current = 'DUNGEON.HMI';
    const heard = played.length;
    root.querySelector('.music-play').click();
    assert.equal(played.length, heard, 'the game moved the music on: Stop leaves it');
    music._current = 'TAVERN.HMI';
    root.querySelector('.music-play').click();
    music._current = 'GATEWAR1.HMI';
    releaseMusicPane();
    assert.deepEqual(played.at(-1), ['TAVERN.HMI', { exact: true, loop: false }], 'closing the menu stops it too');
  } finally {
    music.enabled = wasEnabled;
    music._current = wasCurrent;
    music._loop = wasLoop;
  }
});

test('the Music page is a door on the title screen, in its foot and on the pause menu, and goes with the menu', () => {
  assert.ok(SYSTEM_PANES.some(([id, label]) => id === 'music' && label === 'Music'));
  assert.ok(HOME_LINKS.includes('Music'));
  const menu = readFileSync(new URL('../../src/ui/enhanced/enhancedMenu.js', import.meta.url), 'utf8');
  assert.match(menu, /music: \(detail\) => drawMusicPane\(detail, \{ ask: askCard \}\)/, 'the pause door');
  assert.match(menu, /music: \(paneBody\) => \{ paneBody\.classList\.add\('wide'\); drawMusicPane\(paneBody, \{ ask: askCard \}\); \}/, 'the title door');
  assert.match(menu, /\n\s+releaseMusicPane\(\);/, 'the preview gives the music back when the menu goes');
});
