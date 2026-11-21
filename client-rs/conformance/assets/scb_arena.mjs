// The display side of src/scenes/ketch, src/scenes/gate and src/scenes/superDungeon against the JS: the ketch's deck
// posed frame by frame, its frame look, its sky pose and lift ride, its constructs' acts and the client's presses; the
// gate's placement, fire box and stone, his host's looks and lines, the Captive; the Hour's lamp dimming, hands and
// air. Values made in code; reads no game data. Read by crates/dfo-hosts/tests/scb_arena.rs and
// crates/dfo-audio/tests/scb_arena.rs.
import { fnv } from './_util.mjs';

const DH = await import('../../../src/scenes/ketch/ketchDeckHost.js');
const KS = await import('../../../src/scenes/ketch/ketchSky.js');
const KF = await import('../../../src/scenes/ketch/ketchFight.js');
const KC = await import('../../../src/scenes/ketch/ketchClient.js');
const KM = await import('../../../src/world/ketch/ketchModel.js');
const LAW = await import('../../../src/net/ketch/ketchLaw.js');
const GP = await import('../../../src/scenes/gate/gatePool.js');
const GH = await import('../../../src/scenes/gate/gateHost.js');
const GC = await import('../../../src/scenes/gate/gateCaptive.js');
const GW = await import('../../../src/scenes/gate/gateSpriteWarm.js');
const GB = await import('../../../src/world/gate/gateBoss.js');
const GM = await import('../../../src/world/gate/gateModel.js');
const GL = await import('../../../src/net/gate/gateLaw.js');
const AW = await import('../../../src/scenes/superDungeon/sdArenaWatch.js');
const PM = await import('../../../src/world/superDungeon/sdPillarModel.js');
const TH = await import('../../../src/scenes/superDungeon/sdThrough.js');
const SA = await import('../../../src/scenes/superDungeon/sdAir.js');
const IM = await import('../../../src/world/superDungeon/sdIslandModel.js');
const LK = await import('../../../src/world/superDungeon/sdLook.js');

const arr = (m) => (m ? Array.from(m) : null);

function deck() {
  const renderer = {
    createMesh: (m) => ({ m }),
    uploadTexture() {},
    uploadEmissionTexture() {},
    createBillboardBatch: () => ({}),
    moveBillboardBatch() {},
  };
  const D = DH.createKetchDeck({ renderer, palette: false });
  D.stand({ dynamicDraws: [], collider: null });
  const arcFrames = KM.buildKetchParts().arc.length;
  const frames = [];
  const base = 1_000_000;
  const states = (now) => [
    null,
    { sg: 2, cl: { cr: [1, 0, 1, 0, 1, 1], sk: [1, 0, 0, 1, 0, 0, 0], lo: [[3, 1.5, -12, 100], [7, -2, 0, 30]], bk: 3, nd: 7 }, ws: null },
    { sg: 3, cl: { sk: [0, 0, 0, 0, 0, 0, 0] }, ws: null },
    {
      sg: 4,
      cl: { br: [1, 1] },
      ws: { ph: 2, sec: [[2, now - 500, now + 5000], [5, now + 1000, now + 9000], [6, now - 2900, now + 300]], rs: [1, 0, 1, 1], ward: true, fk: { c: [[3, 190, 1], [-4, 200, 0], [6, 205]] } },
    },
    { sg: 5, cl: null, ws: { ph: 1, sec: [[0, now - 8000, now + 100]] } },
  ];
  // shortcut: compares the cage height and carried glows only, not every part's matrix (the draw order is the JS stand's own)
  for (const t of [0, 1.3, 7.77, 13.5, 123.4, 4001.25]) {
    const now = base + t * 1000;
    for (const [vi, V] of states(now).entries()) {
      const carried = vi === 1 ? [[30, 1, 40], [31, 2, 41]] : [];
      D.pose(V, t, now, null, carried);
      const glows = D.lightsNear(null, 999).filter((l) => l.carried).map((l) => ({ at: [l.x, l.y, l.z], range: l.range, color: [...l.color] }));
      frames.push({ t, now, v: V, carried, cageY: D.cageY(), glows });
    }
  }
  const lamps = KM.ketchLights().map((l) => ({ at: [l.x, l.y, l.z], range: l.range, color: [...l.color], zone: l.zone }));
  return { arcFrames, frames, lamps };
}

