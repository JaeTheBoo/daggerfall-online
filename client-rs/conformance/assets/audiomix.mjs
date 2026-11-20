// The audio logic crates/dfo-audio ports, recorded from the JS on fixed cases: the positional gain and the voice cap of
// src/systems/audio.js, its limiter's ceiling, the FM bank of src/systems/gmSynth.js, the song player's pure scheduling
// maths (src/systems/song/songPlayer.js) and SongManager's playlists and song choice (src/systems/song/songManager.js).
// Only the pedal map reads ARENA2 (MIDI.BSA); every other case is made here.
import {
  distanceGain, voiceRoom, limitAmplitude, limiterCurve, limiterTrim, REAL_VOICES,
} from '../../../src/systems/audio.js';
import { noteToHz, fmSpec, percussionSpec, velocityGain, panPosition, bendCents } from '../../../src/systems/gmSynth.js';
import {
  eventsInWindow, applyChannelEvents, freshChannelState, sustainIntervals, sustainedDuration, noteSeconds, MUSIC_GAIN,
} from '../../../src/systems/song/songPlayer.js';
import {
  selectSong, dungeonKey, playlistForEnvironment, musicEnvironment, environmentForBuilding, templeAlignment,
  SongManager, MUSIC_ENVIRONMENTS, LOCATION_TYPES,
} from '../../../src/systems/song/songManager.js';
import { MidiBsaFile } from '../../../src/formats/hmiFile.js';
import { readArena2 } from './_util.mjs';

/** A small fixed generator so the made cases are the same every run. */
function lcg(seed) {
  let s = seed >>> 0;
  return () => ((s = (Math.imul(s, 1664525) + 1013904223) >>> 0) / 4294967296);
}

const WEATHERS = ['sunny', 'cloudy', 'overcast', 'fog', 'ashfall', 'rain', 'thunder', 'snow', 'Snow', 'hail'];

function distance() {
  const out = [];
  const profiles = [
    { refDistance: 1, maxDistance: 500, rolloffFactor: 1 },
    { refDistance: 2, maxDistance: 16, rolloffFactor: 1 },
    { refDistance: 1, maxDistance: 5, rolloffFactor: 0 },
    { refDistance: 3, maxDistance: 1, rolloffFactor: 2 },
    { refDistance: 0, maxDistance: 40, rolloffFactor: 0.5 },
  ];
  for (const distanceModel of ['linear', 'inverse', 'exponential']) {
    for (const p of profiles) {
      for (const d of [0, 0.5, 1, 2, 3.3, 5, 10, 16, 50, 100, 499, 500, 1000]) {
        out.push({ d, distanceModel, ...p, gain: distanceGain(d, { ...p, distanceModel }) });
      }
    }
  }
  return out;
}

function voices() {
  const rnd = lcg(7), out = [];
  for (let n = 0; n < 60; n++) {
    const size = [0, 5, 31, 32, 33][n % 5];
    const live = Array.from({ length: size }, () => ({ level: Math.round(rnd() * 100) / 100, flat: rnd() < (n % 3) / 2 }));
    const level = Math.round(rnd() * 100) / 100, flat = rnd() < 0.4;
    const r = voiceRoom(live, level, REAL_VOICES, flat);
    out.push({ live, level, flat, play: r.play, steal: r.steal ? live.indexOf(r.steal) : -1 });
  }
  return out;
}

function songEvents() {
  // A made stream covering every event kind the player folds, in tick order.
  const rnd = lcg(11), ev = [];
  let tick = 0;
  for (let i = 0; i < 400; i++) {
    tick += Math.floor(rnd() * 30);
    const channel = Math.floor(rnd() * 16), k = Math.floor(rnd() * 6);
    if (k === 0) ev.push({ tick, type: 'noteOn', channel, note: 30 + Math.floor(rnd() * 60), velocity: Math.floor(rnd() * 128), duration: Math.floor(rnd() * 200) });
    else if (k === 1) ev.push({ tick, type: 'programChange', channel, program: Math.floor(rnd() * 128) });
    else if (k === 2) ev.push({ tick, type: 'pitchBend', channel, value: Math.floor(rnd() * 16384) });
    else if (k === 3) ev.push({ tick, type: 'controller', channel, controller: [7, 10, 64, 91][Math.floor(rnd() * 4)], value: Math.floor(rnd() * 128) });
    else if (k === 4) ev.push({ tick, type: 'noteOff', channel, note: 60, velocity: 0 });
    else ev.push({ tick, type: 'hmi', channel: null, subtype: 0x14, data: [] });
  }
  return ev;
}

