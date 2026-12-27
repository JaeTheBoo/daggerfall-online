// The game server's journal, read back: each line it writes about a seat as an event, and a digest of the events
// per character. The patterns are the server's own log lines (game-server/src), so a line this file cannot read is
// counted, never dropped in silence: a new line the server learns shows up as unread until a pattern is added here.
import { LOOT_REFUSALS } from '../../game-server/src/loot.js';

/** A journald prefix: `-o short`, `-o short-iso` or `-o short-precise`. `-o cat` lines carry none. */
const JOURNAL_PREFIX =
  /^(?:\d{4}-\d\d-\d\dT[\d:.]+(?:[+-]\d\d:?\d\d|Z)?|[A-Z][a-z]{2} [ \d]\d [\d:.]+) \S+ [^:\s]+(?:\[\d+\])?: /;

/** One line with its journald prefix, if any, taken off. */
export function stripJournal(line) {
  return String(line).replace(/\r$/, '').replace(JOURNAL_PREFIX, '');
}

/** Bot characters by name: the load harness's handles and this kit's own. */
export const BOT_NAME = /^(?:LoadBot|Load Bot |GsBot)/;

/** The reasons a flag names (shadow.js FIX_WHY and the reported-only ones). */
const FLAG_WHY = 'ahead|up|wall|free|jump|outside|placed|act|turn|unfixed';