function deckPure() {
  const lights = [
    { x: 1, y: 2, z: 3, range: 4, color: [0.5, 0.85, 1.0], carried: true },
    { x: 4, y: 5, z: 6, range: 40, color: [0.6, 0.9, 1.0], carried: true },
    { x: 0, y: 0, z: 0, range: 11, color: [1.2, 0.9, 0.3], zone: 'deck' },
    { x: 7, y: 7, z: 7, range: 9, color: [0.4, 0.95, 0.2], zone: 'below' },
    { x: 7, y: 7, z: 7, range: 9, color: [0.4, 0.95, 0.2], zone: 'cabin' },
  ];
  const halos = DH.ketchHalosInto([], lights).map((h) => ({ at: [...h.at], size: h.size, color: [...h.color] }));
  const gates = [-12, -11.96, -11.9, 0, 15.9, 15.96, 16].flatMap((y) => [true, false].map((runs) => ({ y, runs, out: DH.ketchShaftGates(y, runs) })));
  const looks = [];
  for (const eye of [null, [25.6, 2, 25.6], [25.6, -4, 120], [25.6, -10, 150], [25.6, 1.6, 255], [34.6, -1, 83.6], [25.6, 3, 70]])
    for (const minute of [0, 300, 360, 420, 720, 1000, 1080, 1140, 1300])
      for (const lane of [false, true])
        for (const moon of [null, { dir: [0.3, 0.8, 0.5], scale: 0.1 }, { dir: [0, 1, 0], scale: 0.4 }]) {
          const L = DH.ketchFrameLook(eye, minute, lane, moon);
          looks.push({
            eye, minute, lane, moon,
            out: { ambient: [...L.ambient], triSky: [...L.tri.sky], triEq: [...L.tri.equator], triGround: [...L.tri.ground], sunColor: [...L.sunColor], sunScale: L.sunScale, keyScale: L.key.scale, keyDir: [...L.key.dir], fogColor: [...L.fog.color], fogDensity: L.fog.density, lamps: L.lamps, clear: [...L.clear], below: L.below, zone: L.zone },
          });
        }
  const foot = [0, 360, 720, 1080, 1439].map((m) => ({ m, out: [...DH.ketchSkyFoot(m)] }));
  const pts = [];
  for (const x of [-14, -8, 0, 9, 12.5, 20]) for (const y of [-1, 6.75, 7, 7.5, 8, 10, 12.9, 13.2]) for (const z of [-1, 5, 30, 58, 62.3, 100, 169, 171])
    pts.push({ p: [x, y, z], lid: DH.ketchOnLid(x, y, z), roof: DH.ketchOnRoof(x, y, z) });
  return { halos, lights, gates, looks, foot, pts, farM: DH.KT_FAR_M };
}

function sky() {
  const v = LAW.ketchVoyageAt(LAW.ketchVoyageOf ? 0 : 0, 0);
  const vv = LAW.ketchVoyageOf(5);
  const times = [];
  for (const k of [-0.5, 0, 0.2, 0.5, 0.96, 0.99, 1]) times.push(vv.sightAt + k * (vv.at - vv.sightAt));
  for (const k of [0, 5_000, 20_000, 39_999, 40_000, 100_000]) times.push(vv.at + k);
  for (const k of [0, 10_000, 40_000, 70_000, 100_000, 200_000, 800_000, 1_100_000, 4_000_000]) times.push(vv.departAt + k);
  const poses = [];
  for (const theatre of [0, 3])
    for (const now of times) {
      const p = KS.ketchSkyPose(now, theatre);
      poses.push({ now, theatre, out: p && { phase: p.phase, dx: p.dx, dy: p.dy, dz: p.dz, yaw: p.yaw, lift: p.lift, moving: p.moving, n: p.v.n }, m: p && arr(KS.ketchSkyMatrix(new Float64Array(16), [100, 50, -30], p)) });
    }
  // the ride: a body walks up, stands in the lowered lift, rides; stands again
  const city = [200, -400];
  const ax = city[0] + KS.KT_LIFT_AT.x, az = city[1] + KS.KT_LIFT_AT.z;
  let now = vv.at + 45_000, feet = null;
  const said = [], board = [];
  const S = KS.createKetchSky({ now: () => now, city: () => city, groundAt: () => 12.5, frameY: () => 3, feet: () => feet, say: (t) => said.push([now, t]), onBoard: () => board.push(now), theatre: 0 });
  const ride = [];
  const script = [null, [ax + 30, 10, az], [ax + 10, 10, az], [ax + 0.5, 9.6, az], [ax + 0.5, 9.6, az], [ax + 0.5, 9.6, az], [ax + 0.5, 9.6, az], [ax + 0.5, 9.6, az], [ax + 0.5, 9.6, az], [ax + 5, 9.6, az], [ax + 0.5, 9.6, az], [ax + 40, 9.6, az]];
  for (const [i, f] of script.entries()) {
    feet = f;
    const p = S.frame();
    ride.push({ now, feet: f, place: p && { lift: [...p.lift], deck: p.deck, ground: p.ground, let: p.let, still: p.still } });
    now += i >= 3 ? 700 : 300;
  }
  return { poses, ride, said, board, city, voyage: v.n };
}

