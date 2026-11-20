// The sigil part of the long tail (crates/dfo-tail/src/sigil): src/systems/sigil (sigil.js, setReach.js, sigilSets.js,
// sigilSetPowers.js' fold, sigilBroker.js) and src/scenes/sigilBrokerPool.js, run on seeded inputs and edge cases.
// Every roll's draws are recorded so the Rust replays the same ones.
import { enc, src } from './enc.mjs';

await import('../items/boot.mjs');
const sigil = await import(src('systems/sigil/sigil.js'));
const reach = await import(src('systems/sigil/setReach.js'));
const sets = await import(src('systems/sigil/sigilSets.js'));
const powers = await import(src('systems/sigil/sigilSetPowers.js'));
const broker = await import(src('systems/sigil/sigilBroker.js'));
const pool = await import(src('scenes/sigilBrokerPool.js'));
const { blowRoom } = await import(src('systems/powerCeiling.js'));
const { EMPTY_MODS } = await import(src('systems/entityMods.js'));
const { createEquipTable } = await import(src('characters/equipTable.js'));
const { INSIGNIA } = await import(src('net/insignia.js'));
const eg = await import(src('net/eliteGates/egPay.js'));
const rite = await import(src('net/gate/gateRite.js'));
const gateLaw = await import(src('net/gate/gateLaw.js'));
const { setRealmLocked } = await import(src('systems/item/itemBound.js'));

let seed = 0x5197a;
const rnd = () => {
  seed = (seed + 0x6d2b79f5) >>> 0;
  let t = seed;
  t = Math.imul(t ^ (t >>> 15), t | 1);
  t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
};
const pick = (a) => a[Math.floor(rnd() * a.length)];
const recorder = () => {
  const draws = [];
  return {
    draws,
    rolls: () => {
      const x = rnd();
      draws.push(x);
      return x;
    },
  };
};
const json = (x) => JSON.parse(JSON.stringify(x ?? null));
const session = (online, renown, dueling = false) => {
  sigil.setSigilOnline(online);
  sigil.setSigilRenown(renown ?? 0);
  sigil.setSigilDueling(dueling);
};

const PARTIES = [undefined, null, 1, 2, 3, 4.9, 8, 9, 100, 0, -3, NaN, Infinity, -Infinity, '3', true];
const TIERS = ['magic', 'rare', 'legendary', 'common', 'artifact', ''];
const XPS = [0, 1, 4999, 5000, 7420, 12500, 22499, 22500, 37499, 37500];
const randomSigil = () => {
  const s = { party: pick([1, 2, 3, 7, 8, 0, 1.5, 9]), xp: pick([...XPS, 37501, -1, 2.5, '5000']) };
  if (rnd() < 0.8) s.power = pick([1, 2, 5, 7, 12, 3, 0, 13, 2.5, '5']);
  if (rnd() < 0.4) s.set = pick([...sigil.SIGIL_SET_IDS, 'nope', 5]);
  return s;
};