/** Per-seat lines: [kind, pattern, fields from the match]. The name is group 1 and the room group 2 where it has one. */
const SEAT_LINES = [
  [
    'flag',
    new RegExp(`^shadow: (.+) in (\\S+) (${FLAG_WHY}) ([\\d.]+) m at (\\S+)$`),
    (m) => ({ why: m[3], metres: +m[4], at: m[5] }),
  ],
  [
    'uncaused',
    /^shadow: (.+) in (\S+) placed with no cause the server knows ([\d.]+) m at (\S+)$/,
    (m) => ({ metres: +m[3], at: m[4] }),
  ],
  ['statsPast', /^stats: (.+) claimed past the record: (.*)$/, (m) => ({ over: m[2] })],
  ['sheetRefused', /^sheet: (.+)'s read was refused, so it stands on the stock sheet$/, () => ({})],
  [
    'sheetNoRecord',
    /^sheet: (.+) has no record, stood at level (\d+), held: (.*)$/,
    (m) => ({ level: +m[2], held: m[3] }),
  ],
  ['sheetLate', /^sheet: (.+)'s record came after the welcome and is its sheet now$/, () => ({})],
  ['passRefused', /^pass: (.+) in (\S+) showed a pass the relay did not seal for it$/, () => ({})],
  [
    'passHeld',
    /^pass: (.+) in (\S+) showed no pass the relay sealed for this room: out of the fight and its loot until one opens$/,
    () => ({}),
  ],
  [
    'passOpened',
    /^pass: (.+) in (\S+) opened its pass (\d+) ms after its welcome: in the fight$/,
    (m) => ({ ms: +m[3] }),
  ],
  ['idTaken', /^seat: (.+) in (\S+) named (\S+), which another seat answers to: named nobody$/, (m) => ({ id: m[3] })],
  [
    'allyRefused',
    /^ally: (.+) in (\S+): (\d+) companion blows refused, the last for (.*)$/,
    (m) => ({ n: +m[3], why: m[4] }),
  ],
  ['restRefused', /^rest: (.+) in (\S+) asked for an encounter: refused, (.*)$/, (m) => ({ why: m[3] })],
  [
    'restStood',
    /^rest: (.+) in (\S+) asked for an encounter: (a .+ stands as \d+|no spot or no foe)$/,
    (m) => ({ what: m[3] }),
  ],
  [
    'lootRefused',
    /^loot: (.+) in (\S+) refused (a claim|\S+) on (\S+): (\w+)(?: \(body at [^)]*\))?$/,
    (m) => ({ id: m[3], canon: m[4], why: m[5] }),
  ],
  ['shotRefused', /^shots: (.+) in (\S+) loosed a shot refused for (.*)$/, (m) => ({ why: m[3] })],
  ['blowRefused', /^blows: (.+) in (\S+) refused a blow for (.*) \((\d+) so far\)$/, (m) => ({ why: m[3], n: +m[4] })],
  [
    'blowOnNothing',
    /^blows: (.+) in (\S+) struck foe (\d+), which (.*) \((\d+) so far\)$/,
    (m) => ({ foe: +m[3], what: m[4], n: +m[5] }),
  ],
  ['bowMalformed', /^shots: (.+) in (\S+) holds a bow its record cannot roll, passed over$/, () => ({})],
  ['bowUnheld', /^shots: (.+) in (\S+) loosed a bow its record does not hold: no strike spell is cast$/, () => ({})],
  [
    'roundsPast',
    /^shots: (.+) in (\S+) shot past the (\d+) (?:conjured )?rounds its record holds$/,
    (m) => ({ rounds: +m[3] }),
  ],
  ['bookPast', /^spells: (.+) in (\S+) cast (.+), past its record's book$/, (m) => ({ spell: m[3] })],
  ['conditionPast', /^spells: (.+) in (\S+) used (.+) past its record's condition$/, (m) => ({ item: m[3] })],
  ['itemUnheld', /^spells: (.+) in (\S+) cast from an item its record does not hold$/, () => ({})],
  ['reflectRefused', /^spells: (.+) in (\S+) reflected a spell the server did not reflect$/, () => ({})],
  ['outOfFight', /^vitals: (.+) in (\S+) sent a (\w+) while out of the fight$/, (m) => ({ kind: m[3] })],
  ['unserved', /^vitals: (.+) in (\S+) sends no health, so it is seated without the foes$/, () => ({})],
  ['rejoinedDead', /^vitals: (.+) in (\S+) joined again after its death, at (\d+) health$/, (m) => ({ health: +m[3] })],
  ['wouldDie', /^vitals: (.+) in (\S+) would have died \((.*)\)$/, (m) => ({ why: m[3] })],
  ['died', /^vitals: (.+) in (\S+) died on the server's count \((.*)\)$/, (m) => ({ why: m[3] })],
  [
    'fell',
    /^vitals: (.+) in (\S+) fell \((.*?)\): the count at (-?\d+) of (\d+); (.*)$/,
    (m) => ({ why: m[3], count: +m[4], max: +m[5], blows: m[6] }),
  ],
  [
    'doorPast',
    /^vitals: (.+) in (\S+) claimed its door kept (\d+) health( and a death save)? past what its record reaches$/,
    (m) => ({ health: +m[3], save: !!m[4] }),
  ],
  [
    'maxPast',
    /^vitals: (.+) in (\S+) shows (\d+) health at most, past the (\d+) the server allows$/,
    (m) => ({ shown: +m[3], max: +m[4] }),
  ],
  [
    'risePast',
    /^vitals: (.+) in (\S+) rose (\d+) health past what the server can account for$/,
    (m) => ({ health: +m[3] }),
  ],
  ['potionsPast', /^vitals: (.+) in (\S+) drank past the (\d+) potions its record holds$/, (m) => ({ potions: +m[3] })],
  [
    'spentPast',
    /^vitals: (.+) in (\S+) spent (\d+) (magicka|fatigue) with (\d+) left on the count$/,
    (m) => ({ n: +m[3], pool: m[4], left: +m[5] }),
  ],
  [
    'poolPast',
    /^vitals: (.+) in (\S+) rose (\d+) (magicka|fatigue) past what the server can account for$/,
    (m) => ({ n: +m[3], pool: m[4] }),
  ],
  ['allyStandFailed', /^ally: \S+ could not stand a (\d+) for (.+): (.*)$/, (m) => ({ species: +m[1], why: m[3] }), 2],
  ['creditDeclined', /^uses: (.+) in (\S+) earned no credit for (.*)$/, (m) => ({ why: m[3] })],
];

/** Lines about the server or a room, with no seat. */
const SERVER_LINES = [
  ['grantFeed', /^grant feed: (.*)$/],
  // the balance log's sums (game-server/src/balanceLog.js) and the swing watch's (game-server/src/swingWatch.js), read by
  // their own queries and never by this digest
  ['balance', /^balance: \{/],
  ['swingWatch', /^swing watch: \{/],
  ['thrown', /^frame: (\d+) threw, the last from (.+) in (\S+): (.*)$/],
  ['roomFault', /^(?:room|loot): \S+ (?:threw|kept nothing)/],
  ['foes', /^(?:foes|rest|build): /],
  ['kin', /^kin: /],
  ['seatRead', /^seat: /],
  ['flights', /^flights: /],
  ['worker', /^worker \d+: /],
  ['main', /^main: /],
  ['ticks', /^rooms \d+ ticks /],
  ['listening', /^game server listening /],
  ['service', /^(?:Started|Stopping|Stopped|dfo-[\w-]+\.service:) /],
];

/** The leave line's parts after the shadow's summary, each a pattern on the whole tail. */
const n = (s) => (s == null ? 0 : +s);
const reasons = (list) => {
  const out = {};
  for (const part of (list ?? '').split(', ')) {
    const m = /^(\d+) (?:for )?(.+)$/.exec(part);
    if (m) out[m[2]] = (out[m[2]] ?? 0) + +m[1];
  }
  return out;
};

/** A leave line's summary (seats.js seatLeave), read into numbers. Null when it is not one. */
export function readLeave(tail) {
  const shadow =
    /^(\d+) batches judged, (\d+) free, (\d+) anchored, (\d+) flags(?:, (\d+) fixes, (\d+) batches from before one)?/.exec(
      tail,
    );
  if (!shadow) return null;
  const out = {
    judged: +shadow[1],
    free: +shadow[2],
    anchored: +shadow[3],
    flags: +shadow[4],
    fixes: n(shadow[5]),
    stale: n(shadow[6]),
  };
  const blows =
    /, (\d+) blows landed, (\d+) refused(?: \(([^)]*)\))?(?:, (\d+) blows on a foe the server does not hold)?(?:, (\d+) on a fallen foe)?(?:, (\d+) rest asks refused)?/.exec(
      tail,
    );
  out.blows = {
    landed: n(blows?.[1]),
    refused: n(blows?.[2]),
    why: reasons(blows?.[3]),
    unheld: n(blows?.[4]),
    fallen: n(blows?.[5]),
  };
  out.restAsksRefused = n(blows?.[6]);
  const allies = /, (\d+) companion blows landed, (\d+) refused(?: \(([^)]*)\))?/.exec(tail);
  out.allies = { landed: n(allies?.[1]), refused: n(allies?.[2]), why: reasons(allies?.[3]) };
  const shots =
    /, (\d+) shots flown, (\d+) landed, (\d+) refused(?: \(([^)]*)\))?(?:, (\d+) past its record's rounds)?/.exec(tail);
  out.shots = {
    flown: n(shots?.[1]),
    landed: n(shots?.[2]),
    refused: n(shots?.[3]),
    why: reasons(shots?.[4]),
    pastRounds: n(shots?.[5]),
  };
  out.shots.bowMalformed = tail.includes(', a bow its record cannot roll passed over');
  const casts = /, (\d+) casts, (\d+) landed, (\d+) refused/.exec(tail);
  const castPart = (re) => n(re.exec(tail)?.[1]);
  out.casts = {
    cast: n(casts?.[1]),
    landed: n(casts?.[2]),
    refused: n(casts?.[3]),
    pastBook: castPart(/, (\d+) past the record's book/),
    reflectionsRefused: castPart(/, (\d+) reflections refused/),
    strikes: castPart(/, (\d+) strike spells/),
    itemUnheld: castPart(/, (\d+) from an item its record does not hold/),
    pastCondition: castPart(/, (\d+) past an item's condition/),
  };
  out.loot = {};
  const loot = tail.indexOf('loot claims refused: ');
  if (loot >= 0) {
    for (const part of tail.slice(loot + 'loot claims refused: '.length).split(', ')) {
      const m = /^(\d+) (\w+)$/.exec(part);
      if (!m || !LOOT_REFUSALS.includes(m[2])) break;
      out.loot[m[2]] = +m[1];
    }
  }
  const rises = /, (\d+) rises past the count \((\d+) health, (\d+) at most\)/.exec(tail);
  const cuts = /, (\d+) cuts \((\d+) health\)/.exec(tail);
  const claims = /, (\d+) claims past the record \((\d+) health, (\d+) saves\)/.exec(tail);
  const magicka = /, magicka (\d+) past the count, (\d+) casts past it/.exec(tail);
  const refusedOut = /, refused while out: (.*)$/.exec(tail);
  out.vitals = {
    rises: n(rises?.[1]),
    risenHealth: n(rises?.[2]),
    riseMost: n(rises?.[3]),
    cuts: n(cuts?.[1]),
    cutHealth: n(cuts?.[2]),
    claimsPast: n(claims?.[1]),
    claimedHealth: n(claims?.[2]),
    savesDenied: n(claims?.[3]),
    deaths: n(/, (\d+) deaths(?:,|$)/.exec(tail)?.[1]),
    wouldDie: n(/, (\d+) deaths it would have called/.exec(tail)?.[1]),
    magickaPast: n(magicka?.[1]),
    castsPastMagicka: n(magicka?.[2]),
    fatiguePast: n(/, fatigue (\d+) past the count/.exec(tail)?.[1]),
    refusedOut: reasons(refusedOut?.[1]),
  };
  return out;
}

/**
 * One journal line as an event: `{ kind, name?, room?, ...fields }`, `{ kind: 'server', what }` for a line about the
 * server, or `{ kind: 'unread', text }` for one no pattern knows.
 */
export function readGsLine(line) {
  const text = stripJournal(line).trim();
  if (!text) return null;
  const left = /^left: (.*) from (\S+): (\d+ batches judged.*)$/.exec(text);
  if (left) {
    const summary = readLeave(left[3]);
    if (summary) return { kind: 'left', name: left[1], room: left[2], ...summary };
  }
  for (const [kind, re, fields, nameAt = 1] of SEAT_LINES) {
    const m = re.exec(text);
    if (m)
      return {
        kind,
        name: m[nameAt],
        ...(nameAt === 1 && /^(?:dungeon|interior|world|wild)/.test(m[2] ?? '') ? { room: m[2] } : {}),
        ...fields(m),
      };
  }
  for (const [what, re] of SERVER_LINES) if (re.test(text)) return { kind: 'server', what, text };
  return { kind: 'unread', text };
}

/** A character's tally, empty. */
function tally(name, bot) {
  return {
    name,
    bot,
    rooms: new Set(),
    seenIn: new Set(),
    visits: 0,
    refusals: {
      blows: 0,
      blowReasons: {},
      allies: {},
      shots: {},
      casts: 0,
      loot: {},
      restAsks: 0,
      reflections: 0,
      itemUnheld: 0,
      whileOut: {},
    },
    past: {
      stats: [],
      door: 0,
      doorHealth: 0,
      savesDenied: 0,
      maxShown: 0,
      potions: 0,
      book: 0,
      condition: 0,
      rounds: 0,
      magicka: 0,
      fatigue: 0,
      castsPastMagicka: 0,
    },
    health: { rises: 0, risenHealth: 0, riseMost: 0, cuts: 0, cutHealth: 0, wouldDie: 0, deaths: 0 },
    flags: {},
    fixes: 0,
    staleBatches: 0,
    other: {
      judged: 0,
      free: 0,
      anchored: 0,
      blowsLanded: 0,
      companionBlows: 0,
      shotsFlown: 0,
      shotsLanded: 0,
      casts: 0,
      castsLanded: 0,
      strikes: 0,
    },
    sheet: [],
    lines: 0,
  };
}

const add = (into, from) => {
  for (const [k, v] of Object.entries(from)) into[k] = (into[k] ?? 0) + v;
};

/**
 * The digest of a journal: per character, its refusals by kind and reason, its claims past the record, its health
 * past the count, its flags and the times its body was put back, and its leave lines' other counts. The leave line
 * holds a seat's counts, so they are taken from it; a line that tells of one event the first time it happens is
 * read as evidence and counted where no leave line covers it. `bots` names extra bot characters.
 */
export function digestOf(lines, { bots = new Set(), botName = BOT_NAME } = {}) {
  const people = new Map();
  const server = { lines: 0, grantFeed: [], thrown: [], faults: [], unread: [], kinds: {} };
  const who = (name) => {
    if (!people.has(name)) people.set(name, tally(name, botName.test(name) || bots.has(name)));
    return people.get(name);
  };
  const told = new Map();
  const toldAmount = new Map();
  for (const line of lines) {
    const e = readGsLine(line);
    if (!e) continue;
    if (e.kind === 'unread') {
      server.unread.push(e.text);
      continue;
    }
    if (e.kind === 'server') {
      server.lines++;
      server.kinds[e.what] = (server.kinds[e.what] ?? 0) + 1;
      if (e.what === 'grantFeed') server.grantFeed.push(e.text);
      if (e.what === 'thrown') server.thrown.push(e.text);
      if (e.what === 'roomFault') server.faults.push(e.text);
      continue;
    }
    const t = who(e.name);
    t.lines++;
    if (e.kind === 'left') {
      t.rooms.add(e.room);
      t.visits++;
      t.refusals.blows += e.blows.refused;
      add(t.refusals.blowReasons, e.blows.why);
      t.refusals.restAsks += e.restAsksRefused;
      add(t.refusals.allies, e.allies.why);
      if (e.allies.refused && !Object.keys(e.allies.why).length) add(t.refusals.allies, { unsaid: e.allies.refused });
      add(t.refusals.shots, e.shots.why);
      t.refusals.casts += e.casts.refused;
      t.refusals.reflections += e.casts.reflectionsRefused;
      t.refusals.itemUnheld += e.casts.itemUnheld;
      add(t.refusals.loot, e.loot);
      add(t.refusals.whileOut, e.vitals.refusedOut);
      t.past.door += e.vitals.claimsPast;
      t.past.doorHealth += e.vitals.claimedHealth;
      t.past.savesDenied += e.vitals.savesDenied;
      t.past.book += e.casts.pastBook;
      t.past.condition += e.casts.pastCondition;
      t.past.rounds += e.shots.pastRounds;
      t.past.magicka += e.vitals.magickaPast;
      t.past.castsPastMagicka += e.vitals.castsPastMagicka;
      t.past.fatigue += e.vitals.fatiguePast;
      t.health.rises += e.vitals.rises;
      t.health.risenHealth += e.vitals.risenHealth;
      t.health.riseMost = Math.max(t.health.riseMost, e.vitals.riseMost);
      t.health.cuts += e.vitals.cuts;
      t.health.cutHealth += e.vitals.cutHealth;
      t.health.wouldDie += e.vitals.wouldDie;
      t.health.deaths += e.vitals.deaths;
      t.fixes += e.fixes;
      t.staleBatches += e.stale;
      add(t.other, {
        judged: e.judged,
        free: e.free,
        anchored: e.anchored,
        blowsLanded: e.blows.landed,
        companionBlows: e.allies.landed,
        shotsFlown: e.shots.flown,
        shotsLanded: e.shots.landed,
        casts: e.casts.cast,
        castsLanded: e.casts.landed,
        strikes: e.casts.strikes,
      });
      continue;
    }
    if (e.kind === 'flag') t.flags[e.why] = (t.flags[e.why] ?? 0) + 1;
    else if (e.kind === 'statsPast') t.past.stats.push(e.over);
    else if (e.kind === 'maxPast') t.past.maxShown = Math.max(t.past.maxShown, e.shown);
    else if (e.kind === 'potionsPast') t.past.potions++;
    else if (e.kind.startsWith('sheet')) t.sheet.push(e.kind);
    if (e.room) t.seenIn.add(e.room);
    // Lines told once a visit stand for what no leave line has yet counted (a seat still seated as the window ends).
    const key = `${e.name}\n${e.kind}${e.pool ? `:${e.pool}` : ''}`;
    told.set(key, (told.get(key) ?? 0) + 1);
    toldAmount.set(key, (toldAmount.get(key) ?? 0) + (e.health ?? e.n ?? 0));
  }
  for (const [key, count] of told) {
    const [name, kind] = key.split('\n');
    const t = people.get(name);
    const amount = toldAmount.get(key) ?? 0;
    if (kind === 'risePast' && !t.health.rises) {
      t.health.rises = count;
      t.health.risenHealth = amount;
    }
    if (kind === 'wouldDie' && !t.health.wouldDie) t.health.wouldDie = count;
    if (kind === 'died' && !t.health.deaths) t.health.deaths = count;
    if (kind === 'doorPast' && !t.past.door) {
      t.past.door = count;
      t.past.doorHealth = amount;
    }
    if (kind === 'bookPast' && !t.past.book) t.past.book = count;
    if (kind === 'roundsPast' && !t.past.rounds) t.past.rounds = count;
    if (kind === 'conditionPast' && !t.past.condition) t.past.condition = count;
    if (kind === 'itemUnheld' && !t.refusals.itemUnheld) t.refusals.itemUnheld = count;
    if (kind === 'reflectRefused' && !t.refusals.reflections) t.refusals.reflections = count;
    if (kind === 'spentPast:magicka' && !t.past.castsPastMagicka) t.past.castsPastMagicka = count;
    if (kind === 'poolPast:magicka' && !t.past.magicka) t.past.magicka = amount;
    if (kind === 'poolPast:fatigue' && !t.past.fatigue) t.past.fatigue = amount;
  }
  // The leave line names the seat's room; a loot line names the room's loot key, so it stands only when no leave does.
  const out = [...people.values()].map(({ seenIn, ...t }) => ({
    ...t,
    rooms: [...(t.rooms.size ? t.rooms : seenIn)],
  }));
  out.sort((a, b) => Number(a.bot) - Number(b.bot) || a.name.localeCompare(b.name));
  return { characters: out, server, told: Object.fromEntries(told) };
}

/** Whether a character's tally holds anything the server refused, logged past the record, cut or flagged. */
export function flagged(t) {
  const r = t.refusals;
  const any = (o) => Object.values(o).some((v) => v > 0);
  return (
    r.blows + r.casts + r.restAsks + r.reflections + r.itemUnheld > 0 ||
    any(r.allies) ||
    any(r.shots) ||
    any(r.loot) ||
    any(r.whileOut) ||
    t.past.stats.length > 0 ||
    t.past.door + t.past.maxShown + t.past.potions + t.past.book + t.past.condition + t.past.rounds > 0 ||
    t.past.magicka + t.past.fatigue + t.past.castsPastMagicka > 0 ||
    t.health.rises + t.health.cuts + t.health.wouldDie > 0 ||
    any(t.flags)
  );
}
