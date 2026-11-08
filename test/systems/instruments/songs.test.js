// The songs: their scores, a performance judged, the songbook, the song sheets and the buff a song leaves.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  SONGS, SONG_PARTS, SONG_INDEX_MAX, STARTER_SONG, readLine, chordTone, chordLine, drumLine, songOf, songIndexOf,
  partNotes, songSeconds, barSeconds, stepSeconds,
} from '../../../src/systems/instruments/songScores.js';
import {
  createPerformance, judgePress, sweepMisses, performanceQuality, performanceDone, joinBar, soloStartMs, laneNotes,
  LANE_LEAD_S, HIT_GREAT_S, HIT_GOOD_S, GOOD_WORTH, START_STEP_MS,
} from '../../../src/systems/instruments/performance.js';
import { knowsSong, learnSong, songsKnown, readSongbook, songCount, _resetSongbookForTests } from '../../../src/systems/instruments/songbook.js';
import {
  SONG_SHEET_BASE, sheetSongOf, mintSongSheet, readSongSheet, songSheetFind, sheetPool, songSheetForKill, SONG_SHEET_CHANCE,
} from '../../../src/systems/instruments/songSheets.js';
import {
  SONG_BUFFS, SONG_BUFF_MINUTES, SONG_BUFF_KIND, SONG_BUFF_CHANNELS, songBuffRounds, grantSongBuff, songBuffOf, songBuffFold,
} from '../../../src/systems/instruments/songBuffs.js';
import { computeEntityMods } from '../../../src/systems/entityMods.js';
import { SKILLS } from '../../../src/systems/skills.js';
import { MUSIC_SHEET_TEMPLATE } from '../../../src/systems/musicSheetRow.js';
import { itemUseHandler } from '../../../src/systems/item/itemTemplates.js';
import { mintSheet, _resetMusicBoxForTests } from '../../../src/systems/musicBox.js';
import { modSaveRecords } from '../../../src/systems/modSaveData.js';
import { PROVINCES } from '../../../src/world/tamriel/tamrielGeography.js';
import { INSTRUMENT_KINDS } from '../../../src/systems/instruments/instrumentIds.js';

// ── THE SCORES ───────────────────────────────────────────────────────────────────────────────────────────────────

test('SONG1: the table - its songs in their index order (a sheet and the wire name a song by it), the starter first', () => {
  assert.deepEqual(SONGS.map((s) => s.key), [
    'simple-air', 'wayrest-rose', 'sentinel-sands', 'throat-night', 'ash-wind', 'ruby-road', 'under-hist', 'two-moons',
    'green-pact', 'tower-light', 'lantern-waltz', 'long-road',
  ]);
  assert.equal(STARTER_SONG, 'simple-air');
  assert.ok(SONGS.length <= SONG_INDEX_MAX);
  assert.deepEqual(SONG_PARTS, INSTRUMENT_KINDS);
  assert.equal(songIndexOf('two-moons'), 7);
  assert.equal(songOf(7)?.key, 'two-moons');
  assert.equal(songOf('nope'), null);
  assert.equal(songOf(SONGS.length), null);
});

test('SONG2: every song is whole - sixteen bars, all four parts the bars long, every note one of the eight keys, 20 to 45 seconds, no part past three notes a second', () => {
  for (const s of SONGS) {
    assert.equal(s.bars, 16, s.key);
    assert.deepEqual(Object.keys(s.parts), [...SONG_PARTS], s.key);
    for (const part of SONG_PARTS) {
      const notes = s.parts[part];
      assert.ok(notes.length > 0, `${s.key} ${part}`);
      for (const [step, key, held] of notes) {
        assert.ok(key >= 1 && key <= 8, `${s.key} ${part} key ${key}`);
        assert.ok(held >= 1 && step + held <= s.bars * s.barSteps, `${s.key} ${part} step ${step}`);
      }
      assert.ok(notes.length / songSeconds(s) <= 3, `${s.key} ${part} density`);
    }
    assert.ok(songSeconds(s) >= 20 && songSeconds(s) <= 45, `${s.key} ${songSeconds(s)}`);
  }
});