function grow() {
  const party = PARTIES.map((p) => ({ party: enc(p ?? null), missing: p === undefined, sigilParty: sigil.sigilParty(p), chance: sigil.sigilChance(p) }));
  const records = [null, 5, 'x', [], {}, { power: 5, party: 1, xp: 0 }, { set: 'dagon', party: 1, xp: 0 }];
  for (let i = 0; i < 80; i++) records.push(randomSigil());
  const blows = records.map((s) => ({ sigil: json(s), hasBlow: sigil.sigilHasBlow(s), setId: sigil.sigilSetId(s) }));
  const rolls = [];
  for (let i = 0; i < 300; i++) {
    const tier = pick(TIERS);
    const party = pick([null, 1, 2, 3, 4.9, 8, 9, 100, 0, -3]);
    const r = recorder();
    rolls.push({ tier, party, draws: r.draws, out: sigil.rollSigil(tier, party, r.rolls) });
  }
  const opens = [];
  for (const min of [0, 1, 5, 10, 40])
    for (const online of [false, true])
      for (const renown of [null, 0, 1, 5, 9.5, 10, 40, 2 ** 53, -1]) opens.push({ min, online, renown, out: sigil.renownOpens(min, { online, renown }) });
  const drinks = [];
  for (let i = 0; i < 200; i++) {
    const online = rnd() < 0.85;
    const renown = pick([null, 1, 10, 25, 40]);
    session(online, renown);
    const item =
      rnd() < 0.05
        ? null
        : { name: 'Longsword', sigil: rnd() < 0.1 ? randomSigil() : { power: pick([3, 7]), party: 1, xp: pick(XPS), ...(rnd() < 0.3 ? { set: 'dagon' } : {}) } };
    const before = json(item);
    const xp = pick([0, -5, 1, 10.7, 100, 4999, 5000, 20000, 40000, NaN, Infinity]);
    const out = sigil.drinkSigil(item, xp);
    drinks.push({ online, renown, item: before, xp: enc(xp), out, after: json(item) });
  }
  // the blow: a run of blows on one weapon, its fraction carried
  const blowRuns = [];
  for (let i = 0; i < 60; i++) {
    const online = rnd() < 0.9;
    const renown = pick([null, 1, 10, 20, 40]);
    const dueling = rnd() < 0.1;
    session(online, renown, dueling);
    const weapon = rnd() < 0.08 ? null : { sigil: rnd() < 0.2 ? randomSigil() : { power: pick([2, 5, 7, 12]), party: 1, xp: pick(XPS) } };
    const wraps = rnd() < 0.5 ? { sigil: { power: 4, party: 1, xp: 22500 } } : null;
    const steps = [];
    for (let k = 0; k < 8; k++) {
      const attacker = rnd() < 0.08 ? null : { isPlayer: rnd() < 0.9, peer: rnd() < 0.05 };
      const target = rnd() < 0.05 ? null : { isPlayer: rnd() < 0.08 };
      const damage = pick([0, -3, 1, 7, 10, 23, 55.5, 120, NaN]);
      const estimate = rnd() < 0.15;
      const held = weapon ?? wraps;
      const pct = sigil.sigilPercent(held?.sigil, sigil.sigilRenown());
      const room = blowRoom(pct, 'sigil');
      const out = sigil.sigilBlow(weapon, damage, attacker, target, wraps || estimate ? { wraps, estimate } : null);
      steps.push({ attacker, target, damage: enc(damage), estimate, pct: enc(pct), room: enc(room), out: enc(out) });
    }
    blowRuns.push({ online, renown, dueling, weapon: json(weapon), wraps, steps });
  }
  session(false, null);
  return { party, blows, rolls, opens, drinks, blowRuns, consts: [sigil.SIGIL_CHANCE_BASE, sigil.SIGIL_CHANCE_PER, sigil.SIGIL_XP_MAX] };
}

function reaches() {
  const catchUp = [];
  const xs = [0, -0, -1, 0.5, 1, 7, 100, 1000, 5000, 20000, NaN, Infinity];
  const haves = [undefined, 0, -5, 1000, 4999, 5000, 12000, 12499, 12500, 30000, NaN];
  for (const xp of xs)
    for (const have of haves)
      for (const r of [-1, 0, 1, 2, 4, 7]) catchUp.push({ xp: enc(xp), have: enc(have ?? NaN), reach: r, out: enc(reach.catchUpXp(xp, have, r)) });
  const records = [null, 5, [], {}, { reach: [] }, { reach: 5 }, { reach: { dagon: 2, mora: 4, ruhn: 5, oath: -1, nocturnal: 1.5, malacath: '3', nope: 2, eltheric: 0 } }];
  for (let i = 0; i < 30; i++) {
    const m = {};
    for (const id of sigil.SIGIL_SET_IDS) if (rnd() < 0.4) m[id] = pick([0, 1, 2, 3, 4, 5, -1, 2.5, null]);
    records.push({ reach: m });
  }
  const valid = records.map((r) => ({ r, out: Object.entries(reach.validReachRecord(r)) }));
  const notes = [];
  for (let i = 0; i < 30; i++) {
    reach._resetSetReachForTests();
    const steps = [];
    for (let k = 0; k < 5; k++) {
      const worn = [];
      for (const id of sigil.SIGIL_SET_IDS)
        if (rnd() < 0.25) worn.push([id, Array.from({ length: pick([0, 1, 2, 3, 5]) }, () => pick([0, 1, 2, 3, 4]))]);
      const out = [...reach.noteReach(new Map(worn))];
      steps.push({ worn, out, recorded: sigil.SIGIL_SET_IDS.map((id) => reach.recordedReach(id)) });
    }
    notes.push(steps);
  }
  reach._resetSetReachForTests();
  return { catchUp, valid, notes };
}

