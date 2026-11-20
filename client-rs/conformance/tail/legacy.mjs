// Project Legacy's rules as the JS runs them (crates/dfo-tail/src/legacy): each case a seeded or hand-made input and
// the JS's answer. Records go through JSON (what the store and the realm keep); numbers JSON cannot hold go by `enc`.
//
// The name banks draw on DFRandom's one stream inside family.js: a load hook hands family.js a copy of nameHelper.js
// that logs each draw with the seed it began on (legacy.names.mjs), and the Rust replays the log. A member's look is
// the wire's law (validLook): each case carries the JS's answer for every look it reads (`looks`).
import { register } from 'node:module';
import { enc, src } from './enc.mjs';

const NAMES = new URL('./legacy.names.mjs', import.meta.url).href;
const HOOK = `export async function resolve(spec, ctx, next) {
  if (spec.endsWith('characters/nameHelper.js') && (ctx.parentURL ?? '').includes('/systems/legacy/'))
    return { url: ${JSON.stringify(NAMES)}, shortCircuit: true };
  return next(spec, ctx);
}`;
register('data:text/javascript,' + encodeURIComponent(HOOK));

const J = (x) => (x === undefined ? null : JSON.parse(JSON.stringify(x)));
const names = () => (globalThis.__legacyNames ??= []);
const takeNames = () => names().splice(0);

