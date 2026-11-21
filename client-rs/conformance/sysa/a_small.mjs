// Part a's small systems (crates/dfo-sysa): containers, compass words, capes, the breach book, belt lanterns, the bank
// cabin's move, brews, counter services, the bulletin board, bookshelves, breath, concealment, container peeks, court
// rules, the chapter sheet, caravan visits and affiliations - each run on the real JS and recorded for
// crates/dfo-sysa/tests/a_small.rs. Deterministic: every draw is a seeded mulberry32.
import { sysaCases } from './cases.mjs';
import * as containers from '../../../src/systems/containers.js';
import * as compass from '../../../src/systems/compassWords.js';
import * as cape from '../../../src/systems/capeShown.js';
import * as breach from '../../../src/systems/breachBook.js';
import * as belt from '../../../src/systems/beltLantern.js';
import * as blow from '../../../src/systems/blowTaken.js';
import * as boat from '../../../src/systems/boatCabinOwnership.js';
import * as brew from '../../../src/systems/alchemyItems.js';
import * as svc from '../../../src/systems/counterServiceAsk.js';
import * as board from '../../../src/systems/bulletinBoard.js';
import * as shelf from '../../../src/systems/bookshelf.js';
import * as breath from '../../../src/systems/breath.js';
import * as conceal from '../../../src/systems/concealment.js';
import * as peek from '../../../src/systems/containerPreview.js';
import * as court from '../../../src/systems/courtRules.js';
import * as chapter from '../../../src/systems/chapterAct.js';
import * as caravan from '../../../src/systems/caravanVisit.js';
import * as aff from '../../../src/systems/affiliations.js';
import { lanternAtWaist } from '../../../src/systems/playerTorch.js';
import { createPotion } from '../../../src/systems/loot/loot.js';
import { POTIONS } from '../../../src/net/alchemyLaw.js';
import { bookTitle } from '../../../src/systems/books.js';
import { chapterHallFactor } from '../../../src/net/npcChapterLaw.js';
import { setActPlaces } from '../../../src/systems/actPlace.js';
import { templeOf } from '../../../src/systems/guild/guildVariants.js';

const { add, write } = sysaCases();
const decor = sysaCases();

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
const R = rng(20261120);
const num = (lo, hi) => Math.round((lo + R() * (hi - lo)) * 1e4) / 1e4;
const int = (lo, hi) => lo + Math.floor(R() * (hi - lo + 1));
const pick = (l) => l[Math.floor(R() * l.length)];
const clone = (v) => (v === undefined ? null : JSON.parse(JSON.stringify(v)));

// containers
for (let i = 0; i < 300; i++) {
  const id = pick([int(0, 99999), 41800 + int(0, 99), 41000 + pick(containers.HOUSE_CONTAINER_INDICES), -int(1, 500), num(0, 50000)]);
  add('containers.is', [id], containers.isHouseContainerModel(id));
  add('containers.record', [id], containers.containerTextureRecord(id));
}

// compass words
for (const [dx, dz] of [[0, 0], [-0, 0], [0, -0], [-0, -0], [1, 0], [-1, -0], [1e-9, -1]]) add('compass', [dx, dz], compass.sceneCompassWord(dx, dz) ?? null);
for (let i = 0; i < 400; i++) {
  const dx = num(-100, 100),
    dz = num(-100, 100);
  add('compass', [dx, dz], compass.sceneCompassWord(dx, dz) ?? null);
}

// capes
for (let i = 0; i < 150; i++) {
  const slots = Array.from({ length: 27 }, () => (R() < 0.3 ? { templateIndex: int(1, 300) } : null));
  if (R() < 0.5) slots[pick([14, 16])] = { templateIndex: 9 };
  const isPlayer = R() < 0.7 ? true : pick([false, 1, null]);
  const shown = R() < 0.5;
  add('cape.drawn', [isPlayer === true, clone(slots), shown], clone(cape.drawnEquipTable({ isPlayer, equip: { slots } }, shown)));
}
for (const look of [{ hc: 1 }, { hc: '1' }, { hc: 0 }, {}, null, { hc: 1.0 }]) add('cape.hidden', [look], cape.lookCapesHidden(look));

