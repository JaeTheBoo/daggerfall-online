// The realm's small page laws, second part (net/realm/heldGroups.js, handPlace.js, pocketLaw.js, ownRead.js,
// questKeptPieces.js) against crates/dfo-rulesc/src/net/realm: fixtures/rulesc/net_realm_b.json.
import * as HG from '../../../src/net/realm/heldGroups.js';
import * as SO from '../../../src/net/realm/saveOwners.js';
import { standingHeld } from '../../../src/net/realm/standingReps.js';
import * as HP from '../../../src/net/realm/handPlace.js';
import * as PL from '../../../src/net/realm/pocketLaw.js';
import { ownReadTakes, OWN_READ_SLACK_MS } from '../../../src/net/realm/ownRead.js';
import { piecesLaidIn } from '../../../src/net/realm/questKeptPieces.js';
import { MEND_ON_MAX } from '../../../src/net/realm/mendLaw.js';
import { SEA_HOLD_F } from '../../../src/net/sea/seaPrizeLaw.js';
import { rulescCases, mulberry32 } from './cases.mjs';
import { netCases, mutants } from './net_kit.mjs';

const { add, write } = netCases(rulescCases);
add('consts', [], [HP.HAND_PLACES_MAX, PL.POCKET_NOTHING, OWN_READ_SLACK_MS, MEND_ON_MAX, SEA_HOLD_F]);

// held groups: what the page holds after each word heard
const PAGE_KEYS = ['yardShips', 'yardCargo', 'guildMemberships', 'factionRep', 'legalRep', 'gold', 'skills'];
for (const hg of [undefined, null, [], ['fleet'], ['guilds'], ['guilds', 'standing'], ['standing'], ['law', 'law', 'fleet'], ['fleet', 'nope', 3, 'toString'], 'fleet', ['standing', 'guilds', 'law', 'fleet']]) {
  const f = hg === undefined ? {} : { hg };
  HG.groupsHeard(f);
  add('groupsHeard', [f], { said: HG.groupsSaid(), held: ['fleet', 'guilds', 'law', 'standing', 'nope'].map(HG.groupHeld), page: PAGE_KEYS.map(SO.heldPageField), standing: standingHeld() });
}
HG.groupsHeard(null);

// hand places
const rooms = ['house:4', 'shelf:1', 'a:b', 'Room:1', 'x:', ':y', 'ship:\u0001', 'ship:é ok', 'ab:c:d', `k:${'z'.repeat(158)}`, `k:${'z'.repeat(159)}`, 7, null, 'house:4'];
for (let seed = 1; seed <= 200; seed++) {
  const rnd = mulberry32(seed);
  const pick = (a) => a[Math.floor(rnd() * a.length)];
  const places = seed % 13 === 0 ? pick([null, 'house:4', {}]) : Array.from({ length: Math.floor(rnd() * 12) }, () => pick(rooms));
  const room = pick(rooms);
  add('handPlacesOf', [places], HP.handPlacesOf(places));
  add('handPlaced', [places, room], HP.handPlaced(places, room));
  add('handPlaceRefused', [places, room], HP.handPlaceRefused(places, room));
}

// pocketing
for (const m of mutants({ m: 'foe:12|a.b,c-d_e', lv: 5 })) add('pocketFrameOk', [m], PL.pocketFrameOk(m));
for (const m of ['', 'x'.repeat(96), 'x'.repeat(97), 'a b', 'é', 'a/b']) add('pocketFrameOk', [{ m }], PL.pocketFrameOk({ m }));
for (const f of mutants({ t: 'pocketed', q: 3, ok: true, got: false, g: 4, why: 'far' })) add('readPocketAnswer', [f], PL.readPocketAnswer(f));
for (let seed = 1; seed <= 120; seed++) {
  const rnd = mulberry32(500 + seed);
  const pp = Math.floor(rnd() * 120) - 10, level = Math.floor(rnd() * 40), lv = rnd() < 0.3 ? null : Math.floor(rnd() * 40);
  const draws = [rnd(), rnd(), rnd()];
  let i = 0;
  add('pocketChance', [pp, level, lv], PL.pocketChance(pp, level, lv));
  add('pocketRolled', [pp, level, lv, draws], PL.pocketRolled(pp, level, lv, () => draws[i++]));
}

// a use's weight against the read
for (let seed = 1; seed <= 300; seed++) {
  const rnd = mulberry32(900 + seed);
  const pick = (a) => a[Math.floor(rnd() * a.length)];
  const val = Array.from({ length: 6 }, () => pick([10, 25, 50, null]));
  const read = seed % 29 === 0 ? null : {
    val,
    ma: [0, 1, 2, 3, 4, 5].filter(() => rnd() < 0.3),
    ch: Object.fromEntries([0, 1, 2, 3].filter(() => rnd() < 0.5).map((s) => [s, { was: [pick([10, 25, 50]), pick([0, 1])], at: pick([null, 5000, 8000]) }])),
    rr: false,
    ...(rnd() < 0.1 ? { loose: true } : {}),
  };
  const s = Math.floor(rnd() * 7);
  const w = rnd() < 0.1 ? pick([null, 5, 'x']) : [pick([...val, 10, 25, 50, 0]), pick([0, 1])];
  const m = pick([undefined, 4000, 4500, 5000, 5900, 6100, 7999, 9500, 1.5, '5000']);
  const before = JSON.parse(JSON.stringify(read));
  add('ownReadTakes', [before, s, w, m], { takes: ownReadTakes(read, s, w, m), read });
}

// pieces laid in
const uid = (n) => n.toString(16).padStart(16, '0');
const kinds = [{ group: 2, templateIndex: 3 }, { group: 10, templateIndex: 1 }, { group: 3, templateIndex: 132 }, { group: 9, templateIndex: 0 }, { group: 16, templateIndex: 4 }, { group: 4, templateIndex: 2 }];
for (let seed = 1; seed <= 150; seed++) {
  const rnd = mulberry32(2000 + seed);
  const pick = (a) => a[Math.floor(rnd() * a.length)];
  const piece = () => ({ ...pick(kinds), ...(rnd() < 0.5 ? { stackCount: pick([1, 2, 5, 0, 1.5]) } : {}), ...(rnd() < 0.2 ? { questItem: true } : {}), ...(rnd() < 0.3 ? { material: pick([0, 1]) } : {}) });
  const owned = () => ({ ...piece(), uid: uid(Math.floor(rnd() * 8)) });
  const target = seed % 17 === 0 ? pick([null, 5, []]) : {
    ...(rnd() < 0.8 ? { items: Array.from({ length: Math.floor(rnd() * 4) }, () => (rnd() < 0.5 ? owned() : piece())) } : {}),
    ...(rnd() < 0.4 ? { wagonItems: [owned()] } : {}),
    ...(rnd() < 0.2 ? { otherItems: [owned(), 'x'] } : {}),
    ...(rnd() < 0.1 ? { bagItems: 'nope' } : {}),
  };
  const a = Array.from({ length: Math.floor(rnd() * 5) }, () => pick([owned, owned, piece, () => ({ ...piece(), uid: 'NOPE' }), () => 'x'])());
  const ch = seed % 11 === 0 ? pick([null, {}, { a: 'x' }]) : { a };
  const before = JSON.parse(JSON.stringify(target));
  add('piecesLaidIn', [before, ch], { n: piecesLaidIn(target, ch), target });
}
console.log(`net_realm_b: ${write('net_realm_b.json')} cases`);
