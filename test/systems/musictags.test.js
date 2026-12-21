// The music tags: the ladder that ranks tag sets, how a set matches a place, and the two layers that choose a place's
// playlist - the player's own sets first, then the game's, which are DFU's playlists where AssignPlaylist plays them.
import test from 'node:test';
import assert from 'node:assert/strict';

import {
  MUSIC_TAG_LEVELS, tagRank, tagsMatch, normaliseTags, tagsKey, weatherTag, LOCATION_NAME_MAX_LENGTH, LOCATION_NAMES_MAX,
} from '../../src/systems/song/musicTags.js';
import { gameTagSets, playlistForPlace, setPlayerMusic, playerTagSets } from '../../src/systems/song/musicPlaylists.js';
import { musicPlaceOf } from '../../src/systems/song/taggedSongManager.js';
import { MUSIC_ENVIRONMENTS, playlistForEnvironment, DUNGEON_SONGS, TAVERN_SONGS } from '../../src/systems/song/songManager.js';

const HAMMERFELL_DAEDRA_FIGHT = {
  region: ['Hammerfell'], climate: ['mountain'], type: ['dungeonInterior'], enemies: ['daedra'], mode: ['combat'],
};
/** A Daedra dungeon in Sentinel's mountains, mid-fight: the region's name and its province's. */
const SENTINEL_DUNGEON_FIGHT = {
  weather: 'sunny', time: 'day', region: ['Sentinel', 'Hammerfell'], climate: 'mountain', type: 'dungeonInterior',
  enemies: 'daedra', mode: 'combat', location: ['Castle Sentinel Dungeon'],
};

test('the ladder: each level outranks every level below it together, so the owner\'s order holds', () => {
  assert.deepEqual([...MUSIC_TAG_LEVELS], ['weather', 'time', 'region', 'climate', 'type', 'enemies', 'mode', 'location']);
  const combat = { mode: ['combat'] };
  const placeOnly = { region: ['Hammerfell'], climate: ['mountain'], type: ['dungeonInterior'], enemies: ['daedra'] };
  assert.ok(tagRank(HAMMERFELL_DAEDRA_FIGHT) > tagRank(combat), 'Hammerfell/Mountain/Dungeon/Daedra/Combat beats Combat');
  assert.ok(tagRank(combat) > tagRank(placeOnly), 'Combat beats Hammerfell/Mountain/Dungeon/Daedra');
  const everythingBelowLocation = Object.fromEntries(MUSIC_TAG_LEVELS.slice(0, -1).map((level) => [level, ['x']]));
  assert.ok(tagRank({ location: ['Daggerfall'] }) > tagRank(everythingBelowLocation), 'a named place beats all the rest');
  assert.ok(tagRank({ region: ['Hammerfell'] }) > tagRank({ weather: ['rain'], time: ['night'] }), 'weather and time rank lowest');
  assert.equal(tagRank({ region: ['Sentinel', 'Hammerfell'] }), tagRank({ region: ['Hammerfell'] }), 'two values at one level are one level');
});

test('a set matches when each level it names holds one of the place\'s values; an open level matches anything', () => {
  assert.ok(tagsMatch(HAMMERFELL_DAEDRA_FIGHT, SENTINEL_DUNGEON_FIGHT), 'the province names the place as well as its region');
  assert.ok(tagsMatch({ region: ['Hammerfell'] }, SENTINEL_DUNGEON_FIGHT));
  assert.ok(tagsMatch({ region: ['Sentinel', 'Daggerfall'] }, SENTINEL_DUNGEON_FIGHT), 'a list at one level is any of it');
  assert.ok(!tagsMatch({ region: ['Daggerfall'] }, SENTINEL_DUNGEON_FIGHT));
  assert.ok(!tagsMatch({ ...HAMMERFELL_DAEDRA_FIGHT, mode: ['exploration'] }, SENTINEL_DUNGEON_FIGHT), 'every named level must hold');
  assert.ok(!tagsMatch({ enemies: ['undead'] }, { ...SENTINEL_DUNGEON_FIGHT, enemies: null }), 'a place with no value fails a named level');
  assert.ok(tagsMatch({ location: ['  castle SENTINEL dungeon '] }, SENTINEL_DUNGEON_FIGHT), 'a name matches whatever its case or spacing');
  // past the Bay: a province's region carries the province's name
  const skyrimWoods = { region: 'Skyrim', climate: 'mountainWoods', type: 'wilderness', time: 'night', weather: 'snow' };
  assert.ok(tagsMatch({ region: ['Skyrim'], climate: ['mountainWoods'] }, skyrimWoods));
  assert.ok(!tagsMatch({ region: ['Hammerfell'] }, skyrimWoods));
});

