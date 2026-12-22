// The Music pane, driven as a player drives it: the game's songs and where the game plays each, tags made in the
// editor and refused when they name nothing, a song taken out of one place and put back, a song file added, a song of
// the player's typed into a game song's place, songs typed into the game's moments and opened from them, how a song
// loops in each tag set, Reset song, Reset all, and Listen giving the music back when it stops.
import '../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

import { drawMusicPane, releaseMusicPane } from '../../src/ui/musicPane.js';
import { LOOP_TIMES_DEFAULT, readPlayerMusic, setSongTags, usePlayerMusicStore } from '../../src/systems/song/playerMusicStore.js';
import { GAME_SONGS, gamePlacesOfSong } from '../../src/systems/song/musicCatalog.js';
import { tagsKey } from '../../src/systems/song/musicTags.js';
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
/** A song field, by its data-act, and the words it suggests. */
const songField = (root, act_) => root.querySelectorAll('input').find((input) => input.dataset.act === `${act_}-field`) ?? null;
const suggested = (root) => root.querySelector('datalist').children.map((option) => option.value);
/** Nothing kept. */
const NOTHING = { songs: [], tags: {}, withheld: [], replacements: {}, looping: [] };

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
  assert.deepEqual(playlistForPlace(crypt), { playlist: ['02.HMI'], layer: 'player', loops: new Map() });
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