function scheduling() {
  const events = songEvents();
  const windows = [];
  const state = freshChannelState();
  for (let from = 0; from < 7000; from += 333) {
    const w = eventsInWindow(events, from, from + 333);
    applyChannelEvents(state, w);
    windows.push({ from, to: from + 333, count: w.length, first: w.length ? events.indexOf(w[0]) : -1, state: structuredClone(state) });
  }
  const sustain = Object.fromEntries(sustainIntervals(events, 7000));
  const held = [];
  for (const e of events) if (e.type === 'noteOn') held.push(sustainedDuration(e.tick, e.duration, sustainIntervals(events, 7000).get(e.channel)));
  return {
    events: events.map((e) => ({ ...e, data: undefined })),
    windows,
    sustain,
    held,
    noteSeconds: [0, 0.01, 0.04, 0.05, 0.3, 2, -1, null, Infinity].map((d) => ({ d: d === Infinity ? 'inf' : d, s: noteSeconds(d) })),
  };
}

function songChoice() {
  const lists = new Map();
  const playlists = [];
  for (const environment of [...MUSIC_ENVIRONMENTS, 'nowhere']) {
    for (const arrested of [false, true]) for (const night of [false, true]) for (const fm of [false, true]) {
      for (const weather of WEATHERS) {
        const list = playlistForEnvironment(environment, { arrested, night, weather, fm });
        lists.set(list.join(','), list);
        playlists.push({ environment, arrested, night, fm, weather, list: [...list] });
      }
    }
  }
  const picks = [];
  for (const list of lists.values()) {
    for (const gameDays of [0, 1, 2, 3, 7, 30, 365, 1000, 123456, -1, -40]) {
      picks.push({ list: [...list], gameDays, tavern: false, dungeonKey: null, pick: selectSong(list, { gameDays }) });
      picks.push({ list: [...list], gameDays, tavern: true, dungeonKey: null, pick: selectSong(list, { gameDays, tavern: true }) });
    }
    for (const key of [0, 1, 0x1234, dungeonKey(0xbeef, 17), dungeonKey(-5, 300)]) {
      picks.push({ list: [...list], gameDays: 3, tavern: false, dungeonKey: key, pick: selectSong(list, { gameDays: 3, dungeonKey: key }) });
    }
  }
  const keys = [[0, 0], [0xbeef, 17], [-5, 300], [0x12345, 255], [7, -1]].map(([u, r]) => ({ unknown2: u, region: r, key: dungeonKey(u, r) }));
  const environments = [];
  for (const inside of [false, true]) for (const insideDungeon of [false, true]) for (const insideDungeonCastle of [false, true]) {
    for (const inLocationRect of [false, true]) {
      for (const locationType of [...Object.values(LOCATION_TYPES), 15]) {
        for (const [buildingType, factionId] of [[-1, 0], [0, 0], [11, 40], [11, 41], [14, 41], [14, 0x52], [14, 0x54], [14, 0x15], [14, 0x5c], [14, 0], [15, 0], [16, 0], [17, 0]]) {
          if (!inside && (buildingType > 0 || insideDungeon)) continue;
          const c = { inside, insideDungeon, insideDungeonCastle, inLocationRect, locationType, buildingType, factionId };
          environments.push({ ...c, environment: musicEnvironment(c) });
        }
      }
    }
  }
  const temples = [];
  for (let f = 0; f < 300; f += 1) temples.push(templeAlignment(f));
  const buildings = [];
  for (let b = -1; b < 20; b++) for (const factionId of [0, 40, 41, 0x58, 0x1b, 0x23, 0x100 + 0x52]) {
    buildings.push({ buildingType: b, factionId, environment: environmentForBuilding(b, { factionId, templeAlignment: templeAlignment(factionId) }) });
  }
  return { playlists, picks, keys, environments, temples, buildings };
}

