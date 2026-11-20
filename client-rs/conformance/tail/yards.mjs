// The yards as the JS answers them (crates/dfo-tail/src/yards): the yard cell law, the draw range, the push, the
// merchant yards, the shipyard's counter, the fleet's record readers and a yard lamp's slot. Inputs go through JSON
// first, so the JS reads what the Rust reads.
import { enc, src } from './enc.mjs';

const cell = await import(src('net/yardCellLaw.js'));
const range = await import(src('net/yardRange.js'));
const push = await import(src('net/yardPush.js'));
const words = await import(src('net/yardWordLaw.js'));
const sync = await import(src('scenes/yardCellSync.js'));
const merchant = await import(src('systems/merchantYards.js'));
const ship = await import(src('systems/shipyards.js'));
const acts = await import(src('systems/yardActs.js'));
const home = await import(src('scenes/homeYards.js'));

const J = (x) => (x === undefined ? null : JSON.parse(JSON.stringify(x)));
const mulberry = (seed) => () => {
  seed = (seed + 0x6d2b79f5) >>> 0;
  let t = seed;
  t = Math.imul(t ^ (t >>> 15), t | 1);
  t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
};
const R = mulberry(0x9a4d);
const pick = (a) => a[Math.floor(R() * a.length)];
const int = (lo, hi) => lo + Math.floor(R() * (hi - lo + 1));

const ODD = [null, true, false, 0, -1, 1.5, 'x', '', '3', [], {}, [1, 2], 1e21, 65536, 65537, 2 ** 53];

function cellLaw() {
  const asks = [
    null, 5, [], {}, { mapId: 1, cells: [[0, 0]] }, { mapId: 0, cells: [[0, 0]] }, { mapId: 4294967295, cells: [[65536, 3]] },
    { mapId: 4294967296, cells: [[1, 1]] }, { mapId: 7, cells: [] }, { mapId: 7, cells: [[1, 0], [1, 2]] },
    { mapId: 7, cells: [[1, -1]] }, { mapId: 7, cells: [[1, 1.5]] }, { mapId: 7, cells: [[65537, 0]] }, { mapId: 7, cells: [[2, 0, 1]] },
    { mapId: 7, cells: [['2', 0]] }, { mapId: 7, cells: Array.from({ length: 65 }, (_, i) => [i, i]) },
    { mapId: 7, cells: Array.from({ length: 66 }, (_, i) => [i, i]) }, { mapId: 1.5, cells: [[0, 0]] }, { mapId: '7', cells: [[0, 0]] },
  ];
  for (let i = 0; i < 30; i++) {
    const n = int(1, 6);
    asks.push({ mapId: pick([1, 99, 123456789, 4294967295]), cells: Array.from({ length: n }, () => [pick([int(0, 70), 65536, -1, 0.5]), pick([0, int(1, 9), -2])]) });
  }
  const keys = [0, 1, 255, 256, 257, 16777215, 16777216, 33554432, -1, -256, 1.5, 1e12];
  return {
    of: keys.map((k) => ({ in: k, out: enc(cell.yardCellOf(k)) })),
    ok: ODD.map((v) => ({ in: J(v), out: cell.yardCellOk(J(v)) })),
    keys: [0, 1, 65535, 65536].map((c) => ({ in: c, out: cell.yardCellKeys(c) })),
    ask: asks.map((a) => ({ in: J(a), out: J(cell.yardCellAskOf(J(a))) })),
    range: [...ODD, 75, 150, 300, 301].map((v) => ({ in: J(v), out: enc(range.yardRangeOf(J(v))) })),
    retry: [-5, 0, 1, 2, 3, 5, 6, 10, 100, 1e6, 1.5, NaN, Infinity].map((n) => ({ in: enc(n), out: enc(sync.yardRetryMs(n)) })),
    consts: {
      max: cell.YARD_CELL_MAX, askMax: cell.YARD_CELLS_ASK_MAX, piecesMax: cell.YARD_CELL_PIECES_MAX, drawM: range.YARD_DRAW_M,
      tiers: range.YARD_RANGE_TIERS, ttl: sync.YARD_TOWN_TTL_MS, askM: sync.YARD_ASK_M, keepMargin: sync.YARD_KEEP_MARGIN_M,
      slow: sync.YARD_SLOW_POLL_MS, slowMax: sync.YARD_SLOW_POLL_MAX_MS, pushWait: sync.YARD_PUSH_WAIT_MS,
      pushRetry: sync.YARD_PUSH_RETRY_MS, pushTries: sync.YARD_PUSH_TRIES, writeHold: sync.YARD_WRITE_HOLD_MS,
      sendMs: push.YARD_SEND_MS, keepMs: push.YARD_ORDER_KEEP_MS,
    },
  };
}

