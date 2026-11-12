// The songs played near the player: the parts scheduled on the audio clock, the songs heard and the buff given, the
// songs a player can join, the NPCs' set, other players' poses, the shared clock, the wire's law, the keys, the host's
// frame, the stage and the minstrel's sale.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import {
  setMusicSource, clearMusicSources, musicSourceIds, liveMusicFrame, joinableSongs, npcSongAt, notePlayed,
  NPC_SLOT_MS, NPC_LEAD_MS, SONG_HEAR_M, MUSIC_HOLD_M, MUSIC_EARSHOT_M, SCHEDULE_AHEAD_S, SOURCE_TTL_MS, _resetLiveMusicForTests,
} from '../../../src/systems/instruments/liveMusic.js';
import { SONGS, songOf, songSeconds, partNotes, barSeconds, songIndexOf, SONG_INDEX_MAX } from '../../../src/systems/instruments/songScores.js';
import { SONG_BUFF_KIND } from '../../../src/systems/instruments/songBuffs.js';
import {
  MUSICIAN_FLATS, musicianKindOf, isMusicianFlat, minstrelKindOf, minstrelFlatOf, nameHash,
} from '../../../src/systems/instruments/musicianIds.js';
import { publishPlacedMusicians, setInteriorMusicRoom, interiorMusicRoom, leaveInteriorMusicRoom, NPC_MUSIC_HEIGHT_M } from '../../../src/systems/instruments/npcMusicians.js';
import { worldPixelKey } from '../../../src/world/worldWide/worldGrid.js';
import { PeerMusic, unwrapStart, PEER_INSTRUMENT_HEIGHT_M } from '../../../src/net/peer/peerMusic.js';
import { sharedNowMs, setSharedClockRough, sharedClockDue, sharedClockAnswer, sharedClockFine, _resetSharedClockForTests } from '../../../src/net/sharedClock.js';
import {
  validPose, poseChanged, slimPose, parseClient, validClockIn, validClockOut, relaySupportsClock, CLOCK_RELAY_MIN,
  POSE_INSTRUMENT_KINDS, POSE_SONG_MAX, POSE_SONG_TS_MOD, POSE_FREE_NOTE_MIN, POSE_FREE_NOTE_MAX, RELAY_VERSION,
} from '../../../src/net/wire.js';
import {
  raiseInstrument, lowerInstrument, startPerformance, stopPerformance, currentPerformance, keepPerformance, playNote,
  instrumentPose, instrumentKey, instrumentKeyOfAction, setInstrumentMenu, SONGBOOK_KEY, STOP_KEY, instrumentMenuOpen, instrumentNav,
} from '../../../src/systems/instruments/instrumentPlay.js';
import { INSTRUMENT_KINDS, LUTE_TEMPLATE, TAMBOURINE_TEMPLATE } from '../../../src/systems/instruments/instrumentIds.js';
import { createInstrument } from '../../../src/systems/instruments/instrumentItems.js';
import { performanceFrame, songsHoldMusic, _resetPerformanceHostForTests } from '../../../src/scenes/performanceHost.js';
import { songbookRows, songBuffWords, createSongStage, SONGBOOK_ROWS } from '../../../src/ui/songStage.js';
import { minstrelBook, minstrelOffers } from '../../../src/scenes/livingWorld/minstrelOffer.js';
import { _resetSongbookForTests, learnSong, knowsSong } from '../../../src/systems/instruments/songbook.js';
import { SONG_SHEET_PRICE, sheetSongOf } from '../../../src/systems/instruments/songSheets.js';
import { HIT_GREAT_S } from '../../../src/systems/instruments/performance.js';
import { NOTE_LAYOUT_PREF } from '../../../src/systems/instruments/noteKeys.js';
import { setPref } from '../../../src/systems/uiPrefs.js';
import { instrumentKeyOf } from '../../../src/ui/instrumentKeys.js';

const L0 = { x: 0, y: 0, z: 0 };
const frame = (o) => liveMusicFrame({ mine: null, kind: null, listener: L0, entity: null, ctxNow: 100, sound: () => {}, ...o });

// ── THE PARTS, IN TIME ───────────────────────────────────────────────────────────────────────────────────────────

test('LIVE1: a player\'s part near me is asked for a moment ahead on the audio clock, each note once, at its place; a note gone by is never played late', () => {
  _resetLiveMusicForTests();
  const song = SONGS[0];
  const played = [];
  const sound = (part, key, pos, at) => played.push([part, key, pos[0], +at.toFixed(3)]);
  setMusicSource('peer:a', { who: 'peer', song: 0, part: 'flute', startMs: 10_000, pos: [3, 0, 0], quality: 1 }, Date.now());
  frame({ nowMs: 10_000, sound });
  const due = partNotes(song, 'flute').filter((n) => n.at <= SCHEDULE_AHEAD_S);
  assert.deepEqual(played, due.map((n) => ['flute', n.key, 3, +(100 + n.at).toFixed(3)]));
  frame({ nowMs: 10_000, sound });
  assert.equal(played.length, due.length, 'once each');
  const before = played.length;
  frame({ nowMs: 13_000, sound, ctxNow: 103 });
  const gone = partNotes(song, 'flute').filter((n) => n.at > SCHEDULE_AHEAD_S && n.at * 1000 < 3000 - 50).length;
  assert.equal(played.length - before, partNotes(song, 'flute').filter((n) => n.at * 1000 >= 3000 - 50 && n.at <= 3 + SCHEDULE_AHEAD_S).length);
  assert.ok(gone > 0, 'the frames between were skipped, and those notes with them');
  _resetLiveMusicForTests();
});

test('LIVE2: a part out of earshot is not played; a part played poorly is patchy to the others, a whole one never', () => {
  _resetLiveMusicForTests();
  const played = [];
  setMusicSource('peer:far', { who: 'peer', song: 0, part: 'lute', startMs: 0, pos: [MUSIC_EARSHOT_M + 1, 0, 0], quality: 1 });
  frame({ nowMs: 0, sound: () => played.push(1) });
  assert.equal(played.length, 0);
  assert.equal(notePlayed(0.9, 'x', 3), true);
  const kept = Array.from({ length: 400 }, (_, i) => notePlayed(0.45, 'seed', i)).filter(Boolean).length;
  assert.ok(kept > 150 && kept < 250, `about half kept (${kept})`);
  assert.equal(Array.from({ length: 400 }, (_, i) => notePlayed(0, 'seed', i)).filter(Boolean).length > 100, true, 'never under a third or so');
  _resetLiveMusicForTests();
});

