// The flagged-back gate and Elite Gates rules (gate.rs gateClaimWaits, gate/boss_blow_terms.rs, elite_gates/eg_arch.rs).
import { gateClaimWaits } from '../../../src/scenes/gate/gateSeat.js';
import * as BT from '../../../src/scenes/gate/bossBlowTerms.js';
import { bookSpellName, usedPart } from '../../../src/net/gsWire.js';
import { gsShaftTerms } from '../../../src/net/gsSwingTerms.js';
import * as EA from '../../../src/scenes/eliteGates/egArch.js';
import { GATE_LANE_SPAN } from '../../../src/net/gate/gateLaw.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();

// gateSeat.js: the Bay's lane waits for its scan; a lane past the Bay never does
for (const d of [-1, 0, 5, 1.5, NaN, GATE_LANE_SPAN - 1, GATE_LANE_SPAN, GATE_LANE_SPAN * 3 + 7, GATE_LANE_SPAN * 9, GATE_LANE_SPAN * 10])
  for (const scan of [null, {}]) c.add('gateClaimWaits', [d, !!scan], gateClaimWaits(d, scan));

// bossBlowTerms.js: one scenario over the module's state, replayed op by op
const flags = [false, false, false];
const fns = flags.map((_, i) => () => flags[i]);
const tokens = [{}, {}, {}];
const book = [{ name: 'Fireball', effects: [{ k: 1 }] }, { name: 'Heal', effects: [{ k: 2 }] }];
const shaft = gsShaftTerms(undefined);
let saved = 0;
BT.bossSaves({ changed: () => saved++ });
const ops = [];
const op = (o, out) => ops.push([o, out === undefined ? null : out]);
const terms = (r, dmg, how = null) => op(['terms', r, dmg, how, shaft], BT.blowTerms(r, dmg, how));
const all = () => {
  op(['served'], BT.bossServed());
  for (const r of [0, 1, 2]) for (const dmg of [0, 0.5, 3]) terms(r, dmg);
  terms(0, 3, { sw: 2, hw: [1, 2] });
  op(['swing', { d: 3, r: 0 }, { sw: 1 }], BT.bossSwing({ d: 3, r: 0 }, { strikingWeapon: null }).how !== undefined);
  op(['swing', { d: 3, r: 1 }, { sw: 1 }], BT.bossSwing({ d: 3, r: 1 }, null).how !== undefined);
  for (const dealt of [0, NaN, 2]) {
    let sent = false;
    BT.servedMiss(dealt, () => (sent = true), {}, 0);
    op(['miss', dealt], sent);
  }
};
all();
op(['set', 0, 'gate', null]); BT.setBossServed(fns[0], 'gate');
all();
op(['flag', 0, true]); flags[0] = true;
all();
const before = saved;
BT.setBossServed(fns[0], 'gate'); // the potion listener is the module's own; its effect is the save asked
op(['set', 1, 'sd', null]); BT.setBossServed(fns[1], 'sd');
op(['set', null, 'gate', 1]); BT.setBossServed(null, 'gate', fns[1]); // not the word standing: kept
all();
op(['set', null, 'gate', 0]); BT.setBossServed(null, 'gate', fns[0]);
all();
op(['flag', 1, true]); flags[1] = true;
all();
// naming: a book's place, an item's release, a round; nested names come back
const names = [];
const k0 = bookSpellName(book[1], book);
op(['naming', k0, null, [2, 4]], BT.namingSpell(book[1], book, () => BT.blowTerms(2, 4)));
const it = usedPart([book, {}], { uid: undefined }, { index: 3 });
const item = { name: 'Wand' };
const pack = [{}, item];
BT.bossItemCast(tokens[0], pack, item, { index: 3 });
op(['cast', 0, usedPart(pack, item, { index: 3 })]);
op(['naming', bookSpellName(book[0], book), 0, [2, 1]], BT.namingSpell(book[0], book, () => BT.blowTerms(2, 1), tokens[0]));
op(['naming', null, 1, [2, 1]], BT.namingSpell(null, book, () => BT.blowTerms(2, 1), tokens[1]));
op(['round', [2, 7]], BT.asRound(() => BT.blowTerms(2, 7)));
op(['round', [0, 7]], BT.asRound(() => BT.blowTerms(0, 7)));
terms(2, 5);
op(['set', null, 'sd', null]); BT.setBossServed(null, 'sd');
all();
c.add('bossScenario', [ops], null);
void names; void it; void before;