// A script of the push's acts: ['welcome', session, welcome, now, sendOk], ['carry', order, now], ['flush', now] (the
// flush timer's own call, made at its moment), ['closed', session], ['hear', session, frame, now], ['state'].
function pushScripts() {
  const long = 'o'.repeat(1025);
  const scripts = [
    [['carry', 'a', 0], ['welcome', 1, { yd: 1 }, 10, true], ['carry', 'b', 20], ['flush', 610], ['flush', 700], ['state']],
    [['welcome', 1, { yd: 0 }, 0, true], ['carry', 'a', 1], ['state'], ['welcome', 1, { yd: '1' }, 2, true], ['welcome', 2, { yd: 1 }, 3, false], ['flush', 700], ['welcome', 2, { yd: 1 }, 800, true]],
    [['welcome', 1, { yd: 1 }, 0, true], ['carry', '', 1], ['carry', 5, 2], ['carry', long, 3], ['carry', 'o'.repeat(1024), 4], ['carry', 'x', 5], ['closed', 2], ['state'], ['closed', 1], ['state'], ['flush', 900]],
    [['carry', 'old', 0], ['welcome', 1, { yd: 1 }, 50000, true], ['carry', 'new', 50000], ['flush', 50599], ['flush', 50600]],
    [['welcome', 7, null, 0, true], ['hear', 7, { l: [[1, 2, 3]] }, 0], ['hear', 8, { l: [[1, 2, 3]] }, 0], ['hear', 7, { l: [[1, 2, 3]] }, 1], ['hear', 7, { l: [[1, 2, 3]] }, 2], ['hear', 7, { l: [[1, 2, 3]] }, 600], ['hear', 7, { l: [] }, 2000], ['hear', 7, { l: [[0, 1, 1]] }, 3000], ['hear', 7, { l: [[5, 65536, 9], [6, 1, 1]] }, 4000], ['closed', 7], ['hear', 7, { l: [[1, 2, 3]] }, 9000]],
  ];
  for (let i = 0; i < 25; i++) {
    let now = 0;
    const s = [];
    for (let j = 0; j < 14; j++) {
      now += pick([0, 1, 100, 599, 600, 601, 5000, 49999, 50001]);
      const op = pick(['carry', 'carry', 'carry', 'welcome', 'closed', 'flush', 'state', 'hear']);
      if (op === 'carry') s.push(['carry', pick(['a', 'b', 'c' + j, '', 7]), now]);
      else if (op === 'welcome') s.push(['welcome', int(1, 2), pick([{ yd: 1 }, { yd: 1 }, {}, null]), now, R() < 0.8]);
      else if (op === 'closed') s.push(['closed', int(1, 2)]);
      else if (op === 'flush') s.push(['flush', now]);
      else if (op === 'hear') s.push(['hear', int(1, 2), pick([{ l: [[1, 2, 3]] }, { l: [[2, 0, 1], [3, 4, 5]] }, { l: 'x' }]), now]);
      else s.push(['state']);
    }
    scripts.push(s);
  }
  return scripts.map((script) => {
    push._resetYardPush();
    let heard = null;
    push.onYardWords((w) => {
      heard = w;
    });
    let sent = [];
    const out = [];
    for (const step of script) {
      sent = [];
      const [op] = step;
      let got = null;
      if (op === 'welcome') {
        const ok = step[4];
        push.yardLinkWelcomed(step[1], step[2], (frame) => (sent.push(frame), ok), step[3]);
      } else if (op === 'carry') got = push.carryYardOrder(step[1], step[2]);
      else if (op === 'flush') got = push.flushYardOrders(step[1]);
      else if (op === 'closed') push.yardLinkClosed(step[1]);
      else if (op === 'hear') {
        heard = null;
        push.hearYardFrame(step[1], step[2], step[3]);
        got = { words: J(words.validYardFrame(step[2])), heard: J(heard) };
      }
      out.push({ step: J(step), got: J(got), sent: [...sent], state: push.yardPushState() });
    }
    push._resetYardPush();
    return out;
  });
}