test('a special set plays only in its moment, and nothing else plays in a moment', () => {
  const court = { special: 'court', type: 'city', time: 'day', weather: 'sunny' };
  assert.ok(tagsMatch({ special: 'court' }, court));
  assert.ok(!tagsMatch({ type: ['city'] }, court), 'a place set is not the court\'s');
  assert.ok(!tagsMatch({ special: 'court' }, { ...court, special: null }), 'nor the court\'s a street\'s');
  assert.ok(tagsMatch({ special: 'court', region: ['Sentinel'] }, { ...court, region: 'Sentinel' }), 'a moment can be placed too');
});

test('tags from storage or a form keep known levels and values only, and a set naming nothing is no set', () => {
  assert.equal(normaliseTags(null), null);
  assert.equal(normaliseTags('dungeon'), null);
  assert.equal(normaliseTags({}), null);
  assert.equal(normaliseTags({ type: ['nowhere'], colour: ['red'] }), null, 'unknown values and levels go');
  assert.deepEqual(normaliseTags({ type: ['dungeonInterior', 'dungeonInterior', 'nowhere'], mode: 'combat' }), { type: ['dungeonInterior'] },
    'repeats go, and a level must be a list');
  assert.deepEqual(normaliseTags({ special: 'sea' }), { special: 'sea' });
  assert.equal(normaliseTags({ special: 'party' }), null);
  assert.deepEqual(normaliseTags({ region: ['Hammerfell', 'Atlantis', 'Daggerfall'] }), { region: ['Hammerfell', 'Daggerfall'] });
  const long = 'x'.repeat(LOCATION_NAME_MAX_LENGTH + 10);
  const names = normaliseTags({ location: ['  Daggerfall ', 'DAGGERFALL', '', 7, long, ...Array.from({ length: 12 }, (_, i) => `Town ${i}`)] });
  assert.equal(names?.location?.[0], 'Daggerfall', 'trimmed, and one entry per name whatever its case');
  assert.equal(names?.location?.[1].length, LOCATION_NAME_MAX_LENGTH, 'cut to length');
  assert.equal(names?.location?.length, LOCATION_NAMES_MAX);
  assert.ok(Object.isFrozen(names) && Object.isFrozen(names?.location));
});

test('one key for sets that match the same places, whatever the order of their values', () => {
  assert.equal(tagsKey({ region: ['Sentinel', 'Hammerfell'], location: ['Daggerfall'] }), tagsKey({ location: ['daggerfall '], region: ['Hammerfell', 'Sentinel'] }));
  assert.notEqual(tagsKey({ special: 'court' }), tagsKey({ special: 'sea' }));
  assert.notEqual(tagsKey({ region: ['Sentinel'] }), tagsKey({ climate: ['desert'] }));
});

test('the weather tag folds the sky\'s word as DFU does', () => {
  for (const [sky, tag] of [['sunny', 'sunny'], ['cloudy', 'cloudy'], ['overcast', 'overcast'], ['fog', 'overcast'],
    ['ashfall', 'overcast'], ['rain', 'rain'], ['thunder', 'rain'], ['snow', 'snow'], ['sandstorm', 'sunny'], [undefined, 'sunny']]) {
    assert.equal(weatherTag(sky), tag, sky);
  }
});