test('SONG3: TAMRIEL-WIDE - every province of the nine has a song of its own; the rest are anywhere\'s', () => {
  const homes = new Set(SONGS.map((s) => s.home).filter(Boolean));
  assert.deepEqual([...homes].sort(), PROVINCES.map((p) => p.key).sort());
  assert.deepEqual(SONGS.filter((s) => s.home == null).map((s) => s.key), ['simple-air', 'lantern-waltz', 'long-road']);
});

test('SONG4: a line is read a step a character - a key, a hold, a rest; a wrong bar or a stray character throws', () => {
  assert.deepEqual(readLine('1-.3|5---', 4), [[0, 1, 2], [3, 3, 1], [4, 5, 4]]);
  assert.throws(() => readLine('1-.|5---', 4), /a bar of 3 steps/);
  assert.throws(() => readLine('1x..', 4), /no such step/);
  assert.throws(() => readLine('-1..', 4), /a hold with no note/);
  assert.throws(() => readLine('1.-.', 4), /a hold with no note/);
});

test('SONG5: the Lute\'s line is its chords\' tones folded into the eight keys; the Tambourine\'s a beat, a fill each fourth bar and an end', () => {
  assert.deepEqual([1, 5, 7].map((r) => ['r', 't', 'f', 'o'].map((t) => chordTone(r, t))), [[1, 3, 5, 8], [5, 7, 2, 5], [7, 2, 4, 7]]);
  assert.equal(chordLine([1, 5], 'r-f.'), '1-5.|5-2.');
  assert.equal(drumLine(5, 'a', 'b', 'c'), 'a|a|a|b|c');
  assert.equal(drumLine(8, 'a', 'b', 'c'), 'a|a|a|b|a|a|a|c');
});

test('SONG6: a part\'s notes in time - each step the song\'s pace, its bar counted', () => {
  const s = /** @type {any} */ (songOf('simple-air'));
  assert.equal(stepSeconds(s), 60 / 200);
  assert.equal(barSeconds(s), 8 * 0.3);
  const n = partNotes(s, 'flute');
  assert.deepEqual(n.slice(0, 3), [
    { at: 0, key: 1, held: 0.6, bar: 0 },
    { at: 0.6, key: 2, held: 0.6, bar: 0 },
    { at: 1.2, key: 3, held: 0.6, bar: 0 },
  ]);
  assert.deepEqual(partNotes(s, 'harp'), []);
});

// ── A PERFORMANCE ────────────────────────────────────────────────────────────────────────────────────────────────

test('PERF1: a press in the great window is great, in the good one good, outside it or of another key a stray; a note gone by unjudged is a miss', () => {
  const p = /** @type {any} */ (createPerformance({ song: 'simple-air', part: 'flute', startMs: 10_000 }));
  assert.equal(p.notes.length, partNotes(/** @type {any} */ (songOf('simple-air')), 'flute').length);
  assert.equal(judgePress(p, 1, 10_000 + HIT_GREAT_S * 1000), 'great');
  assert.equal(judgePress(p, 1, 10_600), 'stray', 'the next note is key 2');
  assert.equal(judgePress(p, 2, 10_600 + (HIT_GREAT_S * 1000 + 10)), 'good');
  assert.equal(judgePress(p, 3, 11_200 + HIT_GOOD_S * 1000 + 1), 'stray', 'past the good window');
  assert.deepEqual([...p.marks.slice(0, 3)], [2, 1, -1], 'the late press found nothing; the note is a miss once its window closed');
  assert.equal(performanceQuality(p), (1 + GOOD_WORTH + 0) / 3);
  assert.equal(sweepMisses(p, 10_000 + 6_000), p.notes.filter((n) => n.at * 1000 < 6000 - HIT_GOOD_S * 1000).length - 3);
});

