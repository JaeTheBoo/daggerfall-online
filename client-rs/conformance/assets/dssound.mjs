// The DRAW/SOUND family's conformance (crates/dfo-audio, dfo-hosts' windfall_effects and ambience_view, dfo-fpview's
// technique_fx): what the JS makes and schedules, recorded for the Rust tests in crates/dfo-audio/tests/dssound.rs,
// crates/dfo-hosts/tests/dssound_view.rs and crates/dfo-fpview/tests/technique_fx.rs. Every case is made here from
// seeded mulberry32 streams and synthetic voices; no ARENA2 bytes are read. Made sounds are recorded as every STRIDE-th
// sample and the energy (V8's Math.exp and sin are not the Rust libm's, so they are compared with a tolerance); songs,
// cues and plans are compared exactly.
import { seaScoreSongs, seaScoreFor, createSeaScore } from '../../../src/systems/soundscape/seaScore.js';
import { arenaScoreSongs, arenaScoreFor } from '../../../src/systems/arena/arenaScore.js';
import { synthArenaSounds, bedGain, createArenaSound } from '../../../src/systems/arena/arenaSound.js';
import { SOUND_BEDS, bedSamples } from '../../../src/systems/soundscape/soundBeds.js';
import { windBedSamples, windGain, windPitchFor, createWindAudio } from '../../../src/systems/wind/windAudio.js';
import { murmurSamples, tavernSamples } from '../../../src/systems/soundscape/townBeds.js';
import { buildImpactSound } from '../../../src/systems/spell/spellImpactSound.js';
import { createHorseVoice, hoofClipFor } from '../../../src/systems/horse/horseVoice.js';
import { TECH_FX, kickFx, stepTechniqueFx, techniqueView, techniqueHands, resetTechniqueFx } from '../../../src/combat/technique/techniqueFx.js';
import { createWindfallEffects } from '../../../src/systems/windfallEffects.js';
import { createBetterFootsteps, baClipNames, MISSING_CLIPS, CameraShaker, damageShake, shakeView, dungeonFogFor, dungeonGameObjectName } from '../../../src/systems/betterAmbience.js';
import { midiMessage, scaledVolume, nextMidiOut, stateKey, channelResetMessages, channelQuietMessages } from '../../../src/systems/midiOut.js';
import { egHallReverb, egReverbZoneAt } from '../../../src/systems/eliteGates/egReverb.js';
import { createLockEar } from '../../../src/systems/lockpick/lockpickSounds.js';
import { createAnimalAmbience } from '../../../src/systems/animalAmbience.js';
import { srand, rand as dfRand } from '../../../src/formats/dfRandom.js';
import { mulberry32 } from '../../../src/systems/soundscape/bedDsp.js';
import { createGatherEar } from '../../../src/systems/gatherSounds.js';
import { PROF_CUES } from '../../../src/systems/professions/profSounds.js';
import { createSeaAir } from '../../../src/systems/soundscape/seaAir.js';
import { createWorldAir } from '../../../src/systems/soundscape/worldAir.js';
import { PEOPLE_RECORDS } from '../../../src/systems/arena/arenaSound.js';
import { createImmersiveFootsteps } from '../../../src/systems/immersiveFootsteps.js';
import { rriNativeMaterialValue } from '../../../src/systems/roleplayRealismItems/rriItems.js';
import { EQUIP_SLOTS } from '../../../src/systems/equip.js';

const STRIDE = 97;

const num = (x) => {
  const s = (x + 0).toFixed(6);
  return /^-0\.0+$/.test(s) ? s.slice(1) : s;
};
const fnv = (s) => {
  let h = 0x811c9dc5;
  for (const b of Buffer.from(s, 'utf8')) h = Math.imul(h ^ b, 0x01000193) >>> 0;
  return h.toString(16).padStart(8, '0');
};
const one = (clip, v, p = 1) => `one ${clip} v=${num(v)} p=${num(p)}`;

/** A made sound as the tests compare it. */
const made = (x) => ({
  length: x.length,
  every: Array.from(x.filter((_, i) => i % STRIDE === 0)),
  energy: x.reduce((a, s) => a + s * s, 0),
});

/** The synthetic DAGGER.SND voices both sides build: f64 math, stored as f32. */
export function voice(k, n = 1500 + k * 300) {
  const x = new Float32Array(n);
  for (let i = 0; i < n; i++) x[i] = Math.sin(i * 0.031 * (k + 1)) * 0.4 + (((i * 7919 + k * 104729) % 97) / 97) * 0.2 - 0.1;
  return x;
}

const songLine = (e) =>
  e.type === 'noteOn'
    ? `${e.tick} n ${e.channel} ${e.note} ${e.velocity} ${e.duration}`
    : e.type === 'programChange'
      ? `${e.tick} p ${e.channel} ${e.program}`
      : `${e.tick} c ${e.channel} ${e.controller} ${e.value}`;

