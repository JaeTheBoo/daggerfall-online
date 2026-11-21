// gsWire.js hitHand and gsFoeCasts.js (ownCompanion, createGsFoeCasts) against the Rust (crates/dfo-rulesg
// gs_foe_casts).
//
// Each casts case is a script over a set of companions and foes: the real createGsFoeCasts runs it with a stand-in
// socket (whose answer the script can turn off), a clock and a queue the script flushes. The case records every
// answer and every frame sent, in order.
const src = '../../../src/';
const { hitHand } = await import(`${src}net/gsWire.js`);
const { createGsFoeCasts, ownCompanion, COMPANION_ASKED_MS, SELF_CAST_TAKEN_MS } = await import(`${src}scenes/gsFoeCasts.js`);
const { rulesgCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulesgCases();
const rng = mulberry32(81);
const pick = (a) => a[Math.floor(rng() * a.length)];

add('consts', [], { COMPANION_ASKED_MS, SELF_CAST_TAKEN_MS });

// ── hitHand ──
const uids = ['0123456789abcdef', '0123456789ABCDEF', '0123456789abcde', 'g123456789abcdef', 7, null];
for (const t of [0, 1, 999, 1000, 1001, -1, 2.5, NaN, Infinity, null, '3'])
  for (const m of [undefined, null, 0, 3, 15, 16, -1, 1.5, '2'])
    for (const u of uids) add('hitHand', [{ templateIndex: t, material: m, uid: u }], hitHand({ templateIndex: t, material: m, uid: u }));
add('hitHand', [null], hitHand(null));

// ── ownCompanion ──
const strikers = [];
for (const companion of [undefined, null, 0, 'crew'])
  for (const puppet of [undefined, true, 0])
    for (const _ownFrom of [undefined, null, 'peer'])
      for (const dead of [false, true]) strikers.push({ companion, puppet, _ownFrom, dead });
for (const s of strikers) add('ownCompanion', [s], ownCompanion(s));
add('ownCompanion', [null], ownCompanion(null));

// ── createGsFoeCasts ──
/** The room's frame of a point: off by a fraction, null past y 900 (out of the room). */
const inRoom = (p) => (p[1] > 900 ? null : [p[0] + 0.123456, p[1] - 1.5, p[2] * 1.0001]);
const coord = () => (rng() - 0.5) * 2000;

function companionOf(k) {
  const own = rng() < 0.8;
  return {
    kind: 'companion', key: k,
    companion: own || rng() < 0.5 ? 'crew' : null,
    puppet: !own && rng() < 0.3,
    _ownFrom: !own && rng() < 0.3 ? 'peer' : null,
    dead: !own && rng() < 0.3,
    seq: pick([1, 2, 7, 0, 1.5, null, null]),
    _ownSeq: pick([3, 9, null, -2]),
    mobileType: pick([0, 128, 255, 2.5, null, 260, 1000]),
    feet: rng() < 0.9 ? [coord(), rng() < 0.15 ? 950 : coord(), coord()] : null,
  };
}
function foeOf(k) {
  return { kind: 'foe', _gs: 1 + k * 3, dead: rng() < 0.1, held: rng() < 0.85, _gsOwn: rng() < 0.7 };
}
const spellOf = () => ({ index: pick([0, 5, 40, 4095, 4096, -1, 2.5, null]), custom: rng() < 0.1, effects: pick([
  undefined, [], [{ type: 10, subType: 8 }], [{ type: 10, subType: 8 }, { type: 10, subType: 9 }], [null], [{ type: 3, subType: 8 }],
]) });

function run(ents, preset = null) {
  const live = ents.map((e) => (e.kind === 'companion' ? { ...e, ai: e.feet ? { feet: e.feet } : null } : { ...e }));
  const comps = live.filter((e) => e.kind === 'companion');
  const foes = live.filter((e) => e.kind === 'foe');
  let t = 1000, up = true, q = [];
  const frames = [];
  const casts = createGsFoeCasts({
    send: (fr) => (frames.push(fr), up),
    held: (f) => f.held === true,
    inRoom,
    now: () => t,
    queue: (fn) => q.push(fn),
  });
  const ops = [], answers = [];
  for (let n = 0; n < (preset ? preset.length : 40); n++) {
    const r = rng();
    let op, ans;
    const p = preset?.[n];
    if (p) {
      op = p;
      const [name, x, y, z] = p;
      if (name === 'companion') ans = casts.companion(live[x], live[y], z);
      else if (name === 'asked') ans = casts.asked(live[x], live[y]);
      else if (name === 'spell') ans = casts.spell(live[x], live[y], z);
      else if (name === 'flush') { const run = q; q = []; for (const fn of run) fn(); ans = null; }
      else { t += x; ans = null; } // tick
    } else if (r < 0.3) {
      const caster = rng() < 0.4 ? pick(comps) : rng() < 0.9 ? pick(foes) : null;
      const tgt = pick(foes), sp = spellOf();
      op = ['spell', caster ? live.indexOf(caster) : -1, live.indexOf(tgt), sp];
      ans = casts.spell(caster ?? { player: true }, tgt, sp);
    } else if (r < 0.4) {
      const f = pick(foes), sp = spellOf();
      op = ['self', live.indexOf(f), sp];
      ans = casts.self(f, sp);
      ans = [ans, f._gsHealed ?? null];
      delete f._gsHealed;
    } else if (r < 0.48) {
      const f = pick(foes), sp = spellOf();
      op = ['absorbed', live.indexOf(f), sp];
      ans = casts.absorbed(f, sp);
    } else if (r < 0.54) {
      const f = pick(foes), sp = spellOf();
      op = ['turned', live.indexOf(f), sp];
      ans = casts.turned(f, sp);
    } else if (r < 0.72) {
      const c = pick(comps), f = pick(foes), sh = rng() < 0.4;
      op = ['companion', live.indexOf(c), live.indexOf(f), sh];
      ans = casts.companion(c, f, sh);
    } else if (r < 0.84) {
      const c = rng() < 0.9 ? pick(comps) : null, f = pick(foes);
      op = ['asked', c ? live.indexOf(c) : -1, live.indexOf(f)];
      ans = casts.asked(c, f);
    } else if (r < 0.92) {
      op = ['flush'];
      const run = q;
      q = [];
      for (const fn of run) fn();
      ans = null;
    } else if (r < 0.97) {
      const dt = pick([200, 500, 999, 1000, 1001, 3000]);
      t += dt;
      op = ['tick', dt];
      ans = null;
    } else {
      up = !up;
      op = ['up', up];
      ans = null;
    }
    ops.push(op);
    answers.push(ans);
  }
  add('casts', [ents, ops], { answers, frames: JSON.parse(JSON.stringify(frames)) });
}
for (let s = 0; s < 120; s++) {
  const ents = [];
  for (let k = 0; k < 4; k++) ents.push(companionOf(k));
  for (let k = 0; k < 6; k++) ents.push(foeOf(k));
  run(ents);
}
// the asked window's edges, another foe, and one area gathering two foes and a repeat
{
  const c = { kind: 'companion', key: 0, companion: 'crew', seq: 2, mobileType: 9, feet: [-1.004, 3, -0.004] };
  const fo = (gs) => ({ kind: 'foe', _gs: gs, dead: false, held: true, _gsOwn: true });
  const sp = { index: 7 };
  run([c, fo(4), fo(5), fo(6)], [
    ['companion', 0, 1, false], ['asked', 0, 1], ['asked', 0, 2], ['tick', 1000], ['asked', 0, 1], ['tick', 1], ['asked', 0, 1],
    ['spell', 1, 2, sp], ['spell', 1, 3, sp], ['spell', 1, 2, sp], ['spell', 1, 1, sp], ['flush'], ['spell', 0, 2, sp],
  ]);
}

console.log(`rulesg h_gs_casts: ${write('h_gs_casts.json')} cases`);