// egArch.js
const F = (o) => ({ online: true, ...o });
const facts = [{}, { online: false, guest: true }, F({ guest: true }), F({ exterior: false }), F({ exterior: true }), F({ hold: 'duel' }), F({ hold: 'siege' }),
  F({ hold: 'zzz' }), F({ hold: '' }), F({ water: true }), F({ aboard: true }), F({ within: 'Daggerfall' }), F({ within: '' }), F({ nearGate: true }), F({ nearArch: true }),
  F({ held: true, opening: true }), F({ opening: true }), F({ shut: true }), F({ room: false }), F({ room: true })];
for (const f of facts) c.add('egKeyRefusal', [f], EA.egKeyRefusal(f));
// probes as tables: a wall at `wall` metres along any way it is asked, ground `ground` metres down
for (const yaw of [0, 1.2, -2.9, Math.PI]) for (const [wall, ground] of [[null, 1], [null, null], [5, 1], [null, 4], [2, 0.5], [9, 3]]) {
  const probes = {
    wall: wall === null ? null : () => wall,
    ground: ground === null ? null : () => ground,
  };
  const p = EA.egArchPlace([10, 50, -20], yaw, probes);
  c.add('egArchPlace', [[10, 50, -20], yaw, wall, ground], p);
}
const ts = [[0, 0, 0], [-4096, 12.5, 2048], [8191 * 1000, 3, -8191 * 1000]];
for (const at of [[1.234, 5.678, -9.995], [-100.005, 0, 3e6]]) for (const yaw of [0, 3.5, -7, 1e-5]) for (const t of ts) {
  const site = EA.egArchSite(at, yaw, 12, -300, t);
  c.add('egArchSite', [at, yaw, 12, -300, t], site);
  c.add('egArchSceneAt', [site, t], EA.egArchSceneAt(site, t));
  c.add('egArchLandingFor', [site, t], EA.egArchLandingFor(site, { pixelTranslation: () => t, heightAt: (x, z) => (x > 1e6 ? NaN : x * 0.01 + z) }));
}
const site = { px: 3, py: -7000, x: 1.5, y: 2, z: -3, yaw: 1 };
const good = { b: '0123456789abcdef', o: ' Ann  ', os: 'acct_1', op: 1000, site, sg: 'A'.repeat(86) };
const words = [null, [], 'x', good, { ...good, ew: 5 }, { ...good, ew: 1000 }, { ...good, ew: null }, { ...good, b: '0123456789ABCDEF' }, { ...good, os: '' },
  { ...good, os: 'a b' }, { ...good, o: 5 }, { ...good, op: 0 }, { ...good, op: 1.5 }, { ...good, sg: 'A'.repeat(85) }, { ...good, sg: 'A'.repeat(85) + '!' },
  { ...good, site: { ...site, px: 8192 } }, { ...good, site: { ...site, yaw: 9 } }, { ...good, site: { ...site, x: 2e7 } }, { ...good, site: null }, { ...good, o: '' }];
for (const w of words) c.add('validEgArchWord', [w], EA.validEgArchWord(w));
for (const a of [{ op: 1000 }, { op: 1000, wk: 50000 }, { op: 1000, end: 30000 }, { op: 1000, wk: NaN, end: -5 }])
  for (const now of [0, 999, 1000, 5000, 21000, 40000, 60000, 1e6, 1e7]) c.add('egArchLife', [a, now], EA.egArchLife(a, now));
console.log(`scenerules scenes_gate2: ${c.write('scenes_gate2.json')} cases`);