function manager() {
  // A scripted walk: the context each frame, whether the song ended, and what the manager played and answered.
  const rnd = lcg(3), steps = [];
  const plays = [];
  const m = new SongManager({ play: (n) => plays.push(`play ${n}`), stop: () => plays.push('stop'), random: () => 0.37 });
  const envs = ['wilderness', 'city', 'tavern', 'dungeonInterior', 'magesGuild', 'templeGood', 'graveyard', 'shop'];
  let ctx = { environment: 'wilderness', weather: 'sunny', night: false, gameDays: 10, locationIndex: -1, arrested: false, dungeonKey: null };
  for (let i = 0; i < 300; i++) {
    const r = rnd();
    if (r < 0.1) ctx = { ...ctx, environment: envs[Math.floor(rnd() * envs.length)] };
    else if (r < 0.15) ctx = { ...ctx, weather: WEATHERS[Math.floor(rnd() * 8)] };
    else if (r < 0.2) ctx = { ...ctx, night: !ctx.night };
    else if (r < 0.25) ctx = { ...ctx, gameDays: ctx.gameDays + 1 };
    else if (r < 0.3) ctx = { ...ctx, locationIndex: Math.floor(rnd() * 5) - 1 };
    else if (r < 0.32) ctx = { ...ctx, arrested: !ctx.arrested };
    else if (r < 0.35) ctx = { ...ctx, dungeonKey: Math.floor(rnd() * 65536) };
    let op = 'update';
    const k = rnd();
    if (k < 0.03) op = 'next';
    else if (k < 0.06) op = 'previous';
    else if (k < 0.08) op = 'toggle';
    const songEnded = rnd() < 0.1;
    plays.length = 0;
    let answer = null;
    if (op === 'next') m.playNextSong();
    else if (op === 'previous') m.playPreviousSong();
    else if (op === 'toggle') m.togglePlay();
    else answer = m.update(ctx, { songEnded });
    steps.push({ ctx: { ...ctx }, op, songEnded, answer, current: m.currentSong, index: m.currentSongIndex, plays: [...plays] });
  }
  return steps;
}

function sustainOfSongs(arena2) {
  const bsa = new MidiBsaFile();
  bsa.load(readArena2(arena2, MidiBsaFile.filename));
  const out = {};
  for (let i = 0; i < bsa.count; i++) {
    const s = bsa.getSong(i);
    out[bsa.getSongName(i)] = Object.fromEntries(sustainIntervals(s.events, s.durationTicks));
  }
  return out;
}

export default function (arena2) {
  const amps = [];
  for (let s = -5; s <= 5.0001; s += 0.37) amps.push({ s, a: limitAmplitude(s) });
  const notes = Array.from({ length: 130 }, (_, n) => n - 1);
  return {
    distance: distance(),
    voices: voices(),
    limiter: { amps, curve: Array.from(limiterCurve(17)), trim: limiterTrim() },
    synth: {
      hz: notes.map(noteToHz),
      fm: notes.map(fmSpec),
      drums: notes.map(percussionSpec),
      velocity: [-5, ...notes, 200].map((v) => ({ v, g: velocityGain(v) })),
      pan: [-5, 0, 1, 63, 64, 65, 127, 200].map((v) => ({ v, p: panPosition(v) })),
      bend: [-1, 0, 1, 4096, 8191, 8192, 8193, 16383, 20000].map((v) => ({ v, c: bendCents(v) })),
      musicGain: MUSIC_GAIN,
    },
    scheduling: scheduling(),
    songChoice: songChoice(),
    manager: manager(),
    sustain: sustainOfSongs(arena2),
  };
}
