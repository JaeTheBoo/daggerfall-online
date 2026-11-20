// The revenant fixture's cases that read the JS's network, storage, clocks or module state: a copy of each module
// is opened with those calls stubbed (`revenant.hook.mjs`), so the JS runs the same rules on known inputs.
import { opened } from './revenant.hook.mjs';
import { swornCases } from './revenant.sworn.mjs';

const S = globalThis.__tailStub;

/** A stub's draw-free stand-ins, the same the Rust test closures run. */
export const mintStubs = {
  randomMaterial: (lv, rolls) => Math.floor(rolls() * 10) % (lv + 1),
  createWeapon: (ti, material, rolls) => ({ templateIndex: ti, material, value: Math.floor(rolls() * 100) }),
  setItemFields: (x) => x,
  mintCondition: (x) => (x.value === 0 ? null : x),
  applyRarity: (item, tier, rolls) => {
    item.rarity = tier;
    item.roll = rolls();
  },
  tieredGear: (level, tier, rolls) => (rolls() < 0.1 ? null : { templateIndex: 113 + (level % 18), tier, v: rolls() }),
  materialCountLabel: (key, n) => `${key} x${n}`,
};

export async function stateCases({ add, pick, recs, cards, full, sworn, errands, rarities }) {
  Object.assign(S, mintStubs);
  const T = await opened('revenantTrophy.js', [], ['randomMaterial', 'createWeapon', 'setItemFields', 'mintCondition', 'applyRarity']);
  add('revenant_trophy', (r, items, level) => T.revenantTrophy(r, { entity: { items }, level, rolls: Math.random }),
    full.slice(0, 30).map((r, i) => [r, [null, [{ group: 'Weapons', templateIndex: 120, value: 9 }]][i % 2], [1, 5, 0, 30, 2.5][i % 5]]));
  const E = await opened('revenantErrands.js', [], ['tieredGear', 'materialCountLabel']);
  const hauls = [];
  add('errand_haul', (r, e, level, rarity, odds) => {
    const h = E.errandHaul(r, e, { level, rarity, odds: odds ?? undefined });
    hauls.push(h);
    return h;
  }, sworn.map((r, i) => [r, errands[i % errands.length], [1, 8, 20][i % 3], rarities[i % 2], [null, 0, 0.5, 1][i % 4]]));
  add('errand_haul_words', E.errandHaulWords, [...hauls.slice(0, 12), { won: true, gold: 0, units: [], items: [] }, { gold: 3, units: [['iron', 2]], items: [{}] }].map((h) => [h]));

  // revenant.js with its clock, storage, the save slot and the live list stubbed.
  let saveSlot = null;
  let store = {};
  Object.assign(S, {
    nowMinutes: () => S.now ?? 0,
    revenantHeld: () => S.held === true,
    revenantOn: () => true,
    mendRevenantLairs: () => {},
    appStorage: () => ({ getItem: (k) => store[k] ?? null, setItem: () => {} }),
    registerModSaveData: (_name, o) => {
      saveSlot = o;
    },
  });
  const V = await opened('revenant.js', ['_state', '_newWounds', '_desertWords', 'liveSource'],
    ['nowMinutes', 'revenantHeld', 'revenantOn', 'mendRevenantLairs', 'appStorage', 'registerModSaveData']);
  const live = recs.slice(2, 22).map((r, i) => ({
    revenant: i % 3 ? null : { name: `Ka ${i}`, rank: i % 4 },
    mobileType: r.mobileType, champion: i % 4 ? null : 'savage', eliteFoe: i % 5 === 0, _voiceId: r.id, _craft: [null, 'smoke', 'blink', 'sink', 'bolt'][i % 5],
  }));
  // The Rust takes the source `liveSource` builds; the case carries it.
  const flee = live.map((e, i) => [V.liveSource(e, 'Orc', ['male', 'female'][i % 2]), e._craft, ['Ross', ''][i % 2], i % 4 ? null : 402, e]);
  add('revenant_flee_event', (src, _craft, p, archive, e) => V.revenantFleeEvent(e, 'Orc', { gender: src.gender, archive, playerName: p }), flee);
  add('revenant_cornered_event', (src, _craft, p, archive, e) => V.revenantCorneredEvent(e, 'Orc', { gender: src.gender, archive, playerName: p }), flee);
  add('live_source', (e, base, gender) => V.liveSource(e, base, gender), live.map((e, i) => [e, 'Orc', ['male', 'female'][i % 2]]));
  const wounds = [null, 'bled', 'hexed', 'x'];
  const tails = cards.slice(0, 24).map((r, i) => [{ ...r, trail: [0, 900, 2000][i % 3], history: [...r.history, ...(i % 2 ? [{ deed: 'fled' }] : [])], lair: i % 3 ? { px: 1, py: 2, name: 'the Hole' } : null }, wounds[i % 4], [100, 1000][i % 2]]);
  const withWound = (fn) => (r, w, now) => {
    S.now = now;
    if (w) V._newWounds.set(r.id, w);
    else V._newWounds.delete(r.id);
    return fn(r);
  };
  add('revenant_escape_tail', withWound((r) => V.revenantEscapeTail(r)), tails);
  add('revenant_escape_event', (r, p, w, now) => withWound((x) => V.revenantEscapeEvent(x, p))(r, w, now), tails.map(([r, w, now]) => [r, 'Ross', w, now]));
  add('revenant_unbroken_event', (r, p, w, now) => withWound((x) => V.revenantUnbrokenEvent(x, p))(r, w, now), tails.map(([r, w, now]) => [r, 'Jess', w, now]));
  add('revenant_desert_event', (r, kept, back, p) => {
    V._desertWords.set(r.id, { kept, back });
    return V.revenantDesertEvent(r, { playerName: p });
  }, cards.slice(0, 12).map((r, i) => [r, [[], ['Iron Dagger'], ['a', 'b', 'c']][i % 3], i % 2, 'Ross']));

  // The save slot and a killer read back from another character's store.
  const saved = sworn.slice(0, 10).map((r, i) => JSON.parse(JSON.stringify({ ...r, given: r.given || 'Ka', epithet: 'the Grim', rev: i % 3, out: i % 2 === 0, outAt: 5, dueAt: [10, 9000, 'x'][i % 3], took: [] })));
  add('save_data', (list, lastDay, now) => {
    V._state.list = list;
    V._state.lastDay = lastDay;
    S.now = now;
    // as the save slot writes it (a NaN due minute is null)
    return JSON.parse(JSON.stringify(saveSlot.getSaveData()));
  }, [[saved, 4, 100], [[...saved.slice(0, 3), { id: 'z', rev: 2, gone: true }], null, 8000], [[], 0, 0]]);
  add('restore_save_data', (rec) => {
    saveSlot.restoreSaveData(rec);
    return [V._state.list, V._state.lastDay];
  }, [[null], [{ list: saved, lastDay: 3 }], [{ list: 'x', lastDay: -1 }], [{ list: [...saved.slice(0, 2), saved[0]], lastDay: 2.5 }]]);
  const killers = saved.map((r, i) => ({ ...r, history: [{ deed: 'slew', at: 100 + i }, { deed: 'fled', at: 200 }], defeated: i === 3, sworn: i === 4 }));
  add('killer_of', (list, ownAt) => {
    store = { 'dagger.revenant.me': JSON.stringify({ list }) };
    return V.killerOf('me', ownAt);
  }, [[killers, 101], [killers, 104.5], [killers, 50], [[], 100], [killers, NaN]]);
  const huntRecs = cards.slice(0, 12).map((r, i) => ({ ...r, lair: { px: 1200 + i, py: 640 - i * 3, name: `Den ${i}` }, lairKnown: true, dread: i % 4 === 0, trail: i % 3 ? 0 : 500 }));
  add('hunt_entries', (list, here, now) => {
    V._state.list = list;
    return V.revenantHuntEntries(here, { now });
  }, [[huntRecs, null, 100], [huntRecs, { px: 1205, py: 630 }, 400], [huntRecs, { px: 1205.5, py: 1 }, 0]]);
  add('map_marks', (list) => {
    V._state.list = list;
    return V.revenantMapMarks();
  }, [[huntRecs], [[...huntRecs, { ...huntRecs[0], id: 'q', lairKnown: false }]]]);

  // The list and its registry (`Registry`): each scenario lays a list, runs the ops, and gives the list back.
  Object.assign(S, {
    ensureMirror: () => {}, persist: () => {}, revenantStale: (e) => e?._stale === true,
    tieredGear: mintStubs.tieredGear, rollerLevel: () => S.roller ?? null, legendaryGate: (at) => Math.min(1, at / 10), goldStack: (n) => ({ gold: n }),
    revenantMayTake: (it) => !!it && typeof it === 'object' && Number.isInteger(it.templateIndex) && !it.questItem, itemValueOf: (it) => it.value ?? 0,
  });
  const W = await opened('revenant.js', ['_state', 'prune', 'trimLiving', 'dueFrom', 'deed'],
    ['ensureMirror', 'persist', 'revenantStale', 'revenantOn', 'revenantHeld', 'nowMinutes', 'mendRevenantLairs', 'appStorage', 'registerModSaveData',
      'tieredGear', 'rollerLevel', 'legendaryGate', 'goldStack', 'revenantMayTake', 'itemValueOf']);
  const base = cards.slice(0, 16).map((r, i) => JSON.parse(JSON.stringify({
    ...r, id: `rv${i}`, rev: i % 3, born: 100 - i, rank: 1 + (i % 5), dread: i % 7 === 3, defeated: i % 6 === 5, defeatedAt: i % 6 === 5 ? i * 10 : null,
    sworn: i % 8 === 7, out: i % 5 === 1, took: i % 4 === 0 ? [{ templateIndex: 113, value: 5 }] : [], history: r.history.slice(0, 2), personality: ['brutal', 'cold', 'witty'][i % 3],
  })));
  for (const r of base) for (const k of ['kin', 'lair', 'sig', 'weak', 'blows', 'p2', 'trait', 'elite', 'archive', 'loyalty', 'dread']) delete r[k];
  const ids2 = base.map((r) => r.id).concat(['nope', '']);
  const opsOf = (k) => Array.from({ length: 6 }, (_, j) => {
    const id = ids2[(k * 5 + j * 3) % ids2.length];
    return [['slain', id, 500 + j, ['fell', 'routed'][j % 2], j % 2 === 0, j === 4], ['yielded', id, 600 + j, j === 5], ['executed', id, 700 + j, j % 3 === 0],
      ['spared', id, 800 + j, ['with', 'away'][j % 2], j % 2 ? 40 : null, 80], ['handBack', id], ['trim', j % 2 ? id : null], ['prune'], ['release', id, 900 + j, j % 2 === 0]][(k + j) % 8];
  });
  add('registry_run', (list, ops) => {
    W._state.list = list;
    const out = [];
    for (const [op, id, now, a, b, c] of ops) {
      const e = { revenant: { id }, _tookCarried: a === true, _stale: op === 'yielded' ? a === true : c === true };
      const r = W.revenantById(id);
      if (op === 'slain') out.push(W.revenantSlain(null, { ...e, _tookCarried: b }, { now, deedName: a })?.id ?? null);
      else if (op === 'yielded') out.push(W.revenantYielded(null, e, { now })?.id ?? null);
      else if (op === 'executed') out.push(W.revenantExecuted(null, { ...e, _stale: false }, { now })?.id ?? null);
      else if (op === 'spared') out.push(W.revenantSpared(null, { ...e, _stale: false }, { now, state: a, health: b, maxHealth: c })?.id ?? null);
      else if (op === 'handBack') out.push(r ? W.revenantHandBack({ items: [] }, r) : null);
      else if (op === 'trim') out.push((W.trimLiving(id ? W.revenantById(id) : null), null));
      else if (op === 'prune') out.push((W.prune(), null));
      else if (op === 'release' && (S.now = now) >= 0) out.push(W.revenantCompanionUpdate(null, id, (c2) => { c2.loyalty = 7; return a ? 'release' : null; })?.id ?? null);
    }
    return [out, W._state.list];
  }, Array.from({ length: 8 }, (_, k) => [base.map((r, i) => (k % 4 === 0 && i > 8 ? { id: r.id, rev: 1, gone: true } : r)), opsOf(k)]));
  add('due_from', (now, r) => W.dueFrom(now, Math.random, r), [[0, null], [100, { personality: 'brutal' }], [100, { personality: 'cold' }], [5, {}]]);
  const foes = [null, {}, { eliteFoe: true, level: 5 }, { eliteFoe: true, level: 5, unquiet: true }, { revenant: { id: 'a', rank: 1 }, level: 2 }, { revenant: { id: 'a', rank: 3 }, level: 9 },
    { champion: 'savage', unquiet: true, level: 3, team: 'PlayerAlly' }, { champion: '', unquiet: true, level: 3 }, { revenant: { rank: 2 }, level: 4, mobileType: 146 },
    { revenant: { rank: 1 }, level: 4, wildFoe: 1 }, { revenant: { rank: 1, dread: true }, level: 4, health: 2, maxHealth: 10 }, { unquiet: true, eliteFoe: 1, level: 3, retinueOf: 0 },
    { revenant: { rank: 4 }, level: 5, health: 1, maxHealth: 0 }, { eliteFoe: true, unquiet: true, level: 6, health: 3, maxHealth: 10 }];
  const recsC = [null, { questMarker: 1 }, { puppet: false }];
  add('candidate', (e, rec, list) => {
    W._state.list = list;
    return W.revenantCandidate(e, rec);
  }, foes.flatMap((e, i) => [[e, recsC[i % 3], base.slice(0, i % 2 ? 2 : 4).map((r) => ({ id: r.id, dread: i % 4 === 0 }))]]));
  add('roll_flee', (e, list) => {
    W._state.list = list;
    return W.rollRevenantFlee(e, Math.random);
  }, foes.map((e, i) => [e, base.slice(0, i % 2 ? 2 : 4).map((r) => ({ id: r.id }))]));
  add('flee_health', W.revenantFleeHealth, foes.map((e) => [e]));
  add('revenant_loot', (level, rank, goldMult, roller) => {
    S.roller = roller;
    return W.revenantLoot(level, rank, Math.random, goldMult);
  }, [[1, 1, 1, null], [10, 3, 1, 4], [30, 5, 2, 30], [0, 0, 0, null], [7.5, 2.5, -1, 12], [20, 9, 1.5, null], [3, 2, 1, 1], [12, 4, 1, 8]].flatMap((a) => [a, a]));
  const packs = [[{ templateIndex: 113, value: 5 }, { templateIndex: 120, value: 50 }, { templateIndex: 'x' }, { templateIndex: 102, value: 9, questItem: 1 }, { templateIndex: 104, value: 7 },
    { templateIndex: 105, value: 2 }, { templateIndex: 106, value: 70 }, { templateIndex: 107, value: 3 }], [], null];
  add('pick_taken', (id, kills, weaponAt, items) => {
    const w = weaponAt == null ? null : items?.[weaponAt] ?? { templateIndex: 121, value: 1 };
    const it = W.pickTaken(id, kills, w, items);
    return it == null ? null : it === w ? 'weapon' : items.indexOf(it);
  }, ["a1", "rv-7f3c", "", "Ωmega", "rv-🐉"].flatMap((id, i) => [[id, i, null, packs[i % 3]], [id, i * 2, 1, packs[0]], [id, 'x', 99, packs[i % 3]]]));

  // The daily loop, desertion and betrayal: a pack's goods named and valued by stubs the Rust mirrors.
  Object.assign(S, { isGoldPieces: (it) => it?.gold != null, takenName: (it) => it?.name ?? 'thing' });
  const X = await opened('revenant.js', ['_state', '_desertWords'],
    ['ensureMirror', 'persist', 'revenantStale', 'revenantOn', 'revenantHeld', 'nowMinutes', 'mendRevenantLairs', 'appStorage', 'registerModSaveData',
      'revenantMayTake', 'itemValueOf', 'isGoldPieces', 'takenName', 'skyIsNight']);
  S.skyIsNight = () => S.night === true;
  const pack = [{ templateIndex: 113, value: 5, name: 'Dagger' }, { gold: 20 }, { templateIndex: 120, value: 50, name: 'Longsword' }, { templateIndex: 102, value: 9, questItem: 1 }];
  const loyal = base.map((r, i) => ({
    ...r, dueAt: 1440 * (i % 4), woundDay: i % 3, wounds: i % 2 ? ['bled', 'lamed'] : [], trail: i % 5 ? 0 : 99999, wrath: i % 3, scars: [{ k: 'blade' }, { k: 'blade' }, { k: 'fire' }],
    sworn: i % 3 === 0, defeated: false, out: false, notice: i % 7 === 2 ? 'slew' : null,
    companion: i % 3 === 0 ? { state: ['with', 'away', 'errand', 'with'][i % 4], loyalty: [5, 15, 50, null][i % 4], items: pack.slice(0, 1 + (i % 4)), gear: {} } : null,
  }));
  const runDays = (list, lastDay, now, held) => {
    X._state.list = list;
    X._state.lastDay = lastDay;
    S.held = held;
    X._desertWords.clear();
    const up = X.revenantFester({ name: 'Ross' }, { now, rolls: Math.random }).map((r) => r.id);
    return [up, X._state.list, X._state.lastDay, [...X._desertWords.entries()]];
  };
  add('fester', runDays, [[loyal.slice(0, 4), null, 1440 * 3, false], [loyal, 2, 1440 * 9 + 5, false], [loyal, 0, 1440 * 30, false], [loyal.slice(0, 8), 1, 1440 * 4, true],
    [loyal.slice(0, 6), 3, 1440 * 12, false], [loyal.slice(0, 2), -1, -5, false]]);
  add('betrays', (list, id, now, held) => {
    X._state.list = list;
    S.held = held;
    const r = X.revenantById(id);
    const out = r ? X.revenantBetrays(null, r, { now, rolls: Math.random })?.id ?? null : null;
    return [out, X._state.list];
  }, loyal.filter((r) => r.sworn).slice(0, 3).map((r, i) => [loyal.slice(0, 10), r.id, 3000 + i, i === 2]));
  add('omen_take', (list, now, night) => {
    X._state.list = list;
    X._state.lastDay = null;
    S.night = night;
    S.held = false;
    const ev = X.takeRevenantNotice({ name: 'Ross', health: 5 }, { now, rolls: Math.random });
    return [ev?.kind ?? null, ev?.id ?? null, X._state.list];
  }, [[loyal, 1440 * 2, true], [loyal.map((r) => ({ ...r, notice: null })), 1440 * 2, false], [loyal.map((r) => ({ ...r, notice: null, learned: ['nightStalker'] })), 9000, false]]);

  // A foe's deeds: a revenant born, ranked, wounded, scarred, taught and housed, on a stubbed copy of revenant.js.
  Object.assign(S, {
    takeFeud: (e) => e._ledger ?? null, playerDoor: () => ({ lairHere: () => S.here ?? null }), computeEntityMods: () => {}, bodyStood: () => {},
    foeSeed: (rec) => rec.seed ?? 7, bodyRaceOf: (rec) => rec.race ?? 'Nord',
  });
  const Y = await opened('revenant.js', ['_state', '_newWounds', '_lastSlew'],
    ['ensureMirror', 'persist', 'revenantStale', 'revenantOn', 'revenantHeld', 'nowMinutes', 'mendRevenantLairs', 'appStorage', 'registerModSaveData',
      'takeFeud', 'playerDoor', 'computeEntityMods', 'bodyStood', 'foeSeed', 'bodyRaceOf']);
  const here = { px: 1205, py: 640, dungeons: [{ px: 1210, py: 645, name: 'Far Den', region: 61 }, { px: 1100, py: 600, name: 'Old Hole', region: 60 }] };
  const ledgers = [null, { dmg: { blade: 30, fire: 5 }, last: 'blade', staggers: 2 }, { dmg: { axe: 10 }, last: 'axe', night: true }, { dmg: { arrow: 9, silver: 1 }, silver: 5, last: 'arrow' }];
  const foe = (i) => ({ unquiet: true, eliteFoe: i % 2 === 0, champion: i % 3 ? null : 'savage', level: 3 + i, mobileType: [7, 128, 9, 24][i % 4], _voiceId: `fv${i % 5}`, career: i % 4 ? null : { found: ['fire'] } });
  const deeds = ['slew', 'fled', 'slew', 'felled', 'routed', 'fled', 'slew', 'fled'];
  add('deed_run', (list, steps, withHere) => {
    Y._state.list = list;
    Y._newWounds.clear();
    Y.forgetLastSlew();
    S.held = false;
    S.here = withHere ? here : null;
    const real = Date.now;
    Date.now = () => 5000;
    const out = [];
    try {
      for (const [e, deedName, o] of steps) {
        const r = Y.revenantDeed({ name: 'Ross Bold' }, e, deedName, { ...o, rolls: Math.random });
        out.push([r?.id ?? null, e.revenant ?? null]);
      }
    } finally {
      Date.now = real;
    }
    return [out, Y._state.list, [...Y._newWounds.entries()], Y._lastSlew];
  }, Array.from({ length: 8 }, (_, k) => {
    const steps = [];
    let stamp = null;
    for (let j = 0; j < 7; j++) {
      const e = foe((k + j) % 5);
      if (j > 0 && stamp && j % 3) e.revenant = stamp;
      e._ledger = ledgers[(k + j) % 4];
      e._stale = k === 7 && j === 2;
      const o = { mobileType: j === 6 && k === 1 ? 'x' : e.mobileType, gender: ['male', 'female'][j % 2], rec: j % 3 === 0 ? { seed: 11 + j, race: 'Breton', questMarker: k === 6 && j === 3 } : null,
        archive: j % 4 === 0 ? 400 : null, now: 1000 + 1440 * j, ally: j % 2 ? 'Ann' : null, unbroken: j % 2 === 1, slip: k % 3 === 0 };
      steps.push([e, deeds[(k + j) % deeds.length], o]);
      stamp = { id: `fv${(k + j) % 5}` };
    }
    return [k % 2 ? base.slice(0, 1).map((r) => ({ ...r, sworn: false, defeated: false })) : [], steps, k % 2 === 0];
  }));
  await swornCases({ add, T, E });
}