function songs() {
  const all = { ...seaScoreSongs(), ...arenaScoreSongs() };
  return Object.entries(all).map(([k, s]) => {
    const lines = s.events.map(songLine);
    return {
      key: k,
      bpm: s.beatsPerMinute,
      secondsPerTick: s.secondsPerTick,
      durationTicks: s.durationTicks,
      seamless: !!s.seamless,
      count: lines.length,
      head: lines.slice(0, 24),
      hash: fnv(lines.join('\n')),
    };
  });
}

function seaLaw() {
  const rng = mulberry32(31);
  const weathers = ['sunny', 'fog', 'thunder', 'rain'];
  const cases = [];
  const hold = createSeaScore();
  let now = 0;
  for (let i = 0; i < 400; i++) {
    const ctx =
      rng() < 0.05
        ? null
        : {
            sailing: rng() < 0.85,
            aboard: rng() < 0.3,
            fight: rng() < 0.08,
            weather: weathers[Math.floor(rng() * weathers.length)],
            night: rng() < 0.3,
            nearPort: rng() < 0.15,
            way: rng() * 6,
          };
    now += Math.floor(rng() * 9000);
    cases.push({ ctx, now, law: seaScoreFor(ctx), held: hold.want(ctx, now) });
  }
  const arena = [];
  for (const phase of [null, 'done', 'call', 'walk', 'count', 'fight', 'verdict', 'after'])
    for (const v of [NaN, 0, 5000])
      for (const now of [0, 4000, 9000, 14000]) arena.push({ phase, v: Number.isFinite(v) ? v : null, now, want: arenaScoreFor(phase, v, now) });
  return { cases, arena };
}

function madeSounds() {
  const voices = [0, 1, 2, 3, 4].map((k) => voice(k));
  const arena = Object.entries(synthArenaSounds(voices)).map(([k, x]) => ({ key: k, ...made(x) }));
  const beds = Object.entries(SOUND_BEDS).map(([k, spec]) => ({ key: k, ...made(bedSamples(spec)) }));
  const wind = made(windBedSamples({ seconds: 2 }));
  const town = { murmur: made(murmurSamples(voices)), tavern: made(tavernSamples(voices)) };
  const v = {
    cast: voice(0),
    ignite: voice(1),
    burning: voice(2),
    splashLarge: voice(3),
    splashSmallLow: voice(4),
    lightningShort: voice(5),
  };
  const impact = ['fire', 'frost', 'poison', 'shock', 'magic', 'heal'].map((kind) => ({
    kind,
    full: made(buildImpactSound(kind, v)),
    bare: made(buildImpactSound(kind, {})),
  }));
  const gains = [];
  for (const mood of [-1, -0.4, 0, 0.3, 1]) for (const near of [0, 0.5, 1, 2]) gains.push({ mood, near, g: bedGain(mood, near) });
  const wg = [];
  for (const s of [0, 0.2, 0.5, 1, 1.5]) for (const g of [0, 0.5, 1]) wg.push({ s, g, gain: windGain(s, g), pitch: windPitchFor(s) });
  return { stride: STRIDE, arena, beds, wind, town, impact, bedGains: gains, windGains: wg };
}

function horse() {
  const runs = [];
  for (const ready of ['all', 'none', 'some']) {
    const has = (k) => ready === 'all' || (ready === 'some' && k !== 'horse:spook' && k !== 'horse:breath-2' && k !== 'horse:blow-1');
    const v = createHorseVoice({ rolls: mulberry32(1234) });
    const script = mulberry32(77);
    const frames = [];
    let breath = 1;
    for (let i = 0; i < 900; i++) {
      const phase = Math.floor(i / 150) % 6;
      const f = {
        dt: 1 / 30,
        neigh: script() < 0.04,
        clip: ['HorseClop', 'HorseClop2', 'HorseClop2', 'HorseAndCart', 'HorseClop', 'HorseClop2'][phase],
        moving: phase !== 4,
        running: phase === 1 || phase === 2 || phase === 5,
        pitch: phase === 2 ? 1.2 : 1,
        paused: script() < 0.02,
        breath: phase === 5 ? null : breath,
        winded: phase === 3 && script() < 0.5,
        foes: script() < 0.5 ? script() < 0.3 : null,
        mount: i === 0 || i === 450 ? true : null,
        hush: i === 600,
      };
      breath = Math.max(0, breath - 0.002);
      if (f.mount) v.mount(true);
      let out = [];
      if (f.hush) v.hush();
      else
        out = v
          .update(f.dt, {
            neigh: f.neigh,
            clip: f.clip,
            moving: f.moving,
            running: f.running,
            pitch: f.pitch,
            paused: f.paused,
            breath: f.breath,
            winded: f.winded,
            foesNear: f.foes == null ? null : () => f.foes,
            ready: has,
          })
          .map((s) => one(s.clip, s.volume, s.pitch));
      frames.push({ ...f, out });
    }
    runs.push({ ready, frames });
  }
  const hooves = [];
  for (const clip of ['HorseClop', 'HorseClop2', 'HorseAndCart'])
    for (const kind of [null, 0, 1, 2, 3, 4, 5, 9])
      for (const ready of [true, false]) hooves.push({ clip, kind, ready, out: String(hoofClipFor(clip, kind, () => ready)) });
  return { runs, hooves };
}

