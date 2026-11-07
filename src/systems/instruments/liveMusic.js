// @ts-check
// The songs played near the player: my own, the other players' (their poses, net/peer/peerMusic.js) and the NPCs'
// (the minstrels and Daggerfall's musicians). Every part but my own is played here from its score, each note asked for
// a moment ahead on the audio clock at the player's place, so a song's parts keep its bars wherever they are heard. My
// own part is the keys I press (instrumentPlay.js). A song is its index and its start on the shared clock: every part
// with the same two is one song, so no one leads it and anyone may join a part no one plays. A listener near a song
// played by players hears it, and one who heard most of it carries its buff away (songBuffs.js). An NPC's song gives no
// buff: a bard's is a player's to give.
import { audio } from '../audio.js';
import { voiceSamples, voiceKey, VOICE_RATE } from './instrumentVoices.js';
import { SONGS, SONG_PARTS, songOf, partNotes, songSeconds } from './songScores.js';
import { joinBar, LANE_LEAD_S } from './performance.js';
import { SONG_HEARD_SHARE, grantSongBuff } from './songBuffs.js';
import { nameHash } from './musicianIds.js';

/** A part is played to me from within this, m; a song's buff is heard within SONG_HEAR_M; the room's own music gives way
 *  to a song within MUSIC_HOLD_M. */
export const MUSIC_EARSHOT_M = 30;
export const SONG_HEAR_M = 25;
export const MUSIC_HOLD_M = 20;
/** How far ahead a note is asked for, s: past a frame's longest gap, short of a stop being late. */
export const SCHEDULE_AHEAD_S = 0.4;
/** How a part falls off with distance: the peers' own sounds' law (net/remotePlayers.js PEER_SOUND_PROFILE). */
export const MUSIC_PROFILE = Object.freeze({ refDistance: 6, maxDistance: MUSIC_EARSHOT_M, distanceModel: 'linear' });
export const LIVE_NOTE_VOLUME = 0.8;
/** The NPCs' set: a song begun every NPC_SLOT_MS on the shared clock, NPC_LEAD_MS into its slot, then rest - the
 *  longest song and the lead leave a band a few seconds' rest at least. */
export const NPC_SLOT_MS = 46_000;
export const NPC_LEAD_MS = 3_000;
/** A poorly played part is patchy to the others: below this quality, notes are dropped as it falls. */
export const PATCHY_BELOW = 0.9;

/** The song the NPCs of room `room` play at `nowMs`: `{ song, startMs }`, or null while they rest between songs. */
export function npcSongAt(/** @type {string} */ room, /** @type {number} */ nowMs) {
  const slot = Math.floor(nowMs / NPC_SLOT_MS);
  const song = nameHash(`${room}:${slot}`) % SONGS.length;
  const startMs = slot * NPC_SLOT_MS + NPC_LEAD_MS;
  return nowMs <= startMs + songSeconds(SONGS[song]) * 1000 ? { song, startMs } : null;
}

/**
 * The sources: `peer:<id>` a player's part ({ song, part, startMs, pos, quality }), `npc:<owner>:<id>` an NPC's
 * ({ part, pos, room }, its song the room's set). Each publisher sets its own and clears them when they go.
 * @type {Map<string, { who: 'peer'|'npc', song?: number, part: string, startMs?: number, pos: number[], quality?: number, room?: string, seen: number }>}
 */
const _sources = new Map();

/** A source not set again for this long has gone (its publisher stopped: a room left, a scene torn down), ms. */
export const SOURCE_TTL_MS = 1500;

/** A source set, or `null` to take it away. Each publisher sets its own every frame they play. */
export function setMusicSource(/** @type {string} */ id, /** @type {any} */ src, wall = Date.now()) {
  if (src && SONG_PARTS.includes(src.part) && Array.isArray(src.pos) && src.pos.length >= 3) _sources.set(id, { ...src, seen: wall });
  else _sources.delete(id);
}
/** Every source whose id begins `prefix` taken away (an interior left, a town unloaded). */
export function clearMusicSources(/** @type {string} */ prefix) {
  for (const id of [..._sources.keys()]) if (id.startsWith(prefix)) _sources.delete(id);
}
export const musicSourceIds = () => [..._sources.keys()];

const dist = (/** @type {number[]} */ a, /** @type {{x:number,y:number,z:number}} */ ear) => Math.hypot(a[0] - ear.x, a[1] - ear.y, a[2] - ear.z);