const BODY = [[12, 107], [13, 105], [15, 104], [18, 102], [20, 106], [23, 103], [26, 108]];
function wearer(ids) {
  const piece = (group, templateIndex) => {
    const it = { name: `piece ${templateIndex}`, group, templateIndex, sigil: { set: pick(ids), party: 1, xp: pick(XPS) } };
    if (group === 'Weapons' && rnd() < 0.5) it.sigil.power = pick([3, 7, 12]);
    return it;
  };
  const slots = new Array(27).fill(null);
  for (const [slot, tpl] of BODY) if (rnd() < 0.7) slots[slot] = rnd() < 0.85 ? piece('Armor', tpl) : { group: 'Armor', templateIndex: tpl };
  if (rnd() < 0.5) slots[21] = rnd() < 0.6 ? piece('Armor', pick([109, 110, 111, 112])) : piece('Weapons', 120);
  if (rnd() < 0.8)
    slots[19] =
      rnd() < 0.7 ? piece('Weapons', pick([113, 120, 131])) : { name: 'Plain', group: 'Weapons', templateIndex: 120, sigil: { power: 5, party: 1, xp: pick(XPS) } };
  const entity = { isPlayer: true, equip: createEquipTable() };
  slots.forEach((it, i) => (entity.equip.slots[i] = it));
  return { entity, slots };
}
const wire = (slots) => slots.map((it) => (it ? JSON.stringify(it) : null));

function setsPart() {
  const rolls = [];
  for (let i = 0; i < 200; i++) {
    const kind = pick(['world', 'set', 'join']);
    const tier = pick(TIERS);
    const party = pick([null, 1, 3, 8, 20]);
    const r = recorder();
    const out = kind === 'world' ? sets.rollWorldSet(r.rolls) : kind === 'set' ? sets.rollSetSigil(tier, party, r.rolls) : sets.rollSetJoin(r.rolls);
    rolls.push({ kind, tier, party, draws: r.draws, out: out ?? null });
  }
  const stageValues = [];
  for (const pair of [[1, 5], [2, 9], [0, 0], [10, 3], [0.5, 2.5], [-3, 3]])
    for (const st of [0, 1, 2, 3, 4, 5, -1, 2.7, NaN, Infinity, -Infinity]) stageValues.push({ pair, stage: enc(st), out: enc(sets.stageValue(pair, st)) });
  const drinks = [];
  const folds = [];
  for (let n = 0; n < 100; n++) {
    const ids = [pick(sigil.SIGIL_SET_IDS), pick(sigil.SIGIL_SET_IDS)];
    const { entity, slots } = wearer(ids);
    const online = rnd() < 0.9;
    const renown = pick([null, 1, 10, 20, 30, 40]);
    const dueling = rnd() < 0.1;
    const me = rnd() < 0.9;
    session(online, renown, dueling);
    entity.isPlayer = me;
    const tiers = powers.awakeTiersOf(entity);
    const mods = powers.setFold(entity);
    entity.isPlayer = true;
    folds.push({
      slots: wire(slots), online, renown, dueling, me,
      tiers: tiers && [...tiers].map(([id, ts]) => [id, ts.map((t) => (t ? Object.entries(t) : null))]),
      fold: {
        empty: mods === EMPTY_MODS,
        armorParts: mods.armorParts,
        stats: Object.entries(mods.stats),
        skills: Object.entries(mods.skills).map(([k, v]) => [Number(k), v]),
        resist: Object.entries(mods.resist),
        magicka: mods.magicka,
      },
    });
    reach._resetSetReachForTests();
    const pre = [];
    if (rnd() < 0.4) {
      const r = pick([1, 2, 3, 4]);
      pre.push([pick(ids), [r, r]]);
      reach.noteReach(new Map(pre));
    }
    const held = pick([19, 19, 21, null]);
    const before = wire(slots);
    const xp = pick([0, 5, 100, 999.5, 5000, 12500, 40000]);
    const out = sets.drinkWorn(entity, held == null ? null : slots[held], xp, (it) => String(it?.name ?? 'weapon'));
    drinks.push({
      slots: before, online, renown, dueling, pre, held, xp,
      lines: out.lines, rose: out.rose,
      after: wire(slots),
      reach: sigil.SIGIL_SET_IDS.map((id) => reach.recordedReach(id)),
    });
  }
  reach._resetSetReachForTests();
  session(false, null);
  return { rolls, stageValues, worldSetIds: sets.WORLD_SET_IDS, drinks, folds, join: sets.SET_WEAPON_JOIN_IN };
}