test('PERF2: a player joining is judged from the first bar the lane shows whole; a song started alone begins the lane\'s lead away on a whole step', () => {
  const s = /** @type {any} */ (songOf('simple-air'));
  const barMs = barSeconds(s) * 1000;
  assert.equal(joinBar(s, 0, -LANE_LEAD_S * 1000), 0);
  assert.equal(joinBar(s, 0, 1), 2, 'a moment in: the lead reaches into the second bar, so the third is the first whole');
  assert.equal(joinBar(s, 0, 15 * barMs), -1, 'no bar left to come in at');
  const p = /** @type {any} */ (createPerformance({ song: s.key, part: 'lute', startMs: 0, fromBar: 2 }));
  assert.ok(p.notes.every((n) => n.bar >= 2));
  assert.equal(soloStartMs(1234), Math.ceil((1234 + LANE_LEAD_S * 1000) / START_STEP_MS) * START_STEP_MS);
  assert.equal(createPerformance({ song: 'nope', part: 'lute', startMs: 0 }), null);
  assert.equal(createPerformance({ song: s.key, part: 'harp', startMs: 0 }), null);
});

test('PERF3: the song ends past its last bar and the good window; the lane shows the notes to come inside the lead, each with its mark', () => {
  const s = /** @type {any} */ (songOf('throat-night'));
  const p = /** @type {any} */ (createPerformance({ song: s.key, part: 'recorder', startMs: 0 }));
  assert.equal(performanceDone(p, songSeconds(s) * 1000), false);
  assert.equal(performanceDone(p, songSeconds(s) * 1000 + HIT_GOOD_S * 1000 + 1), true);
  const lane = laneNotes(p, -1000);
  assert.ok(lane.length > 0 && lane.every((n) => n.down >= 0 && n.down <= 1 && n.mark === 0));
  assert.equal(lane[0].key, p.notes[0].key);
});

// ── THE SONGBOOK ─────────────────────────────────────────────────────────────────────────────────────────────────

test('BOOK1: every bard knows the starter; a song learned is known with its day; a save keeps the found ones and drops what is no song', () => {
  _resetSongbookForTests();
  assert.equal(knowsSong(STARTER_SONG), true);
  assert.equal(knowsSong('green-pact'), false);
  assert.equal(learnSong('green-pact', 20_000), true);
  assert.equal(learnSong('green-pact', 20_001), false, 'known already');
  assert.equal(learnSong(STARTER_SONG, 1), false);
  assert.equal(learnSong('nope', 1), false);
  assert.deepEqual(songsKnown().map((s) => s.key), ['simple-air', 'green-pact']);
  assert.deepEqual(songCount(), { held: 2, total: SONGS.length });
  assert.deepEqual(modSaveRecords().songbook, { songs: { 'green-pact': 20_000 } });
  assert.deepEqual(readSongbook({ songs: { 'green-pact': 3, nope: 1, 'ash-wind': -1, [STARTER_SONG]: 2, 'two-moons': 1.5 } }), { songs: { 'green-pact': 3 } });
  assert.deepEqual(readSongbook(null), { songs: {} });
  _resetSongbookForTests();
});

// ── THE SHEETS ───────────────────────────────────────────────────────────────────────────────────────────────────

test('SHEET1: a song sheet is the music box\'s Sheet music, its message past the tunes; read, its song is learned and the sheet spent; known, it is kept to sell', () => {
  _resetSongbookForTests();
  _resetMusicBoxForTests();
  const sheet = /** @type {any} */ (mintSongSheet('ash-wind'));
  assert.equal(sheet.templateIndex, MUSIC_SHEET_TEMPLATE);
  assert.equal(sheet.message, SONG_SHEET_BASE + songIndexOf('ash-wind'));
  assert.equal(sheet.name, 'Song sheet: Ash on the Wind');
  assert.equal(sheetSongOf(sheet), 'ash-wind');
  assert.equal(sheetSongOf(mintSheet('TAVERN')), null, 'a tune\'s sheet is no song');
  const use = /** @type {Function} */ (itemUseHandler(MUSIC_SHEET_TEMPLATE));
  const pack = [sheet];
  assert.match(use(sheet, pack).text, /You learned Ash on the Wind\./);
  assert.deepEqual(pack, [], 'spent');
  assert.equal(knowsSong('ash-wind'), true);
  const again = /** @type {any} */ (mintSongSheet('ash-wind'));
  const pack2 = [again];
  assert.equal(use(again, pack2).text, 'You already know Ash on the Wind. You can sell this sheet.');
  assert.equal(pack2.length, 1, 'kept');
  const tune = mintSheet('TAVERN');
  assert.match(use(tune, [tune]).text, /music box/, 'a tune\'s sheet is still the box\'s');
  assert.equal(readSongSheet({ templateIndex: 1, message: SONG_SHEET_BASE }, []), null);
  assert.equal(mintSongSheet('nope'), null);
  _resetSongbookForTests();
});

