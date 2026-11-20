// The wire's laws, one by one: every JS function that refuses or projects a relay frame (or a part of one), with
// the inputs it is tried on. relay.fixture.mjs writes fixtures/relay/laws.json from it: for each law, inputs and
// the law's output on each (its projection, or null for a refusal). crates/dfo-wire/tests/relay_laws.rs holds
// the Rust port of each law (crates/dfo-wire/src/relay/law/) to the same outputs.
//
// The inputs are the samples' frames (relay.samples.mjs), the fixtures' own, and their neighbours: every field
// dropped, nulled, given another type, nudged past its bound. A law is a whole function of its input, so a law's
// cases are its whole contract here.
import * as W from '../../src/net/wire.js';
import { validHoldemIn, validHoldemOut } from '../../src/net/holdemTable.js';
import { validIliacIn, validIliacOut } from '../../src/net/iliac/iliacTable.js';
import { validGambitIn, validGambitOut } from '../../src/net/gambit/gambitTable.js';
import { validArenaIn } from '../../src/net/arena/arenaLaw.js';
import { validYardFrame } from '../../src/net/yardWordLaw.js';
import { hubHopOf } from '../../src/net/hubShards.js';
import { validStaffEventIn, validStaffEventOut } from '../../src/net/staffEvent/staffEventLaw.js';
import { validStaffTeleportIn, validStaffTeleportOut } from '../../src/net/staffTeleport.js';
import { validFollowOut } from '../../src/net/staffFollow.js';
import { validRelayCfgIn, validRelayCfgOut } from '../../src/net/relayCfg.js';
import { validGrantOut } from '../../src/net/grantLaw.js';
import { readWatchReceipt } from '../../src/net/watchReceipt.js';
import { readMaulProof } from '../../src/net/maulProof.js';
import { gsPassOf } from '../../src/net/gsPass.js';
import { validRoll } from '../../src/net/dice.js';
import { readHouse } from '../../src/net/houseLaw.js';
import { CRUDE, IMPERSONATION, nameAllowed, maskText, textCaught } from '../../src/net/nameFilter.js';

/** Words the filter catches, spelled plain and dressed (the filter's own lists; its slurs are left out of the fixtures). */
const BAD_WORDS_SAMPLE = [...CRUDE.slice(0, 6), ...IMPERSONATION.slice(0, 2), `${CRUDE[0]}s`, CRUDE[1].toUpperCase(), CRUDE[2].split('').join('.'), `x${CRUDE[3]}x`, 'Adm1n', 'Sk4mp'];

/** The frame itself. */
const frame = (m) => m;
/** The frame's `data`. */
const data = (m) => m?.data;

/**
 * Every law: `fn` the JS law, `c2r`/`r2c` the sample kinds whose frames seed it, `arg` the part of a frame it reads,
 * `family` the Rust module its port lives in, `seeds` more inputs of its own.
 */