test('LIVE3: a song played by players and heard for most of it leaves its buff when it ends - its parts counted, its quality the players\' mean; an NPC\'s song none', () => {
  _resetLiveMusicForTests();
  const song = songOf('wayrest-rose');
  const len = songSeconds(song) * 1000;
  const me = { activeEffects: [], skills: {} };
  const buffs = [];
  const at = (t, srcs) => {
    for (const [id, s] of srcs) setMusicSource(id, s);
    return frame({ nowMs: t, entity: me, onBuff: (s, k) => buffs.push(k) });
  };
  const both = [
    ['peer:a', { who: 'peer', song: 1, part: 'lute', startMs: 0, pos: [2, 0, 0], quality: 1 }],
    ['peer:b', { who: 'peer', song: 1, part: 'flute', startMs: 0, pos: [-2, 0, 0], quality: 0.5 }],
  ];
  for (let t = 0; t <= len; t += 200) at(t, both);
  clearMusicSources('peer:');
  at(len + 400, []);
  assert.deepEqual(buffs, ['wayrest-rose']);
  const e = me.activeEffects.find((a) => a.kind === SONG_BUFF_KIND);
  assert.equal(e.roundsRemaining + 1, Math.round(180 * (0.5 + 0.5 * 0.75)), 'two parts, a mean quality of three quarters');
  // an NPC's song, heard whole: nothing
  const me2 = { activeEffects: [], skills: {} };
  const room = 'tavern:1';
  const set = /** @type {any} */ (npcSongAt(room, NPC_LEAD_MS + 1));
  const end = set.startMs + songSeconds(SONGS[set.song]) * 1000;
  for (let t = set.startMs; t <= end + 400; t += 200) {
    setMusicSource('npc:x', { who: 'npc', part: 'lute', pos: [1, 0, 0], room });
    frame({ nowMs: t, entity: me2 });
  }
  assert.equal(me2.activeEffects.length, 0);
  _resetLiveMusicForTests();
});

test('LIVE4: a song stopped early, or heard for less than three quarters of it, leaves nothing', () => {
  _resetLiveMusicForTests();
  const me = { activeEffects: [], skills: {} };
  const src = { who: 'peer', song: 0, part: 'lute', startMs: 0, pos: [2, 0, 0], quality: 1 };
  const len = songSeconds(SONGS[0]) * 1000;
  for (let t = 0; t <= len / 2; t += 200) { setMusicSource('peer:a', src); frame({ nowMs: t, entity: me }); }
  clearMusicSources('peer:');
  frame({ nowMs: len / 2 + 200, entity: me });
  assert.equal(me.activeEffects.length, 0, 'stopped early');
  for (let t = 0; t <= len; t += 200) { setMusicSource('peer:a', { ...src, pos: t < len * 0.3 ? [2, 0, 0] : [SONG_HEAR_M + 1, 0, 0] }); frame({ nowMs: t, entity: me }); }
  clearMusicSources('peer:');
  frame({ nowMs: len + 400, entity: me });
  assert.equal(me.activeEffects.length, 0, 'walked away');
  _resetLiveMusicForTests();
});

test('LIVE5: my own song, played to its end, leaves its buff on me too - one part', () => {
  _resetLiveMusicForTests();
  const me = { activeEffects: [], skills: {} };
  const song = SONGS[0];
  const len = songSeconds(song) * 1000;
  const mine = { song, part: 'lute', startMs: 0, quality: 1 };
  for (let t = 0; t <= len; t += 200) frame({ nowMs: t, entity: me, mine });
  frame({ nowMs: len + 400, entity: me });
  assert.equal(me.activeEffects[0]?.roundsRemaining + 1, 120);
  _resetLiveMusicForTests();
});

test('LIVE6: the songs I could join - near, with my instrument\'s part free, a bar still to come, and none of my own; the room\'s music held within MUSIC_HOLD_M', () => {
  _resetLiveMusicForTests();
  setMusicSource('peer:a', { who: 'peer', song: 2, part: 'lute', startMs: 0, pos: [MUSIC_HOLD_M - 1, 0, 0], quality: 1 });
  assert.equal(frame({ nowMs: 100, kind: 'flute' }), true, 'a song near holds the music');
  assert.deepEqual(joinableSongs().map((j) => [j.song, j.startMs, j.fromBar]), [['sentinel-sands', 0, 2]]);
  frame({ nowMs: 100, kind: 'lute' });
  assert.deepEqual(joinableSongs(), [], 'the lute part is taken');
  frame({ nowMs: 100, kind: 'flute', mine: { song: SONGS[0], part: 'flute', startMs: 0, quality: 1 } });
  assert.deepEqual(joinableSongs().length, 0, 'not while I play my own');
  setMusicSource('peer:a', { who: 'peer', song: 2, part: 'lute', startMs: 0, pos: [MUSIC_HOLD_M + 1, 0, 0], quality: 1 });
  assert.equal(frame({ nowMs: 100, kind: 'flute' }), false, 'further off, the room keeps its music');
  assert.equal(joinableSongs().length, 1, 'but it may still be joined within SONG_HEAR_M');
  _resetLiveMusicForTests();
});