test('SHEET2: a sheet found is a song of the province it is found in or of anywhere, never the starter; one not yet known three times in four', () => {
  _resetSongbookForTests();
  assert.deepEqual(sheetPool('Skyrim').map((s) => s.key), ['throat-night', 'lantern-waltz', 'long-road']);
  assert.deepEqual(sheetPool('Elsweyr').map((s) => s.key), ['two-moons', 'lantern-waltz', 'long-road']);
  assert.deepEqual(sheetPool(null).map((s) => s.key), ['lantern-waltz', 'long-road'], 'at sea: anywhere\'s');
  learnSong('throat-night', 1);
  const seq = (...v) => { let i = 0; return () => v[i++]; };
  assert.equal(songSheetFind('Skyrim', seq(0.1, 0)), 'lantern-waltz', 'the fresh ones first');
  assert.equal(songSheetFind('Skyrim', seq(0.9, 0)), 'throat-night', 'a quarter of the time any of the pool');
  _resetSongbookForTests();
});

test('SHEET3: a foe of my killing blow drops a song sheet SONG_SHEET_CHANCE of the time, once a body, into my pack with a word', () => {
  _resetSongbookForTests();
  const me = { items: [] };
  const said = [];
  const door = { player: () => me, say: (s) => said.push(s), lairHere: () => ({ px: 0, py: 0 }) };
  const foe = {};
  assert.equal(songSheetForKill(foe, door, () => SONG_SHEET_CHANCE), null, 'the roll missed');
  assert.equal(songSheetForKill(foe, door, () => 0), null, 'a body rolls once');
  const sheet = songSheetForKill({}, door, () => 0);
  assert.ok(sheet && me.items.includes(sheet));
  assert.match(said[0], /^You found a song sheet: /);
  _resetSongbookForTests();
});

// ── THE BUFF ─────────────────────────────────────────────────────────────────────────────────────────────────────

test('BUFF1: each song has its buff, sideways of combat - non-combat skills and comforts, never an attribute, a blow or a guard', () => {
  assert.deepEqual(Object.keys(SONG_BUFFS), SONGS.map((s) => s.key));
  const combat = [SKILLS.ShortBlade, SKILLS.LongBlade, SKILLS.HandToHand, SKILLS.Axe, SKILLS.BluntWeapon, SKILLS.Archery, SKILLS.CriticalStrike,
    SKILLS.Dodging, SKILLS.Backstabbing, SKILLS.Destruction, SKILLS.Restoration, SKILLS.Illusion, SKILLS.Alteration, SKILLS.Thaumaturgy, SKILLS.Mysticism];
  for (const [key, b] of Object.entries(SONG_BUFFS)) {
    for (const k of Object.keys(b)) assert.ok(k === 'skills' || SONG_BUFF_CHANNELS.includes(k), `${key}: ${k}`);
    for (const id of Object.keys(/** @type {any} */ (b).skills ?? {})) assert.ok(!combat.includes(Number(id)), `${key}: skill ${id}`);
  }
  assert.deepEqual(SONG_BUFFS['throat-night'], { coldDegrees: 8, skills: { [SKILLS.Climbing]: 10 } });
});

test('BUFF2: it lasts by the parts played, 120 to 360 game minutes, scaled from half to whole by the playing - never stronger', () => {
  assert.deepEqual(SONG_BUFF_MINUTES, [120, 180, 240, 360]);
  assert.deepEqual([1, 2, 3, 4].map((p) => songBuffRounds(p, 1)), [120, 180, 240, 360]);
  assert.deepEqual([1, 2, 3, 4].map((p) => songBuffRounds(p, 0)), [60, 90, 120, 180]);
  assert.equal(songBuffRounds(3, 0.5), 180);
  assert.equal(songBuffRounds(9, 2), 360, 'held to four parts and a whole quality');
  assert.equal(songBuffRounds(0, NaN), 60);
});