function techFx() {
  const table = [];
  for (const [id, row] of Object.entries(TECH_FX)) for (const [moment, m] of Object.entries(row)) table.push({ id, moment, m });
  resetTechniqueFx();
  const script = mulberry32(5);
  const steps = [];
  for (let i = 0; i < 400; i++) {
    let kick = null;
    if (i % 37 === 0) {
      const t = table[Math.floor(script() * table.length)];
      const m = [1, 0.5, 0.75, 0][Math.floor(script() * 4)];
      kick = { id: t.id, moment: t.moment, m };
      kickFx(t.m.cam, t.m.hands, m);
    }
    const dt = [1 / 60, 1 / 144, 1 / 30, 0.05][i % 4];
    stepTechniqueFx(dt);
    const v = techniqueView();
    steps.push({ kick, dt, out: [v.pitch, v.roll, v.eye[1], v.fov, techniqueHands().y] });
  }
  return { table, steps };
}

function windfall() {
  const log = [];
  const src = (which) => ({
    volume: 1,
    pitch: 1,
    isPlaying: false,
    playOneShot(name) {
      this.isPlaying = true;
      log.push(`play ${which} ${name} v=${num(this.volume)} p=${num(this.pitch)}`);
    },
    stop() {
      this.isPlaying = false;
      log.push(`stop ${which}`);
    },
  });
  const sources = { gust: src('gust'), ambient: src('ambient'), ruffle: src('ruffle') };
  const fx = createWindfallEffects({ sources, random: mulberry32(2024) });
  const script = mulberry32(8);
  const cfg = {
    audioEnabled: true,
    audioVolume: 0.8,
    regularWindVolume: 1,
    gustVolume: 0.9,
    ruffleVolume: 1,
    leavesEnabled: true,
    leafAmount: 1,
    ambientLeafAmount: 0.7,
    snowFlurriesEnabled: true,
    snowFlurryAmount: 1,
  };
  const frames = [];
  for (let i = 0; i < 1500; i++) {
    log.length = 0;
    let configure = null;
    if (i === 0) configure = cfg;
    if (i === 900) configure = { ...cfg, ruffleVolume: 0 };
    if (i === 1200) configure = { ...cfg, audioEnabled: false };
    if (i === 1300) configure = cfg;
    if (configure) fx.configure(configure);
    const ends = [];
    for (const k of ['gust', 'ambient', 'ruffle']) if (sources[k].isPlaying && script() < 0.01) { sources[k].isPlaying = false; ends.push(k); }
    const a = script() * Math.PI * 2;
    const phase = Math.floor(i / 250);
    const f = {
      hasPlayer: i % 400 !== 399,
      outside: !(i >= 700 && i < 760),
      weather: [0, 4, 6, 5, 0, 1][phase],
      natureArchive: [504, 505, 506, 504, 507, 508][phase],
      season: [1, 2, 3, 0, 3, 1][phase],
      climate: [223, 226, 227, 231, 224, 230][phase],
      windyDay: phase === 1 || phase === 4,
      storm: phase === 3,
      gust: Math.max(0, Math.sin(i * 0.05)) * script(),
      windDirection: [Math.cos(a), Math.sin(a)],
      dt: 1 / 30,
      playerPos: [i * 0.1, 3, -i * 0.05],
    };
    fx.update(f);
    let event = null;
    if (script() < 0.03) {
      event = { peak: script(), windy: f.windyDay, storm: f.storm };
      fx.playWindEvent(event.peak, event.windy, event.storm);
    }
    const flows = Object.values(fx.flows).map((fl) => ({ ...fl, position: [...fl.position], velocity: [...fl.velocity] }));
    for (const fl of Object.values(fx.flows)) {
      fl.clear = false;
      fl.emit = 0;
      fl.emitAt = null;
    }
    frames.push({ configure, ends, f, event, out: [...log], flows, fall: fx.leafSeason === 'fall' });
  }
  return { frames };
}