function fight() {
  const bodies = [
    [{ h: 0, down: 1000 }, 1500, null], [{ h: 0, down: 1000 }, 1800, null], [{ h: 0, down: 1000 }, 2500, null], [{ h: 0 }, 2500, null],
    [{ h: 5, up: 3000 }, 2500, null], [{ h: 5, up: 3000 }, 2000, 'sphere'],
    [{ h: 5, up: 0, wake: 0 }, 2500, null], [{ h: 5, up: 0, wake: 1 }, 2500, null],
    [{ h: 5, wake: true }, 2500, { at: 3000, wu: 1000 }], [{ h: 5, wake: true }, 2100, { at: 3000, wu: 1000 }],
    [{ h: 5, wake: true }, 3300, { at: 3000, wu: 1000 }], [{ h: 5, wake: true }, 3700, { at: 3000, wu: 1000 }],
    [{ h: 5, wake: true, hurtAt: 3500 }, 3700, null],
    [{ h: 5, wake: true, x: 0, z: 0, mv: { x: 0, z: 0, tx: 10, tz: 0, v: 2, at: 3000 } }, 4000, null],
    [{ h: 5, wake: true, x: 0, z: 0, mv: { x: 0, z: 0, tx: 1, tz: 0, v: 2, at: 0 } }, 4000, null],
  ];
  const acts = [];
  for (const mobile of [289, 6, 270, 290, 36])
    for (const [B, now, extra] of bodies) {
      const blow = extra && typeof extra === 'object' ? extra : null;
      const look = extra === 'sphere' ? KF.KT_LOOKS.sphere : null;
      const a = KF.ktBodyAct(B, now, mobile, blow, look);
      acts.push({ B, now, mobile, blow, look: extra === 'sphere' ? 'sphere' : null, out: { act: a.act, frame: a.frame, loop: a.loop, lift: a.lift, k: a.k ?? null, rec0: a.anims?.[0]?.record ?? null } });
    }
  const floors = [[-20, 90], [-9.5, 90], [-8, 90], [-4, 60], [0, 160], [0, 140], [2, 151]].map(([y, z]) => ({ y, z, out: KF.ktFloorOf(y, z) }));
  return { acts, floors };
}

function client() {
  const cl = { lo: [[4, 1, -12, 80], [9, -3, 0, 40]] };
  const keys = ['kt:cr:0', 'kt:cr:5', 'kt:cr:6', 'kt:bc:1', 'kt:sk:3', 'kt:rs:2', 'kt:lo:9', 'kt:lo:5', 'kt:xx:1', 'kt:cr:x'];
  const spots = keys.map((k) => ({ k, out: KC.ketchPressSpot(k, cl) }));
  const far = [];
  for (const k of keys) for (const feet of [null, [-7, 0, 112], [-7, 0, 115.5], [-4, 0, 116], [1, 0, 80]]) far.push({ k, feet, out: KC.ketchPressFar(k, cl, feet) });
  const kept = [
    [{ k: 'st', n: 4, cr: [['me', 1], ['you', 2]] }, 'me', { n: 4, owner: 'O' }, 'p1'],
    [{ k: 'st', n: 4, cr: [['you', 2]] }, 'me', { n: 4, owner: 'O' }, null],
    [{ k: 'xx', n: 4, cr: [['me', 1]] }, 'me', { n: 4, owner: 'O' }, null],
    [{ k: 'st', n: 5, cr: [['me', 1]] }, 'me', { n: 4, owner: 'O' }, null],
  ].map(([w, mine, at, party]) => ({ w, mine, at, party, out: KC.ketchShipKept(w, mine, at, party) }));
  const K = { n: 4, a: 'me', o: 'O', p: 'p1' };
  const choice = [[4, 'me', 'L', K, 'p1'], [4, 'me', 'L', K, null], [4, 'me', null, null, null], [5, 'me', 'L', K, 'p1'], [4, 'you', null, K, 'p1'], [4, 'me', 'L', { ...K, o: '' }, 'p1']].map(([n, mine, leader, kept, party]) => ({ n, mine, leader, kept, party, out: KC.ketchShipChoice(n, mine, leader, kept, party) }));
  const unheard = [[null, 30000], [{ n: -1 }, 30000], [{ n: 0 }, 30000], [null, 10000]].map(([V, s]) => ({ n: V?.n ?? null, s, out: KC.ketchShipUnheard(V, s) }));
  return { spots, far, kept, choice, unheard, reach: KC.KT_PRESS_REACH };
}