/** The members playing now: each `{ id, who, song, part, startMs, pos, quality }`, NPCs' songs resolved. */
function members(/** @type {number} */ nowMs, /** @type {any} */ mine, /** @type {number[]} */ myPos, wall = Date.now()) {
  const out = [];
  if (mine) out.push({ id: 'me', who: 'me', song: SONGS.indexOf(mine.song), part: mine.part, startMs: mine.startMs, pos: myPos, quality: mine.quality });
  for (const [id, src] of _sources) {
    if (wall - src.seen > SOURCE_TTL_MS) {
      _sources.delete(id);
      continue;
    }
    if (src.who === 'npc') {
      const set = npcSongAt(/** @type {string} */ (src.room), nowMs);
      if (set) out.push({ id, who: 'npc', song: set.song, part: src.part, startMs: set.startMs, pos: src.pos, quality: 1 });
    } else if (Number.isInteger(src.song) && songOf(/** @type {number} */ (src.song)) && Number.isFinite(src.startMs)) {
      out.push({ id, who: 'peer', song: src.song, part: src.part, startMs: src.startMs, pos: src.pos, quality: src.quality ?? 1 });
    }
  }
  return out;
}

const groupKey = (/** @type {{ song: number, startMs: number }} */ member) => `${member.song}@${member.startMs}`;

/** Which notes of a part are played to the others: all of a well played one, fewer as it is played worse. */
export const notePlayed = (/** @type {number} */ quality, /** @type {string} */ seed, /** @type {number} */ i) =>
  quality >= PATCHY_BELOW || nameHash(`${seed}#${i}`) / 4294967296 < Math.max(0.35, quality / PATCHY_BELOW);

/** How a peer's part is heard: through the place's scope for the peers' sounds (net/peer/peerFx.js peerHeard, set by
 *  net/remotePlayers.js), so a place that hears the others quieter hears their songs so too. */
let _peerScope = (/** @type {() => any} */ run) => run();
export const setPeerMusicScope = (/** @type {(run: () => any) => any} */ scope) => {
  _peerScope = typeof scope === 'function' ? scope : (run) => run();
};

/** Each source's place in its part: the song it was scheduled for, and the next note not yet asked for. */
const _sched = new Map();
/** The songs heard: by group, `{ song, startMs, endMs, heard, parts, quality }`. */
const _hearing = new Map();
let _lastMs = null;
let _joinable = /** @type {Array<{ song: string, startMs: number, fromBar: number, d: number }>} */ ([]);
let _held = false;
let _playersNear = false;

/** Whether a song played by another player was in earshot on the last frame (the shared clock is wanted). */
export const playersSongNear = () => _playersNear;
/** The songs near me with a part free for an instrument of kind `kind` that I am not in: nearest first. */
export const joinableSongs = () => _joinable;
/** Whether live music held the room's music on the last frame. */
export const liveMusicHolds = () => _held;

/** A part's notes asked for: every one due before `nowMs + SCHEDULE_AHEAD_S` and not yet asked, at its place. */
function schedulePart(/** @type {any} */ member, /** @type {number} */ nowMs, /** @type {number|null} */ ctxNow, /** @type {any} */ sound) {
  const song = SONGS[member.song];
  const seed = `${member.song}@${member.startMs}:${member.part}`;
  let place = _sched.get(member.id);
  if (!place || place.seed !== seed) _sched.set(member.id, (place = { seed, next: 0, notes: partNotes(song, member.part) }));
  const ahead = nowMs + SCHEDULE_AHEAD_S * 1000;
  while (place.next < place.notes.length) {
    const n = place.notes[place.next];
    const at = member.startMs + n.at * 1000;
    if (at > ahead) break;
    const i = place.next++;
    if (at < nowMs - 50 || ctxNow == null) continue;   // a note gone by is not played late
    if (member.who === 'peer' && !notePlayed(member.quality, seed, i)) continue;
    const play = () => sound(member.part, n.key, member.pos, ctxNow + (at - nowMs) / 1000);
    if (member.who === 'peer') _peerScope(play);
    else play();
  }
}

/** A note of `kind` at `pos`, starting at `at` on the audio clock. */
export function soundLiveNote(/** @type {string} */ kind, /** @type {number} */ key, /** @type {number[]} */ pos, /** @type {number} */ at, /** @type {any} */ a = audio) {
  const k = voiceKey(kind, key);
  const samples = voiceSamples(kind, key);
  if (!samples || !a.registerSamples(k, samples, VOICE_RATE)) return undefined;
  return a.play3d(k, pos, LIVE_NOTE_VOLUME, { ...MUSIC_PROFILE, at });
}