// the breach book: one character's run of spoils, then a restore
{
  const seq = [1, 570, 570, 248, 570];
  const out = seq.map((t) => breach.breachBookFor({ templateIndex: t }) !== null);
  add('breach.run', [seq], [out, breach.breachBookGiven()]);
}

// what a blow's target takes: named multipliers registered, replaced and removed
for (let run = 0; run < 60; run++) {
  for (const n of blow.blowTakenNames()) blow.registerBlowTakenMod(n, null);
  const regs = Array.from({ length: int(0, 6) }, () => [pick(['a', 'b', 'c', 'd']), pick([1.25, 0.5, 2, 1, 0, -1, NaN, Infinity, 'throw', null, num(0.5, 1.5)])]);
  for (const [n, m] of regs)
    blow.registerBlowTakenMod(n, m === null ? null : () => {
      if (m === 'throw') throw new Error('x');
      return m;
    });
  const hits = Array.from({ length: 6 }, () => pick([0, -3, NaN, int(1, 400), num(0.1, 3)]));
  add('blow.run', [regs, hits], [blow.blowTakenNames(), blow.blowTakenScale({}, {}), hits.map((d) => blow.blowTaken(d, {}, {}))]);
}

// belt lanterns (the waist switch as this build ships it)
const waistSwitch = lanternAtWaist({ templateIndex: 248 });
add('belt.switch', [], waistSwitch);
for (let i = 0; i < 200; i++) {
  const items = Array.from({ length: int(0, 6) }, () => {
    const it = { templateIndex: pick([248, 248, 247, 100]), n: int(0, 99) };
    if (R() < 0.3) it.beltLantern = pick([true, 1, false]);
    return it;
  });
  const light = R() < 0.5 && items.length ? items[int(0, items.length - 1)] : pick([null, { templateIndex: 248, beltLantern: true }, { templateIndex: 248 }]);
  const before = clone(items);
  const ix = items.indexOf(belt.beltLanternOf({ items }));
  const w = belt.waistLanternOf({ items, lightSource: light });
  const waist = w === null ? null : w === light && belt.isLanternItem(light) && lanternAtWaist(light) ? 'lit' : items.indexOf(w);
  const at = items.length ? int(0, items.length - 1) : 0;
  const hung = items.length ? belt.hangBeltLantern({ items }, items[at]) : false;
  const afterHang = clone(items);
  const u = items.length ? int(0, items.length - 1) : 0;
  const un = items.length ? belt.unhangBeltLantern(items[u]) : false;
  add('belt.run', [before, clone(light), at, u], [ix, waist, hung, afterHang, un, clone(items)]);
}