test('BUFF3: one song\'s buff at a time - a new song\'s replaces it, the same song\'s is renewed and never shortened; its fold carries its skills and comforts', () => {
  const e = { activeEffects: [], skills: {} };
  const a = /** @type {any} */ (grantSongBuff(e, 'throat-night', 4, 1));
  assert.equal(a.kind, SONG_BUFF_KIND);
  assert.equal(a.roundsRemaining, 360 - 1, 'the bundle\'s first round taken as it is laid on');
  assert.equal(a.bundleName, 'The Long Night of the Throat');
  assert.equal(computeEntityMods(e).skills[SKILLS.Climbing], 10);
  assert.equal(e._mods.coldDegrees, 8);
  assert.equal(grantSongBuff(e, 'throat-night', 1, 0), null, 'a shorter one of the same song never cuts it');
  const b = /** @type {any} */ (grantSongBuff(e, 'wayrest-rose', 1, 0));
  assert.equal(e.activeEffects.filter((x) => x.kind === SONG_BUFF_KIND).length, 1);
  assert.equal(songBuffOf(e), b);
  assert.deepEqual(songBuffFold(e), { skills: { [SKILLS.Etiquette]: 10, [SKILLS.Mercantile]: 10 } });
  assert.equal(computeEntityMods(e).skills[SKILLS.Climbing] ?? 0, 0, 'the old song\'s gone');
  b.roundsRemaining = 0;
  assert.equal(songBuffFold(e), null, 'run out, it carries nothing');
  assert.equal(grantSongBuff(e, 'nope', 1, 1), null);
  assert.equal(grantSongBuff(null, 'throat-night', 1, 1), null);
});

test('SHEET4: TAMRIEL-WIDE - a sheet found past the Bay is that province\'s: each province\'s own pixel reads as it, and a kill there drops its song or anywhere\'s', async () => {
  const { PROVINCES: provinces } = await import('../../../src/world/tamriel/tamrielGeography.js');
  const { pictureToBay, inBay } = await import('../../../src/world/tamriel/tamrielFrame.js');
  const { provinceOfPixel, sheetProvince } = await import('../../../src/systems/instruments/songSheets.js');
  for (const p of provinces) {
    const [x, y] = pictureToBay(...p.label);
    const px = Math.floor(x), py = Math.floor(y);
    assert.equal(inBay(px, py), false, `${p.key}: a pixel past the Bay`);
    assert.equal(provinceOfPixel(px, py), p.key);
  }
  const morrowind = provinces.find((p) => p.key === 'Morrowind');
  const [mx, my] = pictureToBay(...morrowind.label);
  assert.equal(sheetProvince({ lairHere: () => ({ px: Math.floor(mx), py: Math.floor(my) }) }), 'Morrowind');
  const hammerfell = provinces.find((p) => p.key === 'Hammerfell');
  const [hx, hy] = pictureToBay(...hammerfell.label);
  const dungeon = { lairHere: () => ({ underground: { px: Math.floor(hx), py: Math.floor(hy), name: 'a lair', region: -1 } }) };
  assert.equal(sheetProvince(dungeon), 'Hammerfell', 'underground: the dungeon\'s own pixel (dungeonContext.js lairHere)');
  assert.equal(sheetProvince({ lairHere: () => null }), 'Hammerfell', 'no word: the last province known');
  assert.equal(sheetProvince({ lairHere: () => ({ px: Math.floor(mx), py: Math.floor(my) }) }), 'Morrowind');
  _resetSongbookForTests();
  const me = { items: [] };
  songSheetForKill({}, { player: () => me, say: () => {}, lairHere: () => ({ px: Math.floor(mx), py: Math.floor(my) }) }, () => 0);
  assert.ok(['ash-wind', 'lantern-waltz', 'long-road'].includes(/** @type {string} */ (sheetSongOf(me.items[0]))));
});