function gate() {
  const day = 20_000;
  const t = GL.gateTimes(day);
  const tr = (px, py) => [px * 100, 0, py * 100];
  const hAt = (x, z) => (x > 1e9 ? NaN : 5 + Math.sin(x * 0.01) * 3 + z * 0.001);
  const nows = [t.omenAt - 1, t.omenAt + 1, t.riseAt + 1, t.riseAt + 9000, t.openAt + 5, t.sealAt + 5, t.wrathAt + 2000, t.wrathAt + 20000];
  const g = { day, px: 10, py: 20, spot: [12.5, 40.25], t, fellAt: null };
  const places = [];
  for (const now of nows)
    for (const fell of [null, t.openAt + 100]) {
      const gg = { ...g, fellAt: fell };
      places.push({ now, fell, out: GP.gatePlacement(gg, { pixelTranslation: tr, heightAt: hAt, now }) });
    }
  const coarse = GP.gatePlacement({ ...g, px: 1e8 }, { pixelTranslation: tr, heightAt: hAt, now: t.openAt + 5, groundAt: () => 7 });
  const profile = Array.from(GM.gateArchProfile());
  const widths = [-1, 0, 0.5, 1, 2.2, 3.3, 4.9, GM.ARCH_Y1, GM.ARCH_Y1 + 0.1].map((y) => ({ y, out: GP.openingHalfWidth(profile, y) }));
  const place = places.find((p) => p.out && p.out.risen).out;
  const box = GP.fireBox(place, profile);
  const local = [];
  for (const dx of [-3, -0.2, 0, 1.5, 4]) for (const dz of [-1, 0, 0.3, 2]) for (const dy of [0, 1, 3, 6]) {
    const p = [place.origin[0] + dx, place.origin[1] + dy, place.origin[2] + dz];
    local.push({ p, l: GP.gateLocal(place, p), root: GP.inGateRoot(place, p) });
  }
  const waves = [];
  for (const vg of [null, [0], [1], [2]]) for (const k of [0, 1, 2, 3, 6, 7]) waves.push({ vg: vg?.[0] ?? null, k, out: GH.waveLine(vg ? { vg } : {}, k, 'Ruhn', 'Imps') });
  const looks = [];
  for (const k of [0, 1, 2, 3, 4, 5, 6, 7, 9]) for (const a of ['burning', 'rime', 'storm', 'venom', 'none']) looks.push({ k, a, out: GB.hostLookOf(k, a) });
  const nights = [];
  for (const pt of [[], ['vanguard'], ['sunder'], ['captive'], ['vanguard', 'sunder', 'captive']]) for (const legion of [false, true]) for (const a of ['burning', 'venom'])
    nights.push({ pt, legion, a, out: GW.nightMobiles({ day: 3, boss: 'ruhn', pt }, { aspect: { id: a }, legion }) });
  nights.push({ none: true, out: GW.nightMobiles({ day: null }, null) });
  const captive = [];
  const cps = [null, { at: 0, n: 1, f: 0, w: 0, s: 0 }, { at: 100, n: 1, f: 0, w: 0, s: 0 }, { at: 100, n: 1, f: 200, w: 3, s: 0 }, { at: 100, n: 1, f: 200, w: 3, s: 900 }];
  const atks = [null, { i: 3, a: 9, at: 1000 }, { i: 4, a: 9, at: 1000 }];
  for (const cp of cps) for (const atk of atks) for (const ended of [false, true]) for (const now of [500, 1000, 2000, 2600]) {
    const s = { cp, atk, fell: ended ? 1 : 0, wrath: null, lg: { ads: [{ k: 7, x: 60, z: -5 }, { k: 1, x: 0, z: 0 }, { k: 7, x: 75, z: -15 }] } };
    captive.push({ cp, atk, ended, now, shown: GC.captiveShown(s, now), chains: GC.captiveChains(s, now, [], 4).map((c) => ({ origin: [...c.origin], end: [...c.end], since: c.since })) });
  }
  return { places, coarse, profile, widths, box, place, local, waves, looks, nights, captive, yaw: GC.CAPTIVE_YAW };
}