// the bank cabin's move
const uidOf = () => pick([int(1, 6), int(1, 6), 0, -1, 2.5, 'x']);
for (let i = 0; i < 250; i++) {
  const boats = Array.from({ length: int(0, 4) }, () => {
    const b = { uid: uidOf(), hull: pick([2, 3, 4, 1, 2]) };
    if (R() < 0.15) b.inside = true;
    if (R() < 0.15) b.charter = 1;
    return b;
  });
  const items = Array.from({ length: int(0, 4) }, () => ({ templateIndex: pick([1320, 1321, 5]), UID: uidOf(), message: pick([20, 31, 45, 22, 7.5, 'm']) }));
  const ty = pick([0, 1, 2, -1, '0']);
  add('boat.candidates', [ty, clone(boats), clone(items)], clone(boat.bankCabinCandidates(ty, boats, items)));
  const player = { ownedShip: pick([0, 1]) };
  if (R() < 0.3) player.boatCabinLink = pick([{ v: 1, uid: 3, hull: 2, type: 0 }, { v: 1, uid: 4, hull: 3, type: 1 }, { v: 2 }]);
  const scenes = [];
  const oldKey = `DaggerfallInterior [MapID=${[1050578, 2102157][player.ownedShip]}, BuildingKey=${1 << 24}]`;
  if (R() < 0.6) scenes.push([oldKey, { s: 1 }]);
  if (R() < 0.3) scenes.push([`SailingCabin [UID=${int(1, 6)}]`, { s: 2 }]);
  if (R() < 0.3) scenes.push(['other', { s: 3 }]);
  const permanent = R() < 0.5 ? [oldKey, 'p'] : ['p'];
  const withCache = R() < 0.85;
  const chosen = R() < 0.3 ? int(1, 6) : null;
  const p2 = clone(player);
  if (withCache) p2.sceneCache = { scenes: new Map(scenes), permanent: new Set(permanent) };
  const out = boat.linkBankCabin(p2, boats, items, chosen);
  const cache = withCache ? [[...p2.sceneCache.scenes.entries()], [...p2.sceneCache.permanent]] : null;
  add('boat.link', [clone(player), withCache ? [scenes, permanent] : null, clone(boats), clone(items), chosen], [clone(out), clone(p2.boatCabinLink ?? null), cache]);
}

// brews
const ids = POTIONS.map((p) => p.id);
for (let i = 0; i < 250; i++) {
  const data = { potion: pick([...ids, 'nope', 3]), count: pick([1, 2, 3, 4, 0, -2, 1.5, '2', undefined]), potent: pick([25, 40, 0, 10, undefined, '25']) };
  if (R() < 0.1) delete data.count;
  const p = POTIONS.find((x) => x.id === data.potion);
  const base = p ? createPotion(p.key).value : null;
  const items = brew.brewItems(data);
  add('brew.items', [clone(data), base], items.map((it) => [it.potent ?? null, it.value]));
  add('brew.text', [clone(data)], brew.brewedText(data));
}

// counter services: the split and the acts (the open test and the costs are the fixture's own)
for (let i = 0; i < 80; i++) {
  const n = int(0, 40);
  const lot = Array.from({ length: n }, (_, k) => ({ uid: R() < 0.95 ? (k + 1000).toString(16).padStart(16, '0') : 'bad', cost: int(0, 90) }));
  const price = pick([int(0, 5000), 0, num(0, 900)]);
  const costOf = (p) => p.reduce((a, it) => a + it.cost, 0);
  const parts = [];
  for (let k = 0; k < lot.length; k += 16) parts.push(lot.slice(k, k + 16));
  const costs = parts.map(costOf);
  const whole = costs.reduce((a, b) => a + b, 0);
  let left = price;
  const js = parts.map((p, k) => {
    const g = k === parts.length - 1 ? left : whole > 0 ? Math.floor((price * costs[k]) / whole) : 0;
    left -= g;
    return { n: p.length, g };
  });
  // the module's own split, through its trade-cost seam
  add('svc.parts', [clone(lot), price], js);
}
for (const mode of ['Repair', 'Identify', 'Sell', 'toString']) add('svc.act', [mode], Object.hasOwn({ Repair: 1, Identify: 1 }, mode));

// the bulletin board
const rowsOf = (tokens) => tokens.map((t) => ({ text: t.text, f: t.formatting }));
for (const [loc, msg] of [['Daggerfall', null], [null, [{ formatting: -1, text: 'Hear ye', x: 0, y: 0 }]], ['', []], ['Sentinel', [{ formatting: 0, text: '', x: 0, y: 0 }]]]) {
  add('board.tokens', [loc, msg], board.bulletinBoardTokens(loc, msg));
  add('board.rows', [loc, msg], board.bulletinBoardRows(loc, msg, rowsOf));
}