const STONE = broker.SIGIL_STONE_TEMPLATE;
const randomPack = () => {
  const pack = [];
  const n = Math.floor(rnd() * 7);
  for (let i = 0; i < n; i++) {
    const r = rnd();
    if (r < 0.6) {
      const st = { group: 'Gems', templateIndex: STONE };
      const c = pick([undefined, undefined, 1, 2, 5, 12, 0, null, '3', -2]);
      if (c !== undefined) st.stackCount = c;
      if (rnd() < 0.2) st.locked = true;
      pack.push(st);
    } else if (r < 0.8) pack.push({ group: 'Weapons', templateIndex: 120 });
    else pack.push(pick([null, 5, 'x', { templateIndex: '570' }]));
  }
  return pack;
};

function brokerPart() {
  const days = [];
  for (const t of [0, 1, 86_399_999, 86_400_000, -1, -86_400_001, 1.79e12, 1_760_000_000_123, NaN, Infinity, -0])
    days.push({ t: enc(t), day: enc(broker.brokerDay(t)), turns: enc(broker.brokerTurnsIn(t)) });
  const packs = [];
  for (let i = 0; i < 80; i++) {
    const pack = randomPack();
    const price = pick([0, 1, 2, 4, 6, 12, 30, -1, 2.5, NaN]);
    const list = rnd() < 0.05 ? pick([null, 'x', {}]) : pack;
    const ref = json(pack);
    const at = (xs) => xs.map((it) => ref.indexOf(it));
    const row = {
      pack: json(pack), list: json(list), price: enc(price),
      stones: at(broker.stonesIn(ref)), count: enc(broker.stoneCount(ref)),
      spendable: at(broker.spendableStonesIn(ref)), locked: at(broker.lockedStonesIn(ref)),
      take: broker.stonesToTake(ref, price).map(({ item, count }) => [ref.indexOf(item), enc(count)]),
    };
    row.spent = broker.spendStones(list, price);
    row.after = json(list);
    packs.push(row);
  }
  const offers = [];
  const OFFERS = [
    null, undefined, 0, 5, 'x', {},
    { id: '3:0', day: 3, price: 4 }, { id: '3:1', day: 3, price: 12 }, { id: '3:2', day: '3', price: 4 }, { id: 7, day: 3, price: 4 },
    { id: '4:0', day: 4, price: '2' }, { id: '4:1', day: 4 }, { id: '4:2', day: 4, price: null }, { id: '4:3', day: NaN, price: 1 },
  ];
  for (const offer of OFFERS)
    for (const day of [null, 3, 4, NaN])
      for (let k = 0; k < 3; k++) {
        const items = randomPack();
        const bought = pick([[], ['3:0'], ['3:1', '4:0'], ['4:3', '3:2']]);
        offers.push({ offer: offer === undefined ? 'undef' : json(offer), day: enc(day), items: json(items), bought, out: enc(broker.brokerOfferState(offer, { items, bought, day })) });
      }
  const records = [
    null, 5, 'x', [], {}, { day: 3 }, { day: 3, ids: [] }, { day: 3.5, ids: [] }, { day: 2 ** 53, ids: [] },
    { day: -4, ids: ['-4:0', '-4:0', '-4:5'] }, { day: 3, ids: ['3:0', 'x'] }, { day: 3, ids: ['3:0', 3] },
    { day: 3, ids: Array.from({ length: 33 }, (_, i) => `3:${i}`) }, { day: 3, ids: Array.from({ length: 32 }, (_, i) => `3:${i % 5}`) },
    { day: 3, ids: ['3:0\n'] }, { day: 3, ids: [':0', '3:', '+3:0', '3:00'] }, { day: 3, ids: ['3:00', '٣:0'] },
  ];
  const valid = records.map((r) => ({ r, out: broker.validBrokerRecord(r) }));
  broker._resetBrokerForTests();
  const marks = [];
  for (let i = 0; i < 40; i++) {
    const day = pick([3, 3, 4, 5]);
    const id = `${day}:${pick([0, 1, 2, 5])}`;
    const none = rnd() < 0.1;
    if (none) broker.markBrokerBought(null);
    else broker.markBrokerBought({ id, day });
    marks.push({ id, day, none, bought: [3, 4, 5, -1].map((d) => broker.brokerBought(d)) });
  }
  broker._resetBrokerForTests();
  const rid = (n) => 'b' + 'a1b2c3d4e5f6g7h8i9j0k1l2m3n4o5p6'.slice(0, n);
  const ROWS = [
    { kind: 'insignia', id: 'title:gatebreaker', embers: 30, rid: rid(15), account: 'acc' },
    { kind: 'insignia', id: 'aura:dagonfire', embers: 50, rid: rid(16), account: 'a'.repeat(64) },
    { kind: 'insignia', id: 'aura:dagonfire', embers: 50, rid: rid(16), account: 'dup' },
    { kind: 'insignia', id: 'aura:dagonfire', embers: 30, rid: rid(17), account: 'acc' },
    { kind: 'insignia', id: 'armory:emberheart', embers: 75, rid: rid(31), account: 'é'.repeat(64) },
    { kind: 'insignia', id: 'armory:emberheart', embers: 75, rid: rid(32), account: 'acc' },
    { kind: 'panoply', id: 'panoply-saber', embers: 20, rid: rid(18), account: '😀'.repeat(32), extra: 1 },
    { kind: 'panoply', id: 'panoply-saber', embers: 20, rid: rid(19), account: '😀'.repeat(33) },
    { kind: 'panoply', id: 'panoply-nope', embers: 20, rid: rid(20), account: 'acc' },
    { kind: 'panoply', id: 'panoply-boots', embers: '20', rid: rid(21), account: 'acc' },
    { kind: 'panoply', id: 'panoply-boots', embers: 20, rid: 'B' + rid(21).slice(1), account: 'acc' },
    { kind: 'panoply', id: 'panoply-boots', embers: 20, rid: rid(14), account: 'acc' },
    { kind: 'panoply', id: 'panoply-boots', embers: 20, rid: rid(22), account: '' },
    { kind: 'other', id: 'panoply-boots', embers: 20, rid: rid(23), account: 'acc' },
    { kind: 'insignia', id: 'title:nope', embers: 0, rid: rid(24), account: 'acc' },
    null, 5, [],
  ];
  const owed = [null, 5, {}, [], ROWS];
  for (let i = 0; i < 40; i++)
    owed.push(
      Array.from({ length: Math.floor(rnd() * 14) }, () => {
        const r = json(pick(ROWS));
        if (r && typeof r === 'object' && !Array.isArray(r) && rnd() < 0.5) r.rid = rid(15 + Math.floor(rnd() * 17));
        return r;
      }),
    );
  const owedCases = owed.map((r) => ({ r, out: broker.validOwed(r) }));
  const answers = [
    null, undefined, 5, {}, { ok: true }, { ok: false }, { ok: false, error: 'no-session' }, { ok: false, error: 'offline' },
    { ok: false, status: 400 }, { ok: false, status: 499.5 }, { ok: false, status: 500 }, { ok: false, status: 503, error: 'x' },
    { ok: false, status: '400' }, { ok: 1 }, { ok: '' },
  ];
  const unheard = answers.map((r) => ({ r: r === undefined ? 'undef' : json(r), out: broker.insigniaUnheard(r) }));
  const wares = [
    null, {}, { bound: true }, { bound: true, stonesPaid: 4 }, { bound: true, stonesPaid: 1 }, { bound: true, stonesPaid: 6 },
    { bound: true, stonesPaid: 12 }, { bound: true, stonesPaid: 13 }, { bound: 1, stonesPaid: 4 }, { bound: true, stonesPaid: 4.5 },
    { bound: true, stonesPaid: '4' }, { bound: true, stonesPaid: -4 }, { bound: true, stonesPaid: 0 }, { bound: true, stonesPaid: 4, equipSlot: 3 },
    { bound: true, stonesPaid: 4, equipSlot: null }, { bound: true, stonesPaid: 4, locked: true }, { bound: true, stonesPaid: 4, provenance: 'p1' },
    { bound: true, stonesPaid: 4, uid: 'u1' }, { bound: true, stonesPaid: 4, uid: 'u2', provenance: 7 },
  ];
  const dismantle = [];
  for (const realm of [[], ['p1', 'u1']]) {
    setRealmLocked(realm);
    for (const w of wares) dismantle.push({ item: w, realm, stones: broker.dismantleStones(w), refusal: w ? broker.dismantleRefusal(w) : null });
  }
  setRealmLocked([]);
  const ns = [0, 1, 2, 3, 6, 12, 1.5, -1];
  const words = ns.map((n) => ({ n, stones: broker.stonesText(n), ask: broker.dismantleAsk('The Warden', n), instead: broker.DISMANTLE_INSTEAD(n), done: broker.DISMANTLED('Ebony Helm', n) }));
  const ITEMS = [null, {}, { sigil: { set: 'mora' } }, { sigil: { set: 'ruhn' } }, { sigil: { set: 'nope' } }, { sigil: { set: 5 } }, { sigil: { set: 'oath' } }, { sigil: { set: 'toString' } }];
  const names = ITEMS.map((it) => ({ item: it, ware: broker.wareName('The Warden', it), offer: broker.offerSetName(it?.sigil ?? null) }));
  return {
    days, packs, offers, valid, marks, owedCases, unheard, dismantle, words, names,
    worn: broker.DISMANTLE_WORN('Ebony Helm'),
    refusals: Object.entries(broker.BROKER_REFUSALS),
    owedText: broker.BROKER_OWED_TEXT,
    prices: Object.entries(broker.BROKER_PRICES),
    insignia: INSIGNIA.map((r) => [r.id, r.price]),
    panoply: eg.EG_PANOPLY_IDS,
    sink: eg.EG_SINK_EMBERS,
    consts: [broker.BROKER_DAY_MS, broker.BROKER_LEGENDARY_IN, broker.OWED_MAX, broker.BROKER_DISMANTLE_SHARE, broker.SIGIL_STONE_TEMPLATE],
    vendors: [broker.BROKER_OWED_VENDOR, broker.BROKER_SAVE_VENDOR, reach.SET_REACH_SAVE_VENDOR],
    places: broker.BROKER_ARMOR_PLACES.map((p) => (p === 'shield' ? null : p)),
    shields: broker.BROKER_SHIELDS,
    weapons: broker.BROKER_WEAPONS,
  };
}