export const LAWS = {
  // directed frames and their referees (family: directed)
  validTradeData: { fn: W.validTradeData, c2r: ['trade'], r2c: ['trade'], arg: data, family: 'directed' },
  validCastData: { fn: W.validCastData, c2r: ['cast'], r2c: ['cast'], arg: data, family: 'directed' },
  validCardData: { fn: W.validCardData, c2r: ['card'], r2c: ['card'], arg: data, family: 'directed' },
  validPageData: { fn: W.validPageData, c2r: ['page'], r2c: ['page'], arg: data, family: 'directed' },
  validDuelData: { fn: W.validDuelData, c2r: ['duel'], r2c: ['duel'], arg: data, family: 'directed' },
  validDuelRefOut: { fn: W.validDuelRefOut, r2c: ['dref'], arg: frame, family: 'directed' },
  validWedData: { fn: W.validWedData, c2r: ['wed'], r2c: ['wed'], arg: data, family: 'directed' },
  validWildData: { fn: W.validWildData, c2r: ['wild'], r2c: ['wildTo'], arg: data, family: 'directed' },
  wildDirected: { fn: (d) => { const v = W.validWildData(d); return v ? W.wildDirected(v) : null; }, c2r: ['wild'], r2c: ['wildTo'], arg: data, family: 'directed', note: 'wildDirected(validWildData(d)), null when the data is refused' },
  validWildOut: { fn: W.validWildOut, r2c: ['wild'], arg: frame, family: 'directed' },
  validWildRefOut: { fn: W.validWildRefOut, r2c: ['wref'], arg: frame, family: 'directed' },
  validVitIn: { fn: W.validVitIn, c2r: ['vit'], arg: frame, family: 'directed' },
  validVitOut: { fn: W.validVitOut, r2c: ['vit'], arg: frame, family: 'directed' },
  validWdunIn: { fn: W.validWdunIn, c2r: ['wdun'], arg: frame, family: 'directed' },
  validWdunOut: { fn: W.validWdunOut, r2c: ['wdun'], arg: frame, family: 'directed' },
  validParkData: { fn: W.validParkData, c2r: ['park'], arg: data, family: 'directed' },
  validParkYeet: { fn: W.validParkYeet, r2c: ['parkYeet'], arg: frame, family: 'directed' },
  validCaravanData: { fn: W.validCaravanData, c2r: ['caravan'], arg: data, family: 'directed' },
  // the world's events (family: events)
  validGateIn: { fn: W.validGateIn, c2r: ['gate'], arg: frame, family: 'events' },
  validGateOut: { fn: W.validGateOut, r2c: ['gate'], arg: frame, family: 'events' },
  validSiegeIn: { fn: W.validSiegeIn, c2r: ['siege'], arg: frame, family: 'events' },
  validSiegeOut: { fn: W.validSiegeOut, r2c: ['siege'], arg: frame, family: 'events' },
  validRaidIn: { fn: W.validRaidIn, c2r: ['raid'], arg: frame, family: 'events' },
  validRaidOut: { fn: W.validRaidOut, r2c: ['raid'], arg: frame, family: 'events' },
  validRaidTownsIn: { fn: W.validRaidTownsIn, c2r: ['raidtowns'], arg: data, family: 'events' },
  validRiteIn: { fn: W.validRiteIn, c2r: ['rite'], arg: frame, family: 'events' },
  validRiteOut: { fn: W.validRiteOut, r2c: ['rite'], arg: frame, family: 'events' },
  validStarIn: { fn: W.validStarIn, c2r: ['star'], arg: frame, family: 'events' },
  validStarOut: { fn: W.validStarOut, r2c: ['star'], arg: frame, family: 'events' },
  validSerpentIn: { fn: W.validSerpentIn, c2r: ['serpent'], arg: frame, family: 'events' },
  validSerpentOut: { fn: W.validSerpentOut, r2c: ['serpent'], arg: frame, family: 'events' },
  validDragonIn: { fn: W.validDragonIn, c2r: ['dragon'], arg: frame, family: 'events' },
  validDragonOut: { fn: W.validDragonOut, r2c: ['dragon'], arg: frame, family: 'events' },
  validOwIn: { fn: W.validOwIn, c2r: ['ow'], arg: frame, family: 'events' },
  validOwOut: { fn: W.validOwOut, r2c: ['ow'], arg: frame, family: 'events' },
  // the dungeons and ships (family: realms)
  validDelveIn: { fn: W.validDelveIn, c2r: ['dv'], arg: frame, family: 'realms' },
  validDelveOut: { fn: W.validDelveOut, r2c: ['dv'], arg: frame, family: 'realms' },
  validKetchIn: { fn: W.validKetchIn, c2r: ['kt'], arg: frame, family: 'realms' },
  validKetchOut: { fn: W.validKetchOut, r2c: ['kt'], arg: frame, family: 'realms' },
  validEgIn: { fn: W.validEgIn, c2r: ['eg'], arg: frame, family: 'realms' },
  validEgOut: { fn: W.validEgOut, r2c: ['eg'], arg: frame, family: 'realms' },
  validSdIn: { fn: W.validSdIn, c2r: ['sd'], arg: frame, family: 'realms' },
  validSdOut: { fn: W.validSdOut, r2c: ['sd'], arg: frame, family: 'realms' },
  // the card tables and the arena (family: tables)
  validHoldemIn: { fn: validHoldemIn, c2r: ['holdem'], arg: frame, family: 'tables' },
  validHoldemOut: { fn: validHoldemOut, r2c: ['holdem'], arg: frame, family: 'tables' },
  validIliacIn: { fn: validIliacIn, c2r: ['iliac'], arg: frame, family: 'tables' },
  validIliacOut: { fn: validIliacOut, r2c: ['iliac'], arg: frame, family: 'tables' },
  validGambitIn: { fn: validGambitIn, c2r: ['gambit'], arg: frame, family: 'tables' },
  validGambitOut: { fn: validGambitOut, r2c: ['gambit'], arg: frame, family: 'tables' },
  validArenaIn: { fn: validArenaIn, c2r: ['arena'], arg: frame, family: 'tables' },
  readArenaOut: { fn: W.readArenaOut, r2c: ['arena'], arg: frame, family: 'tables' },
  // the hub, the party, the staff (family: hub)
  validSocialAct: { fn: W.validSocialAct, c2r: ['social'], arg: frame, family: 'hub' },
  validSocialFrame: { fn: W.validSocialFrame, r2c: ['social'], arg: frame, family: 'hub' },
  validPartyPose: { fn: W.validPartyPose, c2r: ['party'], arg: (m) => m?.p, family: 'hub' },
  validPartyFrame: { fn: W.validPartyFrame, r2c: ['party'], arg: frame, family: 'hub' },
  amapBody: { fn: W.amapBody, c2r: ['amap'], arg: frame, family: 'hub' },
  validAmapFrame: { fn: W.validAmapFrame, r2c: ['amap'], arg: frame, family: 'hub' },
  validQuestFrame: { fn: W.validQuestFrame, r2c: ['quest'], arg: frame, family: 'hub' },
  validTravellerMark: { fn: W.validTravellerMark, c2r: ['trav'], arg: (m) => m?.p, family: 'hub' },
  validTravWords: { fn: (m) => { const p = W.validTravellerMark(m?.p); return p ? W.validTravWords(m, p) : null; }, c2r: ['trav'], arg: frame, family: 'hub', note: 'validTravWords(m, validTravellerMark(m.p)), null when the mark is refused' },
  validTravellerFrame: { fn: W.validTravellerFrame, r2c: ['trav'], arg: frame, family: 'hub' },
  validHomeFrame: { fn: W.validHomeFrame, r2c: ['home'], arg: frame, family: 'hub' },
  validYardFrame: { fn: validYardFrame, r2c: ['yard'], arg: frame, family: 'hub' },
  hubHopOf: { fn: hubHopOf, r2c: ['hub'], arg: frame, family: 'hub' },
  validStaffEventIn: { fn: validStaffEventIn, c2r: ['sev'], arg: frame, family: 'hub' },
  validStaffEventOut: { fn: validStaffEventOut, r2c: ['sev'], arg: frame, family: 'hub' },
  validStaffTeleportIn: { fn: validStaffTeleportIn, c2r: ['stp'], arg: frame, family: 'hub' },
  validStaffTeleportOut: { fn: validStaffTeleportOut, r2c: ['stp'], arg: frame, family: 'hub' },
  validFollowOut: { fn: validFollowOut, r2c: ['fol'], arg: frame, family: 'hub' },
  validRelayCfgIn: { fn: validRelayCfgIn, c2r: ['cfg'], arg: frame, family: 'hub' },
  validRelayCfgOut: { fn: validRelayCfgOut, r2c: ['cfg'], arg: frame, family: 'hub' },
  validGrantOut: { fn: validGrantOut, r2c: ['grant'], arg: frame, family: 'hub' },
  readWatchReceipt: { fn: readWatchReceipt, r2c: ['watch'], arg: (m) => m?.r, family: 'hub' },
  readMaulProof: { fn: readMaulProof, r2c: ['maul'], arg: (m) => m?.p, family: 'hub' },
  gsPassOf: { fn: (m) => gsPassOf(m, 'world:12,34'), r2c: ['gp'], arg: frame, family: 'hub', note: 'gsPassOf(m, "world:12,34")' },
  // the core: poses, looks, names, words, peers (family: core)
  validPose: { fn: W.validPose, arg: frame, family: 'core' },
  validLook: { fn: W.validLook, c2r: ['look'], arg: (m) => m?.look, family: 'core' },
  sanitizeName: { fn: W.sanitizeName, arg: frame, family: 'core' },
  sanitizeChat: { fn: W.sanitizeChat, arg: frame, family: 'core' },
  visibleText: { fn: W.visibleText, arg: frame, family: 'core' },
  nameAllowed: { fn: nameAllowed, arg: frame, family: 'core' },
  maskText: { fn: maskText, arg: frame, family: 'core' },
  textCaught: { fn: textCaught, arg: frame, family: 'core' },
  // a peer's badge, rolls, events and chat items (family: peers)
  validChatItems: { fn: W.validChatItems, arg: frame, family: 'peers' },
  validRoll: { fn: validRoll, arg: frame, family: 'peers' },
  validLiveEvent: { fn: W.validLiveEvent, arg: frame, family: 'peers' },
  mutedUntilOf: { fn: W.mutedUntilOf, arg: frame, family: 'peers' },
  readBadge: { fn: W.readBadge, arg: frame, family: 'peers' },
  readAura: { fn: W.readAura, arg: frame, family: 'peers' },
  readArmory: { fn: W.readArmory, arg: frame, family: 'peers' },
  readEffects: { fn: W.readEffects, arg: frame, family: 'peers' },
  readIcon: { fn: W.readIcon, arg: frame, family: 'peers' },
  readRibbon: { fn: W.readRibbon, arg: frame, family: 'peers' },
  readRenown: { fn: W.readRenown, arg: frame, family: 'peers' },
  readGuildTag: { fn: W.readGuildTag, arg: frame, family: 'peers' },
  readHouse: { fn: readHouse, arg: frame, family: 'peers' },
  subOf: { fn: W.subOf, arg: frame, family: 'peers' },
};

