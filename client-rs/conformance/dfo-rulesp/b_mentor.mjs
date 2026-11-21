// src/systems/mentorMode.js against the Rust (crates/dfo-rulesp mentor): groupReferenceLevel, mentorEngages,
// mentorTargetLevel, mentorWorldLevel, mentorProfile, refreshMentor, pupilMentorLevel, refreshPupil and
// createMentorPresence's levels over scripted frames.
const src = '../../../src/';
const M = await import(`${src}systems/mentorMode.js`);
const { rulespCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulespCases();
const rng = mulberry32(20);
const pick = (a) => a[Math.floor(rng() * a.length)];
const KEYS = ['strength', 'intelligence', 'willpower', 'agility', 'endurance', 'personality', 'speed', 'luck'];

const levelList = () => {
  const n = Math.floor(rng() * 5);
  return Array.from({ length: n }, () => pick([1, 2, 3, 5, 8, 12, 20, 33, 0, -3, 1.5, NaN, Infinity]));
};
for (let n = 0; n < 600; n++) {
  const levels = levelList();
  const real = pick([1, 2, 7, 10, 15, 22, 30, 41, 45, 60, 0.5, NaN, 12.5]);
  add('levels', [real, levels], [
    M.groupReferenceLevel(levels),
    M.mentorEngages(real, M.groupReferenceLevel(levels) ?? NaN),
    M.mentorTargetLevel(real, levels),
    M.mentorWorldLevel(real, levels),
    M.pupilMentorLevel(real, levels),
  ]);
}

for (let n = 0; n < 250; n++) {
  const stats = {};
  for (const k of KEYS) if (rng() < 0.9) stats[k] = Math.floor(rng() * 100);
  const e = {
    level: pick([undefined, 1, 10, 15, 25, 33, 45, 60]),
    stats: rng() < 0.95 ? stats : undefined,
    rawMaxHealth: rng() < 0.5 ? Math.floor(rng() * 900) : undefined,
    maxHealth: rng() < 0.8 ? Math.floor(rng() * 900) : undefined,
    evenHp: pick([undefined, 0, 40, -5, NaN, 120.5]),
  };
  const partners = rng() < 0.85 ? [pick([1, 3, 5, 8, 10])].concat(rng() < 0.5 ? [pick([2, 4, 6, 12])] : []) : levelList();
  const was = rng() < 0.3 ? M.mentorProfile({ ...e }, levelList()) : rng() < 0.5 ? { level: 3, worldLevel: 4 } : null;
  const ent = { ...e, _mentor: was };
  const enabled = rng() < 0.9;
  const said = M.refreshMentor(ent, partners, enabled);
  const pupil = { level: e.level, _pupil: rng() < 0.5 ? { mentor: 40 } : null };
  const pupilWas = pupil._pupil === null ? null : pupil._pupil.mentor;
  const pupilSaid = M.refreshPupil(pupil, partners);
  add('profile', [e, partners, was, enabled, pupilWas], [M.mentorProfile(e, partners), said, ent._mentor, pupilSaid, pupil._pupil]);
}

// createMentorPresence: frames of partners near, the clock, fighting and the party's members
for (let n = 0; n < 25; n++) {
  const p = M.createMentorPresence();
  const frames = [], outs = [];
  let now = pick([0, 1000, 1.7e12]);
  for (let i = 0; i < 40; i++) {
    now += pick([16, 500, 1000, 2999, 3000, 10_000, 29_999, 30_001]);
    const near = [];
    for (const acct of ['a', 'b', 7, 'c']) if (rng() < 0.6) near.push({ acct, level: pick([3, 5, 8, 1, 0, 2.5, 9]) });
    if (rng() < 0.05) near.push(null, { acct: null, level: 4 });
    const fighting = pick([false, true, 'fn-true', 'fn-false']);
    const members = rng() < 0.3 ? ['a', 7] : null;
    const reset = rng() < 0.03;
    if (reset) p.reset();
    const out = p.levels(near, now, {
      fighting: typeof fighting === 'string' ? () => fighting === 'fn-true' : fighting,
      member: members ? (acct) => members.includes(acct) : null,
    });
    frames.push([reset, near, now, fighting, members]);
    outs.push([...out]);
  }
  add('presence', [frames], outs);
}

console.log(`b_mentor: ${write('b_mentor.json')} cases`);