function merchantYards() {
  const kinds = ['stable', 'transport', 'carpenter', 'nope', 'constructor', 'toString', null, 5, ''];
  const names = ['Halbrecht Oakes', '  Jalib  ', '', null, 'Anna Maria Lynn', 7, 'a　b', '\t'];
  const seeds = [];
  for (const m of [0, 1, 1234, 4294967295, -1, 2 ** 32 + 5, 1.7]) for (const salt of [0, 1, 0xdeadbeef, -3]) seeds.push({ m, salt, out: merchant.townSeed(m, salt) });
  const items = [null, {}, { templateIndex: 94 }, { templateIndex: 93 }, { templateIndex: 93, wagonKind: 'wagon' }, { templateIndex: '94' }, 0];
  const sites = [
    null,
    [],
    [{ kind: 'stable', x: 1, z: 2, keeper: { name: 'Halbrecht Oakes' } }, { kind: 'transport', x: -0.5, z: 1e9 }, { kind: 'carpenter', x: 3, z: 4, keeper: {} }],
    [{ kind: 'nope', x: 1, z: 1 }, { kind: 'stable', x: '1', z: 1 }, { kind: 'stable', x: 1, z: null }, null, { kind: 'transport', x: 0, z: 0, keeper: { name: 'Jalib' } }],
  ];
  return {
    seeds,
    yardSeed: [0, 77, 4294967295].flatMap((m) => kinds.map((k) => ({ m, k: J(k), out: merchant.yardSeed(m, J(k)) }))),
    named: names.flatMap((n) => ['Stables', 'Shipyard'].map((t) => ({ n: J(n), t, out: merchant.namedAfter(J(n), t) }))),
    yardName: kinds.flatMap((k) => names.map((n) => ({ k: J(k), n: J(n), out: merchant.yardName(J(k), J(n)) }))),
    counter: kinds.flatMap((k) => [null, 0, 17, '4'].flatMap((r) => [null, '', '  ', ' Pip ', 5].map((n) => {
      const { accepts, ...c } = merchant.yardCounter(J(k), J(r), n === null ? undefined : n);
      return { k: J(k), r: J(r), n: J(n), out: J(c) };
    }))),
    buys: kinds.flatMap((k) => items.map((it) => ({ k: J(k), it: J(it), out: merchant.yardBuysItem(J(k), J(it)) }))),
    rows: kinds.map((k) => ({ k: J(k), out: J(merchant.yardRowsFor(J(k))) })),
    key: kinds.map((k) => ({ k: J(k), out: merchant.yardBuildingKey(J(k)) })),
    groups: J(merchant.YARD_TALK_GROUPS),
    directory: sites.map((s) => ({ in: J(s), out: J(merchant.yardDirectoryRows(J(s))) })),
    valid: kinds.map((k) => ({ k: J(k), out: merchant.validYardKind(J(k)) })),
    text: { steal: merchant.YARD_TEXT.steal, shut: merchant.YARD_TEXT.shut, ask: merchant.YARD_TEXT.ask('Stable Master'), carpenter: merchant.CARPENTER_STEAL_TEXT },
  };
}