// ---------------------------------------------------------------- seeds the samples do not give

const POSE = { x: 6553600, y: 12.5, z: -1736704, yaw: 0.5, pitch: -0.25, mv: 1 };
const FULL_POSE = { ...POSE, wd: 2, an: 70000, as: 9, am: 1, sr: 1, cn: 3, cr: 9, ce: 9, ar: 2, fk: 7, rd: 3, rv: 9, hs: 1, rc: 2, lh: 1, ah: 1, wb: 2, dd: true, hl: 1, lt: 40, lc: 1, hk: 2, hp: [1, 2, 3], hb: 70, hq: 120, hu: 1, uq: 50, xk: 1, xp: [4, 5, 6], xh: 200, cv: 9, cl: 3, cw: 7, ck: 2, cy: 30, cd: 40, st: 12, ga: 2, gb: 40, gm: 6, ts: 99, pl: [1, 0.123, 0.456, 9], ab: ['owner-1', 1, 1.234, 2, 3], fy: 2.5, jp: 3, tv: 4 };
const LOOK = { race: 'Nord', gender: 'female', faceIndex: 2, class: 'Spell Sword', eo: 3, lg: 1, hc: 1, items: [{ templateIndex: 113, group: 'Weapons', equipSlot: 3, material: 2, dye: 5, variant: 1, glow: 'fire' }, { templateIndex: 2, group: 'Armor', equipSlot: 0, ap: 'x' }] };
const BADGE = { id: 'bbbb-0001', name: 'Bran', title: 'Founder', ts: 'x', glyphs: ['star', 'nope'], au: 'x', ak: 'x', fx: 'x', pi: 'x', rb: 'x', lv: 3, gt: 'ABC', hn: 'House', hc: 'x', hb: 'x', hg: 'x', sub: 'acct-0002' };

