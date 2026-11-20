// The DRAW/SOUND family's conformance (crates/dfo-audio, dfo-hosts' windfall_effects and ambience_view, dfo-fpview's
// technique_fx): what the JS makes and schedules, recorded for the Rust tests in crates/dfo-audio/tests/dssound.rs,
// crates/dfo-hosts/tests/dssound_view.rs and crates/dfo-fpview/tests/technique_fx.rs. Every case is made here from
// seeded mulberry32 streams and synthetic voices; no ARENA2 bytes are read. Made sounds are recorded as every STRIDE-th
// sample and the energy (V8's Math.exp and sin are not the Rust libm's, so they are compared with a tolerance); songs,
// cues and plans are compared exactly.
import { seaScoreSongs, seaScoreFor, createSeaScore } from '../../../src/systems/soundscape/seaScore.js';
import { arenaScoreSongs, arenaScoreFor } from '../../../src/systems/arena/arenaScore.js';
import { synthArenaSounds, bedGain } from '../../../src/systems/arena/arenaSound.js';
import { SOUND_BEDS, bedSamples } from '../../../src/systems/soundscape/soundBeds.js';
import { windBedSamples, windGain, windPitchFor } from '../../../src/systems/wind/windAudio.js';
import { murmurSamples, tavernSamples } from '../../../src/systems/soundscape/townBeds.js';
import { buildImpactSound } from '../../../src/systems/spell/spellImpactSound.js';
import { createHorseVoice, hoofClipFor } from '../../../src/systems/horse/horseVoice.js';
import { TECH_FX, kickFx, stepTechniqueFx, techniqueView, techniqueHands, resetTechniqueFx } from '../../../src/combat/technique/techniqueFx.js';
import { createWindfallEffects } from '../../../src/systems/windfallEffects.js';
import { CameraShaker, damageShake, shakeView, dungeonFogFor, dungeonGameObjectName } from '../../../src/systems/betterAmbience.js';
import { midiMessage, scaledVolume, nextMidiOut, stateKey, channelResetMessages, channelQuietMessages } from '../../../src/systems/midiOut.js';
import { egHallReverb, egReverbZoneAt } from '../../../src/systems/eliteGates/egReverb.js';
import { createLockEar } from '../../../src/systems/lockpick/lockpickSounds.js';
import { createAnimalAmbience } from '../../../src/systems/animalAmbience.js';
import { srand, rand as dfRand } from '../../../src/formats/dfRandom.js';
import { mulberry32 } from '../../../src/systems/soundscape/bedDsp.js';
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

export default async function () {
  return {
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