test('a game song taken out of one place, its other places kept, and put back', async () => {
  const { root } = await openPane();
  rowFor(root, 'GDAY___D.HMI').click();
  const places = gamePlacesOfSong('GDAY___D.HMI').map(tagsKey);
  assert.equal(places.length, 2, 'a sunny day and a cloudy one');
  assert.deepEqual(acts(root, 'withhold').map((button) => [button.dataset.place, text(button)]), places.map((place) => [place, 'Take out']));
  acts(root, 'withhold')[0].click();
  await settle();
  assert.deepEqual((await readPlayerMusic()).withheld, [{ song: 'GDAY___D.HMI', place: places[0] }]);
  assert.ok(rowFor(root, 'GDAY___D.HMI').classList.contains('own'), 'green: the player changed it');
  assert.match(text(box(root)), /Taken out: /);
  assert.deepEqual(acts(root, 'withhold').map(text), ['Put back', 'Take out']);
  acts(root, 'withhold')[0].click();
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

test("a song of the player's typed into a game song's place, a name no song has refused, and the game's song again", async () => {
  const { root } = await openPane();
  rowFor(root, '03.HMI').click();
  assert.match(text(box(root)), /Add a song of yours first/, 'nothing to pick yet');
  choose(fileInputs(root)[0], songFile('my title.mp3'));
  await settle();
  const [own] = (await readPlayerMusic()).songs;
  tab(root, 'songs').click();
  rowFor(root, '03.HMI').click();
  assert.deepEqual(suggested(root), ['my title'], "only the player's songs");
  act(root, 'replace').click();
  assert.match(text(box(root).querySelector('.repl-refusal')), /Type or pick a song first/);
  songField(root, 'replace').value = 'their title';
  act(root, 'replace').click();
  assert.match(text(box(root).querySelector('.repl-refusal')), /No song is called their title/);
  songField(root, 'replace').value = ' MY TITLE ';
  songField(root, 'replace').onkeydown({ key: 'Enter', preventDefault() {}, stopPropagation() {} });
  await settle();
  assert.deepEqual((await readPlayerMusic()).replacements, { '03.HMI': own.name }, 'Enter picks it too, in any case');
  assert.match(text(box(root)), /my title plays in its place/);
  assert.ok(rowFor(root, '03.HMI').classList.contains('own'));
  act(root, 'use-game').click();
  await settle();
  assert.deepEqual((await readPlayerMusic()).replacements, {});
  assert.equal((await readPlayerMusic()).songs.length, 1, 'the song stays the player\'s');
  assert.ok(songField(root, 'replace'));
});

test('Reset song: nothing to reset until the song changes, then it asks and forgets that song alone', async () => {
  const { root, asked } = await openPane();
  rowFor(root, 'GDAY___D.HMI').click();
  assert.equal(act(root, 'reset-song').disabled, true);
  await setSongTags('GDAY___D.HMI', [{ mode: ['combat'] }]);
  await setSongTags('02.HMI', [{ mode: ['combat'] }]);
  await settle();
  acts(root, 'withhold')[1].click();
  await settle();
  assert.equal(act(root, 'reset-song').disabled, false);
  act(root, 'reset-song').click();
  await settle();
  assert.match(asked.at(-1)[0], /Forget every change you made to Day 1 \(GDAY___D\.HMI\)\?/);
  const kept = await readPlayerMusic();
  assert.deepEqual(Object.keys(kept.tags), ['02.HMI'], 'the other song keeps its tags');
  assert.deepEqual(kept.withheld, []);
  assert.equal(rowFor(root, 'GDAY___D.HMI').classList.contains('own'), false);
});

test("the moments: a song given to one plays for its songs, the main menu takes only a file of the player's own", async () => {
  const { root } = await openPane();
  choose(fileInputs(root)[0], songFile('shanty.ogg'));
  await settle();
  const [own] = (await readPlayerMusic()).songs;
  tab(root, 'moments').click();
  rowFor(root, 'sea').click();
  assert.match(text(box(root)), /SEACALM\.HMI/);
  assert.equal(suggested(root)[0], 'shanty', "the player's songs first");
  assert.ok(suggested(root).includes('Day 1 (GDAY___D.HMI)'), "then the game's");
  songField(root, 'moment-add').value = 'atlantis';
  act(root, 'moment-add').click();
  assert.match(text(box(root).querySelector('.repl-refusal')), /No song is called atlantis/);
  songField(root, 'moment-add').value = 'shanty';
  act(root, 'moment-add').click();
  await settle();
  assert.deepEqual((await readPlayerMusic()).tags[own.name], [{ special: 'sea' }]);
  assert.equal(playerSongInstead(SEA_SONGS.calm), own.name);
  assert.ok(rowFor(root, 'sea').classList.contains('own'));
  assert.ok(!suggested(root).includes('shanty'), 'a song given to it is not offered again');
  songField(root, 'moment-add').value = 'gday___d.hmi';
  act(root, 'moment-add').click();
  await settle();
  assert.deepEqual((await readPlayerMusic()).tags['GDAY___D.HMI'], [{ special: 'sea' }], "a game song by its file's name");
  rowFor(root, 'intro').click();
  assert.deepEqual(suggested(root), ['shanty'], 'no game song can play in the main theme\'s place');
  rowFor(root, 'sea').click();
  act(root, 'moment-remove').click();
  await settle();
  assert.equal(playerSongInstead(SEA_SONGS.calm), 'GDAY___D.HMI', 'the song left for it');
  act(root, 'moment-remove').click();
  await settle();
  assert.equal(playerSongInstead(SEA_SONGS.calm), SEA_SONGS.calm, "none left: the sea's own");
});

test("a song named on a moment opens on its own tab: the game's on Game songs, the player's on Your songs", async () => {
  const { root } = await openPane();
  choose(fileInputs(root)[0], songFile('shanty.ogg'));
  await settle();
  const [own] = (await readPlayerMusic()).songs;
  await setSongTags(own.name, [{ special: 'arena' }]);
  await settle();
  tab(root, 'moments').click();
  rowFor(root, 'arena').click();
  type(root.querySelector('.repl-filter'), 'zzz');
  const links = acts(root, 'open-song');
  assert.deepEqual(links.map(text), ['ARENAMAR.HMI', 'ARENAWIN.HMI', 'shanty']);
  links[0].click();
  assert.ok(tab(root, 'songs').classList.contains('on'));
  assert.match(text(box(root).querySelector('.repl-title')), /ARENAMAR\.HMI/);
  assert.ok(rowFor(root, 'ARENAMAR.HMI').classList.contains('on'), 'picked in the list');
  assert.equal(root.querySelector('.repl-filter').value, '', 'a filter that hid it is cleared');
  tab(root, 'moments').click();
  acts(root, 'open-song').find((link) => link.dataset.song === own.name).click();
  assert.ok(tab(root, 'own').classList.contains('on'));
  assert.equal(text(box(root).querySelector('.repl-title')), 'shanty');
});

test('under each tag set: Loop this song, then Fade out or End after a number of loops, never both', async () => {
  const { root } = await openPane();
  await setSongTags('02.HMI', [{ mode: ['combat'] }, { type: ['tavern'] }, { special: 'arena' }, { special: 'court' }]);
  await settle();
  rowFor(root, '02.HMI').click();
  const places = () => box(root).querySelectorAll('.music-loops').map((rows) => rows.dataset.place);
  const tavern = tagsKey({ type: ['tavern'] });
  assert.deepEqual(places(), [tagsKey({ mode: ['combat'] }), tavern, tagsKey({ special: 'court' })], 'the arena\'s score loops its own');
  const rows = () => box(root).querySelectorAll('.music-loops').find((entry) => entry.dataset.place === tavern);
  const control = (act_) => [...rows().querySelectorAll('input'), ...rows().querySelectorAll('select')].find((node) => node.dataset.act === act_);
  const change = async (act_, value) => {
    const node = control(act_);
    Object.assign(node, value);
    node.onchange();
    await settle();
  };
  const kept = async () => (await readPlayerMusic()).looping;
  assert.equal(text(rows()).replace(/\s+/g, ''), 'LoopthissongFadeoutafter12345678910loopsEndafter12345678910loops');
  assert.deepEqual([control('loop-fade').disabled, control('loop-end').disabled], [true, true], 'both wait for the loop');
  await change('loop', { checked: true });
  assert.deepEqual(await kept(), [{ song: '02.HMI', place: tavern, ending: null, times: LOOP_TIMES_DEFAULT }]);
  assert.deepEqual([control('fade-times').disabled, control('loop-fade').disabled], [true, false]);
  await change('loop-fade', { checked: true });
  await change('fade-times', { value: '5' });
  assert.equal(control('fade-times').value, '5');
  assert.deepEqual(await kept(), [{ song: '02.HMI', place: tavern, ending: 'fade', times: 5 }]);
  await change('loop-end', { checked: true });
  assert.deepEqual([control('loop-fade').checked, control('loop-end').checked], [false, true], 'one at most');
  assert.deepEqual([control('fade-times').disabled, control('end-times').disabled], [true, false]);
  assert.deepEqual(await kept(), [{ song: '02.HMI', place: tavern, ending: 'end', times: 5 }], 'the number goes over');
  await change('end-times', { value: '1' });
  assert.match(text(rows()), /End after.*loop$/, 'one loop');
  assert.equal(control('end-times').getAttribute('aria-label'), 'End after 1 loop');
  await change('loop-end', { checked: false });
  assert.equal((await kept())[0].ending, null, 'loops on and on again');
  await change('loop', { checked: false });
  assert.deepEqual(await kept(), []);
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
  assert.deepEqual(await readPlayerMusic(), NOTHING);
});

test('two songs of the same title are told apart in a field by a number', async () => {
  const { root } = await openPane();
  choose(fileInputs(root)[0], songFile('Hymn.ogg'));
  await settle();
  choose(fileInputs(root)[0], songFile('Hymn.mp3'));
  await settle();
  const [first, second] = (await readPlayerMusic()).songs;
  tab(root, 'songs').click();
  rowFor(root, '03.HMI').click();
  assert.deepEqual(suggested(root), ['Hymn', 'Hymn (2)']);
  songField(root, 'replace').value = 'hymn (2)';
  act(root, 'replace').click();
  await settle();
  assert.deepEqual((await readPlayerMusic()).replacements, { '03.HMI': second.name });
  assert.notEqual(first.name, second.name);
});

test('Listen: off until the music has loaded; then the song asked as it is, and Stop gives back what played', async (t) => {
  const played = [];
  t.mock.method(music, 'playSong', (name, options) => (played.push([name, options]), true));
  t.mock.method(music, 'fadeOut', () => played.push(['fade out']));
  const { root } = await openPane();
  rowFor(root, '02.HMI').click();
  const listen = () => root.querySelector('.music-listen');
  assert.equal(listen().disabled, true);
  assert.match(text(box(root)), /once the game has loaded its music/, 'and says why');
  const wasEnabled = music.enabled;
  const wasCurrent = music._current;
  const wasAsked = music._asked;
  const wasLoop = music._loop;
  const wasPlayer = music.player;
  music.enabled = true;
  music.player = { playing: true };
  music._current = 'TAVERN.HMI';
  music._asked = 'TAVERN.HMI';
  music._loop = false;
  try {
    rowFor(root, 'GATEWAR1.HMI').click();
    assert.equal(text(listen()), 'Listen');
    assert.doesNotMatch(text(box(root)), /once the game has loaded its music/);
    listen().click();
    await settle();
    assert.deepEqual(played.at(-1), ['GATEWAR1.HMI', { exact: true }]);
    assert.ok(music.hasMadeSong('GATEWAR1.HMI'), 'a made song is made for its preview');
    assert.equal(text(listen()), 'Stop');
    music._current = 'GATEWAR1.HMI';
    listen().click();
    await settle();
    assert.deepEqual(played.at(-1), ['TAVERN.HMI', { exact: false, loop: false }], 'the song before, as the game asked it');
    assert.equal(text(listen()), 'Listen');
    music._current = 'TAVERN.HMI';
    listen().click();
    music._current = 'DUNGEON.HMI';
    const heard = played.length;
    listen().click();
    assert.equal(played.length, heard, 'the game moved the music on: Stop leaves it');
    music._current = 'TAVERN.HMI';
    listen().click();
    music._current = 'GATEWAR1.HMI';
    rowFor(root, '02.HMI').click();
    assert.deepEqual(played.at(-1), ['TAVERN.HMI', { exact: false, loop: false }], 'another song stops it');
    assert.equal(text(listen()), 'Listen');
    music._current = 'TAVERN.HMI';
    listen().click();
    music._current = '02.HMI';
    tab(root, 'moments').click();
    assert.deepEqual(played.at(-1), ['TAVERN.HMI', { exact: false, loop: false }], 'another tab stops it');
    tab(root, 'songs').click();
    music._current = 'TAVERN.HMI';
    listen().click();
    music._current = '02.HMI';
    releaseMusicPane();
    assert.deepEqual(played.at(-1), ['TAVERN.HMI', { exact: false, loop: false }], 'closing the menu stops it too');
  } finally {
    music.enabled = wasEnabled;
    music._current = wasCurrent;
    music._asked = wasAsked;
    music._loop = wasLoop;
    music.player = wasPlayer;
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