test('with nothing of the player\'s, every place plays the very array AssignPlaylist answers, General MIDI and FM', () => {
  setPlayerMusic();
  const skies = ['sunny', 'cloudy', 'overcast', 'fog', 'ashfall', 'rain', 'thunder', 'snow', 'sandstorm'];
  let checked = 0;
  for (const fm of [false, true]) {
    for (const environment of MUSIC_ENVIRONMENTS) {
      for (const night of [false, true]) {
        for (const weather of skies) {
          for (const arrested of [false, true]) {
            const answer = playlistForPlace(musicPlaceOf({ environment, night, weather, arrested }), { fm });
            assert.equal(answer?.playlist, playlistForEnvironment(environment, { night, weather, arrested, fm }),
              `${environment} ${night ? 'night' : 'day'} ${weather}${arrested ? ' arrested' : ''}${fm ? ' FM' : ''}`);
            assert.equal(answer?.layer, 'game');
            checked++;
          }
        }
      }
    }
  }
  assert.equal(checked, 2 * MUSIC_ENVIRONMENTS.length * 2 * skies.length * 2);
  assert.ok(gameTagSets(true).every((set) => set.id.startsWith('game:fm:')) && gameTagSets(false).every((set) => set.id.startsWith('game:gm:')));
});

test('a player\'s set outranks the game\'s everywhere it matches: a Hammerfell song plays in its taverns and dungeons too', () => {
  try {
    setPlayerMusic({ songs: [{ song: 'my:hammerfell', tags: [{ region: ['Hammerfell'] }] }] });
    const tavern = musicPlaceOf({ environment: 'tavern', region: ['Sentinel', 'Hammerfell'] });
    assert.deepEqual(playlistForPlace(tavern), { playlist: ['my:hammerfell'], layer: 'player', loops: new Map() });
    const highRock = musicPlaceOf({ environment: 'tavern', region: ['Daggerfall', 'High Rock'] });
    assert.equal(playlistForPlace(highRock)?.playlist, TAVERN_SONGS, 'outside Hammerfell the game\'s own play');
  } finally {
    setPlayerMusic();
  }
});

test('within the player\'s sets the ladder decides, a named place beats all, and equal ranks play together in order', () => {
  try {
    setPlayerMusic({ songs: [
      { song: 'my:combat', tags: [{ mode: ['combat'] }] },
      { song: 'my:hammerfell-daedra', tags: [HAMMERFELL_DAEDRA_FIGHT, { region: ['Hammerfell'], type: ['dungeonInterior'], enemies: ['daedra'] }] },
      { song: 'my:other-daedra', tags: [{ region: ['Hammerfell'], type: ['dungeonInterior'], enemies: ['daedra'] }] },
      { song: 'my:castle', tags: [{ location: ['castle sentinel dungeon'] }] },
    ] });
    assert.equal(playerTagSets().length, 4, 'songs sharing a tag set share one');
    const fight = musicPlaceOf({ environment: 'dungeonInterior', region: ['Sentinel', 'Hammerfell'], climate: 'mountain', enemies: 'daedra', mode: 'combat' });
    assert.deepEqual(playlistForPlace(fight)?.playlist, ['my:hammerfell-daedra'], 'the longer tag list wins at Combat');
    const exploring = musicPlaceOf({ environment: 'dungeonInterior', region: ['Sentinel', 'Hammerfell'], climate: 'mountain', enemies: 'daedra', mode: 'exploration' });
    assert.deepEqual(playlistForPlace(exploring)?.playlist, ['my:hammerfell-daedra', 'my:other-daedra'], 'one set, two songs, in order');
    const elsewhere = musicPlaceOf({ environment: 'wilderness', region: ['Daggerfall', 'High Rock'], mode: 'combat' });
    assert.deepEqual(playlistForPlace(elsewhere)?.playlist, ['my:combat']);
    assert.deepEqual(playlistForPlace({ ...fight, location: ['Castle Sentinel Dungeon'] })?.playlist, ['my:castle']);

    setPlayerMusic({ songs: [
      { song: 'my:a', tags: [{ region: ['Hammerfell'] }] },
      { song: 'my:b', tags: [{ region: ['Sentinel'] }] },
      { song: 'my:a', tags: [{ region: ['Sentinel'] }] },
    ] });
    const sentinel = musicPlaceOf({ environment: 'city', region: ['Sentinel', 'Hammerfell'] });
    const first = playlistForPlace(sentinel)?.playlist;
    assert.deepEqual(first, ['my:a', 'my:b'], 'two sets of one rank merge, without repeats');
    assert.equal(playlistForPlace(sentinel)?.playlist, first, 'and the same array answers again, so the place keeps its song');
  } finally {
    setPlayerMusic();
  }
});