function poolPart() {
  const gateDays = [];
  for (let d = 0; gateDays.length < 6 && d < 20000; d++) if (gateLaw.isGateDay(d)) gateDays.push(d);
  const spots = [...gateDays, 0, 1, 7, 123456].map((day) => ({ day, rite: rite.riteLocalOf(day), gate: gateLaw.gateSpotLocal(day), out: pool.cageSpotLocal(day) }));
  const places = [];
  const SITES = [null, { day: 'x', px: 1, py: 1 }, { day: 2.5, px: 1, py: 1 }];
  for (const day of gateDays.slice(0, 3)) for (const [px, py] of [[100, 200], [1200, 600], [3000, 1400]]) SITES.push({ day, px, py });
  for (const site of SITES) {
    const ok = !!site && Number.isSafeInteger(site.day);
    const w = ok ? rite.riteWindow(site.day) : { from: 0, to: 0 };
    for (const nowMs of [w.from - 1, w.from, w.to + 5000, w.from + 30 * 3600_000]) {
      const t = [(site?.px ?? 0) * 2, 3, (site?.py ?? 0) * -2];
      for (const ground of [7.25, NaN]) {
        const stands = ok && rite.cageStands(site.day, nowMs);
        const out = pool.brokerPlace(site, nowMs, () => t, (x, z) => ground + x * 0.001 - z * 0.002);
        places.push({ site, stands, t, ground: enc(ground), spot: ok ? pool.cageSpotLocal(site.day) : null, out });
      }
    }
  }
  const traps = [];
  for (let i = 0; i < 300; i++) {
    const at = rnd() < 0.05 ? null : [rnd() * 10, rnd() * 2, rnd() * 10];
    const f = rnd() < 0.05 ? null : at ? [at[0] + (rnd() - 0.5) * 5, at[1] + (rnd() - 0.5) * 6, at[2] + (rnd() - 0.5) * 5] : [1, 1, 1];
    const rest = (rnd() - 0.5) * 8;
    traps.push({ at, f, rest, cage: pool.cageTraps(at, rest, f), post: pool.postTraps(at, f) });
  }
  const facing = [];
  for (let i = 0; i < 200; i++) {
    const at = [rnd() * 10, 0, rnd() * 10];
    const feet = rnd() < 0.1 ? null : rnd() < 0.05 ? [...at] : [at[0] + (rnd() - 0.5) * 30, 1, at[2] + (rnd() - 0.5) * 30];
    const rest = (rnd() - 0.5) * 7;
    facing.push({ at, feet, rest, out: pool.brokerFacing(at, rest, feet) });
  }
  const turns = [];
  for (let i = 0; i < 300; i++) {
    const yaw = (rnd() - 0.5) * 20;
    const want = rnd() < 0.05 ? yaw : (rnd() - 0.5) * 20;
    const dt = pick([0, 0.016, 0.1, 1, 5, -1, NaN]);
    const rate = pick([undefined, 2.4, 0.5, 10]);
    turns.push({ yaw, want, dt: enc(dt), rate: rate ?? pool.BROKER_TURN_RATE, out: enc(pool.turnToward(yaw, want, dt, rate)) });
  }
  // her cage's door and her presses, frame by frame through the pool itself (a pixel past the Bay)
  const runs = [];
  for (const day of gateDays.slice(0, 4)) {
    const w = rite.riteWindow(day);
    let t = w.from + 1000;
    let freed = false;
    let freedAt = NaN;
    let feet = null;
    const said = [];
    const b = pool.createSigilBroker({
      site: () => ({ day, px: 1500, py: 700 }),
      pixelTranslation: () => [10, 0, -20],
      heightAt: () => 4,
      now: () => t,
      freed: () => freed,
      freedAt: () => freedAt,
      feet: () => feet,
      say: (s) => said.push(s),
      open: () => said.push('<open>'),
    });
    const frames = [];
    for (let k = 0; k < 40; k++) {
      t += pick([16, 500, 1500, 4000, 400_000]);
      if (!freed && rnd() < 0.12) {
        freed = true;
        freedAt = pick([NaN, t - 10_000_000, t - 100]);
      }
      const her = b.state().at?.feet ?? [0, 4, 0];
      feet = rnd() < 0.15 ? null : rnd() < 0.7 ? [her[0] + (rnd() - 0.5) * 120, 4, her[2] + (rnd() - 0.5) * 40] : [her[0] + 500, 4, her[2]];
      said.length = 0;
      const at = b.frame(0.1);
      const mode = pick(['grab', 'info', 'steal', 'talk']);
      const said0 = [...said];
      said.length = 0;
      const pressed = at ? b.activate(`broker:${day}`, mode) : false;
      frames.push({
        t, freed, freedAt: enc(freedAt), feet, at: at ? { feet: at.feet, rest: at.rest } : null, mode, pressed,
        said: said0, press: [...said], stands: b.stands(), hover: at ? b.hoverName(`broker:${day}`).subs[0] : null,
      });
    }
    runs.push({ day, until: w.to + rite.RITE_GRACE_MS, rite: rite.riteLocalOf(day), gate: gateLaw.gateSpotLocal(day), frames });
  }
  const T = pool.BROKER_TEXT;
  return {
    spots, places, traps, facing, turns, runs,
    text: [T.name, T.trade, T.caged, T.info, T.steal, T.held, T.lost, T.freed, T.gone],
    consts: [
      pool.BROKER_MOBILE, pool.CAGE_R, pool.CAGE_TURN, pool.BROKER_REACH, pool.BROKER_NOTICE_M, pool.BROKER_TURN_RATE, pool.BROKER_FREED_SAY_M,
      pool.BROKER_SHUT_SEEN_MS, pool.BROKER_GROUND_EVERY, pool.BROKER_BODY_R, pool.BROKER_BODY_H, pool.BROKER_BOX_HX, pool.BROKER_BOX_HZ, pool.BROKER_BOX_H,
    ],
  };
}

export async function run() {
  return { grow: grow(), reach: reaches(), sets: setsPart(), broker: brokerPart(), pool: poolPart() };
}