function shipyards() {
  const hulls = [0, 1, 2, 3, 4, 5, -1];
  const recs = [{}, { hull: 2 }, { hull: 2, value: 5000 }, { hull: 3, value: 1e12, upgrades: { hold: 2, guns: 5 } }, { hull: 4, value: -5, upgrades: { rigging: 12, hull: 40 } },
    { hull: 1, value: 'x', upgrades: { hold: '3', guns: 1.9, rigging: -2 } }, { hull: 9, value: 300, upgrades: { hold: 1 } }, { hull: '2', value: 100, upgrades: { hull: 3 } }];
  for (let i = 0; i < 20; i++) {
    recs.push({ hull: pick([0, 1, 2, 3, 4]), value: pick([0, 100, int(1, 400000), 2e6]), upgrades: { hold: int(0, 12), rigging: int(0, 12), hull: int(0, 4), guns: int(0, 13) } });
  }
  const shares = [1, 0, 0.5, -1, 2, NaN, 0.123];
  const skills = [{ mercantile: 0, personality: 0 }, { mercantile: 50, personality: 50 }, { mercantile: 100, personality: 100 }, { mercantile: 150, personality: -20 }, { mercantile: 37, personality: 81 }];
  const values = [0, -5, 1, 99, 500, 1500, 12000, 85000, 250000, 4e6, 1e9];
  const prices = () => values.flatMap((v) => skills.map((s) => ({ v, s, buy: enc(ship.shipBuyPrice(v, s)), sell: enc(ship.shipSalePrice(v, s)) })));
  const had = globalThis.location;
  globalThis.location = { search: '' };
  const offline = prices();
  globalThis.location = { search: '?online=1' };
  const online = prices();
  globalThis.location = had;
  const asks = [];
  for (const where of ['sailing', 'here', 'laidup', 'away', 'packed', 'nowhere', '']) {
    for (const extra of [{}, { atPort: false }, { crossed: true }, { hold: 5, ashore: 2, fighting: true, aboard: 1 }, { hold: 5, ashore: 2, aboard: 1 }, { hold: 5, ashore: 2 }, { hold: 5 }, { hold: -1, aboard: 0 }]) asks.push({ where, ...extra });
  }
  return {
    spec: hulls.map((h) => ({ in: h, out: enc(J(ship.shipSpec(h))) })),
    refit: recs.map((r) => ({ in: J(r), out: enc(ship.refitGold(J(r))) })),
    worth: recs.flatMap((r) => shares.map((s) => ({ in: J(r), share: enc(s), out: enc(ship.shipWorth(J(r), s)) }))),
    offline,
    online,
    refusal: asks.map((a) => ({ in: a, out: ship.saleRefusal(a) })),
    text: {
      bought: [ship.SHIPYARD_TEXT.bought('The Gull', 'Daggerfall'), ship.SHIPYARD_TEXT.bought('The Gull', '')],
      parts: ship.SHIPYARD_TEXT.boughtParts('Rowboat parts'),
      heavy: ship.SHIPYARD_TEXT.heavy('Rowboat parts'),
      sold: [1234567.5, 0, 999.4].map((g) => ship.SHIPYARD_TEXT.sold('The Gull', g)),
      short: [1234567.5, 12, 1000].map((g) => ship.SHIPYARD_TEXT.short(g)),
      notPort: ship.SHIPYARD_TEXT.notPort, noSail: ship.SHIPYARD_TEXT.noSail, steal: ship.SHIPYARD_TEXT.steal, crossed: ship.SHIPYARD_TEXT.crossed,
    },
    lines: ship.HULL_LINES,
  };
}

