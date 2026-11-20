// The terms a blow carries (src/net/gsSwingTerms.js) and the boss room's readers (src/net/bossBlowLaw.js): scripted
// swings, techniques and shafts with shared press tokens, and many frames - well formed, malformed and edge - through
// every reader. crates/dfo-combat/tests/terms.rs replays them and compares each answer whole.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { gsSwingTerms, gsShaftTerms } from '../../src/net/gsSwingTerms.js';
import * as B from '../../src/net/bossBlowLaw.js';

const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, 'fixtures', 'combat', 'terms');
mkdirSync(out, { recursive: true });

function rng(seed) {
  let a = 123456789 ^ seed, b = 362436069, c = 521288629, d = 88675123;
  return () => {
    const t = a ^ (a << 11);
    a = b; b = c; c = d;
    d = (d ^ (d >>> 19)) ^ (t ^ (t >>> 8));
    return (d >>> 0) / 4294967296;
  };
}
const r = rng(11);
const pick = (xs) => xs[Math.floor(r() * xs.length)];

// ---- swing terms: the press tokens are objects; the Rust test names them by their number here --------------------
const tokens = Array.from({ length: 40 }, (_, i) => ({ tokenId: i }));
const WAYS = ['StrikeLeft', 'StrikeRight', 'StrikeDown', 'StrikeUp', 'StrikeDownLeft', 'StrikeDownRight', 'Idle', 'Bogus', null, undefined];
const swings = [];
let own = 1000; // a blow with no `use` object is its own token
for (let n = 0; n < 2000; n++) {
  const shaft = r() < 0.2;
  const roll = r();
  let blow = null, key = null;
  if (roll < 0.5) {
    const tok = pick(tokens);
    const id = r() < 0.9 ? pick(['cleave', 'lunge', 'volley', 'whirlwind', 'x']) : 7;
    if (r() < 0.8) { blow = { id, use: tok }; key = tok.tokenId; }
    else { blow = { id, use: r() < 0.5 ? 'not an object' : null, _own: own }; key = own++; }
  }
  const way = pick(WAYS);
  const offStrike = r() < 0.3;
  const res = shaft ? gsShaftTerms(blow) : gsSwingTerms({ machine: { state: way }, techniqueBlow: blow, offStrike });
  swings.push({ shaft, way: way ?? null, blow: blow && { id: typeof blow.id === 'string' ? blow.id : null, key }, offStrike, res });
}
// the wrap past GS_PRESS_MAX
const wrap = [];
for (let n = 0; n < 65540; n++) wrap.push(gsSwingTerms({ machine: { state: 'StrikeUp' }, techniqueBlow: { id: 'w', use: {} } }).tu);

// ---- the boss readers ----------------------------------------------------------------------------------------------
const CI = 'r0123456789abcdef0123', CI2 = 'rffffffffffffffffffff';
const ITEM = '0123456789abcdef';
const junk = () => pick([null, undefined, -1, 0, 1, 1.5, 2, 63, 64, 4095, 4096, 2 ** 31 - 1, 2 ** 31, 2 ** 53, 'a', '', true, [], {}, [1, 2], 'r0123', 1e9]);
const bossId = () => pick(['warden', 'a', 'z23456789012345678901234', 'z234567890123456789012345', 'Bad', '1a', '', 7]);
function body() {
  const t = { k: pick([...B.BOSS_BODIES, 'q', 1, null]), b: bossId() };
  if (r() < 0.7) t.m = r() < 0.6 ? Math.floor(r() * 70) : junk();
  if (r() < 0.4) t.ap = pick(['night', 'Day', '', 3]);
  if (r() < 0.3) t.i = r() < 0.7 ? Math.floor(r() * 1e6) : junk();
  return r() < 0.05 ? junk() : t;
}
function terms(o) {
  if (r() < 0.3) o.sw = r() < 0.7 ? Math.floor(r() * 7) : junk();
  if (r() < 0.2) o.oh = r() < 0.7 ? 1 : junk();
  if (r() < 0.3) o.tc = pick(['cleave', '', 'x'.repeat(32), 'x'.repeat(33), 5]);
  if (r() < 0.3) o.tu = r() < 0.7 ? 1 + Math.floor(r() * 70000) : junk();
  if (r() < 0.2) o.sp = pick([[3, 77], [1023, 4294967295], [1024, 1], [1], 'x', [2, -1]]);
  if (r() < 0.1) o.it = pick([{ u: ITEM, s: 3 }, { p: 4, s: 4095 }, { p: 4, s: 4096 }, { u: ITEM, p: 1, s: 1 }, { s: 1 }, { u: 'XYZ', s: 1 }, { p: 65535, s: 0 }, 3]);
  if (r() < 0.1) o.rd = pick([1, 2, null]);
  if (r() < 0.15) { o.gn = pick([[[1, 0, 0, 5, 3]], [[1, 4, 0, 5, 3]], [], [[1, 3, 7, 4294967295, 64], [2, 0, 0, 0, 1]], [[1, 0, 0, 5, 65]], 'x']); o.gp = pick([[0, 1, -100, 100], [0, 1, 2], [0, 0, 0, 101], [0, 0, 0, NaN]]); }
  if (r() < 0.2) o.hw = pick([[120, 3], [1000, 15], [1001, 0], [5], 'x', [1, 16]]);
  if (r() < 0.1) o.hu = pick([ITEM, 'zz', 4]);
  if (r() < 0.1) o.hb = pick([1, 2, true]);
  return o;
}
const termCases = [];
for (let n = 0; n < 3000; n++) {
  const m = terms({});
  const kind = pick([0, 1, 2, 3, 4, -1]);
  termCases.push({ m, r: kind, out: B.readBossTerms(m, kind) ?? null });
}
const bodies = [];
for (let n = 0; n < 2000; n++) { const t = body(); bodies.push({ t: t === undefined ? null : t, out: B.readBossBody(t) }); }
const spells = [];
for (const sp of [[0, 0], [1023, 4294967295], [1024, 0], [0, 4294967296], [0.5, 1], [1], null, 'x', [-1, 0], [1, 2, 3]]) spells.push({ sp, out: B.readBossSpell(sp) });
const shares = [];
for (const [hp, max] of [[50, 100], [100, 100], [0, 100], [-5, 100], [101, 100], [1, 3], [2, 3], [1, 0], [1, -1], [NaN, 5], [5, NaN], ['5', 10], [12345, 99999], [0.00004, 1], [0.00005, 1], [0.99995, 1], [0.99996, 1]]) shares.push({ hp, max, out: B.bodyShareOf(hp, max) });
const modes = ['page', 'log', 'server', 'Server', '', null, 3].map((raw) => ({ raw, out: B.bossBlowsModeOf(raw) }));

