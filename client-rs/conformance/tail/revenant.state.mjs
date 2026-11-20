// The revenant fixture's cases that read the JS's network, storage, clocks or module state: a copy of each module
// is opened with those calls stubbed (`revenant.hook.mjs`), so the JS runs the same rules on known inputs.
import { opened } from './revenant.hook.mjs';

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
    revenantHeld: () => false,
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
  void pick;
}
