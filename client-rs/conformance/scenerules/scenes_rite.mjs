// The faithful's rite (top/rite_host.rs) against createRiteHost: one replayed scenario of its frames (the faithful
// stood, landed, failed and stood again, counted at their falls, the rite's word, the hub's words, the opening), and
// the hub's words read back.
import { createRiteHost, RITE_TEXT } from '../../../src/scenes/riteHost.js';
import { riteWindow, riteLocalOf } from '../../../src/net/gate/gateRite.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();
const day = 20,
  px = 100,
  py = 200;
const { from, to } = riteWindow(day);
const [lx, lz] = riteLocalOf(day);
let clock = from + 1000,
  feet = [lx, 0, lz],
  sprangPeer = false,
  heldAgo = 0,
  standsSite = true;
const out = [];
const list = [];
const pending = [];
let seq = 0;
const foes = {
  list: () => list,
  spawn: (career, at, o) => {
    out.push(['spawn', career]);
    return new Promise((res) => pending.push((ok) => {
      const f = ok ? { key: `f${seq++}`, mobileType: career, entity: { maxHealth: 10 }, ai: {}, site: o.site } : null;
      if (f) list.push(f);
      res(f);
    }));
  },
  campId: () => 7,
  reclaim() {},
  remove: (f) => out.push(['remove', f.key]),
  drop: () => out.push(['drop']),
};
const rh = createRiteHost({
  now: () => clock,
  omen: () => (standsSite ? { site: { day, px, py, near: 'Daggerfall' } } : null),
  pixelTranslation: () => [0, 0, 0],
  groundAt: () => 0,
  feet: () => feet,
  online: () => true,
  foes,
  peerSprang: () => sprangPeer,
  peerHeldAgo: () => heldAgo,
  forgetPeer: () => out.push(['forget']),
  sprang: () => out.push(['sprang']),
  unsprang: () => out.push(['unsprang']),
  struckAt: (f) => (f.struck ? 1 : null),
  send: (w) => (out.push(['send', w]), true),
  say: (t) => out.push(['say', t]),
  sayNear: (t) => out.push(['near', t]),
});
const ops = [];
let site = null;
const view = (f) => [f.key, f.riteCareer ?? f.mobileType, f.riteRole ? f.riteRole === 'summoner' : null, f.site === site, !!f.dead, !!f.corpse, !!f.puppet, !!f.struck];
const frame = () => {
  out.length = 0;
  const v = list.map(view);
  rh.frame();
  ops.push([['frame', v, feet, sprangPeer, heldAgo, standsSite], [...out]]);
};
const at = (t) => { clock = t; ops.push([['now', t], null]); };
const land = async (oks) => {
  out.length = 0;
  for (const ok of oks) pending.shift()(ok);
  await new Promise((r) => setTimeout(r, 0));
  ops.push([['land', oks], [...out]]);
};
const word = (w) => { rh.onBroken(w); ops.push([['onBroken', w], null]); };
const ask = () => ops.push([['ask', day, px, py], [rh.isBroken(day, px, py), rh.isCleared(day, px, py, true), rh.isCleared(day, px, py, false), rh.clearedAt(day, px, py)]]);

frame();
await land([true, false, true, true, false, true, true]);
site = list[0].site;
frame();
at(from + 3000); frame();
at(from + 7000); frame();
await land([true, false]);
at(from + 13000); frame();
await land([false]);
at(from + 13100); frame();
// one struck, two fall with bodies, one without, a copy of a peer's
list[0].struck = true; frame();
list[1].dead = true; list[1].corpse = true; list[2].dead = true; frame();
list.push({ key: 'pup1', mobileType: 130, puppet: 'peer', seq: 1, site }); list.push({ key: 'far', mobileType: 128, site: 'elsewhere', dead: true, corpse: true }); frame();
at(from + 13500); frame();
at(from + 19000); frame();
// the Summoner falls while the rite holds
const sum = list.find((f) => f.riteRole === 'summoner');
if (sum) { sum.dead = true; sum.corpse = true; }
at(from + 19100); frame();
for (const f of list) if (!f.puppet) { f.dead = true; f.corpse = true; }
at(from + 25000); frame();
ask();
word({ d: day, px, py, by: ['Ann', '', 3, 'Bo', 'Cy', 'Di'], n: 9 });
word({ d: day, px: 1.5, py });
word({ d: day, px: px + 1, py, k: 'cl', at: 77 });
at(from + 26000); frame();
ask();
word({ d: day, px, py, k: 'cl', at: -1 });
ask();
word({ d: day, px, py, k: 'cl', at: 5000 });
ask();
// a peer holds them, then goes quiet; I walk away and back
list.length = 0;
sprangPeer = true; heldAgo = 3000;
at(from + 32000); frame();
heldAgo = 12000; frame();
feet = [lx + 150, 0, lz]; at(from + 40000); frame();
feet = [lx, 0, lz]; sprangPeer = false;
list.push({ key: 'late', mobileType: 128, riteRole: 'faithful', site });
at(to - 10); frame();
at(to + 10); frame();
standsSite = false; frame();
c.add('riteScenario', [ops, day, px, py], null);
// another day: the rite broken before anyone stood them - the Summoner is never stood, and a failed one is retried
{
  const d2 = 21, w2 = riteWindow(d2), [mx, mz] = riteLocalOf(d2);
  const ops2 = [], o2 = [], q2 = [];
  let t2 = w2.from + 500;
  const h2 = createRiteHost({
    now: () => t2,
    omen: () => ({ site: { day: d2, px: 5, py: 6, near: 'Wayrest' } }),
    pixelTranslation: () => [0, 0, 0],
    groundAt: () => 0,
    feet: () => [mx, 0, mz],
    online: () => true,
    foes: { list: () => [], spawn: (career) => { o2.push(['spawn', career]); return new Promise((res) => q2.push(res)); }, campId: () => 1, reclaim() {}, remove() {}, drop: () => o2.push(['drop']) },
    sprang: () => o2.push(['sprang']),
    unsprang: () => o2.push(['unsprang']),
    send: (w) => (o2.push(['send', w]), true),
    say: (t) => o2.push(['say', t]),
  });
  const w = { d: d2, px: 5, py: 6, by: ['Ann'], n: 1 };
  h2.onBroken(w);
  ops2.push([['onBroken', w], null]);
  const fr = () => { o2.length = 0; h2.frame(); ops2.push([['frame', [], [mx, 0, mz], false, 0, true], [...o2]]); };
  fr();
  o2.length = 0;
  for (const r of q2.splice(0)) r(null);
  await new Promise((r) => setTimeout(r, 0));
  ops2.push([['land', ops2.at(-1)[1].filter((x) => x[0] === 'spawn').map(() => false)], [...o2]]);
  t2 += 6000;
  ops2.push([['now', t2], null]);
  fr();
  c.add('riteScenario', [ops2, d2, 5, 6], null);
}
// the broken line alone
for (const [by, n] of [[[], 0], [['A'], 1], [['A', 'B'], 2], [['A', 'B', 'C', 'D'], 4], [['A'], 2], [['A'], 1.5], [['A', 'B'], 7], [['A', '', 'B'], 3]])
  c.add('brokenLine', ['Wayrest', by, n], RITE_TEXT.broken({ near: 'Wayrest', by, n }));
console.log(`scenerules scenes_rite: ${c.write('scenes_rite.json')} cases`);