/** More inputs for a law, beyond its samples. */
export const EXTRA_SEEDS = {
  validPose: [POSE, FULL_POSE, { x: 1, y: 2, z: 3, yaw: 1e300, pitch: 0 }, { ...POSE, cl: 1, cw: 9 }, { ...POSE, rd: 1, rc: 99 }],
  validLook: [LOOK, {}, [], { race: 'Nord!', gender: 'x', faceIndex: 99, class: '  Bard  ', eo: 99, lg: 9, items: 'x' }],
  sanitizeName: ['Bran', '  Bran  ', 'x'.repeat(40), 'Brén', '', null, 5, '\u0000Bran\u0007', ...BAD_WORDS_SAMPLE.slice(0, 4)],
  sanitizeChat: ['hello there', '  many   spaces\tand\ttabs ', 'a‍b', '👨‍👩', 'é́́́́', 'x'.repeat(300), '‮evil', '', 5, null, ...BAD_WORDS_SAMPLE.map((w) => `you ${w} there`)],
  visibleText: ['a\u200db', '\ud83d\udc68\u200d\ud83d\udc69', 'e\u0301\u0301\u0301\u0301', '\u202e\u00ad\ufeffx', 'line\nbreak'],
  nameAllowed: ['Bran', 'Moderator', 'Grass', 'Scunthorpe', ...BAD_WORDS_SAMPLE],
  maskText: ['a clean line', 'Scunthorpe classic assassin', ...BAD_WORDS_SAMPLE.map((w) => `so ${w}!`)],
  textCaught: ['a clean line', 'Scunthorpe', ...BAD_WORDS_SAMPLE],
  validChatItems: [[{ a: 1 }], [], [{ a: 1 }, { b: 2 }, { c: 3 }, { d: 4 }, { e: 5 }], [{}], [[1]], [{ ['k'.repeat(129)]: 1 }], [{ pad: 'x'.repeat(7000) }]],
  validRoll: [{ n: 2, m: 6, k: 1, dice: [3, 4], total: 8 }, { n: 1, m: 20, k: 0, dice: [20], total: 20 }],
  validLiveEvent: [{ kind: 'dread', at: 5 }, { kind: 'sunbaby', at: 1795132022159 }],
  mutedUntilOf: [{ until: 0 }, { until: 1795132022 }],
  readBadge: [BADGE, { title: 'Founder', glyphs: ['star'] }, {}],
  readAura: [BADGE], readArmory: [BADGE], readEffects: [BADGE], readIcon: [BADGE], readRibbon: [BADGE], readRenown: [BADGE, { lv: 0 }, { lv: 1 }], readGuildTag: [BADGE], readHouse: [BADGE], subOf: [BADGE, { sub: 'x' }],
};

