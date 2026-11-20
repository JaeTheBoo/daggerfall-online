// The revenant fixture's arts, fate and retinue cases: `revenantArts.js`, `revenantFate.js` and
// `revenantCompanions.js` each opened with what they read from the rest of the game stubbed - the list is a stubbed
// copy of `revenant.js` whose `_state` each case sets, the clocks and the scene's answers are `__tailStub`'s.
import { opened } from './revenant.hook.mjs';

const S = globalThis.__tailStub;

const LIST_STUBS = ['ensureMirror', 'persist', 'revenantStale', 'revenantOn', 'revenantHeld', 'nowMinutes', 'mendRevenantLairs', 'appStorage',
  'registerModSaveData', 'revenantMayTake', 'itemValueOf', 'isGoldPieces', 'takenName', 'playerLowSince', 'harmFightSince'];

const comp = (o = {}) => ({
  state: 'with', health: null, maxHealth: null, until: null, items: [], loyalty: 50, rested: false, sentDay: null, gear: {},
  errand: null, worn: false, paid: [], xp: 0, stars: ['oath'], lossCarry: 0, ...o,
});
const rec = (i, o = {}) => ({
  id: `sw${i}`, rev: 1, given: `Ka${i}`, name: `Ka${i} the Grim`, mobileType: [7, 128, 9, 24, 141, 12][i % 6], gender: ['male', 'female'][i % 2],
  personality: ['brutal', 'cold', 'witty', 'craven'][i % 4], rank: 1 + (i % 5), born: i, kills: 1, history: [], took: [], ...o,
});
const SKY = ['oath', 'g_pow1', 'g_pow2', 'g_focus', 'g_wake', 'g_hst1', 'g_hst2', 'g_rite', 'r_loy1', 'r_rest1', 'r_bound', 'b_hp1'];
const slim = (list) => list.map((r) => ({ id: r.id, rev: r.rev, sworn: r.sworn, defeated: r.defeated, rank: r.rank, companion: r.companion, history: r.history }));

