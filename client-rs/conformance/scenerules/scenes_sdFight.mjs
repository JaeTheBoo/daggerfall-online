// The Remnant's fight reads of src/scenes/superDungeon (sd_remnant.rs, sd_arena_read.rs).
import {
  sdTellsAt,
  sdDialHandAt,
  sdRibLampsLit,
  heartsOpenAt,
  remnantOpenAt,
  remnantPose,
  echoPose,
} from '../../../src/scenes/superDungeon/sdRemnant.js';
import { sdPerilAt } from '../../../src/scenes/superDungeon/sdArenaRead.js';
import { sdTint } from '../../../src/scenes/superDungeon/sdRemnantBlows.js';
import { SD_FIGHT_EMPTY } from '../../../src/net/superDungeon/sdFightLink.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();
let seed = 7;
const rnd = () => ((seed = (seed * 1103515245 + 12345) % 2147483648) / 2147483648);
const pick = (a) => a[Math.floor(rnd() * a.length)];
const r1 = (lo, hi) => Math.round((lo + rnd() * (hi - lo)) * 10) / 10;

const T = 100000;
const MARKS = [null, ['blades', 'brazen', 'quickened'], ['wayrest', 'fraying', 'twin'], ['sentinel', 'burning', 'short']];
const ELS = [undefined, 'fire', 'frost', 'shock', 'poison', 'magic', ''];
function atk(a) {
  const o = { b: 0, i: 1, a, at: T + r1(-9000, 4000), x: r1(-12, 12), z: r1(-12, 12), yw: r1(-3.2, 3.2) };
  if (a === 1 && rnd() < 0.5) o.sw = pick([1, -1]);
  if (a === 2) o.tg = Array.from({ length: 1 + Math.floor(rnd() * 4) }, () => [r1(-12, 12), r1(-12, 12)]);
  if (rnd() < 0.35) {
    const sh = {};
    if (rnd() < 0.5) sh.w = pick([0, 900, 1500, 2600]);
    if (a === 0 && rnd() < 0.5) sh.r = 8.5;
    if (a === 1 && rnd() < 0.5) Object.assign(sh, { arc: 4.71238898038469, active: 5000 });
    const el = pick(ELS);
    if (el !== undefined) sh.el = el;
    o.sh = sh;
  }
  return o;
}
const body = (a) => ({ x: r1(-14, 14), z: r1(-14, 14), yw: r1(-3, 3), mv: null, atk: a === null ? null : atk(a) });
const blowId = () => (rnd() < 0.15 ? null : Math.floor(rnd() * 6));
function state() {
  const s = { ...SD_FIGHT_EMPTY, rem: body(blowId()) };
  s.fi = rnd() < 0.9 ? 3 : 0;
  s.ph = pick([1, 1, 2, 3]);
  s.op = T + r1(-20000, 2000);
  s.ou = T + r1(-6000, 3000);
  s.su = rnd() < 0.3 ? T + r1(-1000, 8000) : 0;
  s.ends = rnd() < 0.2 ? T + r1(-1000, 5000) : 0;
  s.ended = rnd() < 0.1 ? T - 500 : 0;
  s.lost = rnd() < 0.1 ? T + r1(-7000, 0) : 0;
  s.mk = pick(MARKS);
  if (rnd() < 0.1) s.fell = { at: T + r1(-5000, 500), top: [], n: 3 };
  if (rnd() < 0.3) s.rem.mv = { x: s.rem.x, z: s.rem.z, tx: r1(-14, 14), tz: r1(-14, 14), v: 2.6, at: T - 3000 };
  if (rnd() < 0.3) s.clk = { b: 3, i: 2, a: 3, at: T + r1(-1000, 3000), x: 0, z: 0, yw: 0 };
  if (s.ph === 2 || rnd() < 0.2) {
    s.ec = [0, 1].map(() => ({
      ...body(pick([0, 1, 2, null])),
      h: rnd() < 0.3 ? 0 : 500,
      m: 500,
      up: T + r1(-3000, 2000),
      dn: rnd() < 0.5 ? T + r1(-16000, 0) : 0,
    }));
  }
  if (rnd() < 0.3) {
    s.rem.atk = { b: 0, i: 4, a: 4, at: T + r1(-500, 8000), x: 0, z: 0, yw: 0 };
    s.cx = { i: pick([4, 5]), m: 900, c: Array.from({ length: 6 }, () => [r1(-9, 9), r1(-9, 9), pick([0, 300, 900])]) };
  }
  return s;
}

