// src/scenes/hostCombat.js tellCues (the held blow's three cues) against the Rust (crates/dfo-rulesm tell_cues).
//
// Each case is a script of frames over one foe: the real tellCues runs every frame with a stand-in audio that records
// what it plays, and the case records each frame's cues, whether a wind-up at the player began, and the perfect word.
const src = '../../../src/';
const { tellCues, setWindupAtMeListener } = await import(`${src}scenes/hostCombat.js`);
const { LOCAL_TARGET } = await import(`${src}ai/tactics.js`);
const { rulesmCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulesmCases();
const rng = mulberry32(71);
const pick = (a) => a[Math.floor(rng() * a.length)];

let threat = false;
setWindupAtMeListener(() => { threat = true; });

const KINDS = ['slam', 'aimed', 'pyre', 'lunge', 'charge'];
const TYPES = [0, 5, 20, 21, 22, 30, 39, 40, 42, 43, 128, 140, 145, 146, 200];

for (let n = 0; n < 120; n++) {
  const blows = [];
  for (let b = 0; b < 3; b++) {
    const bl = { land: 1 + rng() * 6, kind: pick(KINDS) };
    if (rng() < 0.2) bl.feint = true;
    const wp = pick([undefined, undefined, 0.6, 0, 1.1]);
    if (wp !== undefined) bl.windPitch = wp;
    if (rng() < 0.15) bl.cut = pick([0, 1, 'x']);
    blows.push(bl);
  }
  const mobileType = pick(TYPES);
  const quietVoice = rng() < 0.15;
  const hearing = pick([1, 1, 0.5, 2]);
  const f = { mobileType, quietVoice, ai: { feet: [rng() * 100 - 50, rng() * 4, rng() * 100 - 50] }, mobile: rng() < 0.9 ? { meleeSeq: 0 } : undefined };
  const frames = [];
  const out = [];
  let now = 0;
  let cur = null;
  for (let k = 0; k < 24; k++) {
    now += 0.05 + rng() * 0.6;
    // the blow held this frame: keep the last one most of the time
    if (rng() < 0.25) cur = rng() < 0.4 ? null : Math.floor(rng() * blows.length);
    const state = cur == null ? pick(['idle', 'idle', 'recover']) : pick(['windup', 'windup', 'windup', 'dash']);
    const atMe = rng() < 0.5;
    const tac = cur == null ? (rng() < 0.3 ? undefined : { state, key: 'x' })
      : state === 'windup' ? { state, blow: blows[cur], key: atMe ? LOCAL_TARGET : 'peer' }
        : { state, dash: { blow: blows[cur] }, key: atMe ? LOCAL_TARGET : 'peer' };
    f.ai._tac = tac;
    const landedAt = pick([null, null, now, now - 2, now + 1, 3.5]);
    if (landedAt == null) delete f.ai._blowLandedAt; else f.ai._blowLandedAt = landedAt;
    const hold = pick([undefined, false, 'spent', true, 'held']);
    f.ai._blowHold = hold;
    const perfectAt = pick([null, null, now, 0.5]);
    if (perfectAt == null) delete f.ai._perfectAt; else f.ai._perfectAt = perfectAt;
    if (f.mobile && rng() < 0.3) f.mobile.meleeSeq += 1;
    const seq = f.mobile?.meleeSeq ?? 0;
    const blowIndex = tac?.state === 'windup' || tac?.state === 'dash' ? cur : null;
    frames.push([now, blowIndex, tac?.key === LOCAL_TARGET, landedAt, hold === false ? 'no' : hold === 'spent' ? 'spent' : 'other', perfectAt, seq]);
    threat = false;
    const played = [];
    const audio = { play3d: (clip, at, volume, o) => played.push([clip, at, volume, o.maxDistance, o.distanceModel, o.pitch]) };
    tellCues(f, audio, hearing, now);
    out.push([played, threat]);
  }
  add('tellCues', [blows.map((b) => ({ land: b.land, kind: b.kind, feint: !!b.feint, windPitch: b.windPitch ?? null, cut: b.cut != null })),
    mobileType, quietVoice, f.ai.feet, hearing, frames], out);
}
add('noAi', [], tellCues({}, null));
console.log(`a_tell: ${write('a_tell.json')} cases`);