export async function swornCases({ add, T, E }) {
  const Z = await opened('revenant.js', ['_state', '_newWounds'], LIST_STUBS);
  S.revenantOn = () => true;

  // ── a town's news, and the rout ──
  Object.assign(S, { playerLowSince: () => S.low === true, harmFightSince: () => 0 });
  const lairRec = (i, o = {}) => rec(i, {
    id: `ru${i}`, scars: i % 2 ? [{ k: 'blade' }] : [], weak: [null, 'fire', 'silver', 'blade'][i % 4], weakKnown: i % 3, dread: i === 5,
    lair: { px: [2500, 2510, 900, 3100, 2502, 40][i % 6], py: [1400, 1401, 300, 2000, 1400, 9][i % 6], name: `Den ${i}`, region: [61, 61, 17, 70, 60, 3][i % 6] }, ...o,
  });
  const rumorList = [...Array.from({ length: 6 }, (_, i) => lairRec(i)), lairRec(6, { sworn: true }), lairRec(7, { defeated: true }), lairRec(8, { lair: null })]
    .map(({ history, took, kills, born, gender, ...r }) => r);
  add('rumor_run', (list, here, session, held) => {
    Z._state.list = list;
    S.held = held;
    const words = Z.revenantRumor(here, session, { rolls: Math.random });
    return [words, session?.numAnswersGivenTellMeAboutOrRumors ?? null, list.map((r) => [r.rev, r.weakKnown ?? null, r.lairKnown ?? null])];
  }, [
    [{ px: 2500, py: 1400, region: 61 }, {}], [{ px: 2505, py: 1405, region: -1 }, { numAnswersGivenTellMeAboutOrRumors: 0 }], [{ px: 2500, py: 1400, region: 61 }, { numAnswersGivenTellMeAboutOrRumors: 1 }],
    [{ px: 2500, py: 1400, region: 61 }, { numAnswersGivenTellMeAboutOrRumors: 3, isSpyMaster: true }], [{ px: 4000, py: 3000, region: 70 }, {}], [{ px: 1.5, py: 3, region: 2 }, {}],
    [{ px: 905, py: 300, region: 17 }, {}], [{ px: 3100, py: 2000 }, {}], [null, {}], [{ px: 2500, py: 1400, region: 61 }, null],
  ].flatMap(([here, session], k) => Array.from({ length: k < 2 ? 2 : 1 }, (_, j) => [rumorList.slice(0, k % 2 ? 9 : 6), here, session, k === 3 && j === 0])));
  const routFoe = (i) => ({
    entity: { health: [5, 0, 9][i % 3], unquiet: true, mobileType: 7, level: 3, eliteFoe: i % 2 === 0 }, dead: i === 7, _routed: i === 8, fleeing: i === 9, leaving: i === 10 ? {} : null,
    ai: { isHostile: i !== 4, detected: i !== 5, targetIsLocalPlayer: i === 6 ? false : true }, mobileType: 7,
  });
  add('routable', (f, low, list) => { Z._state.list = list; S.low = low; S.held = false; return Z.revenantRoutable(f, { now: 1 }); },
    Array.from({ length: 12 }, (_, i) => [routFoe(i), i % 4 !== 3, i === 11 ? rumorList : []]));

  // ── arts ──
  Object.assign(S, { tacticsNow: () => S.tnow ?? 0, tacticsSwitchOn: () => S.tacticsOn === true, healMine: (_me, n) => { S.healed += n; } });
  const A = await opened('revenantArts.js', [], ['tacticsNow', 'tacticsSwitchOn', 'healMine']);
  const KINDS = [7, 128, 9, 24, 141, 12, 0, 4, 31, 999, 1.5, -1];
  const IDS = ['a1', 'rv-7f3c', 'sw0', 'sw1', 'sw2', 'Ωmega', 'rv-🐉', 'sw9', 'k', ''];
  add('draw_art', A.drawArt, IDS.flatMap((id, i) => [[id, KINDS[i % KINDS.length]], [id, KINDS[(i + 5) % KINDS.length]], [id, 'x']]));
  add('taught_art', A.taughtArt, IDS.map((id, i) => [id, KINDS[(i + 3) % KINDS.length]]));
  const artRecs = Array.from({ length: 10 }, (_, i) => rec(i, {
    id: `art${i}`, sworn: i % 3 !== 2, rank: [0, 1, 2, 5, 7][i % 5],
    companion: i % 4 ? comp({ xp: [0, 900, 99999][i % 3], stars: i % 2 ? SKY : ['oath', 'g_hst1'] }) : null,
  }));
  add('art_of', A.artOf, [[null], ...artRecs.map((r) => [r])]);
  add('sworn_art_numbers', A.swornArtNumbers, [[null], ...artRecs.map((r) => [r])]);
  add('art_magnitude', A.artMagnitude, [[1, 1], [0, 0.6], [12.7, 1.5], [-3, 2], [40, 0.8]]);
  add('art_spell', A.artSpell, [['Siphon', 4, 3, 1], [null, 1, 0, 0.6], ['Nova', 2, 12.7, 1.2], ['X', 'y', 30, 1.5]]);
  add('art_words', (r, sworn, on) => { S.tacticsOn = on; return A.artWords(r, sworn == null ? undefined : { sworn }); },
    artRecs.map((r, i) => [r, [null, true, false][i % 3], i % 2 === 0]));
  add('ward_edge', A.wardEdge, [[null], [{}], [{ weak: 'axe', taken: { blade: 0.5, fire: 0.9 } }], [{ taken: { arrow: 0.8, h2h: '0.3' }, x: 1 }], [{ weak: 'blade' }]]);
  add('shield_bundle', A.shieldBundle, [[9, 6], [0, 0]]);
  add('might_bundle', A.mightBundle, [[4, 6]]);
  // A sworn one's art over a fight: each step is a frame of `swornArtStep` or a hurt for `swornMendStep`.
  const foe = (x, o = {}) => ({ dead: false, entity: { health: 10, team: null }, ai: { feet: [x, 0, 0], isHostile: true }, ...o });
  // One sworn record for each art (drawn on its id, so the ids are searched for one of each).
  const arts = [];
  for (let i = 0; arts.length < 6 && i < 4000; i++) {
    const r = rec(i, { id: `ar${i}`, sworn: true, rank: 1 + (i % 5), companion: comp({ xp: 3000, stars: i % 2 ? SKY : ['oath'] }) });
    const a = A.artOf(r);
    if (a && !arts.some((x) => A.artOf(x) === a)) arts.push(r);
  }
  const FOES = [foe(3), foe(9, { ai: { feet: [1, 9, 1], isHostile: true } }), foe(4, { entity: { health: 5, team: 'PlayerAlly' } }), foe(30), foe(2, { dead: true }), foe(1, { ai: { feet: [1, 0, 1], isHostile: false } })];
  add('sworn_art_run', (rs, foes0, frames) => {
    A._resetArtsForTests();
    const out = [];
    for (const fr of frames) {
      S.tnow = fr.now;
      S.healed = 0;
      if (fr.mend) {
        const said = [];
        const got = A.swornMendStep(fr.mend.entity, fr.mend.after, rs, (id) => fr.mend.standing.includes(id), { say: (l) => said.push(l) });
        out.push([got ? rs.indexOf(got) : null, S.healed, said]);
        continue;
      }
      const foes = foes0.map((f) => structuredClone(f));
      const body = { entity: { health: fr.hp }, dead: false, _knockedOut: fr.ko === true, ai: { feet: [0, 0, 0], target: null } };
      if (fr.self) foes.push(body);
      body.ai.target = fr.target == null ? null : fr.target === -1 ? foe(2) : foes[fr.target];
      let cast = null;
      const hurt = [];
      const said = [];
      const door = fr.noDoor ? null : {
        castOnPlayer: (b) => { cast = b; }, foes: () => foes, player: () => ({ level: fr.level }), clear: (_a, b) => b[1] !== 9,
        hurtFoe: (x, n) => hurt.push([foes.indexOf(x), n]),
      };
      const art = A.swornArtStep(body, rs[fr.who], door, { say: (l) => said.push(l) });
      out.push([art, cast && cast.effects[0].magnitudeBaseLow, hurt, S.healed, said]);
    }
    return out;
  }, [0, 2, 3].map((k) => {
    const frames = [];
    for (let j = 0; j < 16; j++) {
      const now = 1 + j * [4, 7, 30, 2][(k + j) % 4];
      if (j % 5 === 4) {
        frames.push({ now, mend: { entity: { isPlayer: true, maxHealth: (j + k) % 3 ? 100 : 0, peer: j === 14 && k === 0 }, after: [10, 30, 0, 20][(j + k) % 4], standing: arts.map((x) => x.id).slice(k % 2) } });
        continue;
      }
      frames.push({ now, who: (2 * k + Math.floor(j / 3)) % arts.length, hp: j === 6 ? 0 : 20, level: 1 + j, ko: k === 3 && j === 1, noDoor: k === 1 && j === 0, self: k === 2, target: [0, 1, null, -1, 2, 3, 5][(j + k) % 7] });
    }
    return [arts, FOES, frames];
  }));

  // ── fate ──
  Object.assign(S, {
    revenantById: (id) => Z.revenantById(id), revenantYielded: (...a) => Z.revenantYielded(...a), revenantExecuted: (...a) => Z.revenantExecuted(...a),
    revenantSpared: (...a) => Z.revenantSpared(...a), revenantHandBack: (...a) => Z.revenantHandBack(...a), revenantLastStand: (...a) => Z.revenantLastStand(...a),
    revenantEscapeTail: (r) => Z.revenantEscapeTail(r), retinueHasRoom: () => Z.swornRevenants().length < 6, swornPlace: () => (S.used < 4 ? 'with' : 'away'),
    companionsWithYou: () => S.used, setRetinuePlayer: () => {}, holdSworn: () => {}, swornWitness: () => {}, clearPlayerHarm: () => {}, noteAct: () => {},
    revenantTrophy: (...a) => T.revenantTrophy(...a),
  });
  const F = await opened('revenantFate.js', [], ['revenantById', 'revenantOn', 'revenantYielded', 'revenantExecuted', 'revenantSpared', 'revenantHandBack',
    'revenantLastStand', 'revenantEscapeTail', 'retinueHasRoom', 'swornPlace', 'companionsWithYou', 'setRetinuePlayer', 'holdSworn', 'swornWitness',
    'clearPlayerHarm', 'noteAct', 'revenantTrophy', 'takenName']);
  add('owners_whole_kill', (w, fromPlayer, peer) => F.ownersWholeKill(w, { fromPlayer, peer }), [[true, true, false], [true, true, true], [false, true, false], [true, false, false]]);
  add('fate_held', F.fateHeld, [[null], [{}], [{ yielded: { at: 1 } }], [{ leaving: {} }], [{ sparing: 0 }]]);
  add('fate_dissolve', F.fateDissolve, [
    [{}, 0], [{ executing: { at: 0 } }, 400], [{ executing: { at: 0 } }, 900], [{ executing: { at: 0 } }, 9000], [{ sparing: { at: 0 } }, 100],
    [{ sparing: { at: 0 } }, 500], [{ portalFx: { dir: 'in', at: 0, delay: 100, ms: 500 } }, 50], [{ portalFx: { dir: 'in', at: 0, delay: 100, ms: 500 } }, 400],
    [{ portalFx: { dir: 'in', at: 0, delay: 100, ms: 500 } }, 900], [{ portalFx: { dir: 'out', at: 0, delay: 120, ms: 720, tint: [1, 0.42, 0.1] } }, 500],
    [{ portalFx: { dir: 'out', at: 0, delay: 120, ms: 720 } }, 50],
  ]);
  const fateList = (k) => [
    rec(0, { rank: 2 + (k % 3), dread: k === 3, took: k % 2 ? [{ name: 'Iron Dagger', templateIndex: 113, value: 5 }] : [], trait: k % 2 ? 'savage' : null, elite: k === 1 }),
    rec(1, { rank: 4, defeated: k === 4 }),
    ...Array.from({ length: k === 5 ? 6 : 1 }, (_, j) => rec(10 + j, { sworn: true, companion: comp() })),
  ];
  const OPS = [
    [['may'], ['due'], ['stand', 1000, 3, true], ['roar', 1500], ['roar', 2300], ['will'], ['yield', 3000, 4], ['ystep', [0, 0, 0], 500], ['model', 2], ['exec', 4000],
      ['xstep', 4300], ['xstep', 4500], ['xstep', 5600], ['xstep', 5700], ['finish']],
    [['may'], ['stand', 10, 1, null], ['stand', 20, 2, false], ['roar', 9999], ['yield', 30, 1], ['ystep', [70, 0, 0], 10], ['model', 4], ['spare', 50, 1], ['spareDone', 900], ['spareDone', 951], ['may']],
    [['due'], ['tear', 77], ['dissolve', 300], ['will'], ['yield', 80, 2], ['ystep', null, 95000], ['slip'], ['model', 9]],
    [['stand', 5, 0, null], ['due'], ['stand', 6, 0, null], ['due'], ['yield', 7, 3], ['spare', 8, 7]],
    [['may'], ['due'], ['will'], ['yield', 1, 1], ['model', 1], ['exec', 2], ['finish']],
    [['yield', 1, 2], ['model', 0], ['spare', 3, 0], ['finish']],
  ];
  add('fate_run', (list, f, ops) => {
    Z._state.list = list;
    Z._newWounds.clear();
    S.now = 500;
    S.held = false;
    const player = { name: 'Ross', level: 5, items: [] };
    const got = [];
    const out = { push: (v) => got.push(structuredClone(v ?? null)) };
    for (const [op, x, y, z] of ops) {
      if (op === 'may') out.push(F.revenantMayYield(f));
      else if (op === 'due') out.push(F.revenantLastStandDue(f));
      else if (op === 'stand') out.push(F.beginLastStand(player, f, { now: x, clock: y, roar: z == null ? null : () => z }));
      else if (op === 'roar') out.push(F.roarStep(f, x));
      else if (op === 'will') out.push(F.revenantWillHolds(f));
      else if (op === 'tear') out.push(F.beginTearAway(f, undefined, { now: x }) ?? null);
      else if (op === 'yield') { player.level = y; out.push(F.beginYield(player, f, { now: x })); }
      else if (op === 'ystep') out.push(F.yieldStep(f, x, y));
      else if (op === 'slip') out.push(F.slipEvent(player, Z.revenantById(f.entity.revenant.id) ?? list[0], { archive: f.archive ?? null }));
      else if (op === 'model') { S.used = x; const m = F.fateModel(player, f, {}); if (m) { delete m.choose; delete m.live; } out.push(m); }
      else if (op === 'exec') out.push(F.beginExecution(player, f, { now: x }));
      else if (op === 'xstep') out.push(F.executionStep(f, x));
      else if (op === 'finish') out.push(F.finishExecution(player, f));
      else if (op === 'spare') { S.used = y; const s = F.beginSpare(player, f, { now: x }); out.push(s ? [s.r.id, s.state, s.event, player.items.splice(0)] : null); }
      else if (op === 'spareDone') out.push(F.spareDone(f, x));
      else if (op === 'dissolve') out.push(F.fateDissolve(f, x));
    }
    return [got, f, slim(Z._state.list)];
  }, OPS.map((ops, k) => {
    const list = fateList(k);
    const r = list[0];
    // the body carries what it took: the very objects its record lists, as the hand-back finds them
    const f = {
      entity: { revenant: { id: k === 4 ? 'sw1' : r.id, name: r.name }, health: 0, maxHealth: [40, 0, 90][k % 3], damageScale: k % 2 ? 1.5 : null, stats: k === 2 ? null : { speed: 30 },
        items: [{ name: 'Rag', templateIndex: 130, value: 1 }, ...r.took], _tookCarried: k === 0,
        _feud: k === 2 ? { dmg: { blade: 9 }, last: 'blade', weakHit: true } : null },
      ai: k === 3 ? null : { feet: [1, 0, 1], fleeLeft: 3, target: {}, velX: 1, velZ: 1 }, archive: k % 2 ? 402 : null, mobileType: r.mobileType,
      fleeing: true, _craft: k === 1 ? { kind: 'smoke', bundle: 'b9' } : null, portalFx: k === 1 ? { dir: 'out', at: 0, delay: 0, ms: 1 } : null,
      companion: k === 4 ? 0 : null,
    };
    if (k === 1) f.entity.activeEffects = [{ bundleId: 'b9' }, { bundleId: 'x' }];
    return [list, f, ops];
  }));

  // ── the retinue ──
  Object.assign(S, {
    revenantRecord: (_p, id) => Z.revenantById(id), swornRevenants: () => Z.swornRevenants(), revenantCompanionUpdate: (...a) => Z.revenantCompanionUpdate(...a),
    revenantBetrays: (p, r) => Z.revenantBetrays(p, r), setSwornLeftListener: () => {}, registerCompanionCount: () => {}, registerPlayerHurtListener: () => {},
    wildHere: () => S.wild === true, zoneWord: () => 'Only one walks with you here.', wildStoreRefusal: () => S.storeNo ?? null,
    ownMinutes: () => S.own, raisedMinutes: () => S.raised, sharedClockOn: () => S.shared === true, errandBook: () => {}, errandCall: () => {},
    errandHaulNow: () => S.haul, deliverHaul: () => {}, addItem: () => {}, addGoldPieces: () => {}, equipTableOf: () => S.worn ?? [], applySwornGear: () => {},
    popupMessage: (l) => S.said.push(['pop', l]), revenantSay: (ev) => S.said.push(['card', ev]), errandHaulWords: (h) => E.errandHaulWords(h),
  });
  const C = await opened('revenantCompanions.js', ['_wonLevel', '_errandClock'], ['revenantRecord', 'swornRevenants', 'revenantCompanionUpdate', 'revenantBetrays',
    'setSwornLeftListener', 'registerCompanionCount', 'registerPlayerHurtListener', 'wildHere', 'zoneWord', 'wildStoreRefusal', 'ownMinutes', 'raisedMinutes',
    'sharedClockOn', 'errandBook', 'errandCall', 'errandHaulNow', 'deliverHaul', 'addItem', 'addGoldPieces', 'equipTableOf', 'applySwornGear', 'popupMessage',
    'revenantSay', 'companionsWithYou', 'errandHaulWords']);
  const sword = { group: 'Weapons', templateIndex: 120, value: 50, name: 'Longsword', material: 2 };
  const shield = { group: 'Armor', templateIndex: 109, value: 20, name: 'Kite Shield', material: 2 };
  const retList = (k) => Array.from({ length: 6 }, (_, i) => rec(i, {
    sworn: i < 5, rank: 1 + ((i + k) % 5), swornAt: 10 * (5 - i),
    companion: i < 5 ? comp({
      state: ['with', 'away', 'resting', 'errand', 'with'][(i + k) % 5], loyalty: [95, 15, 50, 5, 70][(i + k) % 5], until: 3000 + i, sentDay: k % 2 ? 2 : null,
      rested: (i + k) % 5 === 1, worn: (i + k) % 5 === 2 && k % 2 === 0, xp: [0, 400, 3000][i % 3], stars: i % 2 ? SKY : ['oath'], paid: k === 2 ? [700] : [],
      errand: (i + k) % 5 === 3 ? { place: 'Hammerfell', venture: 'plunder', seed: 700, at: 100, until: 2000 + i * 100, days: 2, sky: { road: 0.1 } } : null,
      gear: i === 0 ? { weapon: sword, shield } : {}, items: i === 1 ? [{ name: 'Rag', templateIndex: 130, value: 1 }] : [], maxHealth: i === 4 ? 60 : null, health: i === 4 ? 30 : null,
    }) : null,
  }));
  const haul = (won) => ({ won, gold: won ? 40 : 3, units: won ? [['iron', 2]] : [], items: [] });
  const ROPS = [
    [['retinue'], ['call', 'sw1', 3500], ['call', 'sw2', 2000], ['call', 'sw2', 3010], ['send', 'sw0', 3000, true], ['send', 'sw1', 3001, true], ['send', 'sw1', 3002, true],
      ['knock', 'sw4', 3100], ['rest', 'sw4', 3100], ['wake', 3700, 3700, 0, false, NaN, true], ['call', 'sw4', 3700], ['won', 'sw4', 20], ['release', 'sw1', 3800]],
    [['errandNo', 'sw0', 100], ['errand', 'sw0', 'Hammerfell', 'plunder', 100, 99, NaN], ['errandNo', 'sw4', 100], ['errand', 'sw4', 'nope', 'plunder', 100, 1, NaN],
      ['abroad', 'sw0', 120], ['charge', 200, 200, 0, false, NaN], ['charge', 400, 420, 60, false, NaN], ['charge', 500, 500, 60, true, 9000],
      ['back', 'sw0', 3000, true], ['back', 'sw0', 3000, false], ['recall', 'sw2', 400], ['take', 'sw0', 'weapon'], ['take', 'sw2', 'helm']],
    [['wake', 2500, 2500, 0, false, NaN, true], ['wake', 9000, 9000, 0, false, NaN, false], ['witness', 7, ['sw0', 'sw4', 'sw1']], ['devoted', ['sw4']], ['devoted', ['sw0', 'sw1', 'sw4']],
      ['betray', { isPlayer: true, maxHealth: 100 }, 10, ['sw0', 'sw1', 'sw2', 'sw3', 'sw4']], ['hurt', 'sw4', 20, 60], ['hurt', 'sw4', 0, 0]],
    [['stars', 'sw1', SKY], ['stars', 'sw3', ['oath']], ['stars', 'sw0', ['oath', 'b_hp1', 'b_hp2', 'b_iron']], ['give', 'sw0', 'sword', false, true], ['give', 'sw4', 'sword', true, true],
      ['give', 'sw4', 'sword', false, false], ['give', 'sw4', 'shield', false, true], ['give', 'sw1', 'sword', false, true], ['call', 'sw3', 100], ['release', 'sw2', 100]],
    [['call', 'sw0', 10], ['call', 'sw3', 10], ['retinue'], ['errand', 'sw3', 'Hammerfell', 'forage', 10, 5, NaN], ['won', 'sw5', 1], ['betray', { isPlayer: true, maxHealth: 0 }, 0.5, ['sw0', 'sw3']]],
  ];
  add('retinue_run', (list, ops, wild, used, shared) => {
    Z._state.list = list;
    C._resetRetinueForTests();
    C.forgetSwornMember();
    C.setRetinuePlayer({ name: 'Ross', level: 6, items: [] });
    Object.assign(S, { wild, used, shared, said: [], now: 0, own: 0, raised: 0, held: false, worn: [] });
    const got = [];
    const out = { push: (v) => got.push(structuredClone(v ?? null)) };
    for (const [op, x, y, z, w, v, u] of ops) {
      S.now = typeof y === 'number' ? y : S.now;
      if (op === 'retinue') out.push(C.retinue().map((r) => r.id));
      else if (op === 'call') out.push(C.callRevenant(x, y));
      else if (op === 'send') out.push(C.sendRevenantAway(x, { now: y, byYou: z }));
      else if (op === 'release') out.push(C.releaseRevenant(x)?.id ?? null);
      else if (op === 'knock') out.push(C.revenantParty().knock('rv', x, y));
      else if (op === 'rest') out.push(C.restUntil(Z.revenantById(x), y));
      else if (op === 'hurt') { C.revenantParty().hurt('rv', x, y, z); out.push(Z.revenantById(x).companion); }
      else if (op === 'won') { C._wonLevel.set(x, y); out.push(C.swornFightWon(x)?.id ?? null); }
      else if (op === 'errandNo') out.push(C.errandRefusal(Z.revenantById(x), y));
      else if (op === 'errand') { S.own = w; S.raised = 0; out.push(C.sendOnErrand(x, y, z, { now: w, seed: v, world: u })); }
      else if (op === 'abroad') out.push(C.abroadWords(Z.revenantById(x), y));
      else if (op === 'charge') { C.chargeErrands(x, { own: y, raised: z, online: w, world: v }); out.push(Z.swornRevenants().map((r) => r.companion.errand)); }
      else if (op === 'back') { S.haul = haul(z); out.push(C.returnFromErrand(x, y)); }
      else if (op === 'recall') out.push(C.recallFromErrand(x, y));
      else if (op === 'wake') { S.haul = haul(u); S.own = y; S.raised = z; S.shared = w; C.revenantParty().wake(x); out.push(null); }
      else if (op === 'witness') { C.setRetinueBodies((id) => (y.includes(id) ? { health: 5 } : null)); out.push(C.swornWitness(x).map((r) => r.id)); }
      else if (op === 'devoted') { C.setRetinueBodies((id) => (x.includes(id) ? { health: 5 } : null)); out.push(C.devotedWithYou()?.id ?? null); }
      else if (op === 'betray') { C.setRetinueBodies((id) => (z.includes(id) ? { health: 5 } : null)); out.push(C.betrayalStep(x, y)?.id ?? null); }
      else if (op === 'stars') out.push(C.setSwornStars(x, y));
      else if (op === 'give') { S.worn = z ? [y === 'sword' ? sword : shield] : []; const it = y === 'sword' ? sword : shield; const p = { name: 'Ross', level: 6, items: w ? [it] : [] }; C.setRetinuePlayer(p); out.push(C.giveSwornGear(x, it)); }
      else if (op === 'take') out.push(C.takeSwornGear(x, y));
    }
    return [got, S.said, slim(Z._state.list)];
  }, ROPS.map((ops, k) => [retList(k), ops, k === 4, [1, 4, 2, 0, 3][k], k === 1]));
}