/**
 * One frame: every part near me asked for on the audio clock, the songs heard kept (a buff given for one heard to its
 * end), and the songs I could join listed. Answers whether a song holds the room's music (THE MODAL CONTRACT: a
 * boolean from every exit).
 * @param {{ nowMs: number, mine: { song: any, part: string, startMs: number, quality: number } | null, kind: string | null,
 *   listener: { x: number, y: number, z: number } | null, entity: any, ctxNow?: number | null, sound?: Function,
 *   onBuff?: ((song: any, key: string) => void) | null }} o
 */
export function liveMusicFrame({ nowMs, mine, kind, listener, entity, ctxNow = audio.contextNow(), sound = soundLiveNote, onBuff = null }) {
  const dt = _lastMs == null ? 0 : Math.max(0, Math.min(250, nowMs - _lastMs));
  _lastMs = nowMs;
  _joinable = [];
  _held = false;
  _playersNear = false;
  if (!listener) return false;
  const myPos = [listener.x, listener.y, listener.z];
  const all = members(nowMs, mine, myPos);
  const groups = new Map();
  for (const member of all) {
    const k = groupKey(member);
    if (!groups.has(k)) groups.set(k, []);
    groups.get(k).push(member);
  }
  // a band near holds the room's music through its rests too, and rests while a player's own song is played near
  for (const src of _sources.values()) if (src.who === 'npc' && dist(src.pos, listener) <= MUSIC_HOLD_M) _held = true;
  const guest = [...groups.values()].some(
    (band) => band.every((member) => member.who !== 'npc') && Math.min(...band.map((member) => dist(member.pos, listener))) <= SONG_HEAR_M,
  );
  const seen = new Set();
  for (const [k, band] of groups) {
    const song = SONGS[band[0].song];
    const startMs = band[0].startMs;
    const endMs = startMs + songSeconds(song) * 1000;
    const near = Math.min(...band.map((member) => dist(member.pos, listener)));
    const playing = nowMs >= startMs - LANE_LEAD_S * 1000 && nowMs <= endMs;
    const resting = guest && band.every((member) => member.who === 'npc');
    if (near <= MUSIC_EARSHOT_M && band.some((member) => member.who === 'peer')) _playersNear = true;
    if (playing && near <= MUSIC_HOLD_M) _held = true;
    for (const member of band) {
      seen.add(member.id);
      if (member.who !== 'me' && !resting && dist(member.pos, listener) <= MUSIC_EARSHOT_M) schedulePart(member, nowMs, ctxNow, sound);
    }
    const players = band.filter((member) => member.who !== 'npc');
    if (players.length && nowMs >= startMs && nowMs <= endMs) {
      let hearing = _hearing.get(k);
      if (!hearing) _hearing.set(k, (hearing = { song: song.key, startMs, endMs, heard: 0, parts: new Set(), quality: 1 }));
      if (near <= SONG_HEAR_M) hearing.heard += dt;
      for (const member of players) hearing.parts.add(member.part);
      hearing.quality = players.reduce((sum, member) => sum + member.quality, 0) / players.length;
    }
    const taken = new Set(band.map((member) => member.part));
    const fromBar = joinBar(song, startMs, nowMs);
    if (kind && !mine && !resting && !taken.has(kind) && fromBar >= 0 && near <= SONG_HEAR_M) _joinable.push({ song: song.key, startMs, fromBar, d: near });
  }
  for (const id of [..._sched.keys()]) if (!seen.has(id)) _sched.delete(id);
  for (const [k, hearing] of [..._hearing]) {
    if (groups.has(k) && nowMs <= hearing.endMs) continue;
    _hearing.delete(k);
    const whole = songSeconds(/** @type {any} */ (songOf(hearing.song))) * 1000;
    if (nowMs < hearing.endMs - 1500 || hearing.heard < SONG_HEARD_SHARE * whole) continue;
    if (grantSongBuff(entity, hearing.song, hearing.parts.size, hearing.quality)) onBuff?.(songOf(hearing.song), hearing.song);
  }
  _joinable.sort((a, b) => a.d - b.d);
  return _held;
}

export function _resetLiveMusicForTests() {
  _sources.clear();
  _sched.clear();
  _hearing.clear();
  _lastMs = null;
  _joinable = [];
  _held = false;
  _playersNear = false;
  _peerScope = (run) => run();
}