function records() {
  const ents = [null, {}, { yardShips: 'x' }, { yardShips: [] },
    { yardShips: [{ u: 1, h: 2, v: 500 }, { u: 2, h: 3, v: 900, r: { hold: 2 }, c: 40 }, { u: 3, h: 9, c: 1.5 }, { u: '4', h: null, r: null }, { u: 5, h: '1', c: -2 }], yardCargo: { fish: 3, ale: 1 } },
    { yardShips: [{ u: 6, h: 4, v: 1, r: { guns: 3, rigging: 1 } }], yardCargo: [1, 2] },
    { yardCargo: 'x' },
  ];
  const uids = [1, 2, '4', 4, 6, 7, null];
  const ships = ents.flatMap((e) => J(acts.yardShipsOf(J(e))));
  // TAMRIEL-WIDE: a town and ports past the Bay (x >= 1000, y >= 500)
  const places = [
    null, {}, { mapPixel: { x: 100, y: 200 } }, { mapPixel: { x: 1200, y: 600 } }, { mapPixel: { x: 'a', y: 1 }, room: 'world:3,4' },
    { room: 'world:3,4' }, { room: 'world:-1,0' }, { room: 'world:1234,1' }, { room: 'room:3,4' }, { room: 'world:75,37' }, { room: 5 },
  ];
  const ports = ['100,200', '102,198', '103,200', '1200,600', '1202,602', '48,64', '46,62', '45,64', '63,79', '64,80', '-17,0', '1201,598', '1214,593'];
  // keyPixel is the module's own and unexported: its law is its regex, read here off the same pattern
  const keyPixel = (k) => {
    const m = typeof k === 'string' ? /^(-?\d{1,5}),(-?\d{1,5})$/.exec(k) : null;
    return m ? { x: Number(m[1]), y: Number(m[2]) } : null;
  };
  return {
    ships: ents.map((e) => ({ in: J(e), ships: J(acts.yardShipsOf(J(e))), cargo: J(acts.yardCargoOf(J(e))) })),
    shipOf: ents.flatMap((e) => uids.map((u) => ({ in: J(e), u: J(u), out: J(acts.yardShipOf(J(e), J(u))) }))),
    crewOf: [...ships, {}, { c: 0 }, { h: 3 }, { h: 3, c: 2 ** 53 }].map((s) => ({ in: J(s), out: acts.yardCrewOf(J(s)) })),
    recOf: ships.map((s) => ({ in: J(s), out: J(acts.yardRecOf(J(s))) })),
    hullCrew: [0, 1, 2, 3, 4, 5, -1, '2', null, 1.5].map((h) => ({ in: J(h), out: acts.hullCrew(J(h)) })),
    keyPixel: [...ports, 'x', '1,2,3', '-0,5', ' 1,2', 5, null, '99999,1', '100000,1'].map((k) => ({ in: J(k), out: enc(keyPixel(J(k))) })),
    near: places.flatMap((pl) => ports.map((k) => ({ place: J(pl), p: keyPixel(k), out: acts.seatNear(J(pl), keyPixel(k)) }))),
  };
}

export async function run() {
  return {
    cell: cellLaw(),
    push: pushScripts(),
    merchant: merchantYards(),
    ship: shipyards(),
    records: records(),
    lamps: ['', 'abc', 'p12', 'ü', '😀', 'x'.repeat(40), 'yard-piece_9'].map((id) => ({ in: id, out: home.yardLampSlot(id) })),
    home: {
      full: home.YARD_FULL, hallFull: home.YARD_HALL_FULL, tooHigh: home.YARD_TOO_HIGH, offLot: home.YARD_OFF_LOT,
      inHouse: home.YARD_IN_HOUSE, onOther: home.YARD_ON_OTHER, inHall: home.YARD_IN_HALL, onRoad: home.YARD_ON_ROAD,
      candles: [...home.YARD_CANDLE_RECORDS], lampsMax: home.YARD_LAMPS_MAX,
    },
  };
}