function blow() {
  // a well-formed blow, then now and then one field spoiled
  const kind = Math.floor(r() * 4);
  const b = { q: Math.floor(r() * 1e6), s: 'acct1', ci: pick([CI, CI2]), r: kind, t: { k: 'b', b: 'warden' }, at: Math.floor(r() * 1e12) };
  if (r() < 0.7) b.t = body();
  if (kind === 0 && r() < 0.6) { b.sw = Math.floor(r() * 6); if (r() < 0.3) b.oh = 1; if (r() < 0.4) { b.tc = 'cleave'; b.tu = 1 + Math.floor(r() * 9); } if (r() < 0.4) b.hw = [120, 3]; }
  if (kind === 1 && r() < 0.5) { b.tc = 'volley'; b.tu = 3; }
  if (kind === 2) Object.assign(b, pick([{ sp: [3, 77] }, { rd: 1 }, { it: { u: ITEM, s: 3 } }, {}]));
  if (kind === 3) Object.assign(b, { gn: [[1, 0, 0, 5, 3]], gp: [0, 1, 2, 3] });
  if (r() < 0.2) b.bk = pick([1, 0, null]);
  if (r() < 0.2) b.hs = pick([0, 0.5, 0.9999, 1, -0.1, 'x', null]);
  if (r() < 0.3) Object.assign(b, terms({}));
  if (r() < 0.2) b[pick(['q', 's', 'ci', 'r', 'at'])] = pick([junk(), 'with space', 'x'.repeat(129), '', 'rABC']);
  return b;
}
const hurt = () => {
  const h = { s: pick(['acct1', 'acct1', 'acct1', '']), ci: pick([CI, CI, CI, 'r1']) };
  if (r() < 0.3) h.l = pick([1, 0]);
  if (r() < 0.9) h.h = pick([0.5, 1, 0.25, 0.5, 0, 1.5, -0.2, 'x']);
  if (r() < 0.3) h.m = pick([1, 1, 2, null]);
  return h;
};
const save = () => {
  const v = { ci: pick([CI, CI, CI, 'r2']), rev: pick(['0123456789abcdef0123456789abcdef', '0123456789abcdef0123456789abcdef', 'ABC']), save: pick(['{"a":1}', '{"a":1}', '{"a":1}', '', 4]) };
  if (r() < 0.4) v.firm = pick(['firm', '', 'x'.repeat(4097), 3, null]);
  return v;
};
const asks = [];
for (let n = 0; n < 900; n++) {
  const m = { f: r() < 0.85 ? 'fight' : pick(['', 'x'.repeat(129), 3]) };
  if (r() < 0.8) m.blows = Array.from({ length: Math.floor(r() * 3) }, blow);
  if (r() < 0.3) m.hurts = Array.from({ length: 1 + Math.floor(r() * 2) }, hurt);
  if (r() < 0.2) m.saves = Array.from({ length: 1 + Math.floor(r() * 2) }, save);
  if (r() < 0.05) m.blows = 'x';
  asks.push({ m, out: B.readBossAsk(m) });
}
const answers = [];
for (let n = 0; n < 500; n++) {
  const a = { ok: r() < 0.95 ? true : pick([1, 'true', false]) };
  if (r() < 0.8) a.d = Array.from({ length: Math.floor(r() * 4) }, () => (r() < 0.9 ? [Math.floor(r() * 5), pick([0, 12.5, 100000, 100001, -1, NaN])] : 'x'));
  if (r() < 0.5) a.need = Array.from({ length: Math.floor(r() * 3) }, () => pick([CI, CI2, CI, 'r1']));
  if (r() < 0.5) a.v = Array.from({ length: Math.floor(r() * 3) }, () => [pick([CI, 'r9']), pick([10, 0, -1]), pick([100, NaN]), pick([0, 1, 2])]);
  if (r() < 0.4) a.st = Array.from({ length: Math.floor(r() * 3) }, () => pick([1, 2, 2, -3, 1.5]));
  const o = B.readBossAnswer(a);
  answers.push({ a, out: o && { d: [...o.d], need: [...o.need], v: o.v, st: [...o.st] } });
}

const exact = (_k, v) => (typeof v === 'number' && (!Number.isFinite(v) || Object.is(v, -0)) ? (Object.is(v, -0) ? '-0' : String(v)) : v);
writeFileSync(join(out, 'terms.json'), JSON.stringify({ swings, wrap, termCases, bodies, spells, shares, modes, asks, answers }, exact));