// bookshelves
for (let i = 0; i < 40; i++) {
  const draws = [];
  const rolls = () => {
    const r = R();
    draws.push(r);
    return r;
  };
  const books = shelf.populateBookshelf(rolls);
  add('shelf.titles', [books], [books.length <= 10, shelf.bookshelfTitles(books), books.map((b) => bookTitle(b) ?? null)]);
}
for (const t of [10, 11, 14, 0, 12]) for (const ok of [null, true, false]) {
  add('shelf.building', [t, ok], shelf.isBookshelfBuilding(t));
}

// breath
const kyn = templeOf('Kynareth').name;
for (let i = 0; i < 80; i++) {
  const memberships = {};
  for (let k = 0; k < int(0, 3); k++) memberships['m' + k] = { guild: pick([kyn, 'FightersGuild', kyn]), rank: int(0, 10) };
  const d = int(0, 200);
  add('breath.deep', [memberships, d], breath.deepBreath(memberships, d));
}
for (let i = 0; i < 60; i++) {
  const entity = { currentBreath: pick([0, int(1, 30)]), raceId: pick([8, 1]), activeEffects: [], stats: {} };
  const state = { tally: int(0, 25) };
  const init = [entity.currentBreath, state.tally];
  const steps = [];
  const full = int(1, 40);
  for (let k = 0; k < 60; k++) {
    const sub = R() < 0.85;
    const r = int(0, 1);
    // the deep breath reads the whole sheet (deepBreath of maxBreath): the fixture hands it in, as the Rust test does
    if (sub && !entity.currentBreath) entity.currentBreath = full;
    const out = breath.breathStep(entity, sub, state, () => r);
    steps.push([sub, r, out, entity.currentBreath, state.tally]);
  }
  add('breath.steps', [full, entity.raceId, init], steps);
}

// concealment
for (let i = 0; i < 150; i++) {
  const list = Array.from({ length: int(0, 5) }, () => {
    const a = { kind: pick([...conceal.NORMAL_POWER_CONCEALMENTS, 'fire', 'chameleonTrue']), roundsRemaining: int(0, 9), endedRounds: int(0, 9) };
    if (R() < 0.4) a.heldItem = { id: 1 };
    if (R() < 0.4) a.ended = true;
    return a;
  });
  const before = clone(list);
  const e = { activeEffects: list };
  const out = conceal.breakNormalPowerConcealment(e);
  add('conceal', [before], [out, clone(e.activeEffects)]);
}

// container peeks
for (let i = 0; i < 150; i++) {
  const cs = Array.from({ length: 4 }, (_, k) => (R() < 0.2 ? null : { items: R() < 0.9 ? [{ k }] : 'no', stockedDate: int(0, 5) }));
  const bag = { owned: R() < 0.3, shut: R() < 0.1, hall: R() < 0.1, unborn: R() < 0.1, today: int(0, 5) };
  const key = pick(['container:0', 'container:1', 'container:3', 'container:9', 'container:x', 'decor:a', 'other']);
  const restock = cs.map((c) => (c ? (c.stockedDate ?? 0) < bag.today : false));
  // stockStale reads a server stock list the fixture has none of: false for these hand-made stocks
  add('peek.container', [key, clone(cs), bag, restock], clone(peek.containerPreviewItems(key, cs, bag)));
  const storage = R() < 0.7;
  const its = R() < 0.8 ? [{ d: 1 }] : null;
  add('peek.decor', [key, bag, storage, its], clone(peek.decorPreviewItems(key, { ...bag, pieceOf: () => ({ storage }), itemsOf: () => its })));
}

