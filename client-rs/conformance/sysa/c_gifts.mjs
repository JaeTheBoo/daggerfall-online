// Part c's gifts and keepsakes (crates/dfo-sysa): a knightly order's armour and house, the lamp and its title, the
// music box and its sheets, each run on the real JS for tests/c_gifts.rs. Every draw is a seeded mulberry32.
import { sysaCases } from './cases.mjs';
import * as kg from '../../../src/systems/knightlyGifts.js';
import * as lk from '../../../src/systems/lampKeeper.js';
import * as mb from '../../../src/systems/musicBox.js';

const { add, write } = sysaCases();
function rng(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
const R = rng(77);
const pick = (l) => l[Math.floor(R() * l.length)];
const int = (lo, hi) => lo + Math.floor(R() * (hi - lo + 1));
const recorded = (draws) => () => { const r = R(); draws.push(r); return r; };

// ---- knightlyGifts.js
const memb = () => {
  const m = {};
  if (R() < 0.9) m.rank = pick([0, 1, 3, 8, 9, 10, 31, 40, -1]);
  if (R() < 0.8) m.flags = pick([0, 1, 2, 3, 4, 5, 12, 4092, 6, 2147483647, -1, int(0, 8191)]);
  return m;
};
for (let i = 0; i < 200; i++) {
  const m = memb();
  const r = { ...m };
  kg.restoreKnightlyOrderFlags(r);
  const draws = [];
  const d = kg.receiveArmorDecision(m, { rolls: recorded(draws) });
  const hd = [];
  const forSale = int(0, 3);
  const ceiling = pick([null, null, 7, 8, 9, 8.5]);
  const full = R() < 0.2;
  const h = kg.receiveHouseDecision(m, { housesFull: full, housesForSale: Array.from({ length: forSale }, (_, k) => k), rolls: recorded(hd), rankCeiling: ceiling });
  const c1 = { ...m }, c2 = { ...m };
  const mask = pick([4, 8, 2, 1 << 30]);
  add('knightly', [m, draws, hd, forSale, ceiling, full, mask], {
    restored: r.flags ?? null,
    claimed: kg.hasClaimedArmor(m),
    material: kg.giftArmorMaterial(m.rank),
    armor: d.kind === 'refuse' ? { kind: d.kind, textId: d.textId } : { kind: d.kind, textId: d.textId, pieces: d.pieces.map((p) => [p.templateIndex, p.material]), mask: d.mask },
    house: h,
    claimHouse: kg.claimHouse(c1),
    claimArmor: kg.claimArmor(c2, mask),
  });
}
add('knightlyNone', [], [kg.hasClaimedArmor(null), kg.claimHouse(null), kg.giftArmorMaterial(undefined), kg.armorMaskForRank(33)]);

// ---- lampKeeper.js
for (let i = 0; i < 400; i++) {
  const pn = R() < 0.05 ? null : {
    textureArchive: pick([182, 182, 183]), textureRecord: pick([0, 1, 2, 3]), factionID: pick([0, 5, 9]),
    ...(R() < 0.9 ? { position: int(-5, 100000) } : {}),
  };
  const w = { buildingType: pick([0, 2, 3, 9, 13, 14, -1]), buildingFactionId: pick([0, 5]), buildingKey: int(-100, 1e6), mapId: pick([int(0, 4e9), -int(1, 1e5), 2 ** 33 + 7]), day: int(-50, 5000) };
  add('lamp', [pn, w], [lk.isLampCandidate(pn, w.buildingType, w.buildingFactionId), lk.isLampKeeper(pn, w)]);
}
for (const d of [0, 1, 2, 3, 4, -1, -5, 7.9, 2 ** 31 + 1]) add('lampLines', [d], lk.lampLines(d));
{
  // the title's carrier, over a scripted service and account
  const script = [];
  const out = [];
  let acct = 'a1';
  let answer = { ok: true, data: { granted: false, why: 'guest' } };
  let gate = null;
  const said = [];
  const announced = [];
  const title = lk.createLampTitle({
    claim: () => new Promise((res) => { gate = () => res(answer); }),
    account: () => acct,
    say: (t) => said.push(t),
    announce: (k, key) => announced.push([k, key]),
  });
  const steps = [
    ['guest'], ['guest'], ['err', 'offline'], ['err', 'auth'], ['err', 'auth'], ['err', 'no-session'], ['acct', 'a2'],
    ['err', 'auth'], ['granted'], ['granted'], ['acct', null], ['held'], ['acct', 'a3'], ['switch', 'a4'], ['granted'],
    ['busy'], ['throw'], ['acct', 'a1'], ['guest'],
  ];
  for (const s of steps) {
    said.length = 0;
    announced.length = 0;
    if (s[0] === 'acct') { acct = s[1]; script.push(s); out.push(null); continue; }
    if (s[0] === 'guest') answer = { ok: true, data: { granted: false, why: 'guest' } };
    if (s[0] === 'held') answer = { ok: true, data: { granted: false, why: 'held' } };
    if (s[0] === 'granted') answer = { ok: true, data: { granted: true } };
    if (s[0] === 'err') answer = { ok: false, error: s[1] };
    const p = title.speak();
    let second = null;
    if (s[0] === 'busy') second = await title.speak();
    if (s[0] === 'switch') acct = s[1];
    if (s[0] === 'throw') { answer = null; }
    if (gate) { const g = gate; gate = null; if (s[0] === 'throw') g(Promise.reject(new Error('net'))); else g(); }
    const r = await p;
    script.push(s);
    out.push({ r, second, said: [...said], announced: [...announced] });
  }
  add('lampTitle', [script], out);
  const off = lk.createLampTitle({ say: (t) => said.push(t) });
  said.length = 0;
  add('lampOffline', [], [await off.speak(), await off.speak(), [...said]]);
}

// ---- musicBox.js
add('MUSIC_TUNES', [], mb.MUSIC_TUNES.map((x) => ({ ...x })));
for (const n of ['GDAY___D.HMI', 'gday___d', 'FM_SUNNY.HMI', '01FM.HMI', 'FDUNGEON', 'FTAVERN.HMI', 'X', '', null, 5, 'SUNNYDAY.HMI', 'FM_DNGN3', '99FM'])
  add('tuneOfSong', [n], mb.tuneOfSong(n));
for (const x of mb.MUSIC_TUNES) add('tuneName', [x.key], mb.tuneName(x.key));
add('tuneName', ['NOPE'], mb.tuneName('NOPE'));
const keys = mb.MUSIC_TUNES.map((x) => x.key);
for (let i = 0; i < 60; i++) {
  const rec = R() < 0.1 ? pick([null, [], 'x']) : {
    tunes: R() < 0.1 ? [] : Object.fromEntries(Array.from({ length: int(0, 6) }, () => [pick([...keys, 'BAD', '12']), pick([0, 3, 2.5, -1, 'x', 9e15, 100])])),
    picks: R() < 0.1 ? 'x' : Object.fromEntries(Array.from({ length: int(0, 40) }, (_, k) => [pick([`p${k}`, `${k}`, 'bad id!', 'x'.repeat(25)]), pick([...keys.slice(0, 5), 'BAD'])])),
  };
  mb._resetMusicBoxForTests(rec);
  const ops = [];
  const out = [];
  for (let k = 0; k < 12; k++) {
    const op = pick(['note', 'note', 'pick', 'pick', 'clear', 'find', 'read', 'kill', 'score']);
    if (op === 'note') {
      const name = pick([...keys.map((k2) => `${k2}.HMI`), 'FM_RAIN', 'junk']);
      const day = pick([5, -2, 1.5]);
      ops.push([op, name, day]);
      out.push(mb.noteTuneHeard(name, day));
    } else if (op === 'pick' || op === 'clear') {
      const id = pick(['b1', 'b2', '7', '3', 'bad id!']);
      const key = op === 'clear' ? null : pick(keys.slice(0, 8));
      ops.push(['pick', id, key]);
      out.push(mb.setBoxPick(id, key));
    } else if (op === 'find') {
      const draws = [];
      out.push(mb.sheetFind(recorded(draws)));
      ops.push([op, draws]);
    } else if (op === 'read') {
      const m = pick([0, 5, 61, 62, -1, 1.5]);
      const item = { templateIndex: pick([1830, 1830, 5]), message: m };
      const list = [item];
      const real = Date.now;
      Date.now = () => 86_400_000 * 20000 + 5;
      const r = mb.readSheet(item, list);
      Date.now = real;
      ops.push([op, item]);
      out.push([r, list.length]);
    } else if (op === 'kill') {
      const draws = [];
      const first = R() < 0.8;
      const ent = {};
      if (!first) mb.sheetForKill(ent, { player: () => null }, () => 0.9);
      const me = R() < 0.9 ? { items: [] } : null;
      const said = [];
      const sheet = mb.sheetForKill(ent, { player: () => me, say: (s) => said.push(s) }, recorded(draws));
      ops.push([op, first, !!me, draws]);
      out.push(sheet ? [mb.sheetTuneOf(sheet), sheet.name, sheet.message, said] : null);
    } else {
      const here = pick(['b1', 'b2', '7', 'none']);
      ops.push([op, here]);
      let played = null;
      const score = mb.createMusicBoxScore({ music: { playSong: (s) => (played = s), fadeOut: () => {} }, here: (p) => p === here });
      score.frame();
      out.push(played);
    }
  }
  add('musicBox', [rec, ops], { out, heard: mb.tunesHeard(), count: mb.tuneCount(), held: mb.tunesHeld(), picks: mb.pickedBoxes(), any: mb.anyBoxPick() });
}
for (const f of [{ w: 'sheet', u: 'u1' }, { w: 'sheet', u: 'u9' }, { w: 'sheet' }, { w: 'x', u: 'u1' }, null]) {
  const said = [];
  const items = [{ uid: 'u1', templateIndex: 1830, message: 4 }, { uid: 'u2', templateIndex: 1830, message: 1 }];
  add('sheetTold', [f, items], [mb.sheetTold(f, { items }, { say: (s) => said.push(s) }), said]);
}

console.log(`sysa c_gifts: ${write('c_gifts.json')} cases`);