function view() {
  const sh = new CameraShaker(mulberry32(5));
  const s = { shakeAmountAdd: 0, shakeAmountMultiplier: 10, maxShake: 10, roughness: 10, fadeInTime: 0.3, fadeOutTime: 0.5 };
  const frames = [];
  for (let i = 0; i < 300; i++) {
    let hit = null;
    if (i % 53 === 0) {
      hit = [10 + i, 100];
      damageShake(sh, s, hit[0], hit[1]);
    }
    sh.update(1 / 60);
    frames.push({ hit, pos: [...sh.posAddShake], rot: [...sh.rotAddShake], n: sh.instances.length });
  }
  const V = [1, 0, 0, 0, 0, 0.8, -0.6, 0, 0, 0.6, 0.8, 0, 3, -2, 5, 1];
  const views = [
    [[0, 0, 0], [0, 0, 0]],
    [[0.1, -0.05, 0.02], [1.5, -2, 0.7]],
    [[0, 0, 0.3], [0, 10, 0]],
  ].map(([p, r]) => ({ p, r, m: Array.from(shakeView(new Float32Array(V), p, r)) }));
  const fogSettings = {
    enableFog: true,
    maxFogDistance: 100,
    minFogDistance: 80,
    maxFogStart: 10,
    minFogStart: 0,
    enableAmbientLighting: true,
    dungeonDarkness: 0.8,
    ambientLerp: 0.2,
  };
  const names = [dungeonGameObjectName('Daggerfall', 'Privateer\'s Hold'), dungeonGameObjectName('Wayrest', 'Castle Wayrest'), 'x', ''];
  const fog = names.map((n) => ({ n, ...dungeonFogFor(n, fogSettings) }));
  return { shake: frames, V, views, fogSettings, fog };
}

function midi() {
  const evs = [];
  const types = ['noteOn', 'noteOff', 'polyPressure', 'controller', 'programChange', 'channelPressure', 'pitchBend', 'meta'];
  const rng = mulberry32(3);
  for (let i = 0; i < 200; i++) {
    const e = {
      type: types[Math.floor(rng() * types.length)],
      channel: Math.floor(rng() * 18) - 1,
      note: rng() * 300 - 50,
      velocity: rng() * 200,
      pressure: rng() * 140,
      controller: Math.floor(rng() * 128),
      value: rng() < 0.5 ? rng() * 140 : rng() * 20000 - 1000,
      program: rng() * 140,
    };
    evs.push({ e, bytes: midiMessage(e), key: stateKey(e) });
  }
  const vols = [];
  for (const raw of [0, 1, 64, 100, 127, 200]) for (const sc of [0, 0.25, 0.5, 1, 1.7, NaN]) vols.push({ raw, sc: Number.isNaN(sc) ? null : sc, v: scaledVolume(raw, sc) });
  const picks = [];
  const outs = [['A', 'B'], ['A', 'A', 'B'], [], ['X']];
  for (const o of outs) for (const cur of ['', 'A', 'B', 'gone', 'X']) picks.push({ cur, o, next: nextMidiOut(cur, o.map((name) => ({ name }))) });
  return { evs, vols, picks, reset: channelResetMessages(5), quiet: channelQuietMessages(5) };
}

function eg() {
  const spec = {
    frags: [
      { cls: 'passage', x: 0, z0: 0, z1: 20, reverb: 'cave' },
      { cls: 'chamber', x: 4, z0: 20, z1: 36, reverb: 'Stoneroom' },
      { cls: 'passage', x: -8, z0: 36, z1: 50, reverb: 'quarry' },
      { cls: 'hall', x: 0, z0: 50, z1: 60, reverb: 'nothing' },
      { cls: 'chamber', x: 2, z0: 60, z1: 80, reverb: 'cave', hero: true },
      { cls: 'passage', x: 10, z0: 80, z1: 90, reverb: 'CAVE' },
    ],
    caves: [{ x: 0, z0: -1, z1: 21, halfW: 3.5 }, { x: -8.2, z0: 36, z1: 50, halfW: 2 }],
    heroes: [{ f: 4, box: [-5, 0, 60, 7, 4, 80] }],
  };
  const plan = egHallReverb(spec);
  const walk = [];
  let cur = -1;
  const rng = mulberry32(11);
  for (let i = 0; i < 300; i++) {
    const x = rng() * 30 - 15,
      z = i * 0.33 - 2;
    cur = egReverbZoneAt(plan.zones, x, z, cur);
    walk.push({ x, z, cur });
  }
  return { spec, plan, walk };
}

function lock() {
  const out = [];
  const audio = { playOneShot: (c, v, p) => out.push(one(c, v, p ?? 1)) };
  let on = true;
  const ear = createLockEar({ audio, on: () => on, rand: mulberry32(19) });
  const answers = ['lift', 'springy', 'set', 'open', 'false-set', 'slip', 'break', 'already', 'nonsense', null];
  const script = mulberry32(20);
  const steps = [];
  for (let i = 0; i < 120; i++) {
    on = i < 80;
    const a = answers[Math.floor(script() * answers.length)];
    out.length = 0;
    ear.cue(a);
    steps.push({ on, a, out: [...out] });
  }
  return steps;
}

function animals() {
  srand(1234);
  const lines = [];
  const audio = {
    play3d: (clip, pos, v, o) => lines.push(`3d ${clip} ${pos.map(num).join(' ')} v=${num(v)} max=${num(o.maxDistance)}`),
  };
  const src = [
    { pos: [0, 0, 5], sound: 99 },
    { pos: [3, 0, -4], sound: 94 },
    { pos: [30, 0, 0], sound: 95 },
  ];
  const amb = createAnimalAmbience(audio, () => src, dfRand);
  const frames = [];
  for (let i = 0; i < 6000; i++) {
    lines.length = 0;
    const eye = [Math.sin(i * 0.01) * 20, 1.6, 0];
    amb.update(1 / 45, eye);
    frames.push({ eye, out: [...lines] });
  }
  return { src, frames };
}