export async function run() {
  const F = await import(src('systems/legacy/family.js'));
  const A = await import(src('systems/legacy/age.js'));
  const C = await import(src('systems/legacy/casual.js'));
  const HN = await import(src('systems/legacy/houseName.js'));
  const FP = await import(src('systems/legacy/facePose.js'));
  const ST = await import(src('systems/legacy/settings.js'));
  const LL = await import(src('systems/legacy/legacyLaw.js'));
  const UKL = await import(src('systems/legacy/unionKinLaw.js'));
  const RV = await import(src('systems/legacy/revived.js'));
  const PL = await import(src('systems/legacy/places.js'));
  const IN = await import(src('systems/legacy/influence.js'));
  const M = await import(src('systems/legacy/marriage.js'));
  const CD = await import(src('systems/legacy/courtDeeds.js'));
  const S = await import(src('systems/legacy/store.js'));
  const HH = await import(src('systems/legacy/household.js'));
  const TR = await import(src('systems/legacy/tree.js'));
  const UK = await import(src('systems/legacy/unionKin.js'));
  const WH = await import(src('systems/legacy/waitingHouses.js'));
  const HL = await import(src('systems/legacy/heirloom.js'));
  const RL = await import(src('systems/legacy/realmLine.js'));
  const HOST = await import(src('scenes/legacyHost.js'));
  const STAND = await import(src('scenes/legacyRemainsStand.js'));
  const HL2 = await import(src('net/houseLaw.js'));
  const { validLook } = await import(src('net/wire.js'));
  const { modSettingsOf } = await import(src('systems/modSettings.js'));
  const { CLASS_CAREERS } = await import(src('systems/chargen.js'));
  const races = await import(src('systems/races.js'));
  const { STAT_KEYS_ORDER } = await import(src('systems/statMods.js'));
  const { SKILL_COUNT } = await import(src('systems/skills.js'));
  const MP = await import(src('characters/mobile/mobilePerson.js'));
  const REL = await import(src('systems/livingWorld/relations.js'));
  const court = await import(src('systems/court.js'));
  const { HOUSES_PER_REGION } = await import(src('systems/banking.js'));
  const { goldStack } = await import(src('systems/inventory.js'));

  // ---- dice and generators ------------------------------------------------------------------------------------
  const R = F.familyRng(0x1e9ac);
  const ri = (n) => Math.floor(R() * n);
  const pickOf = (l) => l[ri(l.length)];
  const RACE_KEYS = races.RACE_KEYS;
  const WORDS = ['Ysolde', 'Hlaalu', 'Tlist', 'of', 'Gothway', 'Garden', 'Mara', 'Sentinel', 'Aldmeri', 'Bréton', 'Ünd', '  '];
  const randName = () => Array.from({ length: ri(5) }, () => pickOf(WORDS)).join(pickOf([' ', '  ', '\t']));
  const randCareer = () =>
    R() < 0.3
      ? null
      : {
          name: R() < 0.5 ? pickOf(CLASS_CAREERS) : pickOf(['Founder', 'MD-Geist', 'Spellsword']),
          primarySkills: Array.from({ length: ri(4) }, () => pickOf([0, 5, 12, 34, 35, -1, 2.5, '3'])),
          majorSkills: Array.from({ length: ri(4) }, () => ri(36)),
          minorSkills: Array.from({ length: ri(3) }, () => ri(36)),
          ...(R() < 0.2 ? { swapped: true } : {}),
        };
  const randEntity = () => ({
    name: randName(),
    gender: pickOf(['male', 'female', 'x']),
    race: R() < 0.9 ? pickOf(RACE_KEYS) : 'Imperial',
    faceIndex: pickOf([0, 3, 9, 12, -2, 4.7, '5', null]),
    careerIndex: pickOf([0, 5, 17, 18, -1, 2.5, null]),
    career: randCareer(),
    level: pickOf([1, 7, 30, 0, -3, 2.9, '12', null]),
    stats: Object.fromEntries(STAT_KEYS_ORDER.map((k) => [k, pickOf([30, 50, 64.5, 75, 89, 100, 45, '70', null])])),
    skills: Array.from({ length: SKILL_COUNT }, () => pickOf([5, 22, 40, 61, 79.5, 99, 100, '33', null])),
    ...(R() < 0.6 ? { characterId: `c${ri(1e6)}` } : {}),
    ...(R() < 0.5 ? { levelingSystem: pickOf(['classic', 'oblivion']) } : {}),
  });
  const SETTINGS = [
    {},
    { descendants: 1 },
    { descendants: 0, maxSiblings: 3, siblingChance: 100 },
    { maxSiblings: 0 },
    { maxSiblings: 10, siblingChance: 80 },
    { maxSiblings: 'x', siblingChance: '60' },
  ];
  const seat = () =>
    R() < 0.3
      ? null
      : { region: pickOf(['Daggerfall', 'Sentinel', 'Cyrodiil']), loc: pickOf(['Daggerfall', 'Sentinel', 'Gothway Garden', '']), ...(R() < 0.6 ? { mapId: ri(3e6) } : {}) };
  const resident = (i) => ({
    id: `L${i}.${ri(99)}`,
    name: randName() || 'Ysolde Hlaalu',
    sex: pickOf(['male', 'female']),
    race: pickOf([...RACE_KEYS, 'Imperial', undefined]),
    face: pickOf([0, 4, 7, undefined]),
    town: ri(9000),
    ...(R() < 0.5 ? { mapId: ri(9000) } : {}),
    roll: pickOf(['h', 'h', 'g', 'v']),
    ...(R() < 0.1 ? { guard: true } : {}),
  });
  /** A family grown by the real law: a founding, births, siblings, weddings, deaths, retirements. */
  function grow(seed, steps = 10) {
    const rng = F.familyRng(seed);
    const settings = SETTINGS[seed % SETTINGS.length];
    const fam = F.foundFamily(randEntity(), { model: pickOf(['bloodline', 'enduring', 'x']), seat: seat(), at: seed, rng, settings, id: `fam-${seed}` });
    for (let s = 0; s < steps; s++) {
      const alive = fam.people.filter((p) => !p.died);
      const p = pickOf(fam.people);
      const op = ri(9);
      if (op <= 2) F.addChild(fam, p.id, { rng, at: seed + s, settings });
      else if (op === 3) F.rollSiblings(fam, p.id, { rng, at: seed + s, settings });
      else if (op === 4 && p.kind === 'member' && p.spouse == null) M.wed(fam, p, resident(s), seed + s, { takeName: R() < 0.3 });
      else if (op === 5 && p.kind === 'member' && p.spouse == null)
        M.wedPlayer(fam, p, { player: `acct${s}`, char: `ch${s}`, name: randName(), house: R() < 0.5 ? { hn: 'Hlaalu', hc: 'Ysolde' } : null, gender: 'female', race: pickOf(RACE_KEYS), face: ri(10) }, `sid${seed}x${s}`, seed + s);
      else if (op === 6 && alive.length > 1) F.recordDeath(fam, p.id, { at: seed * 10 + s, cause: pickOf(['fell', 'years']), place: { region: 'Daggerfall' } });
      else if (op === 7) p.retired = seed + s;
      else if (op === 8) F.setCurrent(fam, p.id);
    }
    takeNames();
    return fam;
  }
  const looksOf = (rec) => {
    const out = [];
    for (const p of rec?.people ?? []) if (p && p.look !== undefined && p.look !== null) out.push([J(p.look), J(validLook(p.look))]);
    return out;
  };
  const LOOK = () => pickOf([
    { race: 'Nord', gender: 'female', faceIndex: 3, class: 'Knight', eo: 4, items: [{ templateIndex: 102, group: 'Armor', equipSlot: 2, material: 3 }] },
    { race: 'x1', gender: 'male', faceIndex: 99, items: 'no' },
    'not a look',
    { race: 'Breton', lg: 1, hc: 1, items: [] },
  ]);

  const out = {};

  // ---- the tables, pinned ------------------------------------------------------------------------------------
  out.tables = J({
    CLASS_CAREERS,
    RACES: races.RACES,
    FACES_PER_RACE: races.FACES_PER_RACE,
    STAT_KEYS_ORDER,
    SKILL_COUNT,
    PERSON_TEXTURES: MP.PERSON_TEXTURES,
    PERSON_FACE_RECORDS: MP.PERSON_FACE_RECORDS,
    heads: Object.fromEntries([...RACE_KEYS, 'Imperial'].map((r) => [r, [races.raceArt(r, 'male').heads, races.raceArt(r, 'female').heads]])),
    FRIEND_AT: REL.FRIEND_AT,
    EVENTS: { compliment: REL.EVENTS.compliment, gift: REL.EVENTS.gift, embrace: REL.EVENTS.embrace, kiss: REL.EVENTS.kiss },
    LEGAL: [court.LEGAL_REP_MIN, court.LEGAL_REP_MAX],
    HOUSES_PER_REGION,
    consts: {
      YEAR_MINUTES: A.YEAR_MINUTES, SPANS: A.SPANS, BLOOD_MAX: LL.BLOOD_MAX, HEARTH_MAX: LL.HEARTH_MAX, ESTATE_MAX: LL.ESTATE_MAX,
      ESTATE_SHARE: LL.ESTATE_SHARE, REMAINS_GOLD_MAX: LL.REMAINS_GOLD_MAX, REMAINS_GOLD_SHARE: LL.REMAINS_GOLD_SHARE,
      UNION_KIN_MAX: UKL.UNION_KIN_MAX, KIN_CAUSES: UKL.KIN_CAUSES, REZ_HOLD_S: RV.REZ_HOLD_S, TOLL_SHARES: ST.TOLL_SHARES,
      NEWS_MAX: IN.NEWS_MAX, HOUSE_NEWS_DAYS: IN.HOUSE_NEWS_DAYS, AFFECTION_MAX: M.AFFECTION_MAX, CHILDREN_MAX: M.CHILDREN_MAX,
      CHILD_DAYS: M.CHILD_DAYS, KISS_AT: CD.KISS_AT, GIFT_GOLD: CD.GIFT_GOLD, HEIRLOOM_GEN_MAX: HL.HEIRLOOM_GEN_MAX,
      REMAINS_TEMPLATE: HL.REMAINS_TEMPLATE, BLESSING_SKILL_MAX: HL.BLESSING_SKILL_MAX, REZ_HOLD_MS: HOST.REZ_HOLD_MS,
      LINE_REFUSALS: RL.LINE_REFUSALS, PUSH_TRIES: RL.PUSH_TRIES, BIRTH_MAX_AGE_MS: S.BIRTH_MAX_AGE_MS,
      MEMBER_SAVE_FIELDS: S.MEMBER_SAVE_FIELDS, REMAINS_MARK: STAND.REMAINS_MARK, REMAINS_FLAT: HOST.REMAINS_FLAT,
      HOUSE_NAME_MAX: HL2.HOUSE_NAME_MAX,
    },
  });

  // ---- age ---------------------------------------------------------------------------------------------------
  out.age = [];
  for (let i = 0; i < 160; i++) {
    const person = {
      race: pickOf([...RACE_KEYS, 'Imperial', undefined]),
      ...(R() < 0.7 ? { startAge: pickOf([20, 23, 50, 0, 7.5, '30', null]) } : {}),
      toll: pickOf([0, 4, 12, 50, 200, -3, 2.7, '6', undefined]),
      lived: pickOf([0, 1e6, 5e7, 9e7, -5, '1000000', null, undefined]),
    };
    const lived = R() < 0.4 ? undefined : pickOf([0, 3e6, 4.4e7, 1e9, NaN, -1]);
    const share = pickOf([0.04, 0.06, 0.1, 0, 0.5]);
    const ageless = R() < 0.15;
    const copy = { ...person };
    const paid = A.payToll(copy, share, lived, { ageless });
    out.age.push(enc({
      person, lived: lived === undefined ? 'undefined' : lived, share, ageless,
      span: A.spanOf(person.race), start: A.startAgeOf(person.race), toll: A.tollYears(person.race, share),
      ageOf: A.ageOf(person, lived), elder: A.isElder(person, lived), spent: A.isSpent(person, lived),
      paid, after: copy.toll ?? null, line: A.tollLine('Ysolde', paid),
    }));
  }

  // ---- the leaves --------------------------------------------------------------------------------------------
  const HOUSE_WORDS = ['Hlaalu', 'of Sentinel', 'OF  Gothway Garden', ' of', 'of', 'ofSentinel', '  of\tWayrest ', '', null, undefined, 42];
  const HOUSE_NAMES = ['Hlaalu', 'Ysolde', "O'Brien-Lee", 'a b', 'a  b', 'ab ', "ab'", 'Ünd', '9lives', '', 'x'.repeat(24), 'x'.repeat(25), 3, null, '日本'];
  out.leaf = J({
    casual: [{ legacyChoice: 'none' }, { legacyChoice: 'bloodline' }, null, {}].map((e) => [e, C.isCasual(e)]),
    houseWord: HOUSE_WORDS.map((s) => [s === undefined ? 'undefined' : s, HN.houseWord(s)]),
    faces: Array.from({ length: 40 }, () => {
      const p = {
        id: ri(4), race: pickOf(RACE_KEYS), gender: pickOf(['male', 'female']), face: ri(10), kind: pickOf(['member', 'resident', 'player', undefined]),
        residentFace: pickOf([3, -1, 2.5, null, undefined, 0]), residentId: pickOf(['L1', '', null, undefined, 7]),
      };
      const currentId = pickOf([0, 1, null, undefined]);
      return { p, currentId: currentId === undefined ? 'undefined' : currentId, out: FP.facePose(p, currentId === undefined ? {} : { currentId }) };
    }),
    settings: { dials: modSettingsOf(F.LEGACY_MOD), out: ST.legacySettings(), on: ST.legacyOn() },
    houseNameOk: HOUSE_NAMES.map((s) => [s, HL2.houseNameOk(s), HL2.houseGivenOk(s)]),
    readHouse: [
      { hn: 'Hlaalu' }, { hn: 'Hlaalu', hc: 'Ysolde', hb: 1, hg: 2 }, { hn: 'Hlaalu', hb: 2 }, { hn: 'Hlaalu', hg: 21 }, { hn: 'Hlaalu', hg: 2.5 },
      { hn: 'a  b' }, { hc: 'Ysolde' }, { hn: null }, null, 'str', { hn: 'Hlaalu', hc: 'x'.repeat(21) }, { hn: 'Hlaalu', hc: null },
    ].map((r) => [r, HL2.readHouse(r)]),
  });

  // ---- the law ----------------------------------------------------------------------------------------------
  out.law = [];
  for (let i = 0; i < 12; i++) {
    const rec = J(grow(1000 + i, 5));
    const stored = R() < 0.3 ? null : J(rec);
    if (stored) {
      const op = ri(7);
      if (op === 0) rec.people.pop();
      else if (op === 1 && stored.people.some((p) => !p.died)) {
        const p = stored.people.find((x) => !x.died);
        p.died = { at: 5, cause: 'fell' };
        if (R() < 0.5) { p.kind = 'union'; rec.people.find((x) => x.id === p.id).revived = [5]; }
      } else if (op === 2) { stored.people[0].retired = 3; rec.people[0].retired = null; }
      else if (op === 3) { stored.remains = [{ id: 'r1', of: 1 }, { id: 'r2', of: 1 }]; rec.remains = [{ id: 'r1', of: 1 }]; }
    }
    const p0 = rec.people[0];
    const bad = ri(8);
    if (bad === 0) p0.blood = { strength: 4 };
    else if (bad === 1) p0.blood = Object.fromEntries('abcdefghi'.split('').map((k) => [k, 1]));
    else if (bad === 2) p0.hearth = { 35: 1 };
    else if (bad === 3) p0.hearth = { '07': 1 };
    else if (bad === 4) rec.pending = { fallenId: 1, estate: 9901 };
    else if (bad === 5) rec.pending = { fallenId: 1, estate: 9900 };
    else if (bad === 6) p0.blood = [1, 2];
    out.law.push({ rec, stored, out: LL.lineageLawFindings(rec, stored) });
  }
  out.bloodGift = [0, 49, 55, 65, 75, 79.9, 85, 100, 1000, -50, '70', null, undefined, NaN, 'x'].map((v) => enc([v === undefined ? 'undefined' : v, LL.bloodGift(v)]));
  out.kinCard = [
    { key: 0, given: ' Ysolde ', surname: 'Hlaalu', house: 'Hlaalu', gender: 'female', race: 'Dark Elf', face: 3, born: 12.7, died: { at: 9, cause: 'slain' }, minor: true, revived: [1, 2, 'x', 3, 4, 5, 6, 7, 8, 9, 10] },
    { key: -1 }, { key: 2.5 }, { key: 9007199254740992 }, null, 'card', [1], { key: 3, given: 'x'.repeat(41), race: '1Nord', face: 1000, born: -1, died: { at: 'x' } },
    { key: 4, died: { at: 3, cause: 'eaten' }, house: 'a  b', race: 'Nord ', gender: 'other', minor: 1, revived: 'no' },
  ].map((c) => [c, UKL.kinCard(c)]);
  out.readUnionKin = [{ sid: 'abcdef', key: 1, house: 'Hlaalu' }, { sid: 'abc', key: 1 }, { sid: 'abcdefghijklmnopq', key: 1 }, { sid: 'abcdef', key: -1 }, { sid: 'abc-ef', key: 1 }, null, { sid: 'ABCdef123', key: 0, house: 3 }].map((u) => [u, UKL.readUnionKin(u)]);

  // ---- revived ----------------------------------------------------------------------------------------------
  out.revived = [];
  for (let i = 0; i < 6; i++) {
    const fam = J(grow(2000 + i, 6));
    const dead = fam.people.filter((p) => p.died);
    for (const p of dead) if (R() < 0.5) { p.revived = [p.died.at, 'x', ri(5)]; fam.remains = [...(fam.remains ?? []), { id: `r${p.id}`, of: p.id, at: p.died.at }, { id: 'rx', of: p.id, at: -1 }]; }
    if (dead[0] && R() < 0.5) fam.pending = { fallenId: dead[0].id, at: dead[0].died.at };
    const other = J(fam);
    for (const p of other.people) if (R() < 0.3 && p.died) p.revived = [p.died.at];
    const mine = J(grow(2000 + i, 6));
    const a = J(fam), b = J(mine);
    const dropped = RV.dropRevived(a);
    const took = RV.takeRevived(b, other);
    const stamped = J(fam.people[0]);
    const at = pickOf([5, 7.5, NaN, fam.people[0].revived?.[0] ?? 1]);
    RV.stampRevived(stamped, at);
    out.revived.push(enc({ fam, other, mine, dropped, droppedOut: a, took, tookOut: b, at, stamped, revivedOf: RV.revivedOf(fam.people[0]) }));
  }

  // ---- places -----------------------------------------------------------------------------------------------
  const region = () => ({
    mapTable: Array.from({ length: 6 + ri(8) }, () => ({ locationType: pickOf([0, 1, 2, 3, 5, 65535]), longitude: ri(1000 * 128 * 1.6), latitude: ri(500 * 128) })),
    mapNames: Array.from({ length: 12 }, (_, i) => pickOf([`Town${i}`, '', `Ville ${i}`])),
  });
  out.places = [];
  for (let i = 0; i < 40; i++) {
    const r = region();
    const e = pickOf(r.mapTable);
    const onPixel = R() < 0.5 ? { x: Math.trunc(e.longitude / 128), y: 499 - Math.trunc(e.latitude / 128) } : { x: 1000 + ri(600), y: ri(500) };
    const hits = Array.from({ length: ri(4) }, () => ({ kind: pickOf(['city', 'temple', 'city']), place: R() < 0.8 ? { name: pickOf(['Sentinel', '', 'Leyawiin']), region: ri(70), px: 1000 + ri(600), py: 500 + ri(100), ...(R() < 0.5 ? { mapId: pickOf([ri(5e6), -1, 2.5]) } : {}) } : null }));
    const nearestOf = (pixel, accept) => hits.find(accept) ?? null;
    const regionNames = Array.from({ length: 70 }, (_, k) => `Region${k}`);
    const search = pickOf(['', '?online&load=1&loadkey=3&realm=a', '?a=1&a=2&world=0&b=x%20y+z', '?classic&test&seat=9&start=x&q=%E2%98%A0', '?x=%zz&online=1']);
    const place = pickOf([{ region: 'Daggerfall', loc: 'Daggerfall' }, { region: 'Cyrodiil', loc: 'Leyawiin', mapId: 2_500_000 }, { region: '', loc: 'A&B=C' }, null, { mapId: -1 }]);
    const anyPixel = R() < 0.9 ? onPixel : null;
    out.places.push(J({
      region: r, regionName: `R${i}`, pixel: onPixel, hits, search, place, personId: pickOf([3, '7', 'x y']),
      townAt: PL.townAt(r, `R${i}`, onPixel), nearest: PL.nearestTown(r, `R${i}`, onPixel), anyPixel, anywhere: PL.nearestTownAnywhere(nearestOf, regionNames, anyPixel),
      birth: PL.birthSearch(search, pickOf([3]), place), load: PL.loadSearch(search, 12),
      isTown: r.mapTable.map(PL.isTownEntry),
    }));
  }

  // ---- influence --------------------------------------------------------------------------------------------
  const randStanding = () => ({
    legal: Object.fromEntries(Array.from({ length: ri(6) }, () => [pickOf(['1', '17', '999', '1000', 'x', '03']), pickOf([5, -150, 0, 2.7, '40', null])])),
    factions: Object.fromEntries(Array.from({ length: ri(50) }, (_, k) => [pickOf([`${k}`, `${k * 1000}`, '1234567', 'y']), pickOf([5, -50, 101, 0, -0.5, 77])])),
    regard: Object.fromEntries(Array.from({ length: ri(70) }, (_, k) => [pickOf([`L${k}`, '', 'z'.repeat(41), `${k}`]), pickOf([10, -12, 0, 99.9, -150])])),
  });
  out.influence = [];
  for (let i = 0; i < 20; i++) {
    const dict = new Map(Array.from({ length: ri(50) }, (_, k) => [k * 3, { rep: pickOf([0, 5, -20, 99, 0.4, -100]) }]));
    const entity = { legalRep: Object.fromEntries(Array.from({ length: ri(6) }, () => [pickOf(['1', '22', 'x', '7']), pickOf([5, 0, -300, 4.6, 'q'])])), factionRep: { dict } };
    const regs = Array.from({ length: ri(80) }, (_, k) => ({ id: `L${k}`, r: pickOf([9.6, 10, -11, 0, 55, -99.5, 120]) }));
    const regards = { entries: () => regs, regard: (id) => regs.find((e) => e.id === id).r };
    const entityJ = { legalRep: J(entity.legalRep), factionRep: { dict: Object.fromEntries([...dict].map(([k, v]) => [k, { ...v }])) } };
    const standing = IN.memberStanding(entity, regards, 0);
    const raw = randStanding();
    const parent = R() < 0.8 ? IN.readStanding(raw) : null;
    const child = { legalRep: J(entity.legalRep), factionRep: { dict: new Map([...dict].map(([k, v]) => [k, { ...v }])) } };
    const moved = IN.inheritStanding(child, parent);
    const got = [];
    const withRegards = R() < 0.9;
    const inherited = IN.inheritRegards(withRegards ? { inherit: (id, d) => got.push([id, d]) } : null, parent, 3);
    out.influence.push(J({
      entity: entityJ, regards: regs.map((e) => [e.id, e.r]), standing, raw, read: IN.readStanding(raw), parent,
      child: { legalRep: child.legalRep, dict: Object.fromEntries([...child.factionRep.dict].map(([k, v]) => [k, v])) }, moved, got, inherited, withRegards,
    }));
  }
  out.readStandingOdd = [null, 'x', [1, 2], { legal: [3, 4] }, { legal: 'q' }].map((r) => J([r, IN.readStanding(r)]));
  const randNews = () => Array.from({ length: ri(30) }, (_, k) => pickOf([
    { k: pickOf(IN.NEWS_KINDS), who: pickOf(['Ysolde Hlaalu', 'Tlist', 'x'.repeat(70)]), t: pickOf([k * 1440, 5000, 20000, '300', 'x']), m: pickOf([3, -1, 2.5, null, undefined, 4294967296]) },
    { k: 'gone', who: 'A', t: 1 }, { k: 'died', who: '', t: 1 }, null,
  ]));
  out.news = [];
  for (let i = 0; i < 25; i++) {
    const a = J(randNews()), b = J(randNews());
    const fam = { surname: pickOf(['of Sentinel', 'Hlaalu', '']), seat: R() < 0.5 ? { mapId: pickOf([3, 4294967299, -1]) } : null, news: IN.readNews(a) };
    const noted = J(fam);
    const kind = pickOf([...IN.NEWS_KINDS, 'gone']);
    const who = pickOf(['Ysolde', '', 'z'.repeat(80)]);
    const tt = pickOf([5000.7, NaN, 20000]);
    const mm = pickOf([3, 2.5, null, -7]);
    const was = IN.noteNews(noted, kind, who, tt, mm);
    const reader = R() < 0.5 ? { heard: R() < 0.5 ? Object.fromEntries((fam.news ?? []).slice(0, 3).map((n) => [IN.newsKey(n), n.t - 5])) : null } : {};
    const readerIn = J(reader);
    const heardT = pickOf([10000, 3000, 1e7]);
    const heardFresh = IN.hearNews(fam, reader, heardT);
    const rawHeard = Object.fromEntries(Array.from({ length: ri(30) }, (_, k) => [pickOf([`died|${k}|A`, 'x'.repeat(101)]), pickOf([k * 7.5, 'x', Infinity, -3])]));
    const mapId = pickOf([3, 4294967299, 7, -1]);
    const forT = pickOf([3000, 9000, 20000, 1e9]);
    out.news.push(enc({
      a, b, read: IN.readNews(a), merged: IN.mergeNews(a, b), fam: J(fam), kind, who, t: tt, m: mm, was, noted: J(noted),
      reader: readerIn, heardT, heardFresh, readerOut: J(reader), rawHeard: J(rawHeard), readHeard: IN.readHeard(rawHeard),
      mergeHeard: IN.mergeHeard(rawHeard, reader.heard), mapId, forT, newsFor: IN.newsFor(fam, mapId, forT, reader.heard ?? null),
      keys: (fam.news ?? []).map(IN.newsKey),
    }));
  }

  // ---- the family -------------------------------------------------------------------------------------------
  out.names = [...WORDS.map((w) => `Ysolde ${w} Hlaalu`), 'Tlist of Gothway Garden', 'of Sentinel', 'Tlist of', 'A of B', ' One ', '', null, 42, 'a b c'].map((n) => J([n, F.surnameOf(n), F.givenOf(n)]));
  out.entities = [];
  for (let i = 0; i < 24; i++) {
    const e = randEntity();
    const person = F.newPerson(i);
    F.writePlayer(person, e);
    const settings = pickOf(SETTINGS);
    const seed = 3000 + i;
    const model = pickOf(['bloodline', 'enduring', 'x', undefined]);
    const st = seat();
    const fid = R() < 0.8 ? `fam-${i}` : undefined;
    const fam = F.foundFamily(e, { model, seat: st, at: i * 7, rng: F.familyRng(seed), settings, id: fid });
    if (fam.id.startsWith('fam-') && !fam.id.endsWith(`-${i}`)) fam.id = 'minted';
    out.entities.push(J({
      e, person, stats: F.permanentStats(e), skills: F.permanentSkills(e), groups: F.groupsOf(e.career), custom: F.isCustomCareer(person),
      seed, settings, fam, heir: F.heirAnswer(settings, F.familyRng(seed)), mint: F.mintFamilyId(1_760_000_000_000 + i, F.familyRng(seed)),
      model: model ?? null, seat: st, fid: fid ?? null, at: i * 7, choices: ['none', 'bloodline', 'x', null].map((c) => [c, F.isLegacyChoice(c)]),
    }));
  }
  out.families = [];
  for (let i = 0; i < 5; i++) {
    const fam = J(grow(4000 + i, 6));
    const settings = SETTINGS[i % SETTINGS.length];
    const p = pickOf(fam.people);
    const q = pickOf(fam.people);
    const seed = 5000 + i;
    const kid = J(fam);
    takeNames();
    const made = F.addChild(kid, p.id, { rng: F.familyRng(seed), at: 77, settings });
    const kidNames = takeNames();
    const sibs = J(fam);
    const madeSibs = F.rollSiblings(sibs, q.id, { rng: F.familyRng(seed), at: 78, settings });
    const sibNames = takeNames();
    const nRace = pickOf(RACE_KEYS), nGender = pickOf(['male', 'female']), nParent = R() < 0.5;
    const named = F.nameChild(fam, nRace, nGender, F.familyRng(seed), nParent ? p : null);
    const nameNames = takeNames();
    const dead = J(fam);
    F.recordDeath(dead, q.id, { at: 99, cause: 'slain', place: { x: 1 }, by: 'Foe' });
    const ended = J(fam);
    F.endFamily(ended, 5);
    const cur = J(fam);
    F.setCurrent(cur, q.id);
    const lean = J(fam);
    for (const x of lean.people) if (R() < 0.5) x.standing = { legal: {}, factions: {}, regard: {} };
    const leanIn = J(lean);
    const leaned = F.leanRecord(lean);
    const named2 = J(fam);
    named2.surname = '';
    for (const x of named2.people) if (R() < 0.5) x.surname = ' ';
    const named2In = J(named2);
    const seated = F.nameAtSeat(named2);
    const rolled = { stats: Object.fromEntries(STAT_KEYS_ORDER.map((k) => [k, pickOf([1, 40, 99, 100, 3.7])])), skills: Array.from({ length: 35 }, () => ri(101)) };
    const hp = J(p);
    if (R() < 0.3) hp.hearth = { 3: 2, '1e1': 1, 40: 1, x: 2, 0: 9 };
    out.families.push(J({
      fam, settings, p: p.id, q: q.id, seed,
      kid, made: { ix: kid.people.indexOf(made.person), changed: made.changed, from: made.from }, kidNames,
      sibs, madeSibs: madeSibs.map((x) => sibs.people.indexOf(x)), sibNames,
      named, nameNames, nRace, nGender, nParent, dead, ended: { ...ended, people: 'same' }, cur: { ...cur, people: 'same' }, leanIn, lean, leaned, named2In, named2, seated,
      siblings: fam.people.map((x) => F.siblingsOf(fam, x).map((y) => y.id)),
      parents: fam.people.map((x) => F.parentsOf(fam, x).map((y) => y.id)),
      children: fam.people.map((x) => F.childrenOf(fam, x).map((y) => y.id)),
      successors: F.successors(fam).map((x) => x.id),
      newborn: [F.newbornAllowed(fam, q, settings), F.newbornAllowed(fam, null, settings)],
      continues: F.lineContinues(fam, q, settings),
      blood: F.bloodOf(p, q), hearth: F.hearthOf(p), line: F.lineSurnameOf(fam, p), lineNull: F.lineSurnameOf(fam, null),
      career: F.inheritCareer(p, F.familyRng(seed)), careerNone: F.inheritCareer(null, F.familyRng(seed)),
      race: F.inheritRace(p, q, F.familyRng(seed)), raceNone: F.inheritRace(null, q, F.familyRng(seed + 1)),
      hp, rolled, born: F.bornValues(hp, rolled),
    }));
  }
  if (!out.families.some((f) => f.kidNames.length)) throw new Error('legacy fixture: family.js was loaded before the name hook');
  out.estate = [0, 100, 399, 39600, 39601, 1e9, -5, '400', null, undefined, NaN].map((g) => enc([g === undefined ? 'undefined' : g, F.estateOf(g), HL.remainsGoldOf(g)]));
  out.rng = [0, 1, 42, 4294967295, -1, 2.5].map((s) => { const r = F.familyRng(s); return [s, Array.from({ length: 5 }, r)]; });

  // ---- reading a record back --------------------------------------------------------------------------------
  out.read = [];
  for (let i = 0; i < 24; i++) {
    const rec = J(grow(6000 + i, 4));
    const p = pickOf(rec.people);
    const mut = i < 24 ? i : ri(30);
    const raw = rec.people;
    if (mut === 0) rec.v = 2;
    else if (mut === 1) rec.id = '';
    else if (mut === 2) rec.people = [];
    else if (mut === 3) rec.people.push(null, { id: 2.5 }, { id: 'x' });
    else if (mut === 4) { p.parents = [p.id, ...raw.map((x) => x.id)]; raw[0].parents = [p.id]; }
    else if (mut === 5) { p.stats = [1, 2]; p.skills = { 0: 1 }; p.blood = 'x'; p.hearth = null; }
    else if (mut === 6) { p.groups = { primary: [1, 2, 99, -1, 'x'], major: 'no' }; }
    else if (mut === 7) { p.died = { at: 'x', cause: null, place: undefined, by: 3 }; }
    else if (mut === 8) { p.courting = { L1: { name: 3, mapId: 2.9, affection: 140, day: 2.5, betrothed: 1, sex: 'female', race: 'Nord', face: -1, deeds: { kiss: 3, hug: 4, gift: 2.5 } }, L2: null, L3: [1] }; }
    else if (mut === 9) { p.deedsTaken = ['1:2', '-3:4', '1:2', 'x', 5, '1:2:3']; p.revived = [1, 'x', 2]; }
    else if (mut === 10) { p.parked = { mapId: 3, buildingKey: 2.5 }; p.savedAt = 9007199254740993; p.residentFace = 2; }
    else if (mut === 11) { p.kind = 'resident'; p.mapId = 'x'; }
    else if (mut === 12) { p.kind = 'player'; p.realm = { sid: 'abcdefg', player: 'p'.repeat(50), char: 'c'.repeat(30), house: { hn: 'Hlaalu' } }; }
    else if (mut === 13) { p.kind = 'union'; p.union = { sid: 'abcdefg', key: 3, house: 'Hlaalu' }; p.characterId = 'c1'; }
    else if (mut === 14) { p.look = LOOK(); }
    else if (mut === 15) { p.heard = { 'died|1|A': 3, b: 'x' }; }
    else if (mut === 16) { p.heard = { b: 'x' }; p.standing = { legal: { 1: 5 } }; }
    else if (mut === 17) { rec.seat = { region: 3, at: 5.5, mapId: 2.5 }; rec.home = { mapId: 3, buildingKey: '7' }; }
    else if (mut === 18) { rec.houses = [{ mapId: 3, buildingKey: 2, layout: 'L', by: 1, from: 2, regionIndex: 2.7 }, { mapId: 2.5, buildingKey: 1 }, { mapId: 4, buildingKey: 0 }, null]; }
    else if (mut === 19) { rec.remains = [{ id: 'r1', of: 1, items: [{ a: 1 }, null], state: 'gone', by: 2.5, killer: 3, at: 'x', extra: 1 }, { id: 3, of: 1 }, { id: 'r2', of: 1, first: 'x' }]; }
    else if (mut === 20) { rec.pending = { fallenId: p.id, at: 'x', estate: -3.5, bequest: [{ a: 1 }, 2] }; }
    else if (mut === 21) { rec.pending = { fallenId: 999 }; rec.rev = -4; rec.nextId = 2; rec.currentId = 999; rec.ended = 'x'; rec.founded = 'y'; }
    else if (mut === 22) { rec.news = randNews(); rec.model = 'x'; rec.surname = null; }
    else if (mut === 23) { p.look = null; p.kind = 'member'; p.union = { sid: 'x' }; p.realm = {}; }
    out.read.push(J({ rec, looks: looksOf(rec), out: F.readFamily(rec) }));
  }
  out.read.push(J({ rec: null, looks: [], out: F.readFamily(null) }), J({ rec: 'x', looks: [], out: F.readFamily('x') }));
  out.looks = [LOOK(), LOOK(), LOOK(), LOOK(), null].map((l) => J([l, validLook(l), F.memberLook(l)]));

  // ---- marriage and the deeds -------------------------------------------------------------------------------
  out.marriage = [];
  for (let i = 0; i < 5; i++) {
    const fam = J(grow(7000 + i, 5));
    const mi = ri(fam.people.length);
    const res = resident(i);
    if (R() < 0.3) res.id = pickOf(fam.people.filter((p) => p.residentId).map((p) => p.residentId)) ?? res.id;
    const regard = pickOf([0, 39, 40, 80]);
    const court = J(fam);
    if (R() < 0.5) court.people[mi].courting = { [res.id]: { name: 'X', affection: pickOf([0, 50, 99, 100]), day: pickOf([-1, 3, 9]), betrothed: R() < 0.3, deeds: R() < 0.5 ? { kiss: 4 } : undefined } };
    if (R() < 0.2) court.people[(mi + 1) % court.people.length].courting = { [res.id]: { betrothed: true } };
    const courtIn = J(court);
    const topics = M.topicsFor(courtIn, courtIn.people[mi], res, regard);
    const deeds = CD.deedsFor(courtIn, courtIn.people[mi], res);
    const o = { day: pickOf([3, 9, 10]), townName: pickOf(['Daggerfall', undefined]), personality: pickOf([50, 90, -5, undefined]), etiquette: pickOf([0, 45, undefined]), taste: pickOf([1, 0, -1, undefined]), roll: pickOf([0, 0.5, 1, 2, undefined]) };
    const courted = M.court(court.people[mi], res, o);
    const warm = J(courtIn);
    const n = pickOf([3, 8, 200, -2, 'x']);
    const deed = pickOf(['kiss', 'gift', null]);
    const dday = pickOf([4, 2.5, null]);
    const warmed = M.warmCourtship(warm.people[mi], res.id, n, { deed, day: dday });
    const prop = J(courtIn);
    const proposed = M.propose(prop.people[mi], res.id);
    const wedF = J(fam);
    const takeName = R() < 0.5;
    const spouse = M.wed(wedF, wedF.people[mi], res, 55, { takeName });
    const wedP = J(fam);
    const card = { player: pickOf(['acct', undefined]), char: 'ch', name: pickOf(['Ysolde Hlaalu', '', undefined]), house: pickOf([{ hn: 'Hlaalu', hc: 'Ysa' }, { hn: 'a  b' }, null]), gender: pickOf(['female', 'x']), race: pickOf([...RACE_KEYS, 'Imperial', null]), face: pickOf([3, -1, 2.5, undefined]) };
    const sidIn = pickOf(['sidabc', 7]);
    const pspouse = M.wedPlayer(wedP, wedP.people[mi], card, sidIn, 66);
    const lost = J(wedP);
    const why = pickOf(['gone', 'died']);
    const lostOk = M.playerSpouseLost(lost, lost.people[lost.people.length - 1], 70, why);
    const step = J(fam);
    const day = pickOf([0, 29, 30, 95, 400]);
    if (R() < 0.6) step.people[mi].childDay = pickOf([0, 10, null, 2.5]);
    const stepIn = J(step);
    takeNames();
    const child = M.childStep(step, step.people[mi], { day, rng: F.familyRng(8000 + i), at: 88, settings: SETTINGS[i % SETTINGS.length] });
    const stepNames = takeNames();
    const forget = J(courtIn);
    M.forgetCourtship(forget.people[mi], res.id);
    out.marriage.push(J({
      fam, mi, res, regard, courtIn, topics, deeds, o, courted, courtOut: court.people[mi], n, deed, dday, warmed, warmOut: warm.people[mi],
      proposed, propOut: prop.people[mi], betrothal: M.betrothalOf(prop.people[mi]), takeName, wedOut: wedF, sidIn, why, spouse: spouse ? wedF.people.indexOf(spouse) : null,
      card, pspouse: wedP.people.indexOf(pspouse), wedP, sid: pspouse.realm.sid, unionSpouse: wedP.people.indexOf(M.unionSpouse(wedP, pspouse.realm.sid)),
      lostOk, lost, day, stepIn, step, child: child ? step.people.indexOf(child) : null, stepNames, settings: SETTINGS[i % SETTINGS.length], seed: 8000 + i,
      forget: forget.people[mi], together: M.childrenTogether(fam, fam.people[mi], pickOf(fam.people)), other: fam.people.indexOf(pickOf(fam.people)),
      spouseOf: (() => { const s = M.spouseOf(fam, fam.people[mi]); return s ? fam.people.indexOf(s) : null; })(),
      inHouse: M.residentInHouse(fam, res.id), elsewhere: M.betrothedElsewhere(courtIn, courtIn.people[mi], res.id), courtable: M.courtable(res),
      done: M.deedDoneOn(courtIn.people[mi].courting?.[res.id], 'kiss', pickOf([3, 4, 5])),
    }));
  }
  // the courtship's last two arms read the member's index: fix childrenTogether's `other` to the one it read
  for (const c of out.marriage) c.together = M.childrenTogether(c.fam, c.fam.people[c.mi], c.fam.people[c.other]);
  for (const c of out.marriage) c.doneDay = 4, c.done = M.deedDoneOn(c.courtIn.people[c.mi].courting?.[c.res.id], 'kiss', 4);
  out.gain = Array.from({ length: 60 }, () => {
    const o = { personality: pickOf([50, 90, -5, 19, 20, '40', undefined, null]), etiquette: pickOf([0, 45, 100, undefined]), taste: pickOf([1, 0, -1, 0.5, undefined]), roll: pickOf([0, 0.5, 1, 2, -1, 0.37, undefined]) };
    return J([o, M.courtGain(o)]);
  });
  out.gain.push(J([null, M.courtGain()]));
  out.words = J({
    split: ['Ysolde Hlaalu', '  A  B  C ', '', null, 'One'].map((n) => [n, M.splitName(n)]),
    day: [0, 1439, 1440, 3000.5, -1, 'x', null].map((m) => [m, M.dayOf(m)]),
    labels: ['court', 'propose', 'wedding', 'family', 'x'].map((t) => [t, M.topicLabel(t), [0, 1, 2, 5, -1, undefined].map((tone) => M.topicQuestion(t, tone))]),
    courted: [0, 33, 34, 66, 67, 99, 100].map((a) => [a, M.MARRIAGE_TEXT.courted('Ysa', a)]),
    texts: {
      again: M.MARRIAGE_TEXT.again('Ysa'), cooled: M.MARRIAGE_TEXT.cooled('Ysa'), accepted: [M.MARRIAGE_TEXT.accepted('Ysa', 'Wayrest'), M.MARRIAGE_TEXT.accepted('Ysa', '')],
      wedding: [M.MARRIAGE_TEXT.wedding('Wayrest'), M.MARRIAGE_TEXT.wedding('')], family: [0, 1, 2, 6, 7].map((n) => M.MARRIAGE_TEXT.family(n)),
      ask: M.MARRIAGE_TEXT.ask('Ysa'), wed: ['of Sentinel', '', 'Hlaalu'].map((h) => M.MARRIAGE_TEXT.wed('Ysa', h)), child: M.MARRIAGE_TEXT.child('A B', 'C'),
      lost: M.MARRIAGE_TEXT.lost('Ysa'), wedPlayer: M.MARRIAGE_TEXT.wedPlayer('Ysa'), gone: M.MARRIAGE_TEXT.gone('Ysa'),
      childLine: [M.childLine({ given: 'A', surname: 'B' }, { given: 'C' }), M.childLine({ given: 'A', surname: '' }, { given: 'C' })],
    },
    deedLabels: [...CD.DEEDS, 'x'].map((k) => [k, CD.deedLabel(k), [0, 1, 2, 9, undefined].map((t) => CD.deedQuestion(k, t)), [1, 0, -1].map((t) => [CD.deedAffection(k, t), CD.deedRegard(k, t)])]),
    refusals: Array.from({ length: 40 }, () => {
      const kind = pickOf([...CD.DEEDS]);
      const o = { regard: pickOf([0, 39, 40, NaN]), courtship: pickOf([null, { affection: 33 }, { affection: 34 }, { betrothed: true, affection: 0 }]), spouse: R() < 0.2 };
      return [kind, o, CD.deedRefusal(kind, o)];
    }),
    tallies: Array.from({ length: 30 }, () => {
      const o = { regard: pickOf([0, 14, -3.7, 1234.5]), gained: pickOf([2, -6, 0, 3.9, -0.4]), ...(R() < 0.6 ? { affection: pickOf([41, 100, 1234]) } : {}), ...(R() < 0.6 ? { warmed: pickOf([0, 4, 7.5]) } : {}) };
      return [o, CD.deedTally(o)];
    }),
    deedText: Object.fromEntries(Object.entries(CD.DEED_TEXT).map(([k, f]) => [k, f('Ysa')])),
  });

  // ---- the store --------------------------------------------------------------------------------------------
  const memStorage = (entries = []) => {
    const m = new Map(entries);
    return {
      m,
      get length() { return m.size; },
      key: (i) => [...m.keys()][i] ?? null,
      getItem: (k) => (m.has(k) ? m.get(k) : null),
      setItem: (k, v) => { m.set(k, String(v)); },
      removeItem: (k) => { m.delete(k); },
    };
  };
  out.store = [];
  for (let i = 0; i < 3; i++) {
    const base = J(grow(9000 + i, 5));
    const mine = J(base), other = J(base);
    const fork = (f, seed) => {
      const rng = F.familyRng(seed);
      for (let s = 0; s < 4; s++) {
        const p = f.people[Math.floor(rng() * f.people.length)];
        const op = Math.floor(rng() * 9);
        if (op === 0) F.addChild(f, p.id, { rng, at: seed + s });
        else if (op === 1) F.recordDeath(f, p.id, { at: seed + s, cause: 'fell' });
        else if (op === 2) { p.toll = Math.floor(rng() * 9); p.lived = Math.floor(rng() * 1e6); p.savedAt = Math.floor(rng() * 1e3) + 1; p.given = `G${seed}`; p.heard = { [`died|${s}|A`]: s }; }
        else if (op === 3) { f.houses = [...(f.houses ?? []), { mapId: s, buildingKey: 1 + s, by: p.id }]; f.remains = [...(f.remains ?? []), { id: `r${p.id}`, of: p.id, by: p.id, at: s }]; }
        else if (op === 4) { f.pending = { fallenId: p.id, at: s, estate: 3, bequest: [] }; }
        else if (op === 5) { f.seat = { region: 'R', loc: `L${seed}`, at: Math.floor(rng() * 9) }; if (rng() < 0.5) f.surname = ''; }
        else if (op === 6) { M.wed(f, p, { id: `L${seed}`, name: 'A B', sex: 'female' }, seed); }
        else if (op === 7) { p.revived = [p.died?.at ?? 0]; }
        else { p.kind = 'union'; p.union = { sid: `sid${seed % 3}xyz`, key: s }; f.news = [{ k: 'born', who: 'Q', t: seed, m: null }]; f.home = { mapId: 1, buildingKey: 2 }; }
        F.touch(f);
      }
    };
    fork(mine, 100 + i);
    fork(other, 200 + i);
    const minR = F.readFamily(mine), othR = F.readFamily(other);
    const aIn = J(minR), bIn = J(othR);
    const same = minR.people.map((p) => othR.people.map((o) => S.samePerson(p, o)));
    const rk = J(minR);
    const moved = [...S.rekeyClashes(rk, othR)];
    const mf = J(minR);
    S.mergeFacts(mf, othR);
    const st = memStorage(R() < 0.7 ? [[`${S.FAMILY_KEY_PREFIX}${othR.id}`, JSON.stringify(othR)]] : []);
    const stIn = [...st.m];
    const toStore = J(minR);
    const baseRev = pickOf([null, othR.rev, othR.rev - 1]);
    const wrote = S.storeFamily(st, toStore, baseRev);
    const la = R() < 0.9 ? aIn : null, lb = R() < 0.9 ? bIn : 'x';
    const lines = RL.mergeLines(la, lb);
    const ma = R() < 0.9 ? aIn : null, mb = R() < 0.9 ? bIn : null, mcid = pickOf([...minR.people.map((p) => p.characterId).filter(Boolean), null, 'c-none']);
    const mfam = HOST.mergeFamily(ma, mb, mcid);
    out.store.push(J({
      a: aIn, b: bIn, same, rekeyed: rk, moved, merged: mf, storageIn: stIn, baseRev, wrote, stored: toStore, storageOut: [...st.m],
      la, lb, lines, ma, mb, mcid, mergeFamily: mfam,
    }));
  }
  // mergeFamily's cid, read back: recorded per case above with the real call
  out.mergeFamily = [];
  for (let i = 0; i < 5; i++) {
    const a = J(F.readFamily(grow(9500 + i, 4)));
    const b = J(a);
    const rng = F.familyRng(i);
    for (const p of b.people) { if (rng() < 0.5) { p.estatePaid = Math.floor(rng() * 500); p.bequestPaid = 1; p.deedsTaken = ['1:2', 3]; } if (rng() < 0.3) p.characterId = `cid${i}`; }
    if (rng() < 0.5) { b.rev += 3; a.people[0].died = { at: 3, cause: 'fell' }; }
    b.remains = [{ id: 'r1', of: 1, items: [{ x: 1 }], state: 'taken', restedAt: 5, found: 1 }];
    a.remains = [{ id: 'r1', of: 1, by: a.people[0].id, items: [], first: [{ y: 2 }] }, { id: 'r2', of: 2, by: a.people[0].id, first: [{ z: 3 }] }];
    if (rng() < 0.5) b.seat = { region: 'X', loc: 'Y', at: 99 };
    if (rng() < 0.3) b.people[0].revived = [3];
    a.people[0].characterId = `cid${i}`;
    const cid = pickOf([`cid${i}`, null, 'nobody']);
    out.mergeFamily.push(J({ stored: a, saved: b, cid, out: HOST.mergeFamily(a, b, cid) }));
  }
  out.mergeFamily.push(J({ stored: null, saved: null, cid: null, out: HOST.mergeFamily(null, null, null) }));
  out.births = Array.from({ length: 30 }, () => {
    const b = pickOf([
      { v: 1, familyId: 'fam-1', personId: 3, region: 'R', loc: 'L', estate: 12.7, at: 1000, newborn: true },
      { v: 1, familyId: 'fam-1', personId: '3', at: 1000 - S.BIRTH_MAX_AGE_MS - 1 },
      { v: 2, familyId: 'fam-1', personId: 3 }, { v: 1, familyId: 4, personId: 3 }, { v: 1, familyId: 'f', personId: 4, estate: -5, newborn: 1, at: 'x' }, null,
    ]);
    const pid = pickOf([3, '3', 4]);
    const now = pickOf([1000, 1000 + S.BIRTH_MAX_AGE_MS, 1001 + S.BIRTH_MAX_AGE_MS]);
    const tab = memStorage();
    const left = S.leaveBirth(tab, { familyId: 'fam-9', personId: pid, region: 'R', loc: 'L', estate: 0 }, now);
    return J({ b, pid, now, out: S.readBirth(memStorage([[S.BIRTH_KEY, JSON.stringify(b)]]), pid, now), left, tab: [...tab.m] });
  });
  out.listed = (() => {
    const st = memStorage([
      ['other', '1'], [`${S.FAMILY_KEY_PREFIX}b`, JSON.stringify({ ...J(grow(1, 3)), id: 'b', founded: 5 })],
      [`${S.FAMILY_KEY_PREFIX}a`, JSON.stringify({ ...J(grow(2, 3)), id: 'a', founded: 5 })], [`${S.FAMILY_KEY_PREFIX}c`, '{bad'],
      [`${S.FAMILY_KEY_PREFIX}d`, JSON.stringify({ ...J(grow(3, 3)), id: 'd', founded: 9 })],
    ]);
    return J({ storage: [...st.m], out: S.listFamilies(st) });
  })();
  out.newest = (() => {
    const info = [[1, { characterId: 'a', dateAndTime: { realTime: 5 } }], [2, { characterId: 'a', dateAndTime: { realTime: 9 } }], [3, { characterId: 'b', dateAndTime: { realTime: 99 } }], [4, null], [5, { characterId: 'a' }]];
    return J({ info, a: S.newestSaveOf(info, 'a'), b: S.newestSaveOf(info, 'b'), none: S.newestSaveOf(info, null), z: S.newestSaveOf(info, 'z') });
  })();

  // ---- the household ----------------------------------------------------------------------------------------
  out.household = [];
  for (let i = 0; i < 6; i++) {
    const fam = J(grow(10000 + i, 5));
    const rng = F.familyRng(i);
    fam.houses = Array.from({ length: ri(4) }, (_, k) => ({ regionIndex: k, mapId: 100 + k, buildingKey: 1 + k, location: pickOf(['Daggerfall', 'Sentinel', fam.seat?.loc ?? 'X']), by: pickOf(fam.people).id, ...(R() < 0.3 ? { from: pickOf(fam.people).id } : {}) }));
    if (R() < 0.5) fam.home = pickOf([{ mapId: 101, buildingKey: 2 }, { mapId: 9, buildingKey: 9 }]);
    for (const p of fam.people) {
      if (R() < 0.4) p.parked = pickOf([{ mapId: 100, buildingKey: 1 }, { mapId: 5, buildingKey: 5 }]);
      if (R() < 0.3) p.deedsTaken = ['100:1', '101:2'];
      if (R() < 0.3) p.look = { race: 'Nord' };
      if (R() < 0.3) { p.career = { name: pickOf(['Mage', 'Founder']), swapped: R() < 0.5 }; p.careerIndex = pickOf([0, 3, 18]); }
    }
    const me = pickOf(fam.people);
    const held = Array.from({ length: ri(3) }, (_, k) => ({ regionIndex: k, mapId: pickOf([100, 101, 102, 200, 0]), buildingKey: pickOf([1, 2, 3, 0]), location: 'Here', ...(R() < 0.3 ? { layout: 'LAY' } : {}) }));
    const taken = pickOf([[], ['100:1'], ['101:2', '102:3']]);
    const whole = R() < 0.3;
    const synced = J(fam);
    const changed = HH.syncHouses(synced, me.id, held, taken, { whole });
    const homed = J(fam);
    const homeTo = pickOf([{ mapId: 100, buildingKey: 1 }, { mapId: 7, buildingKey: 7 }]);
    const setOk = HH.setFamilyHome(homed, homeTo);
    const residents = HH.householdOf(fam).map(({ person, home }) => ({ ix: fam.people.indexOf(person), home, res: HH.residentOf(fam, person, { mapId: home.mapId, buildingKey: home.buildingKey || 77 }) }));
    const kin = fam.people.map((v) => fam.people.map((o) => HH.kinOf(fam, v, o)));
    out.household.push(J({
      fam, me: me.id, held, taken, whole, synced, changed, homeTo, homed, setOk,
      due: fam.people.map((p) => HH.deedsDue(fam, p)), home: HH.familyHome(fam) ?? null, homes: fam.people.map((p) => HH.homeOf(fam, p)),
      residents, kin, lines: fam.people.map((o) => HH.kinLine(fam, me, o)), greet: fam.people.map((o) => { const elder = R() < 0.3; return [elder, HH.kinGreeting(fam, me, o, { elder })]; }),
      tree: TR.layoutTree(fam),
    }));
  }
  out.resIds = J([['fam-1', 3], ['a.b', 12]].map(([f, p]) => [f, p, HH.familyResId(f, p)]).concat(
    ['Ffam-1.3', 'Fa.b.12', 'F.3', 'Fx.', 'Fx.3a', 'L1.2', null, 'Fx\n.3'].map((s) => [s, HH.familyResOf(s)]),
  ));
  out.resIds.push(J(['isFamilyRes', [{ legacy: { personId: 3 } }, { legacy: { personId: 2.5 } }, null, {}].map(HH.isFamilyRes)]));
  out.trees = [];
  for (let i = 0; i < 12; i++) {
    const fam = J(grow(11000 + i, 9));
    if (R() < 0.3 && fam.people.length > 2) fam.people[2].parents = [999];
    out.trees.push(J({ fam, out: TR.layoutTree(fam) }));
  }
  out.trees.push(J({ fam: null, out: TR.layoutTree(null) }));

  // ---- the union's children ---------------------------------------------------------------------------------
  out.unionKin = [];
  for (let i = 0; i < 8; i++) {
    const fam = J(grow(12000 + i, 3));
    const m = fam.people[0];
    const sp = M.wedPlayer(fam, m, { player: 'p', char: 'c', name: 'Ysa Hlaalu', gender: 'female', race: 'Nord', face: 2 }, `sid${i}abc`, 9);
    const famJ = J(fam);
    const cards = R() < 0.1 ? 'x' : Array.from({ length: ri(8) }, (_, k) => pickOf([
      { key: k % 4, given: pickOf(['Ari', '']), surname: 'Hlaalu', house: pickOf(['Hlaalu', null]), gender: pickOf(['male', 'female']), race: pickOf(['Nord', 'Dark Elf', null]), face: k, born: 3, died: R() < 0.3 ? { at: 7, cause: 'slain' } : null, minor: R() < 0.5, revived: R() < 0.3 ? [7] : [] },
      null, { key: -1 },
    ]));
    if (R() < 0.4) { const prev = J(famJ); UK.unionKinHeard(prev, prev.people.find((p) => p.kind === 'player'), [{ key: 1, given: 'Old' }]); Object.assign(famJ, prev); }
    const after = J(famJ);
    const spouse = after.people.findIndex((p) => p.kind === 'player' && p.realm?.sid === `sid${i}abc`);
    const r = UK.unionKinHeard(after, after.people[spouse], cards);
    out.unionKin.push(J({ fam: famJ, spouse, cards, added: r.added.map((p) => after.people.indexOf(p)), changed: r.changed, out: after, raised: after.people.map(UK.raisedWord), born: after.people.map((c) => UK.kinBornLine(c, sp)), sid: sp.realm.sid, kinOf: UK.unionKinOf(after, sp.realm.sid).map((p) => after.people.indexOf(p)) }));
  }

  // ---- the houses that wait ---------------------------------------------------------------------------------
  out.waiting = [];
  for (let i = 0; i < 6; i++) {
    const fams = Array.from({ length: 1 + ri(3) }, (_, k) => {
      const f = J(F.readFamily(grow(13000 + i * 5 + k, 4)));
      const p = pickOf(f.people);
      if (R() < 0.7) f.pending = { fallenId: p.id, at: 50 + k, estate: 0, bequest: [] };
      if (R() < 0.2) f.ended = 4;
      if (R() < 0.3) p.retired = 3;
      return f;
    });
    const played = new Set(fams.flatMap((f) => f.people.map((p) => p.characterId).filter((c) => c && R() < 0.5)));
    const settings = pickOf(SETTINGS);
    const w = WH.waitingHouses(fams, { played: (c) => played.has(c), settings });
    const fam = fams[0];
    const storage = memStorage(R() < 0.9 ? [[`${S.FAMILY_KEY_PREFIX}${fam.id}`, JSON.stringify(fam)]] : []);
    const storageIn = [...storage.m];
    const tab = memStorage();
    const newborn = R() < 0.4;
    const personId = pickOf(fam.people).id;
    takeNames();
    const up = WH.takeUpLine({ storage, tab, familyId: fam.id, personId, now: 5000, newborn, settings, rng: F.familyRng(14000 + i) });
    const upNames = takeNames();
    const rows = fams.map((f, k) => ({ lineage: k === 0 ? f.id : null }));
    const rowsOk = R() < 0.8;
    const loadable = fams.map((f) => f.id).filter(() => R() < 0.7);
    out.waiting.push(J({
      fams, played: [...played], settings,
      out: w.map((x) => ({ family: fams.indexOf(x.family), fallen: x.fallen ? x.family.people.indexOf(x.fallen) : null, heirs: x.heirs.map((h) => x.family.people.indexOf(h)), newborn: x.newborn })),
      storageIn, personId, newborn, seed: 14000 + i, up, upNames, storageOut: [...storage.m], tabOut: [...tab.m].map(([k, v]) => [k, JSON.parse(v)]),
      titles: fams.map((f) => [WH.houseWaitsTitle(f), WH.houseWaitsLine(f, F.personOf(f, f.pending?.fallenId)), f.people.map(WH.heirButtonLabel), WH.newbornButtonLabel(f.people[0])]),
      rows, spare: WH.spareLines(fams.map((f) => f.id), rows), rowsOk, loadable, spareFams: WH.spareFamilies({ rows, rowsOk, lineIds: fams.map((f) => f.id), load: (id) => (loadable.includes(id) ? fams.find((f) => f.id === id) : null) }),
      without: WH.withoutLine(fams.map((f) => f.id), fams[0].id),
    }));
  }
  out.waitWords = J([WH.houseWaitsTitle(null), WH.houseWaitsLine(null, null), WH.newbornButtonLabel(null), WH.newbornButtonLabel({ surname: 'S' }), WH.withoutLine(null, 'x')]);

  // ---- heirlooms --------------------------------------------------------------------------------------------
  const piece = () => pickOf([
    { group: 'Weapons', templateIndex: pickOf([113, 120, 131]), material: ri(9), equipSlot: ri(3), currentCondition: ri(3000), ...(R() < 0.3 ? { value: pickOf([50, 900, NaN]) } : {}) },
    { group: 'Armor', templateIndex: pickOf([102, 103, 109, 111]), material: pickOf([0, 1, 2, 0x203]), equipSlot: ri(3), currentCondition: ri(500) },
    { group: 'Armor', templateIndex: 102, equipSlot: 2, heirloom: { line: 'fam-1', house: 'Hlaalu', of: 1, from: 'Ysa', gen: pickOf([0, 2, 5, 9]), base: 'Cuirass' } },
    { group: 'Weapons', templateIndex: 113, equipSlot: 1, questItem: true },
    { group: 'Weapons', templateIndex: 113, equipSlot: 1, artifact: true },
    { group: 'Weapons', templateIndex: 113, equipSlot: 1, rarity: 'gilded' },
    { group: 'Weapons', templateIndex: 113, equipSlot: 1, sigil: 3 },
    { group: 'Weapons', templateIndex: 113, equipSlot: 1, timeForItemToDisappear: 5 },
    { group: 'Weapons', templateIndex: 113 },
    { group: 'Books', templateIndex: 277, equipSlot: 1 },
    null,
  ]);
  out.heirloom = [];
  for (let i = 0; i < 50; i++) {
    const items = J(Array.from({ length: ri(7) }, piece));
    const pick = HL.pickHeirloom(items);
    const house = pickOf(['of Sentinel', 'Hlaalu', '']), of = pickOf([3, 2.5]);
    const marked = pick ? HL.markHeirloom(pick, { line: 'fam-9', house, of, from: 'Ysa Hlaalu' }) : null;
    const att = J(marked);
    HL.attuneHeirloom(att);
    const entity = { items: J(items), legacyBlessings: Array.from({ length: ri(6) }, () => ({ skill: pickOf([3, 3, 7, 35, -1, '3']), value: pickOf([3, 5, -1, 2.5]) })), ...(R() < 0.3 ? { equip: { slots: J(items).map((x) => x && (R() < 0.5 ? { ...x, heirloom: { line: 'l', gen: ri(7) } } : x)) } } : {}) };
    const mods = HL.legacyFold(entity);
    const person = { id: pickOf([3, 2.5]), skills: R() < 0.8 ? Array.from({ length: ri(40) }, () => pickOf([10, 50, 50, 99, '70'])) : 'x' };
    out.heirloom.push(J({
      items, house, of, eligible: items.map(HL.heirloomEligible), pick: pick ? items.indexOf(pick) : null, marked, attuned: att, isHeirloom: [marked, items[0] ?? null].map(HL.isHeirloom),
      entity, fold: { armorParts: [...mods.armorParts], skills: { ...mods.skills } }, blessed: [3, 7, '3', 35].map((k) => HL.blessedIn(entity, k)),
      damage: [10, 33, 0].map((d) => HL.heirloomWeaponDamage(marked ?? items[0], d)), line: HL.heirloomLine(att), person, best: HL.bestSkillOf(person), blessing: HL.blessingOf(person, 'Ysa'),
    }));
  }
  out.remainsItem = J([['fam-1', 3, 'Ysa Hlaalu'], ['f', 2.5, 7]].map(([line, of, name]) => {
    const it = HL.mintRemainsItem({ line, of, name });
    return [line, of, name, it, HL.isRemainsItem(it), HL.isRemainsItem({ templateIndex: 1810 })];
  }));
  out.remainsItem.push(J(['gold', goldStack(37)]));

  // ---- the host's rules -------------------------------------------------------------------------------------
  // fallOutcome, settlePending, remainsOf and payEstateOf live inside createLegacyHost's closure: each is restated here
  // from the host's own lines over the real law it calls (successors, newbornAllowed, pickHeirloom ...).
  const fallOutcome = (family, settings) => {
    const pend = family?.pending;
    const fallen = pend ? F.personOf(family, pend.fallenId) : null;
    if (!fallen) return null;
    return { kind: 'fall', fallen, estate: pend.estate | 0, choices: F.successors(family).filter((p) => p.id !== fallen.id), newborn: fallen.retired != null || F.newbornAllowed(family, fallen, settings) };
  };
  const settle = (family, heir) => {
    const pend = family.pending;
    if (!pend) return null;
    heir.estate = (heir.estate | 0) + (pend.estate | 0);
    heir.bequest = [...(heir.bequest ?? []), ...(pend.bequest ?? [])];
    family.pending = null;
    F.touch(family);
    return pend.fallenId;
  };
  const remainsOf = (family, p, d, chance0, items, rng) => {
    const chance = family.model === F.MODELS.bloodline ? chance0 : 1;
    const pc = rng() < chance ? HL.pickHeirloom(items) : null;
    const name = F.fullNameOf(p.given, p.surname);
    const gold = HL.remainsGoldOf(d.gold);
    const list = [HL.mintRemainsItem({ line: family.id, of: p.id, name }), ...(pc ? [HL.markHeirloom(pc, { line: family.id, house: family.surname, of: p.id, from: name })] : []), ...(gold > 0 ? [goldStack(gold)] : [])];
    return { id: `r${p.id}`, of: p.id, name, place: d.place ?? null, items: list, first: J(list), killer: d.by ?? null, at: d.at, state: 'lying', by: null, found: false };
  };
  out.host = [];
  for (let i = 0; i < 5; i++) {
    const fam = J(F.readFamily(grow(15000 + i, 5)));
    const p = pickOf(fam.people);
    if (R() < 0.7) fam.pending = { fallenId: p.id, at: 5, estate: pickOf([0, 40, 2.7]), bequest: R() < 0.5 ? [{ a: 1 }] : [] };
    const settings = pickOf(SETTINGS);
    const heirIx = ri(fam.people.length);
    const settled = J(fam);
    const fid = settle(settled, settled.people[heirIx]);
    const items = J(Array.from({ length: ri(5) }, piece));
    const d = { at: 77, place: R() < 0.7 ? { kind: 'town', pixel: { x: 1200, y: 30 } } : undefined, gold: pickOf([0, 9, 10, 99999, 'x']), by: pickOf(['Foe', undefined]) };
    const chance = pickOf([0, 0.5, 1]);
    const rem = remainsOf(fam, p, d, chance, items, F.familyRng(16000 + i));
    const hunted = J(fam);
    hunted.remains = [rem];
    if (p.died) { /* the hunt names the foe on a death */ }
    const hp = hunted.people.find((x) => x.id === p.id);
    if (hp.died) { hp.died.by = 'Hunter'; for (const r of hunted.remains) if (r.of === p.id) r.killer = 'Hunter'; }
    const est = { estate: pickOf([0, 50, 2.5]), estatePaid: pickOf([0, 20, undefined]), bequest: [{ a: 1 }, { b: 2 }], bequestPaid: pickOf([0, 1, 5, undefined]) };
    const due = Math.max(0, (est.estate | 0) - (est.estatePaid | 0));
    const pieces = (est.bequest ?? []).slice(est.bequestPaid | 0);
    out.host.push(J({
      fam, settings, fall: fallOutcome(fam, settings), heirIx, settled, fid: fid ?? null, items, d, chance, seed: 16000 + i, remains: rem, hunted, pid: p.id,
      est, due, pieces, paid: { ...est, estatePaid: est.estate | 0, bequestPaid: est.bequest.length },
    }));
  }
  const pool = { piles: [], seedPile(items, feet) { const pile = { items, feet }; this.piles.push(pile); return pile; }, removePile() {} };
  out.stand = [];
  for (let i = 0; i < 20; i++) {
    const rows = Array.from({ length: ri(6) }, (_, k) => ({ id: pickOf([`r${k}`, 'r0']), state: pickOf(['lying', 'taken', 'rested']), items: pickOf([[{ a: 1 }], [], 'x']), place: pickOf([{ at: [1, 2, 3] }, { at: [1, 2] }, { at: [1, NaN, 3] }, null]) }));
    pool.piles = [];
    const stand = STAND.createRemainsStand({ pool: () => pool, feetOf: (pl) => pl?.at ?? null, icon: HOST.REMAINS_FLAT, label: (r) => r.id });
    const n = stand.frame(rows);
    out.stand.push(enc({ rows, n, stood: pool.piles.map((p) => p.feet), ids: pool.piles.map((p) => rows.find((r) => r.items === p.items)?.id ?? null) }));
  }
  const T = HOST.LEGACY_TEXT;
  out.text = J({
    founded: [['of Sentinel', 'bloodline'], ['', 'enduring'], [null, 'x']].map(([s, m]) => T.founded(s, m)),
    seat: T.seat('Wayrest'), seatMoved: T.seatMoved('Wayrest'), seatNowhere: T.seatNowhere, named: T.named('of Sentinel'),
    elder: T.elder('Ysa', 68), born: T.born('Ysa', 'Wayrest'), hunted: T.hunted('Foe', 'Ysa'), lore: T.lore('A', 'B', 'C'),
    noHeir: T.noHeir, heir: T.heir, kin: T.kin, deadLoad: T.deadLoad('Ysa'), retiredLoad: T.retiredLoad('Ysa'), fight: T.fight,
    unTombed: T.unTombed, pending: T.pending, notSaved: T.notSaved, estate: T.estate(1200), bequest: T.bequest('Sword'),
    deed: [T.deed('Wayrest', 'Ysa'), T.deed('', 'Ysa')], deedWaits: [T.deedWaits('Wayrest', 'Ysa'), T.deedWaits('', 'Ysa')],
    remainsName: T.remainsName('Ysa'), remainsFound: T.remainsFound('Ysa'), remainsTaken: T.remainsTaken('Ysa'), remainsReturned: T.remainsReturned('Ysa'),
    rested: [T.rested('Ysa', 'Archery'), T.rested('Ysa', 'Archery', 0), T.rested('Ysa', 'Archery', 2)], attuned: T.attuned('Sword', 3),
    ended: [T.ended('Hlaalu'), T.ended('')], kinSlain: T.kinSlain('Ysa'), kinKilled: T.kinKilled('Ysa'), playAs: T.playAs('Ysa'), notNow: T.notNow,
    notStored: T.notStored, notBorn: T.notBorn('Ysa'), claimed: T.claimed('A', 'B'), retiredKin: T.retiredKin('Ysa'), minor: T.minor('Ysa'),
    spouseKin: T.spouseKin('Ysa'), wedElsewhere: T.wedElsewhere('Ysa'), lineRefused: T.lineRefused('Too big.'), raiseRefused: T.raiseRefused(), raiseUnheard: T.raiseUnheard(),
  });
  return out;
}
