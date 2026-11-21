// scenes/gate/gateHost.js's blows of his host on my feet (crates/dfo-rulesv gate_blows): the real createGateHost
// driven frame by frame over a court whose host strike at drawn times and places, my feet about the court, alive or
// not, the court fallen or the Wrath gathering. Each frame records the wind-up and landing cues it played (by the
// kind's cue table) at their places, and the blows that landed on me (their kind).
const src = '../../../src/';
const G = await import(`${src}scenes/gate/gateHost.js`);
const B = await import(`${src}net/gate/gateBrain.js`);
const { hostCue, hostLookOf } = await import(`${src}world/gate/gateBoss.js`);
const { rulesvCases, mulberry32 } = await import('./cases.mjs');
const c = rulesvCases();

const P = B.BASE_PROFILE ?? { aspect: { id: 'none' } };
const CC = B.COURT_CENTRE;
c.add('centre', [], CC);
// each kind's wind-up and landing cue, as the frame plays them (clip or id)
const said = (cue) => (cue ? (cue.id ?? cue.clip ?? null) : null);
const cues = Array.from({ length: 8 }, (_, k) => {
  const m = hostLookOf(k, P.aspect.id).mobile;
  return { windup: said(hostCue('windup', m)), land: said(hostCue('land', m)) };
});
c.add('cues', [], cues);

const rnd = mulberry32(0x9a7e);
const pick = (a) => a[Math.floor(rnd() * a.length)];
for (let n = 0; n < 40; n++) {
  let frameCues = [];
  const lands = [];
  let fp = null;
  let me = { health: 10 };
  const h = G.createGateHost({
    audio: { play3d: (clip, p) => frameCues.push([clip, p]), play3dId: (id, p) => frameCues.push([id, p]) },
    feet: () => fp,
    player: () => me,
    land: (b) => lands.push(b.kind),
    say: () => {},
  });
  const ads = Array.from({ length: 1 + Math.floor(rnd() * 4) }, (_, i) => ({ i: i + 1, k: Math.floor(rnd() * 8), h: 10, x: rnd() * 10 - 5, z: rnd() * 10 - 5, yaw: 0 }));
  const s = { day: 1, lg: { ads, gone: [] }, fell: false, wrath: null, shieldUntil: 0 };
  let t = Math.floor(rnd() * 5000);
  const frames = [];
  for (let f = 0; f < 30; f++) {
    for (const a of ads) {
      if (!B.HOST_BLOWS[a.k]) continue; // a kind that strikes nobody never says a blow (the frame would throw)
      const r = rnd();
      if (r < 0.15) a.atk = { at: t + Math.floor(rnd() * 3500) - 300, x: rnd() * 8 - 4, z: rnd() * 8 - 4 };
      else if (r < 0.18) a.atk = null;
      else if (r < 0.2) a.atk = { at: NaN, x: 0, z: 0 };
    }
    fp = rnd() < 0.08 ? null : [CC[0] + rnd() * 8 - 4, CC[1], CC[2] + rnd() * 8 - 4];
    me = rnd() < 0.05 ? null : { health: rnd() < 0.08 ? 0 : 10 };
    s.fell = rnd() < 0.05;
    s.wrath = rnd() < 0.05 ? 1 : null;
    t += pick([0, 16, 100, 250, 700, 1500, 2600]);
    const inp = { ads: structuredClone(ads), feet: fp, me, fell: s.fell, wrath: s.wrath, t };
    frameCues = [];
    lands.length = 0;
    h.frame(s, t, P, 'Boss');
    const heard = frameCues.filter(([cue]) => cues.some((q) => q.windup === cue || q.land === cue));
    frames.push([inp, { cues: heard, lands: [...lands] }]);
  }
  c.add('court', [frames.map((f) => f[0])], frames.map((f) => f[1]));
}
console.log(`d_gate_blows.json: ${c.write('d_gate_blows.json')} cases`);
