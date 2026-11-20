// The revenant fixture's later parts: stars, sheet, gear, the unquiet, the trophy, errands, records and their cards.
import { src } from './enc.mjs';
import { opened } from './revenant.hook.mjs';
import { stateCases } from './revenant.state.mjs';

export async function more({ add, pick, R, recs, ids, KINDS, weapons, dungeons, fields }) {
  const S = await import(src('systems/revenant/revenantStars.js'));
  const H = await import(src('systems/revenant/revenantSheet.js'));
  const G = await import(src('systems/revenant/revenantGear.js'));
  const U = await import(src('systems/revenant/revenantUnquiet.js'));
  const T = await import(src('systems/revenant/revenantTrophy.js'));
  const E = await import(src('systems/revenant/revenantErrands.js'));
  const L = await import(src('systems/revenant/errandList.js'));
  const V = await import(src('systems/revenant/revenant.js'));
  const F = await import(src('systems/revenant/revenantFeud.js'));
  const rv = await opened('revenant.js', ['sanitize', 'revenantStamp', 'allyName', 'firstWord', 'fill', 'joinName', 'risenFor', 'paidOf',
    'sanitizeCompanion', 'sanitizeDay', 'voiceParts', 'capFirst']);
  const ec = await opened('revenantErrands.js', ['goodsTier']);

  // Stars.
  const STAR_IDS = S.RVN_STARS.map((s) => s.id);
  add('xp_won', S.rvnXpWon, [0, 1, 5, 12.5, 30, -2, NaN].map((x) => [x]));
  add('xp_errand', (days, danger, won, road) => S.rvnXpErrand({ days, danger }, won, road),
    [[1, 1, true, 0], [3, 2, false, 0.25], [null, 2, true, 0], [2, 'x', true, 0.5], [5, 3, true, 1]]);
  add('xp_for_level', S.rvnXpForLevel, [0, 1, 2, 5, 10, 20, 2.5].map((x) => [x]));
  add('xp_most', () => S.RVN_XP_MOST, [[]]);
  add('xp_of', S.rvnXpOf, [0, 10, 99.9, -5, 'x', '120', null, 1e12].map((x) => [x]));
  add('level_of', S.rvnLevelOf, [0, 74, 75, 300, 5000, 1e9, -1].map((x) => [x]));
  add('star_points', S.rvnStarPoints, [[1, 1], [5, 2], [20, 5], [0, 0], [10, 7]]);
  const comp = () => ({
    xp: pick([0, 80, 900, 4000, 'x', 1e9]),
    stars: pick([undefined, ['oath'], STAR_IDS.slice(0, 5), STAR_IDS.slice(3, 9), ['x', 'oath']]),
  });
  const swornRecs = recs.map((r, i) => (r && i % 3 ? JSON.parse(JSON.stringify({ ...r, companion: comp() })) : r));
  add('stars_of', S.rvnStarsOf, swornRecs.map((r) => [r]));
  add('star_most', (k) => S.RVN_STAR_MOST[k], S.RVN_STAR_STATS.map((k) => [k]));
  add('star_least', (k) => S.RVN_STAR_LEAST[k], S.RVN_STAR_STATS.map((k) => [k]));
  add('star_of', S.rvnStarOf, [...STAR_IDS, 'x'].map((s) => [s]));
  add('star_edges', () => S.RVN_STAR_EDGES, [[]]);
  add('neighbours_of', S.rvnNeighboursOf, [...STAR_IDS, 'x'].map((s) => [s]));
  const helds = [null, [], ['oath'], STAR_IDS.slice(0, 6), STAR_IDS.slice(4, 12), [...STAR_IDS].reverse(), ['x', 7, STAR_IDS[3]]];
  add('held_stars', S.rvnHeldStars, helds.flatMap((h) => [[h, 3], [h, 2.7], [h]]));
  add('takes_back', S.rvnTakesBack, helds.flatMap((h) => STAR_IDS.slice(0, 8).map((id) => [h, id])));
  add('way_to', S.rvnWayTo, helds.flatMap((h) => [...STAR_IDS.filter((_, i) => i % 3 === 0), 'x'].map((id) => [h, id])));
  add('star_stats', S.rvnStarStats, helds.map((h) => [h]));
  add('stats_of', S.rvnStatsOf, swornRecs.map((r) => [r]));
  add('stat_scale', (held, k) => S.rvnStatScale(S.rvnStarStats(held), k), helds.flatMap((h) => S.RVN_STAR_STATS.map((k) => [h, k])));
  add('awakened', S.rvnAwakened, swornRecs.map((r) => [r]));
  add('loyalty_move', (r, d) => {
    const c = r?.companion ? { ...r.companion, lossCarry: 0.3 } : null;
    const whole = S.rvnLoyaltyMove(r, d, c);
    return [whole, c && d < 0 ? c.lossCarry : null];
  }, swornRecs.slice(0, 24).map((r, i) => [r, [-8, 3, -1, -10.5][i % 4]]));
  add('rest_minutes', S.rvnRestMinutes, swornRecs.slice(0, 20).map((r, i) => [r, [60, 240, 0, 17][i % 4]]));
  add('errand_sky', S.rvnErrandSky, swornRecs.map((r) => [r]));
  add('errand_sky_of', S.rvnErrandSkyOf, [null, 'x', {}, { odds: 0.1, haul: 9, road: -1, bold: true }, { odds: 'x', bold: 1 }].map((v) => [v]));

  // The sheet: a record's terms, its stamp, the body it wears, the `rv` ask and the rules the game serves on it.
  const full = recs.map((r) => (r ? {
    ...r,
    wounds: pick([[], ['bled'], ['cracked', 'burned'], ['lamed', 'x']]),
    wrath: pick([0, 1, 3, 9]),
    name: r.name ?? 'Ka the Grim',
  } : r));
  add('stand_terms', H.standTerms, full.map((r) => [r]));
  add('sheet_stamp', (r) => H.sheetStamp(H.standTerms(r)), full.slice(2).map((r) => [r]));
  add('wear_revenant', (body, r, night, warm) => {
    const e = { ...body, revenant: H.sheetStamp(H.standTerms(r)) };
    H.wearRevenant(e, r, { night, warm });
    return [e.maxHealth, e.health, e.healthMult, e.damageScale, e.stats ? (e.stats.speed ?? null) : 'none', e.revenant.blows];
  }, full.slice(2).map((r, i) => [
    pick([{ maxHealth: 40, health: 40 }, { maxHealth: 0, health: 0, stats: {} }, { maxHealth: 77, health: 3, healthMult: 1.2, damageScale: 1.5, stats: { speed: 10 } }]),
    { ...r, rank: Number.isInteger(r.rank) ? r.rank : 1 }, i % 2 === 0, i % 3 === 0,
  ]));
  const ents = [null, {}, { revenant: { id: 'a' } }, { revenant: { id: 'a' }, revStood: { id: 'a' } }, { revenant: { id: '' } }, { revenant: { id: 'a' }, revStood: { id: 'b' } }];
  const pair = ents.map((e) => [e?.revenant ?? null, e?.revStood ?? null]);
  add('stood_revenant', (rev, stood) => H.stoodRevenant({ revenant: rev, revStood: stood }), pair);
  add('named_revenant', (rev, stood) => H.namedRevenant({ revenant: rev, revStood: stood }), pair);
  add('revenant_level', H.revenantLevel, [[1, 1], [10, 3], [30, 5], [0, 0], [5, 9]]);
  add('stands_most', H.standsMost, [0, 1, 2, 3, 4, 5].flatMap((n) => [[n, false], [n, true]]));
  add('stand_share', H.standShare, [0, 1, 3, 5].flatMap((rank) => [0, 1, 2, 3].flatMap((n) => [[rank, n, false], [rank, n, true]])));
  add('stand_health', H.standHealth, [[100, 3, 1, false], [100, 5, 2, true], [37, 4, 0, false], [0, 3, 1, true], [55.5, 5, 3, false]]);
  const wsets = [null, [], ['bled'], ['bled', 'hexed', 'lamed'], ['x', 'cracked'], [...Object.keys(U.WOUNDS)]];
  add('wound_mask', H.woundMask, wsets.map((w) => [w]));
  add('mask_wounds', H.maskWounds, [0, 1, 7, 511, -1, 'x', 2.5].map((m) => [m]));
  const stoods = full.slice(2, 22).map((r, i) => {
    const stood = i % 3 ? JSON.parse(JSON.stringify(H.standTerms(r))) : null;
    const rev = i % 4 ? { id: r.id, name: r.name } : stood ? { id: stood.id } : null;
    return [rev, stood];
  });
  add('revenant_ask', (rev, stood) => H.revenantAsk({ revenant: rev, revStood: stood }), stoods);
  const asks = [null, {}, { rv: { id: 'a', rk: 3 } }, { rv: { id: 'b', rk: 9, wr: 2, wd: 5, ad: 3, wq: 2, dr: 1 } }, { rv: { id: '', rk: 1 } }, { rv: { id: 'c', nm: 'Ka', rk: 2 } }];
  add('ask_terms', H.askTerms, asks.flatMap((a) => [[a, 7], [a, 128]]));
  add('built_level', H.builtLevel, [[7, 10, null], [128, 10, { rank: 3 }], [128, 10, { rank: 3, named: true }], [133, 1, { rank: 5 }], [7, 4, { rank: 2 }]]);
  globalThis.__tailCap = {};
  let day = false;
  const cap = await import(src('systems/revenant/revenantSheet.js') + '?tail-cap=1');
  cap.serveRevenantRules({ isDay: () => day });
  const C = globalThis.__tailCap;
  const stamps = full.slice(2, 20).map((r) => JSON.parse(JSON.stringify(H.sheetStamp(H.standTerms(r)))));
  const edges = stamps.map((s) => s.edge);
  add('revenant_blow_taken', (rev, isDay, kind, weapon, isPlayer, t) => {
    day = isDay;
    return C.BlowTakenMod({ isPlayer, mobileType: t }, { revenant: rev }, weapon, kind ? { kind } : null);
  }, [[null, false, null, null, true, 0],
    ...stamps.map((s, i) => [s, i % 2 === 0, [null, 'melee', 'arrow', 'spell'][i % 4], weapons[i % weapons.length], i % 3 === 0, KINDS[i]]),
    [{ edge: { taken: {}, resist: {}, weak: 'daylight' } }, true, null, null, true, 0],
    [{ weak: 'blunt', edge: { taken: {}, resist: {}, weak: 'blunt' } }, false, null, { templateIndex: 125 }, true, 0],
    [{ weak: 'blunt', edge: { taken: {}, resist: {} } }, false, 'melee', { templateIndex: 125 }, true, 0]]);
  add('revenant_fold_resist', (edge) => {
    const m = C.EntityFold({ revenant: { edge } });
    return m && Object.keys(m.resist ?? {}).length ? m.resist : null;
  }, [[null], ...edges.map((e) => [e]), [{ resist: {}, weak: 'fire' }], [{ resist: { fire: 25 }, weak: 'frost' }]]);
  add('silver_double_veto', (edge) => C.SilverDoubleVeto({ revenant: { edge } }), [[null], [{ silverScarred: true }], [{ silverScarred: 1 }], ...edges.slice(0, 4).map((e) => [e])]);

  // Gear.
  add('is_gear_key', G.isGearKey, [...G.GEAR_KEYS, 'x', ''].map((k) => [k]));
  add('gear_label', G.gearLabel, [...G.GEAR_KEYS, 'x'].map((k) => [k]));
  add('metal_name', G.metalName, [-1, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10].map((k) => [k]));
  add('tier_word', G.tierWord, [-1, 0, 1, 2, 3, 4, 5].map((k) => [k]));
  add('armed_kind', G.armedKind, [...KINDS, 'x', null].map((t) => [t]));
  const items = [
    null, 'x', {}, { group: 'Weapons', templateIndex: 113, material: 2 }, { group: 'Weapons', templateIndex: 125, material: 5 }, { group: 'Weapons', templateIndex: 121 },
    { group: 'Weapons', templateIndex: 129 }, { group: 'Armor', templateIndex: 102, material: 0x0203 }, { group: 'Armor', templateIndex: 103, material: 0x0100 },
    { group: 'Armor', templateIndex: 109, material: 0x0200 }, { group: 'Armor', templateIndex: 107 }, { group: 'Weapons', templateIndex: 120, currentCondition: 0, maxCondition: 100 },
    { group: 'Weapons', templateIndex: 118, currentCondition: 40, maxCondition: 100, rarity: 'legendary' }, { group: 'Clothing', templateIndex: 130 },
    { group: 'Armor', templateIndex: 104, material: 0x0206 }, { group: 'Armor', templateIndex: 105, material: 0x0101 },
  ];
  add('melee_weapon', G.meleeWeapon, items.filter((x) => x && typeof x === 'object').map((x) => [x]));
  add('needs_both_hands', G.needsBothHands, items.map((x) => [x]));
  add('gear_key_of', G.gearKeyOf, items.map((x) => [x]));
  add('gear_metal', G.gearMetal, items.map((x) => [x]));
  add('gear_tier', G.gearTier, items.map((x) => [x]));
  add('gear_rank_needed', G.gearRankNeeded, items.map((x) => [x]));
  add('broken_piece', G.brokenPiece, items.map((x) => [x]));
  const gearOf = () => Object.fromEntries(G.GEAR_KEYS.filter(() => R() < 0.4).map((k) => [k, pick(items.slice(3))]));
  const geared = full.slice(2, 26).map((r) => ({ ...r, gear: gearOf() }));
  add('gear_refusal', (r, item, gear, kindName) => G.gearRefusal(r, item, { gear, kindName }),
    geared.map((r, i) => [r, items[i % items.length], i % 2 ? r.gear : null, i % 3 ? 'Orc' : null]));
  add('sanitize_gear', G.sanitizeGear, [null, 'x', {}, ...geared.map((r) => r.gear), { mainHand: 7, x: {} }].map((g) => [g]));
  add('gear_items', G.gearItems, geared.slice(0, 8).map((r) => [r.gear]));
  add('worn_gear', (r) => Object.entries(G.wornGear(r)), geared.map((r) => [r]));
  add('gear_power', G.gearPower, geared.map((r) => [r]));

  // The unquiet.
  const deedsU = ['slew', 'fled', 'escaped', 'routed', 'felled', 'x'];
  add('deed_ranks', (deed, blood, unbroken, tears) => U.deedRanks(deed, blood, { unbroken, tears }),
    deedsU.flatMap((d, i) => [[d, i % 4, i % 2 === 0, i % 3], [d, 3, false, 0]]));
  add('sanitize_blood', U.sanitizeBlood, [0, 2, 9, -1, 2.5, 'x', null].map((x) => [x]));
  add('sanitize_tears', U.sanitizeTears, [0, 2, 9, -1, 2.5, 'x', null].map((x) => [x]));
  add('flee_craft_of', U.fleeCraftOf, [...KINDS, null].map((t) => [t]));
  add('revenant_craft', U.revenantCraft, KINDS.map((t, i) => [t, i % 6]));
  add('craft_pace', U.craftPace, [null, 'smoke', 'blink', 'sink', 'bolt', 'x'].map((c) => [c, 1.25]));
  const runs = [
    ['sink', 50, 1000, [[1100, null, 50], [2000, null, 50], [9000, null, 50]]],
    ['sink', 50, 0, [[100, 0.05, 50], [200, 0.1, 40]]],
    ['blink', 30, 0, [[200, null, 30], [900, null, 30], [1400, null, 30], [3000, null, 30], [9000, null, 30]]],
    ['blink', 30, 0, [[0, 0.5, 30], [0, 0.5, 30], [0, 0.25, 30], [0, 0.5, 20]]],
    ['bolt', 30, 0, [[500, null, 30]]],
  ];
  add('craft_run', (craft, health, now, steps) => {
    const f = { entity: { health } };
    U.beginCraft(f, craft, { now });
    const out = [];
    for (const [t, dt, h] of steps) {
      f.entity.health = h;
      const r = U.craftStep(f, t, dt);
      const { bundle, ...c } = f._craft ?? {};
      out.push([r, f._craft ? c : null, f.portalFx ? { ...f.portalFx } : null]);
    }
    U.endCraft(f);
    out.push([f._craft ?? null, f.portalFx ?? null]);
    return out;
  }, runs);
  add('heals_on', U.healsOn, [[0, 5], [0, 4], [3, 13], [3, 3], [-1, 4], [1.5, 6.5], [2, 12]]);
  add('days_to_heal', U.daysToHeal, [[0, 5, ['bled']], [0, 4, ['bled']], [3, 2, ['x']], [3, 9, []], [1.5, 3, ['bled']], [-1, 2, ['bled']]]);
  add('is_wound', U.isWound, [...Object.keys(U.WOUNDS), 'x'].map((w) => [w]));
  add('wound_of', U.woundOf, ['blade', 'blunt', 'h2h', 'axe', 'arrow', 'fire', 'frost', 'shock', 'poison', 'magic', 'other', null].map((c) => [c]));
  add('with_wound', U.withWound, wsets.flatMap((w) => [[w, 'bled'], [w, 'x'], [w, 'hexed']]));
  add('sanitize_wounds', U.sanitizeWounds, [...wsets, 'x', ['bled', 'bled', 'lamed']].map((w) => [w]));
  add('wound_effects', U.woundEffects, wsets.map((w) => [w]));
  add('wounded_edge', U.woundedEdge, [...edges.slice(0, 6), null].flatMap((e, i) => [[e, wsets[i % wsets.length]], [e, ['cracked', 'burned']]]));
  add('ambition_of', U.ambitionOf, ['brutal', 'cold', 'witty', 'x', null].map((p) => [p]));
  add('mastery_festers_on', U.masteryFestersOn, [[0, 2], [0, 3], [0, 4], [5, 1], [1.5, 5.5]]);
  add('plunder_gold', U.plunderGold, [0, 1, 4, 8, 20, -3, 'x', 2.9].map((x) => [x]));
  add('may_ascend', U.mayAscend, full.map((r, i) => [r, [3, 5][i % 2], i % 3]));
  add('hoard_of', U.hoardOf, [[true, 1], [false, 2.5], [false, -1], [true, 5], [false, NaN]]);
  add('dread_stand_health', U.dreadStandHealth, [[1, 0.4], [2, 0.4], [3, 0.6], [0, 0.5]]);
  const scarSets = [[], [{ k: 'blade', at: 1 }, { k: 'blade', at: 2 }, { k: 'fire', at: 3 }], [{ k: 'routed' }, { k: 'night' }, { k: 'silver' }], [{ k: 'staggered' }, { k: 'back' }, { k: 'back' }]];
  const trainees = full.slice(2).map((r, i) => ({ ...r, personality: pick(['cold', 'arrogant', 'honourable', 'brutal']), scars: pick(scarSets), rank: 1 + (i % 5) }));
  add('train_lesson', U.trainLesson, trainees.map((r) => [r]));
  add('trained_how', U.trainedHow, [...F.ADAPTATIONS, 'x', null].map((a) => [a]));
  add('nearest_lair', U.nearestLair, [[12, 20, dungeons], [1210, 650, dungeons], [1.5, 2, dungeons], [5, 5, []], [5, 5, null],
    [0, 0, [{ px: 3, py: 3, name: 'N'.repeat(90), region: 4.5 }]]]);
  add('trail_warm', U.trailWarm, [[{ trail: 100 }, 50], [{ trail: 100 }, 150], [{ trail: 100, dread: true }, 50], [null, 0], [{ trail: 'x' }, 0]]);
  add('trail_hours', U.trailHours, [[{ trail: 100 }, 50], [{ trail: 2000 }, 0], [{ trail: 100 }, 150], [{ trail: 61 }, 0]]);
  add('sanitize_trail', U.sanitizeTrail, [0, 5.7, -1, 'x', null, 1e10].map((x) => [x]));
  add('craft_words', U.craftWords, ['smoke', 'blink', 'sink', 'bolt', 'x'].map((c) => [c]));
  add('craft_flee_words', U.craftFleeWords, ['smoke', 'blink', 'sink', 'bolt', 'x'].map((c) => [c, 'Ka']));
  add('wound_words', U.woundWords, [...Object.keys(U.WOUNDS), 'x', null].map((w) => [w]));
  add('ambition_words', U.ambitionWords, [...U.AMBITIONS, 'x'].map((a) => [a]));
  add('trained_words', U.trainedWords, [['Ka', 'fire'], ['', '']]);
  add('heal_words', U.healWords, [1, 2, 0, 5].map((d) => [d]));
  add('trail_words', U.trailWords, [['the Hole'], ['']]);
  add('omen_words', U.omenWords, [...U.AMBITIONS, 'x'].map((a) => [a, 'Ka']));
  add('ambition_rumor', U.ambitionRumor, [...U.AMBITIONS, 'x'].map((a) => [a]));

  // The trophy.
  add('kind_weapons', (t) => T.TROPHY_KIND_WEAPONS[t] ?? null, KINDS.map((t) => [t]));
  add('trophy_nouns', (ti) => T.TROPHY_NOUNS[ti] ?? null, [112, 113, 120, 125, 130, 131].map((t) => [t]));
  const carried = [null, [], [{ group: 'Weapons', templateIndex: 113, value: 5 }, { group: 'Weapons', templateIndex: 120, value: 50 }, { group: 'Armor', templateIndex: 102, value: 99 }],
    [{ group: 'Weapons', templateIndex: 131, value: 5 }, { group: 'Weapons', templateIndex: 117.5 }], [{ group: 'Weapons', templateIndex: 121, value: 'x' }, { group: 'Weapons', templateIndex: 122 }]];
  add('carried_weapon_template', (items) => T.carriedWeaponTemplate({ items }), carried.map((c) => [c]));
  add('trophy_template', (r, items) => T.trophyTemplate(r, { items }), full.map((r, i) => [r, carried[i % carried.length]]));
  add('trophy_name', T.trophyName, full.map((r, i) => [r, [113, 120, 129, 102, 131, 117.5][i % 6]]));
  add('trophy_rarity', (rank) => T.trophyRarity(rank, Math.random), [0, 1, 2, 3, 4, 5, 9, -1].flatMap((r) => [[r], [r], [r]]));
  add('trophy_kind_words', T.trophyKindWords,
    [null, {}, { templateIndex: 120, rarity: 'rare' }, { templateIndex: 113 }, { templateIndex: 'x', rarity: 'magic' }, { rarity: '' }].map((x) => [x]));

  // Errands.
  const keys = E.ERRAND_PLACES.map((p) => p.key);
  add('is_venture', E.isVenture, [...E.VENTURE_KEYS, 'x', null].map((v) => [v]));
  add('errand_place', E.errandPlace, [...keys, 'x', null].map((k) => [k]));
  const { errandRoadMinutes } = await import(src('systems/revenant/errandRoad.js'));
  add('errand_road_minutes', errandRoadMinutes, keys.flatMap((k, i) => [[k, null], [k, { road: [0, 0.25, -0.5, 1, 'x'][i % 5] }]]).concat([['x', { road: 0 }]]));
  const errands = full.slice(2, 26).map((r, i) => ({
    place: keys[i % keys.length], venture: E.VENTURE_KEYS[i % E.VENTURE_KEYS.length], seed: i * 7919, at: 100, until: 100 + 60 * (i + 1),
  }));
  const sworn = geared.map((r, i) => JSON.parse(JSON.stringify({ ...r, companion: comp(), rank: 1 + (i % 5) })));
  add('errand_power', E.errandPower, sworn.map((r, i) => [r, errands[i % errands.length]]));
  add('errand_minutes', (r, key) => E.errandMinutes(r, E.errandPlace(key)), sworn.map((r, i) => [r, keys[i % keys.length]]));
  add('errand_odds', (r, key, e) => E.errandOdds(r, E.errandPlace(key), e), sworn.map((r, i) => [r, keys[i % keys.length], errands[i % errands.length]]));
  add('odds_kind', E.oddsKind, [0, 0.2, 0.45, 0.5, 0.7, 0.9, 1, NaN].map((x) => [x]));
  add('odds_word', E.oddsWord, [0, 0.2, 0.45, 0.5, 0.7, 0.9, 1].map((x) => [x]));
  add('new_errand', E.newErrand, sworn.map((r, i) => [
    r, [...keys, 'x'][i % (keys.length + 1)], [...E.VENTURE_KEYS, 'x'][i % (E.VENTURE_KEYS.length + 1)], 1000 + i, [i * 31, -1, 'x', 2.5][i % 4], 5000 + i * 13,
  ]));
  const rawErrands = [null, 'x', {}, ...errands, { ...errands[0], seed: -4, until: 'x' }, { ...errands[1], place: 'x' }];
  add('sanitize_errand', E.sanitizeErrand, rawErrands.map((e) => [e]));
  add('errand_until', E.errandUntil, rawErrands.map((e, i) => [e, [0, 150, 1e6][i % 3]]));
  add('errand_step', E.errandStep, [[0, 0, true], [100, 0, true], [100, 30, true], [1e6, 0, true], [100, 0, false], [NaN, 0, true], [100, NaN, true]]);
  add('errand_on_world', E.errandOnWorld, rawErrands.slice(3, 10).map((e, i) => [e, 100 + i, 5000 + i * 100]));
  add('goods_tier', ec.goodsTier, ['iron', 'silver', 'x', ''].map((k) => [k]));
  add('errand_left_words', E.errandLeftWords, [[1000, 0, false], [100, 0, false], [30, 0, true], [0, 10, false], [5000, 0, true]]);
  add('errand_words', E.errandWords, rawErrands.slice(0, 10).map((e, i) => [e, 120 + i * 50, i % 2 === 0]));
  const hauls = [null, {}, { won: true, gold: 50 }, { gold: 5, units: [['iron', 2], ['x', -1]], items: [{ templateIndex: 113 }] }, { gold: 2.5 }, { won: false, units: [['silver', 3]] }];
  add('haul_as_list', L.haulAsList, hauls.map((h) => [h]));
  add('list_as_haul', L.listAsHaul,
    [null, [], ...hauls.map((h) => L.haulAsList(h)), [{ kind: 'gold', gold: 'x' }, { kind: 'gold', gold: 3, key: 'k1' }, { kind: 'unit', m: 'iron', n: 2 }, { kind: 'item', m: 'silver', item: { stackCount: 4 } }, { kind: 'item', item: { templateIndex: 120 } }, 5]].map((l) => [JSON.parse(JSON.stringify(l))]));

  // Records, names and the cards they show.
  add('revenant_speaks', V.revenantSpeaks, [...KINDS, null, 'x'].map((t) => [t]));
  add('epithets', (d) => V.REVENANT_EPITHETS[d] ?? null, ['slew', 'fled', 'risen', 'escaped', 'x'].map((d) => [d]));
  add('first_word', rv.firstWord, ['  Ka the Grim', '', null, 'Solo'].map((s) => [s]));
  add('cap_first', rv.capFirst, ['abc', '', 'Ölaf', 'x'].map((s) => [s]));
  add('fill', (s, p, n, a) => rv.fill(s, { p, n, a }), [['{p} and {n}', 'Ross', 'Ka', 'Ann'], ["{p}'s doom, {a}", 'Jess', '', 'Ally'], ['plain', '', '', '']]);
  add('join_name', rv.joinName, [['Ka', 'the Grim'], ['Ka', 'Bane of Ross'], ['', 'the X']]);
  add('ally_name', rv.allyName, ['  Ka ', '', 7, null, 'L'.repeat(80)].map((s) => [s]));
  add('revenant_person', V.revenantPerson, [...full.slice(0, 10), { id: 'a', person: 5 }, { id: 'a', person: -1 }, { id: 'a', person: 2 ** 32 }].map((r) => [r]));
  add('revenant_stamp', rv.revenantStamp, full.slice(2, 20).map((r) => [r]));
  add('revenant_given_name', V.revenantGivenName, ids.flatMap((id, i) => [
    [id, KINDS[(i * 3) % KINDS.length], 'male'], [id, KINDS[(i * 5 + 1) % KINDS.length], 'female'], [id, 128 + i, i % 2 ? 'female' : 'male'], [id, 1, 'female'], [id, 16, 'male'],
  ]));
  add('revenant_epithet', (deed, rank, p, current, ally) => V.revenantEpithet(deed, rank, p, Math.random, current, ally),
    ['slew', 'fled', 'escaped', 'x'].flatMap((d) => [[d, 1, 'Ross', null, ''], [d, 3, 'Jess the Bold', 'the Grim', 'Ka'], [d, 2, '', null, 'Ann']]));
  add('risen_for', rv.risenFor, ids.map((id) => [id]));
  add('paid_of', rv.paidOf, [null, 5, -1, [1, 2, 'x', 3.5, -2], Array.from({ length: 30 }, (_, i) => i), 2 ** 33].map((v) => [v]));
  const comps = [null, 'x', {}, ...swornRecs.filter((r) => r?.companion).map((r) => r.companion),
    { xp: 5, loyalty: 120, stars: ['oath', 'x'], paid: [1, 2], gear: { mainHand: { group: 'Weapons', templateIndex: 113 } } }];
  add('sanitize_companion', rv.sanitizeCompanion, comps.map((c, i) => [c, ['cold', null, 'x'][i % 3], 1 + (i % 5)]));
  const saved = full.slice(2).map((r, i) => {
    const took = pick([[{ templateIndex: 113, value: 3 }], [{ templateIndex: 120, material: 2 }], []]);
    fields(took);
    return JSON.parse(JSON.stringify({
      ...r, took, kills: i % 4, escapes: i % 3, returns: i % 2, history: [{ deed: 'slew', at: 3 }, { deed: pick(['fled', 'spared', 'routed']), at: 9 }],
      at: 100 + i, status: pick(['hunting', 'sworn', 'fallen', 'x', undefined]), companion: i % 4 ? comp() : undefined, given: r.given ?? 'Ka',
    }));
  });
  add('sanitize', rv.sanitize, [null, 'x', {}, { id: 'a' }, ...saved].map((r) => [r]));
  add('merge_revenants', V.mergeRevenants, [[saved.slice(0, 5), saved.slice(3, 9)], [[], saved.slice(9, 12)], [saved.slice(0, 2), []]]);
  add('sanitize_day', rv.sanitizeDay, [0, 5, -1, 2.5, 'x', null, 1e15].map((v) => [v]));
  add('rank_numeral', V.revenantRankNumeral, [-1, 0, 1, 2, 3, 4, 5, 6, 2.5].map((v) => [v]));
  add('revenant_portrait', (t, gender, archive) => V.revenantPortrait({ mobileType: t, gender: gender ?? undefined, archive }),
    KINDS.flatMap((t, i) => [[t, ['male', 'female', null][i % 3], null], [t, 'female', i % 5 ? null : 400]]));
  const hist = (i) => pick([[], [{ deed: 'slew' }], [{ deed: 'fled' }, { deed: 'felled', ally: 'Ann' }], [{ deed: 'routed' }], [{ deed: 'festered' }],
    [{ deed: 'spared' }, { deed: 'deserted' }], [{ deed: 'slew' }, { deed: 'spared' }], [{ deed: 'betrayed' }, { deed: 'spared' }, { deed: 'betrayed' }]])
    .concat(i % 7 ? [] : [{ deed: 'ascended' }]);
  const cards = full.slice(2).map((r, i) => JSON.parse(JSON.stringify({
    ...r, history: hist(i), took: i % 3 ? [] : [{ name: 'the Iron Dagger', templateIndex: 113 }], returns: i % 4, kills: i % 3, name: r.name ?? 'Ka the Grim',
    given: r.given || 'Ka', rank: 1 + (i % 5), trait: i % 4 ? null : 'savage', elite: i % 5 === 0, archive: i % 6 ? undefined : 400,
  })));
  add('taunt_moment', V.tauntMoment, cards.map((r) => [r]));
  add('voice_parts', (r, ev, p) => rv.voiceParts(r, ev, p, Math.random, {}),
    cards.map((r, i) => [r, ['taunt_slew', 'flee', 'rise', 'slain', 'cornered'][i % 5], ['Ross Bold', '', null][i % 3]]));
  add('revenant_taunt', (r, p) => V.revenantTaunt(r, p), cards.slice(0, 16).map((r, i) => [r, ['Ross', '', 'Jess Q'][i % 3]]));
  add('revenant_taunt_event', (r, p, archive) => V.revenantTauntEvent(r, p, { archive }), cards.slice(0, 16).map((r, i) => [r, 'Ross', i % 4 ? null : 401]));
  add('revenant_event', (kind, s, speech, body, line, archive) => V.revenantEvent(kind, s, { speech, body, line: line ?? undefined, archive }),
    [['taunt', null, null, null, null, null],
      ...cards.slice(0, 20).map((r, i) => [['flee', 'errand', 'art', 'omen', 'x', 'slain'][i % 6], r, i % 2 ? 'Hah' : null, i % 3 ? null : 'Growls', 'line', i % 4 ? null : 7])]);
  add('revenant_escape_line', V.revenantEscapeLine, cards.slice(0, 16).map((r) => [r]));
  add('revenant_slain_line', V.revenantSlainLine, cards.slice(0, 16).map((r) => [r]));
  add('revenant_rise_line', V.revenantRiseLine, cards.slice(0, 16).map((r) => [r]));
  add('revenant_ascended', V.revenantAscended, cards.slice(0, 16).map((r) => [r]));
  add('revenant_weakness_event', (r, found) => V.revenantWeaknessEvent(r, { found }), cards.slice(0, 16).map((r, i) => [r, i % 2 === 0]));
  add('revenant_signature_event', (r, noun, p) => V.revenantSignatureEvent(r, noun, { playerName: p }), cards.slice(0, 16).map((r, i) => [r, [null, 'Ruin'][i % 2], 'Ross']));
  add('revenant_slain_event', (r, p) => V.revenantSlainEvent(r, p), cards.slice(0, 16).map((r) => [r, 'Ross']));
  add('revenant_rise_event', (r, p) => V.revenantRiseEvent(r, p), cards.slice(0, 16).map((r) => [r, 'Jess']));
  add('revenant_felled_event', (r, ally) => V.revenantFelledEvent(r, ally), cards.slice(0, 16).map((r, i) => [r, [null, 'Ann', { name: 'Bo' }][i % 3]]));
  add('revenant_routed_event', (r) => V.revenantRoutedEvent(r), cards.slice(0, 16).map((r) => [r]));
  add('revenant_last_stand_event', (r, p) => V.revenantLastStandEvent(r, p), cards.slice(0, 16).map((r) => [r, 'Ross']));
  add('revenant_betray_event', (r, p) => V.revenantBetrayEvent(r, { playerName: p }), cards.slice(0, 16).map((r) => [r, 'Ross']));
  add('revenant_fester_event', (r) => V.revenantFesterEvent(r), cards.slice(0, 16).map((r) => [r]));
  add('revenant_trained_event', (r) => V.revenantTrainedEvent(r), cards.slice(0, 16).map((r) => [r]));
  add('revenant_omen_event', (r) => V.revenantOmenEvent(r), cards.slice(0, 16).map((r) => [r]));
  add('revenant_wake_event', (r) => V.revenantWakeEvent(r), cards.slice(0, 16).map((r) => [r]));
  add('revenant_warn_event', (r, p) => V.revenantWarnEvent(r, p), cards.slice(0, 16).map((r) => [r, 'Ross']));
  add('took_home_line', (r, item) => V.tookHomeLine(r, item), cards.slice(0, 6).map((r) => [r, { name: 'the Iron Dagger', templateIndex: 113 }]));

  // The lair's door (src/scenes/lairHost.js): a place's entrance and the nearest dungeon, Tamriel-wide.
  const D = await import(src('scenes/lairHost.js'));
  const blocks = [null, [], [{ layout: { models: [{ modelIdNum: 1 }, { modelIdNum: 2, enhancedOnly: true }] } }], [{ layout: { models: [{ modelIdNum: 3 }] } }, {}, { layout: null }],
    [{ layout: { models: [{ modelIdNum: 4 }, { modelIdNum: 1 }] } }]];
  const door = { 1: false, 2: true, 3: null, 4: true };
  add('blocks_place_entrance', (b, enhanced) => D.blocksPlaceEntrance(b, (id) => door[id] ?? null, enhanced), blocks.flatMap((b) => [[b, false], [b, true]]));
  // `ds` the dungeons [x, y, name, region]; `shut` the pixels whose place holds no door.
  add('nearest_lair_door', (px, py, ds, shut) => {
    const key = (x, y) => `${x},${y}`;
    const locations = new Map(shut.map(([x, y]) => [key(x, y), { exterior: { exteriorData: {} } }]));
    const d = D.createLairDoor({
      maps: null, blocks: null, arch: null, locations, enhanced: () => false, here: () => ({ x: px, y: py }), layout: () => ({ blocks: [] }),
      dungeons: new Map(ds.map(([x, y, n]) => [key(x, y), n])), regions: new Map(ds.map(([x, y, , r]) => [key(x, y), r])),
    });
    return d({ x: px, y: py }).nearest(px, py);
  }, [
    [100, 100, [[105, 103, 'A', 1], [98, 99, 'B', 2], [130, 100, 'Far', 3]], []],
    [100, 100, [[105, 103, 'A', 1], [98, 99, 'B', 2]], [[98, 99]]],
    [1500, 900, [[1510, 905, 'Past the Bay', 61], [1490, 900, 'L'.repeat(90), 60], [1500, 900, 'Here', 1]], []],
    [8185, -8185, [[8190, -8190, 'Edge', 0], [8195, -8180, 'Over', 0], [8180, -8184, 'In', 0]], []],
    [0, 0, [[0, 0, 'Self', 1], [1, 1, '', 1]], []],
    [50, 50, [[30, 30, 'Ring', 4], [70, 30, 'Ring2', 5], [30, 70, 'Ring3', 6]], [[30, 30]]],
  ]);
  await stateCases({ add, pick, recs, cards, full, sworn, errands, rarities: [true, false] });
}
