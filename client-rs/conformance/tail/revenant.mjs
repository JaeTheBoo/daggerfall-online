// The revenant system as the JS runs it (crates/dfo-tail/src/revenant): every case is `{ a, r, d }` - the
// arguments as the Rust reads them, the JS's answer and the `Math.random` draws it took - listed under the Rust
// function's name. Records are JSON (no NaN or -0 inside them); a bare number argument may be any double, by `enc`.
// Functions the JS keeps private are read from a copy of their module a load hook opens (`revenant.hook.mjs`).
// `itemFields` lists `setItemFields` on every item a case hands it, which the Rust takes as a closure.
import { enc, src } from './enc.mjs';
import { genData } from './revenant.gen.mjs';
import { opened, mulberry, recorder } from './revenant.hook.mjs';
import { more } from './revenant.more.mjs';

export async function run() {
  const F = await import(src('systems/revenant/revenantFeud.js'));
  const P = await import(src('systems/revenant/revenantPersonality.js'));
  const M = await import(src('systems/revenant/unquietMark.js'));
  const B = await import(src('characters/enemy/enemyBasics.js'));
  const fac = await import(src('characters/mobile/mobileFactions.js'));
  const { FEUD_CLASSES } = await import(src('systems/feudLedger.js'));
  const { setItemFields } = await import(src('systems/item/itemTemplates.js'));
  const hidden = await opened('revenantFeud.js', ['sanitizeLair']);
  const R = mulberry(0x5eed);
  const pick = (xs) => xs[Math.floor(R() * xs.length)];
  const out = { data: [{ a: [], r: await genData() }], itemFields: [] };
  const { draw } = recorder(0xd1ce);
  const add = (name, fn, argsList) => {
    const list = (out[name] ??= []);
    for (const a of argsList) {
      const { r, d } = draw(() => fn(...structuredClone(a)));
      list.push({ a: enc(a), r: enc(r === undefined ? null : r), d });
    }
  };
  const fields = (items) => {
    for (const it of Array.isArray(items) ? items : []) {
      if (it && typeof it === 'object' && Number.isInteger(it.templateIndex)) {
        out.itemFields.push([structuredClone(it), enc(setItemFields(structuredClone(it)))]);
      }
    }
  };
  const KINDS = [0, 1, 4, 7, 9, 12, 15, 16, 18, 21, 24, 25, 26, 28, 30, 31, 32, 33, 34, 35, 40, 41, 42, 128, 133, 139, 141, 143, 145, 146, 999, -1];
  const ids = ['a1', 'rv-7f3c', '', 'Ωmega', 'x'.repeat(40), 'rv-🐉', '0', 'rv-123456789'];
  const CLS = [...FEUD_CLASSES];
  const ledger = () => ({
    dmg: Object.fromEntries(CLS.filter(() => R() < 0.5).map((k) => [k, pick([0, 1, 5, 12.5, 40, '7', 'x', -3, null])])),
    silver: pick([0, 3, 20, '9', null]),
    staggers: pick([0, 1, 2, 5, '2', 2.9]),
    dodged: pick([0, 3, 4]),
    backHits: pick([0, 2, 3]),
    backstab: pick([true, false, 1]),
    night: pick([true, false, 'yes']),
  });
  const ledgers = [null, {}, { dmg: null }, ...Array.from({ length: 40 }, ledger)];
  const deeds = [null, 'slew', 'routed', 'escaped', 'night', 'fled', 'nope', 'silver', 'back'];
  add('feud_scars', F.feudScars, ledgers.map((l, i) => [l, deeds[i % deeds.length]]));
  add('with_scars', F.withScars, [
    [null, ['blade'], 3],
    [[{ k: 'axe', at: 1 }], ['silver', 'night'], 9],
    [Array.from({ length: 7 }, (_, i) => ({ k: 'blade', at: i })), ['back'], 10],
    [[], [], 0],
  ]);
  const weapons = [null, {}, { templateIndex: 113 }, { templateIndex: 120, material: 2 }, { templateIndex: 125 }, { templateIndex: 121 },
    { templateIndex: 129, material: 3 }, { templateIndex: 124, material: 4 }, { templateIndex: 'x' }, { templateIndex: 999 }, { templateIndex: 117.5 },
    { templateIndex: 130 }, { templateIndex: 128 }];
  add('weapon_feud_class', F.weaponFeudClass, weapons.map((w) => [w]));
  add('metal_of', F.metalOf, weapons.map((w) => [w]));
  const strs = ['fire', 'silver', 'daylight', 'blunt', 'h2h', 'magic', 'mailed', 'nope', '', 'slam', 'pyre', 'braced', 'nightStalker', 'arrow'];
  add('is_weakness', F.isWeakness, strs.map((s) => [s]));
  add('weakness_kind', F.weaknessKind, strs.map((s) => [s]));
  add('weakness_pool', F.weaknessPool, KINDS.map((t) => [t]));
  const careers = [null, {}, { found: ['fire'] }, { learned: ['mailed'] }, { found: ['silver', 'daylight', 'blunt'] }, { shut: ['fire'] }];
  add('draw_weakness', F.drawWeakness, KINDS.map((t, i) => [ids[i % ids.length], t, careers[i % careers.length]]));
  add('last_stand_health', F.lastStandHealth, [-1, 0, 1, 2, 3, 4, 5, 9].map((n) => [n]));
  add('phase_two', F.phaseTwo, [[]]);
  const ents = [null, {}, { revenant: null }, { revenant: { p2: 0 } }, { revenant: { p2: 1 } }, { revenant: { p2: { size: 1.3 } } }, { revenant: { p2: true } }];
  add('last_stand_glint', F.lastStandGlint, ents.map((e) => [e]));
  add('last_stand_size', F.lastStandSize, ents.map((e) => [e]));
  const blows = [];
  for (const w of [null, ...strs]) {
    for (const c of ['fire', 'blunt', 'arrow', 'other']) blows.push([w, c, pick([null, 'silver', 'elven']), pick([true, false])]);
  }
  add('is_weak_blow', F.isWeakBlow, blows);
  add('will_broken', F.willBroken, ledgers.slice(0, 20).map((l) => [l]));
  add('will_matters', F.willMatters, [0, 1, 2, 3, 5].map((n) => [n]));
  add('flinch_line', (w) => F.FLINCH_LINES[w] ?? null, strs.map((s) => [s]));
  add('weak_name', (w) => F.WEAK_NAMES[w] ?? null, strs.map((s) => [s]));
  add('weak_hint', (w) => F.WEAK_HINTS[w] ?? null, ['element', 'metal', 'weapon', 'daylight', 'x'].map((s) => [s]));
  add('weakness_shut', F.weaknessShut, strs.map((s, i) => [s, careers[i % careers.length]]));
  add('is_signature', F.isSignature, strs.map((s) => [s]));
  add('signature_family', F.signatureFamily, KINDS.map((t) => [t]));
  add('sig_nouns', (s) => F.SIG_NOUNS[s] ?? [], [...F.SIGNATURES, 'x'].map((s) => [s]));
  add('pyre_element', F.pyreElement, KINDS.map((t) => [t]));
  const rec = (i) => {
    const r = { id: pick(ids) + i, mobileType: pick(KINDS), rank: pick([0, 1, 2, 3, 4, 5, 7, '2', 2.5, null]) };
    if (R() < 0.8) r.given = pick(['Given', 'Ka', 'Ölaf', '', '  ', 'Long Name Here']);
    if (R() < 0.3) r.name = pick(['Given the Cruel', 'Rat', 'Ann, the Grim']);
    if (R() < 0.7) r.sig = pick([...F.SIGNATURES, 'nope', null]);
    if (R() < 0.6) r.kin = pick([[1, 2], [7, 7, 12], [], [128, 'x'], 'no']);
    if (R() < 0.5) r.lair = pick([{ px: 10, py: 20, name: 'Hole' }, { px: 1500, py: 600, name: 'Far', region: 61 }, { px: 1.5, py: 2, name: 'B' }, null]);
    if (R() < 0.5) r.learned = pick([['mailed'], ['braced', 'patient', 'nightStalker'], ['x', 'mailed', 'mailed'], []]);
    if (R() < 0.5) r.weak = pick(strs);
    if (R() < 0.3) r.blows = pick([1, 1.5, 2.2, 9, 0.5]);
    if (R() < 0.3) r.p2 = pick([0, 1, { size: 1.2 }]);
    if (R() < 0.3) r.loyalty = pick([0, 15, 50, 95, 120, -4, 'x']);
    if (R() < 0.3) r.personality = pick(P.PERSONALITY_IDS.concat(['x']));
    if (R() < 0.2) r.dread = pick([true, false]);
    return r;
  };
  const recs = [null, {}, ...Array.from({ length: 40 }, (_, i) => rec(i))];
  add('signature_noun', F.signatureNoun, recs.map((r) => [r]));
  add('signature_name', F.signatureName, recs.map((r) => [r]));
  add('signature_stamp', F.signatureStamp, recs.map((r) => [r]));
  add('pyre_spell', F.pyreSpell, [['Pyre', 0, 2], ['Rimefall', 1, 3], [null, 4, 1.5], ['X', 99, 2], ['Y', 2, 0]]);
  add('draw_signature', F.drawSignature, KINDS.map((t, i) => [ids[i % ids.length], t]));
  add('kin_pool', F.kinPool, KINDS.map((t) => [t]));
  add('draw_kin', F.drawKin, KINDS.map((t, i) => [ids[(i + 3) % ids.length], t]));
  add('retinue_count', F.retinueCount, [-1, 0, 1, 2, 3, 4, 5, 6, 9].map((n) => [n]));
  add('band_word', F.bandWord, KINDS.map((t) => [t]));
  add('band_name', F.bandName, recs.map((r) => [r]));
  add('band_members', F.bandMembers, recs.map((r, i) => [r, [1, 2, 10, 0][i % 4], [0, 1, 3, 9][i % 4]]));
  add('loyalty_start', F.loyaltyStart, [...P.PERSONALITY_IDS, 'x', null].map((p) => [p]));
  add('sanitize_loyalty', F.sanitizeLoyalty, [[50, 'proud'], [null, 'craven'], ['x', null], [150, 'loyal'], [-3, null], [33.5, 'brutal']]);
  add('loyalty_label', F.loyaltyLabel, [0, 9, 10, 20, 49, 50, 89, 90, 100, 'x', null].map((v) => [v]));
  add('moved_loyalty', F.movedLoyalty, [[50, 3], [99, 5], [2, -8], [null, 1], [50.5, -0.25]]);
  add('is_devoted', F.isDevoted, [89, 90, 100, '95', null].map((v) => [v]));
  add('may_betray', F.mayBetray, recs.map((r) => [r]));
  const goods = [{ v: 5 }, { v: 9, gold: 1 }, { v: 2 }, { v: 7 }, null, 'x', { v: 7, n: 2 }, { v: 1, gold: 3 }];
  add('deserter_split', (items, room) => {
    const s = F.deserterSplit(items, { value: (it) => it.v, isGold: (it) => !!it.gold, room });
    return [s.kept, s.back];
  }, [[goods, 3], [goods, 0], [goods, 9], [[], 2], [null, 2], [goods.slice(0, 3), 1.7]]);
  const kins = [0, 1, 7, 12, 21, 24, 128, 130, 145, 146, 28, 30, 'x', 2.5, null];
  add('same_kin', F.sameKin, kins.flatMap((a, i) => [[a, kins[(i * 7 + 3) % kins.length]], [a, a]]));
  const lairs = [null, 'x', {}, { px: 1, py: 2, name: 'A' }, { px: 1, py: 2, name: '' }, { px: 1.5, py: 2, name: 'A' },
    { px: 1200, py: 700, name: 'Past the Bay', region: 61 }, { px: 3, py: 4, name: 'L'.repeat(100), region: 2.5 }];
  add('sanitize_lair', hidden.sanitizeLair, lairs.map((l) => [l]));
  add('rumor_hint', (k) => F.RUMOR_HINTS[k] ?? null, ['element', 'metal', 'weapon', 'daylight', 'x'].map((s) => [s]));
  const dungeons = [
    { px: 10, py: 10, name: 'North' }, { px: 30, py: 12, name: 'East' }, { px: 8, py: 40, name: 'South' },
    { px: 1205, py: 640, name: 'Far', region: 60 }, { px: 'x', py: 1, name: 'Bad' },
  ];
  add('pick_lair', F.pickLair, [
    ...ids.map((id) => [id, 12, 20, dungeons]), ['a', 1210, 650, dungeons], ['a', 1.5, 2, dungeons], ['a', 5, 5, []], ['a', 5, 5, null], [null, 5, 5, dungeons],
  ]);
  // `enterable` as a word the Rust turns back into the place's test: 'open', 'shut'.
  const heres = [null, { px: 12, py: 20, dungeons }, { underground: { px: 4, py: 4, name: 'Deep' } }, { underground: { px: 'x' }, px: 1, py: 1, dungeons },
    { px: 12, py: 20, dungeons, enterable: 'shut' }, { px: 1210, py: 640, dungeons, enterable: 'open' }];
  const doorOf = (h) => (h && typeof h.enterable === 'string' ? { ...h, enterable: () => h.enterable === 'open' } : h);
  add('lair_after', (r, h) => F.lairAfter(r, doorOf(h)), recs.slice(0, 24).map((r, i) => [r, heres[i % heres.length]]));
  add('same_lair', F.sameLair, lairs.flatMap((a, i) => [[a, lairs[(i + 3) % lairs.length]], [a, a]]));
  add('is_adaptation', F.isAdaptation, strs.map((s) => [s]));
  const kindSets = [['blade'], ['slew', 'night'], ['night'], ['routed', 'silver'], ['silver'], ['staggered', 'back', 'dodged'], ['mixed', 'arrow'], ['fire', 'magic'], []];
  add('lesson_of', F.lessonOf, kindSets.flatMap((k, i) => [[k, [], KINDS[i]], [k, ['mailed', 'braced'], 9, careers[i % careers.length]], [k, null, 28, null]]));
  add('with_lesson', F.withLesson, [[[], 'mailed', 1], [['mailed'], 'braced', 1], [['mailed', 'braced'], 'patient', 2], [['a', 'b', 'c'], 'd', 5], [['mailed'], 'mailed', 3]]);
  const learnedSets = [[], ['mailed'], ['braced', 'patient', 'nightStalker'], ['x', 'mailed'], [...F.ADAPTATIONS], null];
  add('adapt_mask', F.adaptMask, learnedSets.map((l) => [l]));
  add('mask_adapt', F.maskAdapt, [0, 1, 5, 65535, -1, 1.5, 'x', null, 2 ** 31].map((m) => [m]));
  add('weak_index', F.weakIndex, [null, ...strs].map((s) => [s]));
  add('weak_at', F.weakAt, [-1, 0, 1, 5, 13, 14, 1.5, 'x', null].map((m) => [m]));
  add('feud_wire', F.feudWire, recs.map((r) => [r]));
  add('feud_from_wire', F.feudFromWire, recs.map((r, i) => [r, [null, { ad: 5, wq: 2, rb: 1500, p2: 1 }, { ad: null }, { rb: 1.5 }][i % 4]]));
  add('puppet_revenant_blows', (scale, was, r) => {
    const e = { damageScale: scale, _revBlows: was };
    const f = F.puppetRevenantBlows(e, r);
    return [f, e.damageScale, e._revBlows];
  }, [[1, 1, { rb: 1500 }], [2, 1.5, { rb: 1500 }], [null, null, { rb: 2000, p2: 1 }], [0, -1, {}], [3, 1.2, { p2: 1 }], [1, 1, null]]);
  add('puppet_band_name', F.puppetBandName, [['Given, the Grim', 7], ['Ka', 128], [null, 7], [7, 7], ['A B', 999]]);
  add('adapt_how', (a) => F.ADAPT_HOW[a] ?? null, [...F.ADAPTATIONS, 'x'].map((s) => [s]));
  add('adapt_edge', F.adaptEdge, learnedSets.flatMap((l, i) => [[l, strs[i]], [l, null]]));
  const atk = [[true, 7], [false, 7], [false, 128], [false, 0]];
  add('adapt_blow_class', (isPlayer, t, weapon, kind) => F.adaptBlowClass({ isPlayer, mobileType: t }, weapon, kind),
    weapons.flatMap((w, i) => [[...atk[i % 4], w, null], [...atk[(i + 1) % 4], w, 'arrow']]));
  add('new_feud_fields', F.newFeudFields, KINDS.map((t, i) => [ids[i % ids.length], t, i % 5, careers[i % careers.length]]));
  add('festers_on', F.festersOn, [[0, 0], [3, 3], [3, 2], [3, 6], [3, 7], [3.5, 9], [NaN, 3]]);
  const fed = recs.slice(2, 30).map((r, i) => {
    const took = pick([[{ templateIndex: 113, value: 3 }], [{ templateIndex: 'x' }, { templateIndex: 120, material: 2 }], undefined]);
    const x = { ...r, took, fights: pick([3, -1, 2.5, undefined]), kills: 2, escapes: '1', wrath: pick([1, 5, -2, 'x']) };
    fields(took);
    return [JSON.parse(JSON.stringify(x)), x.id, x.mobileType, i % 6];
  });
  add('feud_fields', (r, id, t, rank) => F.feudFields(r, { id, mobileType: t, rank }), fed);

  // Personality, the foe kinds and the unquiet mark.
  const pids = [...P.PERSONALITY_IDS, 'x', ''];
  add('is_personality', P.isPersonality, pids.map((p) => [p]));
  add('personality_label', P.personalityLabel, pids.map((p) => [p]));
  add('personality_for', P.personalityFor, ids.flatMap((id, i) => KINDS.slice(i * 4, i * 4 + 4).map((t) => [id, t])).concat([[null, 7]]));
  add('possessive', P.possessive, ['Given', 'Ross', 'Jess', '', 'Ölaf', 'Max', 'Mars'].map((s) => [s]));
  add('voice_lines', P.voiceLines, pids.flatMap((p, i) => [...P.VOICE_EVENTS, 'nope'].filter((_, j) => j % 4 === i % 4).map((e) => [p, e])));
  const vars = [{}, { p: 'Hero', how: 'by fire', item: 'Iron Dagger', move: 'slam', ally: 'Ka' }, { p: 'A', ally: '' }];
  const voiceArgs = [];
  for (const p of pids) for (const e of P.VOICE_EVENTS) voiceArgs.push([p, e, pick(vars)]);
  add('voice_line', P.voiceLine, voiceArgs);
  add('beast_body', P.beastBody, pids.flatMap((p) => P.VOICE_EVENTS.slice(0, 8).map((e) => [p, e])));
  add('is_mute', (t) => P.MUTE_KINDS.has(t), KINDS.map((t) => [t]));
  add('is_class_enemy_id', B.isClassEnemyId, [...KINDS, 2 ** 32 + 128, 65535].map((t) => [t]));
  add('faction_of', fac.factionOf, KINDS.map((t) => [t]));
  add('enemy_display_name', B.enemyDisplayName, KINDS.map((t) => [t]));
  add('unquiet_id', M.unquietId, [...ids, null].map((s) => [s]));
  const foes = [null, {}, { eventFoe: true }, { unquiet: true }, { unquiet: true, wildFoe: 1 }, { unquiet: true, bout: true }, { unquiet: true, eventFoe: true }, { unquiet: 'yes' }];
  add('is_event_foe', M.isEventFoe, foes.map((f) => [f]));
  add('is_unquiet', M.isUnquiet, foes.map((f) => [f]));

  await more({ add, pick, R, recs, ids, KINDS, strs, careers, weapons, dungeons, fields, rec, out });
  return out;
}
