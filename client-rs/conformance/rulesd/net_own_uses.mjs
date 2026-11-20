// skills.js skillUseGain (with skillSoftcap.js's weights), ownUses.js and ownedFields.js applyOwn against the Rust.
import { skillUseGain } from '../../../src/systems/skills.js';
import { ownTallyOf, ownUsesOf } from '../../../src/net/realm/ownUses.js';
import { applyOwn } from '../../../src/net/realm/ownedFields.js';
import { ownReadOf } from '../../../src/net/realm/ownRead.js';
import { rulesdCases, mulberry32 } from './cases.mjs';

const { add, write } = rulesdCases();
const clone = (v) => (v === undefined ? null : JSON.parse(JSON.stringify(v)));

// skillUseGain: scripted runs on one entity, each step [skill, amount, movement, now, challenge?, odometer?].
const ODOS = [{ id: 1, h: 0, v: 0 }, { id: 1, h: 3.7, v: 0.2 }, { id: 1, h: 9, v: 1.4 }, { id: 2, h: 1, v: 1 }, { id: 2, h: 0.5, v: 1 }, { id: 2, h: 40, v: 7 }];
const rng = mulberry32(11);
const SKILLS = [3, 17, 18, 21, 28, 29, 34, 22, 24, 9, 0];
for (let run = 0; run < 60; run++) {
  const vals = Array.from({ length: 35 }, (_, i) => [0, 50, 99, 100, 150, 199, 200, 120][(i + run) % 8]);
  const ent = {
    skills: run % 9 === 0 ? { 3: 150 } : vals,
    masteredSkills: run % 5 === 0 ? [] : SKILLS.filter((_, i) => (i + run) % 3 !== 0),
    _online: run % 7 !== 0,
    masterSkills: run % 7 === 0 && run % 2 === 0,
    _pupil: run % 4 === 0,
    ...(run % 6 === 0 ? { _mentor: { skillFactor: 0.5, skillCeiling: 140 } } : {}),
  };
  const ents = clone(ent);
  const js = { ...ent };
  const odos = ODOS.map((o) => ({ h: o.h, v: o.v }));
  const steps = [];
  const out = [];
  let now = 1_000_000;
  for (let i = 0; i < 40; i++) {
    const skill = SKILLS[Math.floor(rng() * SKILLS.length)];
    const amount = [1, 1, 2, 0.5, 0, -1][Math.floor(rng() * 6)];
    const movement = rng() < 0.4;
    now += Math.floor(rng() * 9000);
    const ch = rng() < 0.5 ? [[0, 3, 10, 30, 60][Math.floor(rng() * 5)], now - Math.floor(rng() * 8000)] : null;
    const oi = rng() < 0.7 ? Math.floor(rng() * ODOS.length) : -1;
    if (ch) js._skillChallenge = { tier: ch[0] * 5 + 30, at: ch[1] };
    if (oi >= 0) js._odometer = odos[oi < 3 ? oi : oi]; // the same object a host keeps (ids 1 and 2)
    const odo = oi >= 0 ? ODOS[oi] : null;
    if (oi >= 0) { const o = ODOS[oi]; js._odometer = o.id === 1 ? (js._o1 ??= {}) : (js._o2 ??= {}); js._odometer.h = o.h; js._odometer.v = o.v; }
    steps.push([skill, amount, movement, now, ch ? ch[0] : null, ch ? ch[1] : null, odo]);
    out.push(skillUseGain(js, skill, amount, movement, now));
  }
  const spam = js._skillSpam ?? {};
  const marks = Object.fromEntries(Object.entries(js._moveMark ?? {}).map(([k, m]) => [k, { src: m.src === js._o1 ? 1 : 2, at: m.at, credit: m.credit }]));
  add('skillUseGain', [ents, steps], { out, frac: clone(js.skillUseFrac), pupil: clone(js._pupilFrac), spam, marks });
}

// ownUsesOf and applyOwn: one copy through a run of events.
const own0 = () => ({ v: 1, gold: { c: 5, p: 0 }, items: { 'a': 1 }, skills: { val: Array.from({ length: 35 }, (_, i) => [40, 100, 130, 199][i % 4]), uses: [0, 1], ma: [28, 29, 30, 34, 22, 9, 19, 20] },
  level: { level: 3, hp: 40, stats: {} }, spells: [], standing: {}, seen: { kills: 0, deaths: 0 } });
const NONCE = '0123456789abcdef';
for (let run = 0; run < 25; run++) {
  const own = own0();
  if (run % 3 === 1) own.tally = { swing: { n: 2, at: 0 }, spam: { 28: { v: 30, at: 999000 } }, frac: [] };
  if (run % 5 === 2) own.skills.ma = null;
  const start = clone(own);
  const read = run % 4 === 3 ? ownReadOf(own) : null;
  const readStart = clone(read);
  const evs = [];
  const out = [];
  let m = 1_000_000;
  for (let i = 0; i < 25; i++) {
    m += Math.floor(rng() * 4000);
    const r = rng();
    let ev;
    if (r < 0.35) ev = { k: 'use', r: 1, m, u: { 29: 1 }, c: Array.from({ length: 1 + Math.floor(rng() * 6) }, () => [[28, 29, 30, -1, 33][Math.floor(rng() * 5)], Math.floor(rng() * 40)]) };
    else if (r < 0.5) ev = { k: 'use', r: 1, m, u: { 22: 1 }, x: [[22, Math.floor(rng() * 40)], [20, 5]] };
    else if (r < 0.7) ev = { k: 'use', n: NONCE, m: rng() < 0.2 ? undefined : m, sw: 1 + Math.floor(rng() * 20), u: { 28: 3, 34: 2, 9: 1 }, ...(rng() < 0.4 ? { w: { 28: [100, 1], 9: [100, 0] } } : {}) };
    else if (r < 0.78) ev = { k: 'use', u: { 5: 2 } };
    else if (r < 0.84) ev = { k: 'loot', gold: 7 };
    else if (r < 0.88) ev = { k: 'loot', gold: 0, item: { templateIndex: 3, group: 'Weapons', stackCount: 2 } };
    else if (r < 0.93) ev = { k: 'kill', t: 4, l: 3, nb: rng() < 0.5 ? 1 : undefined };
    else if (r < 0.97) ev = { k: 'death' };
    else ev = { k: 'use', u: { 99: 1 } };
    evs.push(clone(ev));
    const now = m + (rng() < 0.2 ? -500 : 100);
    if (run % 2 === 0 && ev.k === 'use') out.push([ownUsesOf(own, ev, now), now]);
    else out.push([applyOwn(own, ev, now, read), now]);
  }
  add('ownRun', [start, readStart, evs, out.map((o) => o[1]), run % 2 === 0], { out: out.map((o) => o[0]), own, read });
}
{
  const o = {};
  add('ownTallyOf', [{}], [ownTallyOf(o), o]);
  const o2 = { tally: { swing: { n: 1, at: 2 }, spam: {}, frac: [0.5] } };
  add('ownTallyOf', [clone(o2)], [ownTallyOf(o2), o2]);
  const o3 = { tally: { swing: { n: 'x', at: 2 }, spam: {}, frac: [] } };
  add('ownTallyOf', [clone(o3)], [ownTallyOf(o3), o3]);
}
console.log(`rulesd net_own_uses: ${write('net_own_uses.json')} cases`);