test('the player\'s moments: a court song plays when arrested, and a place song does not', () => {
  try {
    setPlayerMusic({ songs: [{ song: 'my:court', tags: [{ special: 'court' }] }, { song: 'my:city', tags: [{ type: ['city'] }] }] });
    assert.deepEqual(playlistForPlace(musicPlaceOf({ environment: 'city', arrested: true }))?.playlist, ['my:court']);
    assert.deepEqual(playlistForPlace(musicPlaceOf({ environment: 'city' }))?.playlist, ['my:city']);
  } finally {
    setPlayerMusic();
  }
});

test('a game song taken out of one place leaves that place only; untouched sets keep DFU\'s arrays; an emptied set is silence', () => {
  const dungeonPlace = tagsKey({ type: ['dungeonInterior'] });
  const castlePlace = tagsKey({ type: ['castle'] });
  const tavernPlace = tagsKey({ type: ['tavern'] });
  try {
    setPlayerMusic({ withheld: [
      { song: 'DUNGEON.HMI', place: dungeonPlace }, { song: 'GDNGN10.HMI', place: dungeonPlace }, { song: 'GPALAC.HMI', place: castlePlace },
    ] });
    const dungeon = playlistForPlace(musicPlaceOf({ environment: 'dungeonInterior' }))?.playlist;
    assert.deepEqual(dungeon, DUNGEON_SONGS.filter((song) => song !== 'DUNGEON.HMI' && song !== 'GDNGN10.HMI'));
    assert.ok(!playlistForPlace(musicPlaceOf({ environment: 'castle' }))?.playlist.includes('GPALAC.HMI'), 'out of the castles');
    const overcastDay = playlistForPlace(musicPlaceOf({ environment: 'city', weather: 'overcast' }))?.playlist;
    assert.ok(overcastDay?.includes('GPALAC.HMI'), 'still in the overcast days it also plays in');
    assert.equal(playlistForPlace(musicPlaceOf({ environment: 'tavern' }))?.playlist, TAVERN_SONGS);
    setPlayerMusic({ withheld: TAVERN_SONGS.map((song) => ({ song, place: tavernPlace })) });
    assert.equal(playlistForPlace(musicPlaceOf({ environment: 'tavern' })), null);
  } finally {
    setPlayerMusic();
  }
});

test('bad entries from storage are passed over, not thrown on', () => {
  try {
    setPlayerMusic({ songs: [null, { song: '' }, { song: 'my:a', tags: 'dungeon' }, { song: 'my:b', tags: [{}, { type: ['nowhere'] }] }, { song: 'my:c', tags: [{ type: ['shop'] }] }],
      withheld: [7, 'GSHOP.HMI', { song: 'GSHOP.HMI' }, { place: 3 }] });
    assert.deepEqual(playerTagSets().map((set) => set.songs), [['my:c']]);
  } finally {
    setPlayerMusic();
  }
});