// ---------------------------------------------------------------- neighbours

/** A small deterministic PRNG, so the cases are the same on every run. */
function rng(seed) { let s = seed >>> 0 || 1; return () => { s ^= s << 13; s >>>= 0; s ^= s >>> 17; s ^= s << 5; s >>>= 0; return s / 4294967296; }; }

/** What a value can be swapped for: other types, and its own nudges. */
function swaps(v) {
  const out = [undefined, null, true, false, 0, -1, 1, 1.5, 1e9, '', 'x', 'x'.repeat(300), [], {}];
  if (typeof v === 'number') out.push(v + 1, v - 1, -v, v * 2 + 1, Math.floor(v / 2), v + 0.5);
  if (typeof v === 'string') out.push(`${v}x`, v.slice(1), v.toUpperCase(), `${v}\u0000`, v.repeat(10), ` ${v} `);
  if (Array.isArray(v)) out.push([...v, ...v], v.slice(1), v.slice(0, -1), [v[0]]);
  return out;
}
/** Every path into a value, objects' keys and arrays' first items, a few levels down. */
function paths(v, depth = 0, at = []) {
  if (depth > 3 || !v || typeof v !== 'object') return [];
  const keys = Array.isArray(v) ? [...v.keys()].slice(0, 3) : Object.keys(v);
  return keys.flatMap((k) => [[...at, k], ...paths(v[k], depth + 1, [...at, k])]);
}
/** `v` with the value at `path` replaced (undefined: removed). */
function put(v, path, x) {
  const root = structuredClone(v);
  let o = root;
  for (const k of path.slice(0, -1)) o = o[k];
  const last = path[path.length - 1];
  if (x === undefined) { if (Array.isArray(o)) o.splice(last, 1); else delete o[last]; } else o[last] = x;
  return root;
}

/** A law's cases: each seed, then a fair draw of its neighbours, `max` in all; each input once. */
/** JSON.stringify's escape for a lone surrogate: a Rust string cannot hold one (serde_json refuses the frame; tests/relay.rs pins that gap). */
const LONE = /\\ud[89a-f][0-9a-f]{2}/i;

export function casesOf(law, seeds, max = 90) {
  const seen = new Set();
  const inputs = [];
  const add = (v) => { const k = JSON.stringify(v === undefined ? null : v) ?? 'null'; if (!seen.has(k) && !LONE.test(k)) { seen.add(k); inputs.push(v === undefined ? null : JSON.parse(k)); } };
  for (const s of seeds) add(s);
  const near = [];
  for (const s of seeds) {
    near.push(...swaps(s));
    for (const p of paths(s)) for (const x of swaps(p.reduce((o, k) => o?.[k], s))) near.push(put(s, p, x));
  }
  const r = rng(inputs.length * 7919 + near.length);
  // a big neighbour says little a small one does not: a few of them, so the fixture stays small
  let big = 0;
  while (inputs.length < max && near.length) {
    const v = near.splice(Math.floor(r() * near.length), 1)[0];
    if ((JSON.stringify(v ?? null)?.length ?? 0) > 1024 && big++ >= 2) continue;
    add(v);
  }
  return inputs.flatMap((input) => {
    let out;
    try { out = law.fn(structuredClone(input)); } catch (e) { out = { $threw: String(e?.message ?? e) }; }
    const text = JSON.stringify(out) ?? 'null';
    return LONE.test(text) ? [] : [[input, JSON.parse(text)]];   // a law that cuts a pair in two: no Rust answer can match
  });
}