const times = [-9000, -2500, -1200, -400, 0, 150, 700, 2600, 6000];
for (let n = 0; n < 70; n++) {
  const s = state();
  const t = T + pick(times) + r1(-200, 200);
  for (const who of [-1, 0, 1]) {
    c.add('sdTellsAt', [s, who, t], Array.from(sdTellsAt(s, who, t)));
    c.add('sdDialHandAt', [s, who, t], Array.from(sdDialHandAt(s, who, t)));
  }
  c.add('sdRibLampsLit', [s, t], sdRibLampsLit(s, t));
  c.add('heartsOpenAt', [s, t], heartsOpenAt(s, t));
  c.add('remnantOpenAt', [s, t], remnantOpenAt(s, t));
  c.add('remnantPose', [s, t], { ...remnantPose(s, t) });
  for (const e of [0, 1]) c.add('echoPose', [s, e, t], { ...echoPose(s, e, t) });
  // My feet: on a blow's own ground half the time, so the perils show.
  const a = s.rem.atk;
  for (let k = 0; k < 3; k++) {
    const near = a && rnd() < 0.6;
    const fx = near ? a.x + r1(-6, 6) : r1(-24, 24),
      fz = near ? a.z + r1(-6, 6) : r1(-24, 24);
    const yaw = pick([null, 0.7, -2.1]);
    const over = rnd() < 0.2;
    const p = sdPerilAt(s, t, fx, fz, yaw, over);
    c.add('sdPerilAt', [s, t, fx, fz, yaw, over], p && { ...p, color: [...p.color] });
  }
}
// A live fight with one blow near its landing: the perils and the tells it shows.
for (let n = 0; n < 160; n++) {
  const a = pick([0, 0, 1, 1, 1, 2, 2, 3, 4]);
  const s = { ...SD_FIGHT_EMPTY, fi: 2, ph: pick([1, 3]), op: T - 60000, ou: T - 9000, mk: pick(MARKS), rem: body(a) };
  s.rem.atk.at = T + r1(-4500, 2500);
  if (rnd() < 0.3) s.ec = [0, 1].map(() => ({ ...body(pick([0, 1, 2])), h: 500, m: 500, up: T - 9000, dn: 0 }));
  const t = T;
  const fx = s.rem.atk.x + r1(-7, 7),
    fz = s.rem.atk.z + r1(-7, 7);
  const yaw = pick([null, 0.4, 2.8]);
  const over = rnd() < 0.2;
  const p = sdPerilAt(s, t, fx, fz, yaw, over);
  c.add('sdPerilAt', [s, t, fx, fz, yaw, over], p && { ...p, color: [...p.color] });
  c.add('sdTellsAt', [s, -1, t], Array.from(sdTellsAt(s, -1, t)));
  c.add('sdDialHandAt', [s, -1, t], Array.from(sdDialHandAt(s, -1, t)));
}
for (const key of ['stomp', 'hand', 'volley', 'pulse', 'reset', 'end', 'nope'])
  for (const el of [null, '', 'fire', 'frost', 'shock', 'poison', 'magic', 'mud']) c.add('sdTint', [key, el], [...sdTint(key, el)]);
console.log(`scenerules scenes_sdFight: ${c.write('scenes_sdFight.json')} cases`);