test('LIVE8: a band near holds the room\'s music through its rests; while a player\'s song is played near, the band rests and cannot be joined', () => {
  _resetLiveMusicForTests();
  const room = 'tavern:2';
  const set = /** @type {any} */ (npcSongAt(room, 7 * NPC_SLOT_MS + NPC_LEAD_MS));
  const rest = set.startMs + songSeconds(SONGS[set.song]) * 1000 + 500;
  assert.equal(npcSongAt(room, rest), null);
  setMusicSource('npc:b', { who: 'npc', part: 'tambourine', pos: [MUSIC_HOLD_M - 1, 0, 0], room });
  assert.equal(frame({ nowMs: rest }), true, 'resting, the band still holds the music');
  const played = [];
  setMusicSource('npc:b', { who: 'npc', part: 'tambourine', pos: [2, 0, 0], room });
  frame({ nowMs: set.startMs, kind: 'lute', sound: () => played.push('band') });
  assert.ok(played.length > 0, 'alone, the band plays');
  assert.equal(joinableSongs().length, 1, 'and may be joined');
  _resetLiveMusicForTests();
  played.length = 0;
  setMusicSource('npc:b', { who: 'npc', part: 'tambourine', pos: [2, 0, 0], room });
  frame({ nowMs: set.startMs, kind: 'lute', mine: { song: SONGS[0], part: 'flute', startMs: set.startMs, quality: 1 }, sound: () => played.push('band') });
  assert.deepEqual(played, [], 'a player\'s song near: the band rests');
  _resetLiveMusicForTests();
});

test('LIVE7: a source not set again for SOURCE_TTL_MS has gone; the NPCs\' set is the room\'s, a song a slot with a rest after it', () => {
  _resetLiveMusicForTests();
  setMusicSource('npc:old', { who: 'npc', part: 'lute', pos: [0, 0, 0], room: 'r' }, Date.now() - SOURCE_TTL_MS - 1);
  frame({ nowMs: 0 });
  assert.deepEqual(musicSourceIds(), []);
  const a = npcSongAt('tavern:9', 5 * NPC_SLOT_MS + NPC_LEAD_MS);
  assert.deepEqual(a, { song: nameHash(`tavern:9:5`) % SONGS.length, startMs: 5 * NPC_SLOT_MS + NPC_LEAD_MS });
  assert.deepEqual(npcSongAt('tavern:9', 5 * NPC_SLOT_MS + NPC_LEAD_MS + 1000), a, 'the same song through its slot');
  const end = /** @type {any} */ (a).startMs + songSeconds(SONGS[/** @type {any} */ (a).song]) * 1000;
  assert.equal(npcSongAt('tavern:9', end + 1), null, 'rest after the song');
  assert.ok(songSeconds(SONGS.reduce((m, s) => (songSeconds(s) > songSeconds(m) ? s : m))) * 1000 + NPC_LEAD_MS < NPC_SLOT_MS, 'every song fits a slot');
  _resetLiveMusicForTests();
});

// ── THE NPCS ─────────────────────────────────────────────────────────────────────────────────────────────────────

test('NPC1: Daggerfall\'s musicians - the lutist, the flutist, the flute player and the drummer - each their instrument; the minstrel\'s seeded by its name', () => {
  assert.deepEqual(MUSICIAN_FLATS, { lute: [182, 51], flute: [182, 50], recorder: [182, 37], tambourine: [182, 52] });
  assert.equal(musicianKindOf(182, 52), 'tambourine');
  assert.equal(musicianKindOf(182, 49), null, 'the juggler plays nothing');
  assert.equal(isMusicianFlat(182, 37), true);
  const res = { id: 'L1234.5a' };
  assert.equal(minstrelKindOf(res), INSTRUMENT_KINDS[nameHash('L1234.5a:instrument') % 4]);
  const f = MUSICIAN_FLATS[minstrelKindOf(res)];
  assert.deepEqual(minstrelFlatOf(res), { archive: f[0], record: f[1] });
});

test('NPC2: a room\'s standing musicians play its set, each its part over its feet; one not stood, or no musician, plays nothing', () => {
  _resetLiveMusicForTests();
  const people = [
    { textureArchive: 182, textureRecord: 51, x: 1, y: 0, z: 2, standBatch: {} },
    { textureArchive: 182, textureRecord: 52, x: 3, y: 0, z: 4, standBatch: null },
    { textureArchive: 180, textureRecord: 3, x: 5, y: 0, z: 6, standBatch: {} },
    { textureArchive: 180, textureRecord: 3, drawArchive: 182, drawRecord: 50, x: 7, y: 0, z: 8, standBatch: {} },
  ];
  assert.equal(publishPlacedMusicians(people, 'BLOCK.RMB:3'), 2);
  assert.deepEqual(musicSourceIds(), ['npc:room:0', 'npc:room:3']);
  assert.equal(publishPlacedMusicians(people, null), 0, 'no room named, no set');
  assert.deepEqual(musicSourceIds(), []);
  setInteriorMusicRoom('BLOCK.RMB:3');
  assert.equal(interiorMusicRoom(null), 'BLOCK.RMB:3', 'before the scene\'s door answers, the block and record alone');
  const pastBay = { lairHere: () => ({ px: 1200, py: -200 }) };
  assert.equal(interiorMusicRoom(pastBay), `${worldPixelKey(1200, -200)}:BLOCK.RMB:3`, 'TAMRIEL-WIDE: the place\'s own pixel, past the Bay too');
  assert.equal(interiorMusicRoom({ lairHere: () => ({ px: 5, py: 5 }) }), `${worldPixelKey(1200, -200)}:BLOCK.RMB:3`, 'read once a room');
  setInteriorMusicRoom('BLOCK.RMB:3');
  assert.notEqual(interiorMusicRoom({ lairHere: () => ({ px: 300, py: 400 }) }), `${worldPixelKey(1200, -200)}:BLOCK.RMB:3`, 'one block in two towns: two sets');
  leaveInteriorMusicRoom('OTHER.RMB:1');
  assert.ok(interiorMusicRoom(null), 'a room left that is not this one');
  leaveInteriorMusicRoom('BLOCK.RMB:3');
  assert.equal(interiorMusicRoom(null), null);
  setInteriorMusicRoom('');
  assert.equal(interiorMusicRoom(null), null);
  assert.equal(NPC_MUSIC_HEIGHT_M, 1);
  _resetLiveMusicForTests();
});