function sd() {
  const dials = PM.sdPillarDials();
  const toward = [];
  for (const [i, d] of dials.entries()) for (const p of [[25.6, 3, 271.6], [10, 8, 250], [40, -2, 300]]) toward.push({ i, p, out: AW.handToward(d, p) });
  const dim = [];
  const R = 4;
  const ss = [
    null,
    { fi: 0 },
    { fi: 1, rem: { atk: { a: R, at: 20000 } } },
    { fi: 1, rem: { atk: { a: 0, at: 20000 } } },
    { fi: 1, lost: 1, rem: { atk: { a: R, at: 20000 } } },
    { fi: 1, su: 30000, stunAt: 19000, rem: { atk: { a: R, at: 20000 } } },
  ];
  for (const [si, s] of ss.entries()) for (const t of [10000, 12000, 12500, 13000, 15000, 19000, 19200, 19999, 20000, 20100, 20400, 21000]) dim.push({ si, t, out: AW.sdLampDimAt(s, t) });
  const veil = [];
  const m = (x, y, z) => { const a = new Array(16).fill(0); a[12] = x; a[13] = y; a[14] = z; return a; };
  const A = m(0, 0, 0), B = m(10, 0, 0);
  for (const [eye, th, en] of [[[1, 0, 0], A, B], [[9, 0, 0], A, B], [null, A, B], [[1, 0, 0], null, B], [[1, 0, 0], A, null], [[5, 0, 0], A, B]]) {
    const through = th ? { window: { model: th } } : null, end = en ? { window: { model: en } } : null;
    const got = TH.sdVeilModelOf(eye, through, end);
    const far = TH.sdRingsFarFirst(eye, through, end);
    veil.push({ eye, th: !!th, en: !!en, pick: got === A ? 'through' : got === B ? 'end' : null, nearThrough: far[1] === through && !!through });
  }
  const hang = [0, 0.1, 0.24, 0.5, 1.2, 359.9, 720.3, -3.7].map((t) => {
    const ticks = LK.sdTick(t);
    return { t, now: [ticks, IM.chainSwing(ticks), (-1 * 2 * Math.PI * (((t % 720) + 720) % 720)) / 720] };
  });
  return { toward, dim, veil, hang };
}

function air() {
  const voice = (n, seed) => { const a = new Float32Array(n); let s = seed; for (let i = 0; i < n; i++) { s = (Math.imul(s, 1103515245) + 12345) | 0; a[i] = ((s >>> 8) / 16777216) * 2 - 1; } return a; };
  const clunk = voice(3000, 1), grind = voice(5200, 2), bell = voice(9000, 3), moan = voice(7700, 4);
  const pick = (a) => ({ n: a.length, hash: fnv(a), at: [0, 1, 17, 1000, Math.floor(a.length / 2), a.length - 1].map((i) => a[i]) });
  return {
    voices: { clunk: pick(clunk), moan: pick(moan) },
    works: pick(SA.buildHourWorks(clunk, grind)),
    hum: pick(SA.buildOrreryHum(bell)),
    wind: pick(SA.buildVoidWind(moan)),
    gears: pick(SA.buildArenaGears(grind)),
    events: [[0, 720], [10, 70], [700, 1500], [-100, 5], [3, 3]].map(([a, b]) => ({ a, b, out: SA.sdAirEvents(a, b) })),
    gain: [0, 1, 15, 359.5, 720, -3, 1e6 + 0.25].map((s) => ({ s, out: SA.sdAirWindGain(s) })),
  };
}

export default async function () {
  return { deck: deck(), deckPure: deckPure(), sky: sky(), fight: fight(), client: client(), gate: gate(), sd: sd(), air: air() };
}