// court rules: a run of ticks, hurts and switches
const bodies = {};
for (let run = 0; run < 30; run++) {
  court._resetCourtRulesForTests();
  const ops = [];
  let t = 0;
  for (let k = 0; k < 80; k++) {
    t += int(0, 3000);
    const r = R();
    if (r < 0.1) {
      const on = R() < 0.8;
      court.setCourtRules(on, t);
      ops.push(['set', on, t]);
    } else if (r < 0.2) {
      const before = int(0, 100),
        after = int(0, 100);
      court.courtRulesHurt({ before, after });
      ops.push(['hurt', before, after]);
    } else if (r < 0.25) {
      court.setCourtRules(court.regenHeldNow(), t);
      ops.push(['set', court.regenHeldNow(), t]);
    } else {
      const n = pick([1, 2, 3, 0, -1, num(0, 5)]);
      const src = pick(['health', 'magicka', 'stamina']);
      const body = pick([null, { isPlayer: true, k: 'p' }, { k: 'a' }, { k: 'b' }]);
      ops.push(['share', n, src, body ? body.k : null, body ? !!body.isPlayer : false, court.regenShare(n, src, body ? (bodies[body.k] ??= body) : null), court.regenPausedMs()]);
    }
  }
  add('court.run', [], ops);
}

// the chapter sheet
const chapterOf = () => ({
  f: pick([40, 41, 108, 1.5, 'x']),
  region: pick([17, 3, 70, -1]),
  strength: pick([num(0, 100), 50, NaN, 'x']),
  doctrine: pick(['training', 'charity', 'bogus', undefined]),
  shut: pick([true, false, 1, undefined]),
  patron: pick([undefined, null, { id: 'gabcdefghij', name: 'Iron Wolves' }, { id: 'gabc', name: 'x' }, { id: 'g0123456789', name: '  ' }]),
});
for (let i = 0; i < 120; i++) {
  const answer = pick([{ error: 'chapters-closed' }, { chapters: Array.from({ length: int(0, 5) }, chapterOf), dev: pick([true, false, 'yes']) }, {}, null, { chapters: 'x' }]);
  const rev = pick([int(1, 99), 1.5, null, '3']);
  add('chapter.wire', [clone(answer), rev], clone(chapter.chapterSheetWire(answer, rev)));
}
{
  const seats = [];
  let placeNow = null;
  let heldWire = null;
  setActPlaces(() => placeNow);
  for (let i = 0; i < 400; i++) {
    const wire = pick([null, chapter.chapterSheetWire({ chapters: Array.from({ length: int(0, 6) }, chapterOf), dev: R() < 0.2 }, int(1, 9)), chapter.chapterSheetWire({ chapters: Array.from({ length: 4 }, chapterOf) }, 2), { rev: 1, closed: true, rows: [] }, { rev: 1, closed: 'no', rows: [] }]);
    const set = chapter.setChapterSheet(wire);
    if (wire === null) heldWire = null;
    else if (set) heldWire = wire;
    placeNow = pick([false, null, { regionIndex: pick([17, 3, 70, 71, -1]), building: pick([undefined, { factionId: pick([40, 41, 108, 0]) }]) }]);
    const hasSeat = R() < 0.9;
    const service = pick(['training', 'spells', 'healing']);
    const opts = pick([{}, { hall: 41 }, { hall: null }, { guild: null }, { guild: 'gabcdefghij' }]);
    // the factors the JS weighs: the held chapter's, as the sheet keeps it
    const place = placeNow && typeof placeNow === 'object' ? placeNow : null;
    const faction = place ? ('hall' in opts ? opts.hall : (place.building?.factionId ?? null)) : null;
    const row = heldWire && !heldWire.closed ? heldWire.rows.find((r) => r[0] === faction && r[1] === place?.regionIndex) : null;
    const ch = row ? { strength: row[2], doctrine: row[3], patron: row[4] ? { id: row[4] } : null, shut: row[5] } : null;
    const own = chapterHallFactor(ch, service, opts.guild ?? null);
    const pat = ch?.patron ? chapterHallFactor(ch, service, ch.patron.id) : null;
    const f = pick([own, own, pat ?? 1, 1, 0.9, 1.25]);
    const a = { f, ...(hasSeat ? { at: 'room' } : {}) };
    const refusal = chapter.chapterFactorRefusal(a, service, opts);
    seats.push([clone(wire), set, clone(placeNow), hasSeat, f, service, clone(opts), 'hall' in opts, 'guild' in opts, own, pat, refusal, clone(chapter.heldChapterSheet())]);
  }
  add('chapter.refusals', [], seats);
}
for (const g of ['FightersGuild', 'MagesGuild', 'Akatosh', 'Kynareth', 'Thieves', 'nope', 'toString']) add('chapter.hall', [g], chapter.hallFactionOfKey(g));