test('NPC5: a musician\'s picture is its instrument - no body stands for it, placed in a room or a resident playing', async () => {
  const { personLook } = await import('../../../src/characters/peopleBodies.js');
  const { residentWalkerActor } = await import('../../../src/characters/rosterBodies.js');
  for (const [archive, record] of Object.values(MUSICIAN_FLATS)) {
    assert.equal(personLook({}, { billboardArchiveIndex: archive, billboardRecordIndex: record, nameSeed: 1, hash: 1 }, null), null);
    const busker = { living: { res: { id: 'L1' } }, stillLook: { archive, record, frameCount: 1 }, stillRole: 'busk' };
    assert.equal(residentWalkerActor(busker, [0, 0, 0]), null, 'the law is the picture\'s, whatever the role');
  }
});

test('NPC3: a minstrel sells the first song of its own order the player does not know, for SONG_SHEET_PRICE; with too little gold it sells nothing', () => {
  _resetSongbookForTests();
  const res = { id: 'L77.1m', job: 'minstrel', name: 'Lirelle Aubrey' };
  const book = minstrelBook(res);
  assert.equal(book.length, SONGS.length - 1);
  assert.ok(!book.some((s) => s.key === 'simple-air'));
  let opened = null;
  const said = [];
  const me = { goldPieces: SONG_SHEET_PRICE + 5, items: [] };
  const deps = { choose: (lines, options) => (opened = { lines, options }), say: (s) => said.push(s), player: () => me };
  assert.equal(minstrelOffers({ living: { res: { ...res, job: 'carter' } } }, () => {}, deps), false);
  assert.equal(minstrelOffers({ living: { res } }, () => {}, deps), true);
  assert.match(opened.lines[0], new RegExp(`I can teach you ${book[0].title}`));
  assert.deepEqual(opened.options.map((o) => o.code), ['KeyB', 'KeyA', 'Escape']);
  opened.options[0].action();
  assert.equal(me.goldPieces, 5);
  assert.equal(sheetSongOf(me.items[0]), book[0].key);
  me.goldPieces = 1;
  opened.options[0].action();
  assert.equal(said[1], 'You do not have enough gold.');
  for (const s of SONGS) learnSong(s.key, 1);
  assert.equal(minstrelOffers({ living: { res } }, () => {}, deps), false, 'every song known: just the talk');
  _resetSongbookForTests();
});

// ── OTHER PLAYERS ────────────────────────────────────────────────────────────────────────────────────────────────

test('PEER1: a peer\'s free note is played the moment its count moves, never at first sight; their song handed to the songs near me, its start the nearest the clock', () => {
  _resetLiveMusicForTests();
  const heard = [];
  const pm = new PeerMusic({ play: (kind, key, pos) => heard.push([kind, key, pos[1]]), now: () => 5_000_000 });
  pm.update('p', { ik: 2, in: 3 * 16 + 5 }, [0, 10, 0]);
  assert.deepEqual(heard, [], 'first sight replays nothing');
  pm.update('p', { ik: 2, in: 4 * 16 + 6 }, [0, 10, 0]);
  assert.deepEqual(heard, [['flute', 6, 10 + PEER_INSTRUMENT_HEIGHT_M]]);
  pm.update('p', { ik: 2, in: 5 * 16 + 7 }, [0, 10, 0], false);
  assert.equal(heard.length, 1, 'out of earshot, not played');
  pm.update('p', { ik: 1, ps: 3, pp: 1, pt: 4_999_000 % POSE_SONG_TS_MOD, pq: 80 }, [0, 0, 0]);
  assert.deepEqual(musicSourceIds(), ['peer:p']);
  pm.forget('p');
  assert.deepEqual(musicSourceIds(), []);
  const M = POSE_SONG_TS_MOD;
  assert.equal(unwrapStart(10, 5 * M + 20), 5 * M + 10);
  assert.equal(unwrapStart(M - 10, 5 * M + 20), 5 * M - 10, 'a start just before the wrap');
  assert.equal(unwrapStart(10, 5 * M - 20), 5 * M + 10, 'a start just after it');
  _resetLiveMusicForTests();
});

test('CLOCK1: the shared clock - the welcome\'s rough offset until a ping\'s answer corrects it; pings in a burst', () => {
  _resetSharedClockForTests();
  setSharedClockRough(5000);
  assert.ok(Math.abs(sharedNowMs() - (Date.now() + 5000)) < 50);
  const c = /** @type {number} */ (sharedClockDue(1_000));
  assert.ok(Number.isInteger(c));
  assert.equal(sharedClockDue(1_100), null, 'the burst\'s spacing');
  assert.equal(sharedClockAnswer(c, 9_000_100, 1_200), true);
  assert.equal(sharedClockFine(), true);
  assert.ok(Math.abs(sharedNowMs() - (Date.now() + (9_000_100 - 1_100))) < 50, 'the relay\'s time less the round trip\'s middle');
  setSharedClockRough(8_999_000 + 1_500);
  assert.ok(Math.abs(sharedNowMs() - (Date.now() + 8_999_000)) < 50, 'a rough offset within its error never undoes a fine one');
  setSharedClockRough(8_999_000 + 60_000);
  assert.ok(Math.abs(sharedNowMs() - (Date.now() + 9_059_000)) < 50, 'past ROUGH_OVERRULES_MS, this machine\'s clock moved: the welcome wins');
  assert.equal(sharedClockFine(), false, 'and the pings correct it again');
  _resetSharedClockForTests();
});

// ── THE WIRE ─────────────────────────────────────────────────────────────────────────────────────────────────────