const WORN_SLOTS = ['Head', 'RightArm', 'LeftArm', 'ChestArmor', 'Gloves', 'LegsArmor', 'Feet'];

/** immersiveFootsteps.js over a scripted walk: outdoors on each climate, swimming, a house, a dungeon, a ride, a deck. */
async function immersive() {
  const out = [];
  const audio = {
    registerSound: async () => true,
    playOneShot: (k, v, p) => out.push(one(k, v, p ?? 1)),
  };
  const runs = [];
  for (const quality of [0, 1]) {
    const settings = {
      Enabled: true,
      SoundClipQuality: quality,
      AllowFootstepSounds: true,
      FootstepVolumeMulti: 0.9,
      FootstepFrequency: 0.6,
      AllowArmorSwaySounds: true,
      ArmorSwayVolumeMulti: 0.8,
      ArmorSwayFrequency: 0.6,
      AllowCompatibilityWarnings: true,
      AllowVerboseErrorLogging: false,
      DoNotSpamExceptionsLogs: true,
    };
    const fx = createImmersiveFootsteps({ audio, settings: () => settings, random: mulberry32(4242 + quality), fetchClip: async () => new Uint8Array(4) });
    const script = mulberry32(17 + quality);
    const entity = { equip: { slots: [] } };
    const steps = [];
    const pos = [0, 0, 0];
    for (let i = 0; i < 2400; i++) {
      const phase = Math.floor(i / 200) % 12;
      const step = { i, calls: [] };
      out.length = 0;
      if (i % 200 === 0) {
        // the armour changes with the phase: none, leather, chain, plate, a mixed set
        const mats = [null, 0, 0x100, 0x200, 0x300][phase % 5];
        entity.equip.slots = [];
        if (mats !== null)
          for (const [k, name] of WORN_SLOTS.entries())
            if (k === 6 || script() < 0.7) entity.equip.slots[EQUIP_SLOTS[name]] = { material: mats + (k % 2), templateIndex: 100 + k };
        step.worn = WORN_SLOTS.map((name) => {
          const it = entity.equip.slots[EQUIP_SLOTS[name]];
          return it ? rriNativeMaterialValue(it) : null;
        });
        if (phase === 3) {
          step.calls.push({ t: 'interior', b: 5, materials: ['TEXTURE.171 [Index=3] (Instance)', 'TEXTURE.060 [Index=3] (Instance)'] });
          fx.onTransitionInterior({ buildingType: 5, materials: step.calls[0].materials });
        } else if (phase === 4) {
          step.calls.push({ t: 'dungeon' });
          fx.onTransitionDungeonInterior();
        } else if (phase === 5 || phase === 0) {
          step.calls.push({ t: 'exterior' });
          fx.onTransitionExterior();
        } else if (phase === 9) {
          step.calls.push({ t: 'interior', b: -1, materials: [] });
          fx.onTransitionInterior({ buildingType: -1, materials: [] });
        }
        step.calls.push({ t: 'inventory' });
        fx.onInventoryClose(entity);
      }
      const running = script() < 0.4;
      const still = phase === 6 || script() < 0.05;
      const dt = [1 / 60, 1 / 30, 0.05, 0.12][i % 4];
      if (!still) pos[0] += (running ? 6 : 3) * dt;
      const inside = phase === 3 || phase === 4 || phase === 9;
      const m = {
        paused: phase === 6 && i % 3 === 0,
        grounded: script() < 0.95,
        standingStill: still,
        isRunning: running,
        movingLessThanHalfSpeed: !running && script() < 0.3,
        transportMode: phase === 7 ? 'Horse' : 'Foot',
        swimming: phase === 2,
        pos: [pos[0], pos[1], pos[2]],
        inside,
        inDungeon: phase === 4,
        centreY: 0.9,
        waterSurfaceY: phase === 2 || phase === 10 ? 1.2 : null,
        season: [0, 1, 2, 3][Math.floor(i / 600) % 4],
        climateIndex: 223 + ((phase + Math.floor(i / 50)) % 10),
        tileMapIndex: Math.floor(script() * 56),
        waterWalking: phase === 11 && i % 2 === 0,
        entity,
        deck: phase === 8,
        onStaticGeometry: phase === 8 || script() < 0.2,
      };
      fx.update(dt, m);
      if (i === 0) await fx.settle();
      step.m = { ...m, entity: undefined };
      step.dt = dt;
      if (i % 97 === 50) step.fall = [fx.applyPlayerFallDamage(), fx.hardFallAlert(), fx.playLargeSplash()];
      step.out = [...out];
      steps.push(step);
    }
    runs.push({ quality, settings, steps });
  }
  return runs;
}

