// src/net/peer/peerGather.js createGatherPose (the gatherer's pose: `ga`, `gm` and the beats' count `gb`) against the
// Rust (crates/dfo-rulesq gather_pose).
//
// Each case is a run of frames: an act machine's state moving on (a blow, a pluck, a slice, the net's phases), a new
// act begun, the hand let go, a blow taken back; each step answers the pose's fields.
const src = '../../../src/';
const { createGatherPose } = await import(`${src}net/peer/peerGather.js`);
const { rulesqCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulesqCases();
const KINDS = ['chop', 'mine', 'hand', 'steady', 'basket', 'trace', 'fish', 'other'];
const PHASES = ['wind', 'fly', 'wait', 'tug', 'haul'];
const fresh = (kind) => ({ kind, chops: 0, last: '', creaked: false, done: false, strikes: 0, bruised: false, spot: -1, hits: [], gentle: false, tracing: false, reached: 0, points: [0, 0, 0, 0], slips: 0, phase: 'wind', cancelled: false, throwM: 0 });
for (let seed = 1; seed <= 80; seed++) {
  const rng = mulberry32(seed * 23 + 9);
  const pick = (a) => a[Math.floor(rng() * a.length)];
  const pose = createGatherPose();
  let act = null;
  let id = 0;
  const ops = [];
  const out = [];
  for (let s = 0; s < 60; s++) {
    const w = rng();
    if (w < 0.08) { act = { id: ++id, state: fresh(pick(KINDS)) }; }
    else if (w < 0.12) { act = null; }
    else if (w < 0.15) { pose.stop(); ops.push(['stop']); out.push(pose.fields(act)); continue; }
    else if (act) {
      const st = act.state;
      st.gentle = rng() < 0.1;
      if (rng() < 0.4) st.chops += 1;
      if (rng() < 0.4) st.strikes += 1;
      st.last = pick(['', 'clean', 'glint']);
      st.creaked = st.creaked || rng() < 0.2;
      st.bruised = st.bruised || rng() < 0.1;
      if (rng() < 0.3) st.spot = pick([-1, 0, 2]);
      if (rng() < 0.3) st.hits.push(rng() < 0.5);
      st.tracing = rng() < 0.6;
      if (rng() < 0.4) st.reached += 1;
      if (rng() < 0.2) st.slips += 1;
      if (rng() < 0.3) st.phase = pick(PHASES);
      st.throwM = pick([0, 0.4, 3.6, 7.5, 40, -2]);
      if (rng() < 0.08) st.done = true;
      if (rng() < 0.03) st.cancelled = true;
      if (rng() < 0.05) st.points = null;
    }
    // the state as it stands this frame (copied: the machine moves on in place)
    const shown = act ? { id: act.id, state: JSON.parse(JSON.stringify(act.state)) } : null;
    ops.push(['frame', shown]);
    pose.frame(act);
    out.push(pose.fields(act));
  }
  add('script', [ops], out);
}
console.log(`f_pose: ${write('f_pose.json')} cases`);