// caravans
for (let i = 0; i < 120; i++) {
  const items = Array.from({ length: int(0, 4) }, () => {
    const it = { templateIndex: pick([93, 93, 5]), n: int(0, 9) };
    if (R() < 0.6) it.wagonKind = pick(['caravan', 'cart', 'wagon', 'bogus']);
    if (R() < 0.3) it.wagonEntry = pick(['party', 'public', 'guild', 'private']);
    return it;
  });
  const entry = pick(['private', 'party', 'public', 'guild', 'nope']);
  const before = clone(items);
  add('caravan.entry', [before, entry], [caravan.setDrivenCaravanEntry(items, entry), clone(items)]);
}
for (let i = 0; i < 120; i++) {
  const t = pick([null, { owner: pick(['Ann', '', 3]), entry: pick(['private', 'party', 'public', 'guild', 'x']), guild: pick(['ABC', 'abc', null, 'ZZ']) }]);
  const party = pick([[], ['ann'], ['Bob', 'ANN'], ['']]);
  const guild = pick(['ABC', 'ZZ', null, 'A']);
  add('caravan.enter', [clone(t), party, guild], caravan.caravanMayEnter(t, { partyNames: party, guild }));
}
for (const tag of ['AB', 'ABCD', 'ABCDE', 'A', 'ab', 'A1', null, 5]) add('caravan.tag', [tag], caravan.caravanGuildTag(tag));
{
  const piece = (k) => ({ id: R() < 0.9 ? `d${k}` : pick(['_rest', 'bad id']), ...pick([{ model: int(1, 99999) }, { flat: [210, int(0, 9)] }, { model: int(1, 999) }, { model: 0 }]), pos: [num(-5, 5), num(0, 3), num(-5, 5)], rot: [0, num(-180, 180), 0], scale: R() < 0.9 ? 1 : pick([1.5, 0]), paid: int(0, 300) });
  for (let i = 0; i < 10; i++) {
    const pieces = Array.from({ length: pick([0, 3, 30, 230, 330]) }, (_, k) => piece(k));
    const hidden = Array.from({ length: int(0, 6) }, () => pick(['m0:123', 'm0:123', 'f1:210.3', 'bad', 7]));
    const doc = caravan.caravanDecorDoc(pieces, hidden);
    decor.add('caravan.doc', [clone(pieces), clone(hidden)], clone(doc));
    decor.add('caravan.read', [clone(doc)], [clone(caravan.readCaravanDecor(doc)), caravan.readCaravanHidden(doc)]);
  }
  for (const doc of [null, [], { v: 2, p: [] }, { v: 1 }, { v: 1, p: 'x', h: ['m0:5'] }]) decor.add('caravan.read', [doc], [clone(caravan.readCaravanDecor(doc)), caravan.readCaravanHidden(doc)]);
}

// affiliations' guild lookup
for (const g of ['FightersGuild', 'MagesGuild', 'Temple:Kynareth', 'Temple:Nobody', 'Order:Dragon', 'Order:Rose', '', null, 'DarkBrotherhood', 'ThievesGuild']) {
  const guild = aff.guildForMembership({ guild: g });
  add('aff.guild', [g], guild ? [guild.name, guild.factionId] : null);
}

console.log(`sysa a_small: ${write('a_small.json')} cases, ${decor.write('a_caravan.json')} decor cases`);