/** Better Ambience's Better Footsteps over a scripted walk (the camera and the fog are view()'s). */
function betterFootsteps() {
  const out = [];
  const audio = { playOneShot: (c, v, p) => out.push(one(c, v, p ?? 1)) };
  const snowFree = (c) => c === 225 || c === 229;
  const bf = createBetterFootsteps({ audio, random: mulberry32(606), snowFree });
  const missing = new Set([...MISSING_CLIPS, 'sfx_footstep_snow_002']);
  const present = new Set(baClipNames().filter((n) => !missing.has(n)));
  bf.applyFootsteps(present);
  const settings = { footstepVolume: 0.9, armorVolume: 0.7 };
  bf.loadSettings(settings);
  const script = mulberry32(607);
  const pos = [0, 0, 0];
  const steps = [];
  for (let i = 0; i < 3000; i++) {
    out.length = 0;
    const phase = Math.floor(i / 150) % 10;
    const running = script() < 0.4;
    const still = phase === 6 || script() < 0.05;
    if (!still) pos[0] += running ? 0.3 : 0.15;
    pos[1] = script();
    const armor = [[null, null], [0x100, null], [2, 2], [null, 0x200]][Math.floor(i / 300) % 4];
    const entity = { equip: { slots: [] } };
    if (armor[0] !== null) entity.equip.slots[EQUIP_SLOTS.ChestArmor] = { material: armor[0], templateIndex: 102 };
    if (armor[1] !== null) entity.equip.slots[EQUIP_SLOTS.LegsArmor] = { material: armor[1], templateIndex: 103 };
    const water = phase === 4 ? 0.5 : phase === 5 ? 2 : null;
    const m = {
      loadInProgress: i % 500 === 7,
      winter: Math.floor(i / 700) % 2 === 1,
      climateIndex: 223 + ((phase + Math.floor(i / 70)) % 10),
      inside: phase === 3 || phase === 4 || phase === 5,
      inBuilding: phase === 3,
      inDungeon: phase === 4 || phase === 5,
      onExteriorWater: phase === 7 && script() < 0.5,
      onExteriorPath: phase === 8,
      onStaticGeometry: phase === 9,
      waterSurfaceY: water,
      centreY: 1 + script() * 0.4,
      swimming: phase === 5 && script() < 0.5,
      motorSwimming: phase === 5 && script() < 0.4,
      levitating: script() < 0.02,
      onFoot: script() < 0.97,
      onExteriorWaterAny: phase === 7,
      grounded: script() < 0.93,
      standingStill: still,
      isRunning: running,
      movingLessThanHalfSpeed: !running && script() < 0.3,
      pos: [pos[0], pos[1], pos[2]],
      entity,
    };
    let rebase = false;
    if (i % 911 === 0) {
      rebase = true;
      bf.rebase();
    }
    bf.update(m);
    steps.push({ m: { ...m, entity: undefined }, armor, rebase, out: [...out], list: bf.status().list });
  }
  return { present: [...present], settings, steps };
}

const v3s = (p) => p.map(num).join(' ');