test('WIRE1: the pose carries the instrument up, the free notes and the song, each bounded and omitted with none; a change goes at once', () => {
  const base = { x: 0, y: 0, z: 0, yaw: 0, pitch: 0 };
  const pick = (p) => { const v = /** @type {any} */ (validPose({ ...base, ...p })); return { ik: v.ik, in: v.in, ps: v.ps, pp: v.pp, pt: v.pt, pq: v.pq }; };
  assert.deepEqual(pick({ ik: 4, in: 17, ps: 12, pp: 4, pt: 5, pq: 90 }), { ik: 4, in: 17, ps: 12, pp: 4, pt: 5, pq: 90 });
  assert.deepEqual(pick({ ik: 0, in: 17, ps: 1, pp: 1, pt: 0 }), { ik: undefined, in: undefined, ps: undefined, pp: undefined, pt: undefined, pq: undefined }, 'nothing without an instrument');
  assert.deepEqual(pick({ ik: 5 }).ik, undefined);
  assert.deepEqual(pick({ ik: 1, in: 16 }).in, undefined, 'a count with no note');
  assert.deepEqual(pick({ ik: 1, in: 16 + 9 }).in, undefined, 'a note past eight');
  assert.deepEqual(pick({ ik: 1, in: POSE_FREE_NOTE_MAX + 1 }).in, undefined);
  assert.deepEqual(pick({ ik: 1, ps: 1, pp: 1 }).ps, undefined, 'a song only whole');
  assert.deepEqual(pick({ ik: 1, ps: POSE_SONG_MAX + 1, pp: 1, pt: 0 }).ps, undefined);
  assert.deepEqual(pick({ ik: 1, ps: 1, pp: 5, pt: 0 }).ps, undefined);
  assert.deepEqual(pick({ ik: 1, ps: 1, pp: 1, pt: POSE_SONG_TS_MOD }).ps, undefined);
  assert.deepEqual(pick({ ik: 1, ps: 1, pp: 1, pt: 0, pq: 101 }), { ik: 1, in: undefined, ps: 1, pp: 1, pt: 0, pq: undefined });
  const a = validPose({ ...base });
  assert.equal(poseChanged(a, validPose({ ...base, ik: 1 })), true);
  assert.equal(poseChanged(validPose({ ...base, ik: 1, in: 17 }), validPose({ ...base, ik: 1, in: 33 })), true);
  assert.equal(poseChanged(validPose({ ...base, ik: 1, ps: 1, pp: 1, pt: 0 }), validPose({ ...base, ik: 1, ps: 1, pp: 1, pt: 100 })), true);
  assert.equal(poseChanged(validPose({ ...base, ik: 1, ps: 1, pp: 1, pt: 0, pq: 10 }), validPose({ ...base, ik: 1, ps: 1, pp: 1, pt: 0, pq: 90 })), true, 'the quality in tens is news: a still player\'s heartbeat would be dropped as the same pose');
  assert.equal(pick({ ik: 1, ps: 1, pp: 1, pt: 0, pq: 55 }).pq, undefined, 'a quality in tens only');
  const v = /** @type {any} */ (validPose({ ...base, ik: 2, ps: 3, pp: 2, pt: 9 }));
  assert.deepEqual(validPose(slimPose(v)), v, 'the second wire keeps them');
  // the law's bounds, pinned to the client's
  assert.equal(POSE_INSTRUMENT_KINDS, INSTRUMENT_KINDS.length);
  assert.equal(POSE_SONG_MAX, SONG_INDEX_MAX, 'the songs\' bound is the wire\'s own');
  assert.equal(POSE_FREE_NOTE_MIN, 17);
});

test('WIRE2: the clock\'s ping and its answer, bounded; a relay before CLOCK_RELAY_MIN is sent none; the relay today answers it', () => {
  assert.deepEqual(validClockIn({ c: 7 }), { c: 7 });
  assert.equal(validClockIn({ c: -1 }), null);
  assert.equal(validClockIn({ c: 2 ** 31 }), null);
  assert.equal(validClockIn({ c: 1.5 }), null);
  assert.deepEqual(validClockOut({ c: 7, now: 99 }), { c: 7, now: 99 });
  assert.equal(validClockOut({ c: 7 }), null);
  assert.deepEqual(parseClient(JSON.stringify({ t: 'clk', c: 7 }), { hasHello: true }), { t: 'clk', c: 7 });
  assert.equal(parseClient(JSON.stringify({ t: 'clk', c: 7 }), { hasHello: false }).error, 'clk before hello');
  assert.equal(parseClient(JSON.stringify({ t: 'clk', c: 'x' }), { hasHello: true }).error, 'bad clk');
  assert.equal(relaySupportsClock(`world${CLOCK_RELAY_MIN - 1}`), false);
  assert.equal(relaySupportsClock(`world${CLOCK_RELAY_MIN}`), true);
  assert.equal(relaySupportsClock(RELAY_VERSION), true);
  // The minimum is the relay that first answers the ping, as RELAY_VERSION's deploy notes name it: a relay before it
  // closes the socket on `clk`.
  const wire = readFileSync(new URL('../../../src/net/wire.js', import.meta.url), 'utf8');
  const minted = /world(\d+): the songs' clock ping \(`clk`/.exec(wire);
  assert.equal(Number(minted?.[1]), CLOCK_RELAY_MIN);
  for (const before of ['world306', 'world307']) assert.equal(relaySupportsClock(before), false, `${before} (main's hub book, the World Turtle) never answers it`);
});

// ── MY OWN SONG ──────────────────────────────────────────────────────────────────────────────────────────────────

test('PLAY1: a song begun on the instrument up - its part the instrument\'s, each note judged on the shared clock; the pose says it whole; it ends on its own', () => {
  lowerInstrument();
  assert.equal(startPerformance('simple-air', 0), false, 'none up');
  raiseInstrument(createInstrument(LUTE_TEMPLATE));
  assert.deepEqual(instrumentPose(), { ik: 1 });
  assert.equal(startPerformance('nope', 0), false);
  assert.equal(startPerformance('simple-air', 10_000), true);
  const p = currentPerformance();
  assert.equal(p.part, 'lute');
  playNote(p.notes[0].key, 0, () => {}, () => 10_000 + p.notes[0].at * 1000 + HIT_GREAT_S * 500);
  assert.equal(p.marks[0], 2);
  assert.deepEqual(instrumentPose(), { ik: 1, ps: 1, pp: 1, pt: 10_000, pq: 100 });
  assert.equal(keepPerformance(10_000 + 1000), null);
  assert.equal(keepPerformance(10_000 + songSeconds(SONGS[0]) * 1000 + 1000), p, 'played out');
  assert.equal(currentPerformance(), null);
  playNote(3, 0, () => {});
  const freePose = /** @type {any} */ (instrumentPose());
  assert.equal(freePose.ik, 1);
  assert.equal(freePose.in % 16, 3, 'a free note counted, and its key');
  assert.ok(freePose.in >= 16 + 3);
  startPerformance('simple-air', 0);
  playNote(7, 0, () => {}, () => 0);
  stopPerformance();
  assert.deepEqual(instrumentPose(), { ik: 1 }, 'a song\'s note is no free note, and none is said after it until one is played: the others hear nothing new');
  lowerInstrument();
  assert.deepEqual(instrumentPose(), {});
});