/** gatherSounds.js's ear over scripted acts of every kind, said beats, stops and hushes, the switch on and off. */
function gather() {
  const out = [];
  const audio = {
    playOneShot: (k, v, p) => out.push(one(k, v, p ?? 1)),
    play3d: (k, at, v, o) => out.push(`3d ${k} ${v3s(at)} v=${num(v)} ref=${num(o.refDistance)} p=${num(o.pitch)}`),
    play3dVoice: (k, at, v, o) => {
      out.push(`3d ${k} ${v3s(at)} v=${num(v)} ref=${num(o.refDistance)} p=${num(o.pitch)} voice=*`);
      return { stop: () => out.push('hush') };
    },
  };
  const rand = mulberry32(515);
  const cue = (name) => {
    const c = PROF_CUES[name];
    if (!c) return false;
    const clip = c.clips[Math.min(c.clips.length - 1, Math.floor(rand() * c.clips.length))];
    out.push(one(clip, c.volume));
    return true;
  };
  let on = true;
  const ear = createGatherEar({ audio, on: () => on, rand, cue, install: false });
  const script = mulberry32(516);
  const kinds = ['chop', 'mine', 'steady', 'hand', 'basket', 'trace', 'fish'];
  const SAYS = ['fall', 'logs', 'rubble', 'clean', 'haul', 'rank', 'chop', 'creak', 'nothing'];
  const frames = [];
  let act = null,
    id = 0;
  const eye = [0, 1.6, 0];
  let at = [4, 0, 3];
  for (let i = 0; i < 4200; i++) {
    out.length = 0;
    const f = { i, calls: [] };
    on = !(i >= 2800 && i < 3300);
    if (i % 300 === 0) {
      id++;
      const kind = kinds[(i / 300) % kinds.length];
      act = {
        id,
        landsIn: 0,
        state: {
          kind, chops: 0, last: '', creaked: false, done: false, strikes: 0, bruised: false, spot: -1, hits: [],
          gentle: script() < 0.3, tracing: false, reached: 0, points: [0, 1, 2, 3, 4], slips: 0, phase: 'wind',
          cancelled: false, throwM: 6, weight: 0.5, bandAt: 0.4, bandW: 0.2, landed: 0,
        },
      };
      at = [script() * 10 - 5, script(), script() * 10 - 5];
    }
    const st = act?.state;
    const t = i % 300;
    if (st) {
      act.landsIn = script() < 0.5 ? 0.15 : 0;
      if ((st.kind === 'chop' || st.kind === 'mine') && script() < 0.04 && !st.done) {
        if (st.kind === 'chop') st.chops++;
        else st.strikes++;
        st.last = script() < 0.3 ? (st.kind === 'chop' ? 'clean' : 'glint') : 'hit';
        if (st.chops >= 3) st.creaked = true;
        if (st.chops + st.strikes >= 7) st.done = true;
      }
      if (st.landed < st.chops + st.strikes && script() < 0.1) st.landed++;
      if (st.kind === 'steady' && t === 120) st.bruised = true;
      if ((st.kind === 'hand' || st.kind === 'steady' || st.kind === 'trace') && t === 250) st.done = true;
      if (st.kind === 'basket') {
        if (t === 40) st.spot = 2;
        if (script() < 0.02) st.hits = [...st.hits, script() < 0.5];
      }
      if (st.kind === 'trace') {
        if (t === 30) st.tracing = true;
        if (st.tracing && script() < 0.03 && st.reached < 4) st.reached++;
        if (script() < 0.01) st.slips++;
      }
      if (st.kind === 'fish') {
        st.phase = ['wind', 'fly', 'wait', 'wait', 'tug', 'haul', 'haul', 'haul'][Math.floor(t / 37)] ?? 'haul';
        st.weight = script();
        if (t === 290) {
          st.done = true;
          st.cancelled = script() < 0.3;
        }
      }
    }
    if (i % 300 === 299 && script() < 0.5) {
      f.calls.push({ t: 'stop' });
      ear.stop();
      act = null;
    }
    const dt = [1 / 60, 1 / 30, 0.05][i % 3];
    const eyeNow = script() < 0.02 ? null : eye;
    ear.frame(dt, act, at, eyeNow);
    f.dt = dt;
    f.on = on;
    f.act = act ? { id: act.id, landsIn: act.landsIn, state: { ...act.state, points: act.state.points.length } } : null;
    f.at = at;
    f.eye = eyeNow;
    if (script() < 0.01) {
      const name = SAYS[Math.floor(script() * SAYS.length)];
      const c = { t: 'say', name, at: script() < 0.5 ? [1, 2, 3] : null, delay: script() < 0.5 ? 0 : 0.3, of: act && script() < 0.5 ? act.id : null, voice: script() < 0.4 ? `v${i % 3}` : null };
      f.calls.push(c);
      ear.say(name, c.at, { delay: c.delay, of: c.of != null ? act : null, voice: c.voice });
    }
    if (script() < 0.004) {
      const voice = `v${Math.floor(script() * 3)}`;
      f.calls.push({ t: 'hush', voice });
      ear.hush(voice);
    }
    if (i === 2000) {
      f.calls.push({ t: 'rebase', offset: [10, 0, -5] });
      ear.rebase([10, 0, -5]);
    }
    f.out = [...out];
    frames.push(f);
  }
  return frames;
}

/** A fake engine that writes each call as a trace line (dfo-audio's Cue::line words). */
function traceEngine(out) {
  return {
    registerSamples: () => true,
    samplesOf: (i) => (PEOPLE_RECORDS.includes(i) ? voice(i - 441) : null),
    play3d: (k, at, v, o) =>
      out.push(`3d ${k} ${v3s(at)} v=${num(v)} ref=${num(o.refDistance)} max=${num(o.maxDistance)} p=${num(o.pitch)} far=${o.far}`),
    setBed: (name, clip, o) => out.push(`bed ${name} ${clip ?? '-'} v=${num(o?.volume ?? 0)} p=${num(o?.pitch ?? 1)}`),
    setBed3d: (name, clip, pos, o) =>
      out.push(`bed3d ${name} ${clip ?? '-'} ${pos ? v3s(pos) : '-'} v=${num(o?.volume ?? 0)} ref=${num(o?.refDistance ?? 0)} max=${num(o?.maxDistance ?? 0)}`),
    fadeFar: (name) => out.push(`fadeFar ${name}`),
  };
}