test('PLAY2: the ten keys - a note, the songbook, the stop; the open songbook takes them all; lowering stops the song', () => {
  lowerInstrument();
  raiseInstrument(createInstrument(TAMBOURINE_TEMPLATE));
  assert.equal(instrumentKeyOfAction('Hotbar9'), SONGBOOK_KEY);
  assert.equal(instrumentKeyOfAction('Hotbar10'), STOP_KEY);
  assert.equal(instrumentKeyOfAction('Interact'), 0);
  const asked = [];
  let open = false;
  setInstrumentMenu({ open: () => open, key: (n) => (asked.push(n), true) });
  assert.equal(instrumentKey(SONGBOOK_KEY, 0, () => {}), true);
  assert.deepEqual(asked, [SONGBOOK_KEY], 'the songbook\'s door opens it');
  open = true;
  instrumentKey(3, 0, () => {});
  assert.deepEqual(asked, [SONGBOOK_KEY, 3], 'open, it takes a note key as its row');
  open = false;
  startPerformance('simple-air', 0);
  assert.equal(instrumentKey(STOP_KEY, 0, () => {}), true);
  assert.equal(currentPerformance(), null, 'stopped');
  startPerformance('simple-air', 0);
  lowerInstrument();
  assert.equal(currentPerformance(), null);
  assert.equal(stopPerformance(), false);
  setInstrumentMenu(null);
});

// ── THE HOST'S FRAME AND THE STAGE ───────────────────────────────────────────────────────────────────────────────

function fakeDocument() {
  const node = (tag) => {
    const n = {
      tagName: tag, className: '', textContent: '', hidden: false, id: '', style: {}, children: [], parentNode: null, listeners: {},
      append(...cs) { for (const c of cs) { if (c.parentNode) c.parentNode.children.splice(c.parentNode.children.indexOf(c), 1); c.parentNode = n; n.children.push(c); } },
      replaceChildren(...cs) { for (const c of n.children) c.parentNode = null; n.children = []; n.append(...cs); },
      remove() { if (n.parentNode) { n.parentNode.children.splice(n.parentNode.children.indexOf(n), 1); n.parentNode = null; } },
      addEventListener(k, fn) { n.listeners[k] = fn; },
      get firstChild() { return n.children[0] ?? null; },
    };
    return n;
  };
  const doc = { createElement: node, head: node('head'), body: node('body') };
  const byId = (n, id) => (n.id === id ? n : n.children.map((c) => byId(c, id)).find(Boolean) ?? null);
  doc.getElementById = (id) => byId(doc.head, id) ?? byId(doc.body, id);
  return doc;
}
const all = (n, out = []) => { out.push(n); for (const c of n.children) all(c, out); return out; };
const byClass = (doc, cls) => all(doc.body).filter((n) => String(n.className).split(' ').includes(cls));

test('HOST1: the frame answers false always (THE MODAL CONTRACT) and runs whatever score holds the music; the songs hold it last, the director\'s song faded once', () => {
  _resetPerformanceHostForTests();
  _resetLiveMusicForTests();
  lowerInstrument();
  const doc = fakeDocument();
  let fades = 0;
  setMusicSource('peer:a', { who: 'peer', song: 0, part: 'lute', startMs: sharedNowMs(), pos: [0, 0, 0], quality: 1 });
  assert.equal(performanceFrame({ doc, say: () => {} }), false);
  assert.equal(songsHoldMusic(() => fades++), true);
  assert.equal(performanceFrame({ doc, say: () => {} }), false);
  assert.equal(songsHoldMusic(() => fades++), true);
  assert.equal(fades, 1, 'faded once as the hold began');
  clearMusicSources('peer:');
  performanceFrame({ doc, say: () => {} });
  assert.equal(songsHoldMusic(() => fades++), false);
  _resetPerformanceHostForTests();
  _resetLiveMusicForTests();
});

test('STAGE1: the songbook\'s rows - the songs near with my part free first, then every song known; a buff in words', () => {
  _resetSongbookForTests();
  const rows = songbookRows({ kind: 'flute', joinable: [{ song: 'ruby-road', startMs: 0, fromBar: 3 }], known: [SONGS[0]] });
  assert.deepEqual(rows.map((r) => [r.join, r.key, r.title]), [[true, 'ruby-road', 'Join The Ruby Road'], [false, 'simple-air', 'A Simple Air']]);
  assert.equal(rows[0].what, 'Flute');
  assert.equal(songBuffWords('throat-night'), 'Climbing +10, Cold felt less');
  assert.equal(songBuffWords('ruby-road'), 'Streetwise +10, Carry 10% more');
  assert.equal(songBuffWords('nope'), '');
  assert.equal(SONGBOOK_ROWS, 8);
});

test('STAGE2: the stage - the ninth key opens the songbook, a row starts its song and closes it; the lane shows the song\'s notes and the join word a song near', () => {
  _resetSongbookForTests();
  lowerInstrument();
  const doc = fakeDocument();
  const stage = /** @type {any} */ (createSongStage({ doc, now: () => 0 }));
  raiseInstrument(createInstrument(LUTE_TEMPLATE));
  stage.frame({ perf: null, nowMs: 0, kind: 'lute', joinable: [{ song: 'two-moons', startMs: -1000, fromBar: 2 }] });
  const word = byClass(doc, 'song-word')[0];
  assert.equal(word.hidden, false);
  assert.match(word.textContent, /^Two Moons Dancing is playing\. Press .+ to join\.$/);
  instrumentKey(SONGBOOK_KEY, 0, () => {});
  assert.equal(stage.open, true);
  assert.equal(byClass(doc, 'song-row').length, 2, 'the join and the starter');
  instrumentKey(1, 0, () => {});
  assert.equal(stage.open, false);
  const p = currentPerformance();
  assert.deepEqual([p.song.key, p.startMs, p.fromBar], ['two-moons', -1000, 3], 'joined at the bar the lane shows whole at the pick');
  stopPerformance();
  instrumentKey(SONGBOOK_KEY, 0, () => {});
  instrumentKey(2, 0, () => {});
  const solo = currentPerformance();
  assert.equal(solo.song.key, 'simple-air');
  stage.frame({ perf: solo, nowMs: solo.startMs, kind: 'lute', joinable: [] });
  assert.equal(byClass(doc, 'song-lane-wrap')[0].hidden, false);
  assert.ok(byClass(doc, 'song-note').length > 0, 'notes in the lane');
  instrumentKey(SONGBOOK_KEY, 0, () => {});
  assert.equal(stage.open, true);
  instrumentKey(STOP_KEY, 0, () => {});
  assert.equal(stage.open, false, 'the tenth key closes it');
  stage.dispose();
  lowerInstrument();
  assert.equal(knowsSong('two-moons'), false, 'joining needs no sheet');
  void barSeconds; void songIndexOf;
});

// ── THE EDGES ────────────────────────────────────────────────────────────────────────────────────────────────────

test('PLAY3: another instrument raised mid-song stops the song; the free notes\' count only grows, said again only after a note, so the others hear each note once', () => {
  lowerInstrument();
  raiseInstrument(createInstrument(LUTE_TEMPLATE));
  playNote(3, 0, () => {});
  const first = /** @type {any} */ (instrumentPose()).in;
  assert.equal(first % 16, 3);
  lowerInstrument();
  raiseInstrument(createInstrument(LUTE_TEMPLATE));
  assert.deepEqual(instrumentPose(), { ik: 1 }, 'raised again, no stale `in` for a peer to play');
  playNote(3, 0, () => {});
  const again = /** @type {any} */ (instrumentPose()).in;
  assert.equal(again % 16, 3);
  assert.notEqual(again, first, 'the same note after a raise says a new `in`: a peer that missed the raise still hears it');
  startPerformance('simple-air', 0);
  raiseInstrument(createInstrument(TAMBOURINE_TEMPLATE));
  assert.equal(currentPerformance(), null, 'the lute\'s song went with the lute');
  assert.deepEqual(instrumentPose(), { ik: 4 });
  lowerInstrument();
});

test('CLOCK2: a new room takes fresh samples but keeps the corrected offset; the pings are asked only while music is in play', async () => {
  const { resetSharedClock, setSharedClockWanted, sharedClockWanted } = await import('../../../src/net/sharedClock.js');
  _resetSharedClockForTests();
  const c = /** @type {number} */ (sharedClockDue(1_000));
  sharedClockAnswer(c, 5_000_100, 1_200);
  const fine = sharedNowMs() - Date.now();
  resetSharedClock();
  setSharedClockRough(fine - 800);
  assert.ok(Math.abs(sharedNowMs() - Date.now() - fine) < 50, 'the welcome\'s rough offset does not undo it');
  assert.ok(Number.isInteger(sharedClockDue(1_300)), 'a burst asked at once in the new room');
  assert.equal(sharedClockWanted(), false);
  setSharedClockWanted(true);
  assert.equal(sharedClockWanted(), true);
  _resetSharedClockForTests();
});

test('LIVE9: a peer\'s part plays through the place\'s scope for the peers\' sounds, an NPC\'s not; another player\'s song near wants the clock', async () => {
  const { playersSongNear } = await import('../../../src/systems/instruments/liveMusic.js');
  _resetLiveMusicForTests();
  const scoped = [];
  const heard = (run) => { scoped.push('peer'); return run(); };
  const pm = new PeerMusic({ play: () => {}, now: () => 0, heard });
  pm.update('a', { ik: 2, ps: 1, pp: 2, pt: 0, pq: 100 }, [2, -1.2, 0]);
  assert.equal(musicSourceIds().includes('peer:a'), true, 'the peer\'s source carries its scope');
  setMusicSource('npc:b', { who: 'npc', part: 'lute', pos: [3, 0, 0], room: 'r9' });
  const played = [];
  frame({ nowMs: 0, sound: (part) => played.push(part) });
  assert.ok(scoped.length > 0 && scoped.length === played.filter((p) => p === 'flute').length, 'every peer note in the scope, and only those');
  assert.equal(playersSongNear(), true);
  clearMusicSources('peer:');
  frame({ nowMs: 100 });
  assert.equal(playersSongNear(), false, 'a band alone does not want the clock');
  _resetLiveMusicForTests();
});

test('STAGE3: a join row works out its bar when it is chosen, not when the book opened; the progress bar never goes below nothing in the lead', () => {
  _resetSongbookForTests();
  lowerInstrument();
  raiseInstrument(createInstrument(LUTE_TEMPLATE));
  const song = /** @type {any} */ (songOf('two-moons'));
  const rows = songbookRows({ kind: 'lute', joinable: [{ song: 'two-moons', startMs: 0, fromBar: 1 }], known: [] });
  const later = 6 * barSeconds(song) * 1000;
  rows[0].start(later);
  assert.equal(currentPerformance().fromBar, Math.ceil((later + 2400) / (barSeconds(song) * 1000)), 'the bar the lane shows whole at the pick');
  stopPerformance();
  assert.equal(rows[0].start(songSeconds(song) * 1000), false, 'a song over by the pick is not joined');
  const doc = fakeDocument();
  const stage = /** @type {any} */ (createSongStage({ doc, now: () => 0 }));
  startPerformance('simple-air', 5000);
  stage.frame({ perf: currentPerformance(), nowMs: 0, kind: 'lute', joinable: [] });
  assert.equal(byClass(doc, 'song-bar')[0].children[0].style.width, '0%');
  stage.dispose();
  lowerInstrument();
});