/** seaAir.js and worldAir.js over scripted voyages and walks, with stops between. */
function scapes() {
  const out = [];
  const engine = traceEngine(out);
  const sea = createSeaAir({ engine, rand: mulberry32(901) });
  const script = mulberry32(902);
  const weathers = ['sunny', 'cloudy', 'rain', 'thunder', 'fog', 'snow'];
  const seaFrames = [];
  for (let i = 0; i < 3000; i++) {
    out.length = 0;
    const phase = Math.floor(i / 250);
    const stop = phase % 4 === 3 && i % 250 < 40;
    const a = i * 0.01;
    const s = {
      ear: [i * 0.2, 2, -i * 0.1],
      fwd: [Math.sin(a), 0, Math.cos(a)],
      bow: script() < 0.7 ? [Math.sin(a + 0.3), 0.1, Math.cos(a + 0.3)] : null,
      way: (phase % 3) * 2.5,
      wind: script(),
      gust: script(),
      weather: weathers[phase % weathers.length],
      night: phase % 2 === 1,
      nearLand: phase % 5 < 2,
      minute: (i * 0.5) % 1440,
      paused: i % 300 > 290,
    };
    const dt = [1 / 60, 1 / 30, 0.05, 0.3][i % 4];
    if (stop) sea.stop();
    else sea.frame(dt, s);
    seaFrames.push({ dt, stop, s, out: [...out] });
  }
  const world = createWorldAir({ engine, rand: mulberry32(903) });
  const worldFrames = [];
  for (let i = 0; i < 4000; i++) {
    out.length = 0;
    const phase = Math.floor(i / 300);
    const stop = phase % 5 === 4 && i % 300 < 30;
    const ear = [i * 0.3, 1.6, Math.sin(i * 0.01) * 50];
    const w = {
      ear,
      climate: 223 + (phase % 10),
      night: phase % 2 === 1,
      hour: (i * 0.01 + 5) % 24,
      weather: weathers[phase % weathers.length],
      wind: script(),
      winter: phase % 4 === 3,
      inTown: phase % 3 === 0,
      townBlocks: 4 + (phase % 7),
      shore: phase % 3 === 1 ? { dist: (i % 300) * 0.3, dir: script() < 0.5 ? [0.6, 0.8] : null, at: script() < 0.3 ? [ear[0] + 20, 0, ear[2]] : undefined } : null,
      smithies: [[ear[0] + 12, 0, ear[2] + 5]],
      taverns: [[ear[0] - 15, 0, ear[2] - 2], [ear[0] + 40, 0, ear[2]]],
      paused: i % 400 > 390,
    };
    const dt = [1 / 60, 1 / 30, 0.05, 0.3][i % 4];
    if (stop) world.stop();
    else world.frame(dt, w);
    worldFrames.push({ dt, stop, w, out: [...out] });
  }
  return { sea: seaFrames, world: worldFrames };
}

/** arenaSound.js's and windAudio.js's drivers: the crowd's cues and bed, the wind's loop. */
function loops() {
  const out = [];
  const handle = () => ({
    setVolume: (g) => out.push(`vol ${num(g)}`),
    setPitch: (p) => out.push(`pitch ${num(p)}`),
    fadeStop: (t) => out.push(`fadeStop ${num(t)}`),
    stop: () => out.push('stop'),
  });
  let made = false;
  const audio = {
    samplesOf: (i) => (made ? voice(i % 5) : null),
    registerSamples: () => true,
    playOneShot: (c, v, p) => out.push(one(c, v, p ?? 1)),
    loop: (k, v) => {
      out.push(`loop ${k} ${num(v)}`);
      return handle();
    },
  };
  const random = Math.random;
  Math.random = mulberry32(333); // the crowd's pitch roll is Math.random's
  const crowd = createArenaSound(audio);
  const script = mulberry32(334);
  const names = ['cheer', 'roar', 'boo', 'applause', 'gasp', 'groan', 'drums', 'drumsCall', 'bell', 'fanfare', 'title', 'x'];
  const arena = [];
  for (let i = 0; i < 300; i++) {
    out.length = 0;
    if (i === 40) made = true;
    const list = Array.from({ length: Math.floor(script() * 3) }, () => ({ s: names[Math.floor(script() * names.length)], v: script() * 1.5 }));
    const near = script() < 0.1 ? 0 : script();
    const mood = script() * 2 - 1;
    crowd.cue(list, near);
    crowd.bed(mood, near);
    arena.push({ list, near, mood, made: crowd.made, out: [...out] });
  }
  Math.random = random;
  const wind = createWindAudio({ registerSamples: () => true, loop: audio.loop });
  const windFrames = [];
  for (let i = 0; i < 600; i++) {
    out.length = 0;
    const wd = script() < 0.05 ? null : { on: Math.floor(i / 100) % 3 !== 2, strength01: script(), gust: script() };
    const on = i < 500;
    const dt = [1 / 60, 0.5, 2][i % 3];
    wind.update(wd, dt, on);
    windFrames.push({ wd, on, dt, gain: wind.gain, out: [...out] });
  }
  return { arena, wind: windFrames };
}

export default async function () {
  return {
    loops: loops(),
    scapes: scapes(),
    gather: gather(),
    betterFootsteps: betterFootsteps(),
    immersive: await immersive(),
    songs: songs(),
    sea: seaLaw(),
    made: madeSounds(),
    horse: horse(),
    techfx: techFx(),
    windfall: windfall(),
    view: view(),
    midi: midi(),
    eg: eg(),
    lock: lock(),
    animals: animals(),
  };
}