test('NPC4: a minstrel does not sell again a sheet the player carries unread', () => {
  _resetSongbookForTests();
  const res = { id: 'L77.1m', job: 'minstrel', name: 'Lirelle Aubrey' };
  const book = minstrelBook(res);
  const me = { goldPieces: 500, items: [] };
  let opened = null;
  const deps = { choose: (lines, options) => (opened = { lines, options }), say: () => {}, player: () => me };
  minstrelOffers({ living: { res } }, () => {}, deps);
  opened.options[0].action();
  minstrelOffers({ living: { res } }, () => {}, deps);
  assert.match(opened.lines[0], new RegExp(`I can teach you ${book[1].title}`), 'the next song, not the one in the pack');
  _resetSongbookForTests();
});

test('STAGE4: played on the arrows the lane is four columns, a high note a round mark in its arrow\'s column; on the numbers it is eight; the songbook\'s pick moves on the arrows and the right arrow plays it', () => {
  _resetSongbookForTests();
  lowerInstrument();
  setPref(NOTE_LAYOUT_PREF, 'arrows');
  const doc = fakeDocument();
  const stage = /** @type {any} */ (createSongStage({ doc, now: () => 0 }));
  raiseInstrument(createInstrument(LUTE_TEMPLATE));
  stage.frame({ perf: null, nowMs: 0, kind: 'lute', joinable: [{ song: 'two-moons', startMs: -1000, fromBar: 2 }] });
  instrumentKey(SONGBOOK_KEY, 0, () => {});
  assert.equal(instrumentMenuOpen(), true);
  const picked = () => byClass(doc, 'song-row').findIndex((r) => String(r.className).includes('picked'));
  assert.equal(picked(), 0, 'the first row picked as the book opens');
  assert.equal(instrumentNav('down'), true);
  assert.equal(picked(), 1);
  assert.equal(instrumentNav('down'), true);
  assert.equal(picked(), 0, 'past the last row it wraps to the first');
  instrumentNav('up');
  assert.equal(picked(), 1);
  instrumentNav('choose');
  assert.equal(stage.open, false);
  const solo = currentPerformance();
  assert.equal(solo.song.key, 'simple-air', 'the picked row\'s song');
  stage.frame({ perf: solo, nowMs: solo.startMs + 4000, kind: 'lute', joinable: [] });
  const cols = byClass(doc, 'song-col');
  assert.equal(cols.filter((c) => !c.hidden).length, 4, 'four arrow columns');
  const notes = byClass(doc, 'song-note');
  assert.ok(notes.length > 0);
  for (const n of notes) assert.ok(/ (square|round) /.test(` ${n.className} `), n.className);
  assert.ok(notes.every((n) => cols.indexOf(n.parentNode) < 4), 'every mark in an arrow\'s column');
  setPref(NOTE_LAYOUT_PREF, 'numbers');
  stage.frame({ perf: solo, nowMs: solo.startMs + 4000, kind: 'lute', joinable: [] });
  assert.equal(byClass(doc, 'song-col').filter((c) => !c.hidden).length, 8, 'eight number columns');
  stopPerformance();
  lowerInstrument();
  setPref(NOTE_LAYOUT_PREF, 'arrows');
  stage.dispose();
});

test('STAGE5: the songbook\'s pick walks the whole book on the arrows - past a page\'s last row onto the next page, back past its first onto the last; the left arrow turns a page back, and on the first page closes the book; while it is open the arrows move it and play nothing', () => {
  _resetSongbookForTests();
  lowerInstrument();
  for (const s of SONGS) learnSong(s.key, 1);
  const doc = fakeDocument();
  const stage = /** @type {any} */ (createSongStage({ doc, now: () => 0 }));
  raiseInstrument(createInstrument(LUTE_TEMPLATE));
  try {
    stage.frame({ perf: null, nowMs: 0, kind: 'lute', joinable: [] });
    instrumentKey(SONGBOOK_KEY, 0, () => {});
    const rows = songbookRows({ kind: 'lute', joinable: [], known: SONGS.map((s) => s.key) }).length;
    assert.ok(rows > SONGBOOK_ROWS, `more songs than a page holds (${rows})`);
    const picked = () => byClass(doc, 'song-row').findIndex((r) => String(r.className).includes('picked'));
    assert.deepEqual(instrumentKeyOf({ code: 'ArrowDown' }), { nav: 'down' }, 'the book open: an arrow moves the pick');
    for (let i = 0; i < SONGBOOK_ROWS; i++) instrumentNav('down');
    assert.equal(picked(), 0, 'past the first page\'s last row: the next page\'s first');
    assert.equal(stage.open, true);
    instrumentNav('up');
    assert.equal(picked(), SONGBOOK_ROWS - 1, 'back past its first: the first page\'s last');
    instrumentNav('down');   // onto the second page again
    instrumentNav('back');
    assert.equal(stage.open, true, 'a page back: still open');
    assert.equal(picked(), 0, 'on the first page, its first row');
    instrumentNav('back');
    assert.equal(stage.open, false, 'on the first page, back closes the book');
    assert.equal(instrumentMenuOpen(), false);
  } finally {
    lowerInstrument();
    stage.dispose();
    _resetSongbookForTests();
  }
});

test('WARM: a band\'s voices are made as it is placed, not on its first bar - a source new to the songs warms its part, each kind once', async () => {
  const { warmVoices } = await import('../../../src/systems/instruments/instrumentVoices.js');
  const { readFileSync } = await import('node:fs');
  const queued = [];
  warmVoices('tambourine', (fn) => queued.push(fn));
  let steps = 0;
  while (queued.length && steps++ < 20) queued.shift()();
  const again = [];
  warmVoices('tambourine', (fn) => again.push(fn));
  assert.equal(again.length, 0, 'a kind warmed once');
  warmVoices('kazoo', (fn) => again.push(fn));
  assert.equal(again.length, 0, 'no such kind');
  const live = readFileSync(new URL('../../../src/systems/instruments/liveMusic.js', import.meta.url), 'utf8');
  assert.match(live, /if \(!_sources\.has\(id\)\) warmVoices\(src\.part\);/, 'a source new to the songs warms its part');
});
