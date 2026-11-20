// dfo-net, the dfo-ui-social windows' presses: each press that sends a request, driven through the real JS - the
// books that mint and keep a request id (noticeBook, marketBook, townSeatBook, profBook) over the real account doors,
// and the account client's own calls where the window calls them - over a fake fetch, each request kept. A request id
// is kept as its book's letter and `*` (the bytes are crypto's); `keep` says whether the id is the one the group's last
// press carried, after the answer that press had (`answer`: the error, or null for ok). Writes routes/cases.json, read
// by crates/dfo-net/tests/net6_routes.rs. The market's read query is the one marketTab.js q() builds for the press, set
// down here by hand (the tab is a DOM page); the past-Bay board and region ride every market and seat case.
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';

const BASE = 'https://acct.example';
const SESSION = { id: 'a1', name: 'Ada', kind: 'account', sessionId: 's1', secret: 'sec-1' };

export default async function routes(dir) {
  const ac = await import('../../../src/net/accountClient.js');
  const mail = await import('../../../src/net/mail.js');
  const { createNoticeBook } = await import('../../../src/net/noticeBook.js');
  const { createMarketBook } = await import('../../../src/net/marketBook.js');
  const { createTownSeatBook } = await import('../../../src/net/townSeatBook.js');
  const { createProfBook } = await import('../../../src/net/profBook.js');
  const { PostBox } = await import('../../../src/net/serverPost.js');

  const store = new Map([[ac.SERVICE_KEY, BASE], [ac.SESSION_KEY, JSON.stringify(SESSION)]]);
  const storage = { getItem: (k) => store.get(k) ?? null, setItem: (k, v) => { store.set(k, String(v)); }, removeItem: (k) => { store.delete(k); } };
  const sent = [];
  let answer = 'server';
  const fetch = async (url, init = undefined) => {
    sent.push({ url, method: init?.method ?? 'GET', body: typeof init?.body === 'string' ? JSON.parse(init.body) : null });
    const h = { 'content-type': 'application/json' };
    const ok = answer == null;
    const body = ok ? { ok: true } : { error: answer };
    return { ok, status: ok ? 200 : 500, headers: { get: (k) => h[k.toLowerCase()] ?? null }, json: async () => body, text: async () => JSON.stringify(body) };
  };
  const io = { fetch, base: BASE, secret: SESSION.secret };
  const doors = { fetch, storage, waitMs: 60_000 };
  const noSleep = async () => {};

  const CH = 'c-ada1';
  const REGION = 61; // past the Iliac Bay
  const BOARD = [1650, -220];
  const HUBS = [[REGION, 1650, -220], [17, 412, 303]];
  const notice = createNoticeBook({ door: ac.accountBoard(doors), storage: null, nowMs: () => 1_000_000, sleep: noSleep });
  const market = createMarketBook({ door: ac.accountMarket(doors), storage, character: () => CH, now: () => 1_000_000, sleep: noSleep });
  const seats = createTownSeatBook({ door: ac.accountSeats(doors), storage: null, nowMs: () => 1_000_000, character: () => CH });
  const prof = createProfBook({ door: ac.accountProf(doors), storage: null, character: () => CH, now: () => 1_000_000, sleep: noSleep });
  const roll = ac.accountRoll(doors);
  const board = ac.accountBoard(doors);
  const guilds = ac.accountGuilds(doors);
  const eg = ac.accountEg(doors);
  const seatDoor = ac.accountSeats(doors);
  const box = new mail.MailBox({ ioOf: () => io, now: () => 1_000_000 });

  const SEAT = { key: 7, region: REGION, name: 'Ebonheart' };
  const books = {
    character: CH, realm: 'r-ada1', region: REGION, board_map: 9031, notice_tab: '',
    notes: { 'n:1': 'note-1', 'g:2': 'gnote-2', 'd:3': 'notice-3' },
    writs: ['w-1', 'w-2'],
    chapters: [{ faction: 41, acts: [{ Focus: 'trade' }, { Back: 'old' }, { Patron: 250 }] }],
    market_hubs: HUBS, market_board: BOARD, market_families: ['metal', 'cloth'], market_held: ['p-2', 'p-1', 'p-2'],
    market_rows: [
      { id: 'l-1', gold: false, next: null, price: 12, region: REGION, road: null },
      { id: 'l-2', gold: false, next: null, price: 30, region: 17, road: 1316 },
      { id: 'au-1', gold: false, next: 120, price: 100, region: REGION, road: null },
    ],
    market_lines: [[{ Cancel: 'l-9' }, { Withdraw: 'o-3' }, { Fill: { id: 'o-4', price: 20, units: 50, left: 30, region: 17, road: 1316 } }, { Fill: { id: 'o-5', price: 9, units: 10, left: 4, region: REGION, road: null } }]],
    seat_key: SEAT.key, seat_region: REGION, chapters_held: true, seat_tithe_cap: 15,
    seat_battle: ['Sign', 'Unsign', 'Hire', { WithdrawHire: 'Brann' }],
    seat_mine: [{ Politics: ['fealty-accept', 'ORD'] }, { Politics: ['pact-decline', 'KIN'] }, { Offer: 'vassal' }, { Offer: 'liege' }, { Offer: null }],
    seat_orders: ['Tithe', 'Edict', 'EdictBack', 'Window', { Works: ['walls', true] }, 'Gift'],
    insignia: [{ id: 'ins-a', key: 'lexicon', kind: 'title', slot: null, worn: false }, { id: 'ins-b', key: 'radiance', kind: 'aura', slot: null, worn: true }, { id: 'ins-c', key: 'eternalhalo', kind: 'armory', slot: 'head', worn: false }],
    panoply: ['pan-1'],
    draft: {
      subject: 'Iron wanted', body: 'Bring\n\n ten ingots', days: 7, button: 'letter',
      notice_subject: 'Maintenance', notice_body: 'Tonight.', notice_days: 3,
      guild_subject: 'Muster', guild_body: 'At dusk', guild_days: 1,
      'bid:au-1': 150, 'fill:o-4': 25, 'fill:o-5': 4,
      hire_handle: 'Brann', hire_fee: 9000, tag: '  ORD ', tithe: 40, edict: 'bounty', set_aside: 300, day: 2, hour: 19,
      gift_material: 'iron', gift_units: 12,
    },
  };

  const shape = (r) => {
    const body = r.body && typeof r.body.rid === 'string' ? { ...r.body, rid: `${r.body.rid[0]}*` } : r.body;
    if (!r.url.startsWith(BASE)) throw new Error(`off the service: ${r.url}`);
    return { kind: 'Account', method: r.method, path: r.url.slice(BASE.length), body };
  };
  const cases = [];
  const groups = new Map();
  const press = async (screen, verb, args, js, { b = null, group = null, ans = 'server' } = {}) => {
    answer = ans;
    sent.length = 0;
    ac._resetBusyForTests();
    await js();
    // a book that asks again sends the same request again: one request each
    const seen = new Set();
    const reqs = sent.filter((r) => { const k = JSON.stringify(r); if (seen.has(k)) return false; seen.add(k); return true; });
    // an answered act's book reads again after it (noticeBook `forget` and `read`): that is the answer's, not the press's
    if (ans == null) reqs.splice(1);
    const rid = reqs.find((r) => typeof r.body?.rid === 'string')?.body.rid ?? null;
    let keep = null;
    if (group) {
      if (groups.has(group)) keep = groups.get(group) === rid;
      groups.set(group, rid);
    }
    cases.push({ screen, verb, args, b, group, answer: ans, keep, routes: reqs.map(shape) });
  };

  // ── social, account ──
  await press('social', 'LookAtLetters', [], () => mail.inboxCall(io));
  await press('social', 'OpenGuild', [], async () => { await guilds.mine(CH); await guilds.invites(); });
  await press('social', 'OpenLetter', ['m-7'], () => mail.readCall(io, 'm-7'));
  await press('social', 'DeleteLetter', ['m-7'], () => mail.deleteCall(io, 'm-7'));
  const letter = (to, account, subject, body) => box.send({ to, account, subject, body });
  await press('social', 'SendLetter', ['to=Bob', 'account=Some("aBob1")', 'subject=Hi\\tthere', 'body=Line one\\n\\n\\nLine  two\\n'], () => letter('Bob', 'aBob1', 'Hi\tthere', 'Line one\n\n\nLine  two\n'));
  await press('social', 'SendLetter', ['to= Bobby ', 'account=None', 'subject=Re: plans', 'body=Yes'], () => letter(' Bobby ', null, 'Re: plans', 'Yes'));
  await press('social', 'SendLetter', ['to=x', 'account=None', 'subject=s', 'body=b'], () => letter('x', null, 's', 'b'));
  await press('social', 'SendLetter', ['to=Bobby', 'account=None', 'subject=', 'body=b'], () => letter('Bobby', null, '', 'b'));
  await press('account', 'SignOut', ['everywhere=true'], () => ac.logout(io, true));
  await press('account', 'SignOut', ['everywhere=false'], () => ac.logout(io, false));
  await press('account', 'Acknowledge', [], () => ac.readAccount(io));

  // ── notice board ──
  await press('notice', 'Tab', ['Notices'], () => board.read(9031));
  await press('notice', 'Tab', ['Work'], () => ac.accountProf(doors).writs(CH, REGION));
  await press('notice', 'Tab', ['Guilds'], () => board.guildRead(CH));
  await press('notice', 'Retry', [], () => ac.accountProf(doors).writs(CH, REGION), { b: { notice_tab: 'work' } });
  const d = books.draft;
  const pin = () => notice.pin(9031, { subject: d.subject, body: d.body, days: d.days, button: d.button || null, character: CH });
  await press('notice', 'Pin', [], pin, { group: 'pin' });
  await press('notice', 'Pin', [], pin, { group: 'pin', ans: null });
  await press('notice', 'Pin', [], pin, { group: 'pin' });
  await press('notice', 'Pin', [], () => notice.pin(9031, { subject: d.subject, body: d.body, days: d.days, button: null, character: CH }), { b: { draft: { ...d, button: '' } }, group: 'pin' });
  await press('notice', 'PinGuild', [], () => notice.pinGuild(CH, { subject: d.guild_subject, body: d.guild_body, days: d.guild_days }), { group: 'gpin' });
  await press('notice', 'PinGuild', [], () => notice.pinGuild(CH, { subject: d.guild_subject, body: d.guild_body, days: d.guild_days }), { group: 'gpin' });
  await press('notice', 'PostNotice', [], () => notice.notice(9031, { subject: d.notice_subject, body: d.notice_body, days: d.notice_days }), { group: 'notice' });
  await press('notice', 'TakeDown', ['n:1'], () => board.takeDown('note-1'));
  await press('notice', 'Report', ['n:1'], () => board.report('note-1'));
  await press('notice', 'Restore', ['n:1'], () => board.modRestore('note-1'));
  await press('notice', 'Remove', ['n:1'], () => board.modRemove('note-1'));
  await press('notice', 'RemoveNotice', ['d:3'], () => board.noticeRemove('notice-3'));
  await press('notice', 'TakeDownGuild', ['g:2'], () => board.guildTakeDown(CH, 'gnote-2'));
  await press('notice', 'TakeWrit', ['1'], () => prof.deliver('w-2', REGION), { group: 'writ' });
  await press('notice', 'TakeWrit', ['1'], () => prof.deliver('w-2', REGION), { group: 'writ' });
  await press('notice', 'ChapterAct', ['chapter=0', 'act=0'], () => roll.focus('r-ada1', 41, REGION, 'trade'));
  await press('notice', 'ChapterAct', ['chapter=0', 'act=1'], () => roll.back('r-ada1', 41, REGION, 'old'));
  await press('notice', 'ChapterAct', ['chapter=0', 'act=2'], async () => roll.patron('r-ada1', 41, REGION, 250, (await import('../../../src/net/marksBook.js')).mintMarksRid()));

  // ── market ──
  const read = (req) => ac.accountMarket(doors).read({ character: CH, ...req });
  const q = (view, extra = {}) => `MarketQuery { view: ${view}, family: ${extra.family ?? 'None'}, tier: ${extra.tier ?? 0}, sort: ${extra.sort ?? 0}, quality: ${extra.quality ?? 0}, page: ${extra.page ?? 0}, gold: ${extra.gold ?? false} }`;
  await press('market', 'Read', [q('Materials', { family: 'Some(0)', tier: 2 })], () => read({ view: 'materials', region: REGION, hubs: HUBS, family: 'metal', board: BOARD, tier: 2 }));
  await press('market', 'Read', [q('Crafted', { sort: 3, quality: 2, page: 1, gold: true })], () => read({ view: 'crafted', region: REGION, hubs: HUBS, family: null, board: BOARD, currency: 'gold', page: 1, sort: 'quality', quality: 2 }));
  await press('market', 'Read', [q('Mine')], () => read({ view: 'mine', region: REGION, hubs: HUBS, board: BOARD, pieces: ['p-1', 'p-2'] }));
  await press('market', 'Read', [q('Auctions', { family: 'Some(1)', sort: 1 })], () => read({ view: 'auctions', region: REGION, hubs: HUBS, family: 'cloth', board: BOARD, sort: 'cheap' }));
  const buy = (i, units) => {
    const row = books.market_rows[i];
    const courier = row.region === REGION ? 0 : Math.max(2, Math.ceil(Math.ceil(units / 20) * (25 + row.road) / 25));
    return market.buy({ region: REGION, listing: row.id, units, max: units * row.price + courier, hubs: HUBS, board: BOARD }, null);
  };
  await press('market', 'Buy', ['row=0', 'units=5'], () => buy(0, 5), { group: 'buy0' });
  await press('market', 'Buy', ['row=0', 'units=5'], () => buy(0, 5), { group: 'buy0' });
  await press('market', 'Buy', ['row=1', 'units=45'], () => buy(1, 45));
  await press('market', 'Bid', ['2'], () => market.bid({ region: REGION, auction: 'au-1', amount: 150, hubs: HUBS }), { group: 'bid' });
  await press('market', 'Bid', ['2'], () => market.bid({ region: REGION, auction: 'au-1', amount: 150, hubs: HUBS }), { group: 'bid' });
  await press('market', 'Bid', ['2'], () => market.bid({ region: REGION, auction: 'au-1', amount: 120, hubs: HUBS }), { b: { draft: { ...d, 'bid:au-1': 7 } } });
  await press('market', 'Report', ['1'], () => ac.accountMarket(doors).report('l-2'));
  await press('market', 'Remove', ['1'], () => ac.accountMarket(doors).remove('l-2'));
  await press('market', 'Line', ['section=0', 'line=0'], () => market.cancel('l-9', null), { group: 'cancel' });
  await press('market', 'Line', ['section=0', 'line=0'], () => market.cancel('l-9', null), { group: 'cancel' });
  await press('market', 'Line', ['section=0', 'line=1'], () => market.unorder('o-3'), { group: 'unorder' });
  await press('market', 'Line', ['section=0', 'line=1'], () => market.unorder('o-3'), { group: 'unorder' });
  // marketTab fillPay: price less the tax on the order's running total less the courier
  const { fillTaxOn, courierFee } = await import('../../../src/net/marketLaw.js');
  const fill = (o, n) => {
    const c = o.region === REGION ? 0 : courierFee(n, o.road);
    const least = n * o.price - fillTaxOn((o.units - o.left) * o.price, n * o.price, c === 0 && n === o.left) - c;
    return market.fill({ region: REGION, order: o.id, units: n, hubs: HUBS, least, board: BOARD });
  };
  await press('market', 'Line', ['section=0', 'line=2'], () => fill(books.market_lines[0][2].Fill, 25), { group: 'fill' });
  await press('market', 'Line', ['section=0', 'line=2'], () => fill(books.market_lines[0][2].Fill, 25), { group: 'fill' });
  await press('market', 'Line', ['section=0', 'line=3'], () => fill(books.market_lines[0][3].Fill, 4));

  // ── seat ──
  await press('seat', 'Retry', [], async () => { await seatDoor.standings(SEAT.key, CH); await seatDoor.forts(SEAT.key); await seatDoor.gifts(CH, REGION); });
  await press('seat', 'Pledge', [], () => seats.pledge(SEAT));
  await press('seat', 'Unpledge', [], () => seats.unpledge(REGION));
  await press('seat', 'PayTribute', ['105'], () => seats.tribute(SEAT, 100), { group: 'tribute' });
  await press('seat', 'PayTribute', ['109'], () => seats.tribute(SEAT, 100), { group: 'tribute' });
  await press('seat', 'PayTribute', ['250'], () => seats.tribute(SEAT, 250), { group: 'tribute' });
  await press('seat', 'Relinquish', [], () => seats.relinquish(SEAT));
  await press('seat', 'ReadRecords', [], async () => { await seatDoor.records(SEAT.key); await roll.history(REGION); });
  await press('seat', 'Battle', ['0'], () => seats.sign(SEAT));
  await press('seat', 'Battle', ['1'], () => seats.unsign(SEAT));
  await press('seat', 'Battle', ['2'], () => seats.hire(SEAT, 'Brann', 5000));
  await press('seat', 'Battle', ['3'], () => seats.withdrawHire(SEAT, 'Brann'));
  await press('seat', 'Mine', ['0'], () => seats.acceptFealty('ORD'));
  await press('seat', 'Mine', ['1'], () => seats.declinePact('KIN'));
  await press('seat', 'Mine', ['2'], () => seats.offerFealty('ORD', 'vassal'));
  await press('seat', 'Mine', ['3'], () => seats.offerFealty('ORD', 'liege'));
  await press('seat', 'Mine', ['4'], () => seats.offerPact('ORD'));
  await press('seat', 'Order', ['0'], () => seats.tithe(SEAT, 15));
  await press('seat', 'Order', ['1'], () => seats.edict(SEAT, 'bounty', 300));
  await press('seat', 'Order', ['1'], () => seats.edict(SEAT, 'levy', 0), { b: { draft: { ...d, edict: 'levy' } } });
  await press('seat', 'Order', ['2'], () => seats.edict(SEAT, null));
  await press('seat', 'Order', ['3'], () => seats.window(SEAT, 2, 19));
  await press('seat', 'Order', ['4'], () => seats.fortFund(SEAT, 'walls', true), { group: 'fort' });
  await press('seat', 'Order', ['4'], () => seats.fortFund(SEAT, 'walls', true), { group: 'fort' });
  await press('seat', 'Order', ['5'], () => seats.give(REGION, 'iron', 12), { group: 'gift' });

  // ── broker ──
  await press('broker', 'BuyInsignia', ['0'], () => ac.buyInsignia(io, 'ins-a', 'b000000000000000'));
  await press('broker', 'WearInsignia', ['0'], () => ac.equipTitle(io, 'lexicon'));
  await press('broker', 'WearInsignia', ['1'], () => ac.equipAura(io, null));
  await press('broker', 'WearInsignia', ['2'], () => ac.equipArmory(io, 'head', 'eternalhalo'));
  await press('broker', 'BuyPanoply', ['0'], () => eg.sink('pan-1', 'b000000000000000'));

  // ── the enhanced pause menu's post window and account card (dfo-net ui/enh.rs; its books set in the test) ──
  const post = new PostBox({ ioOf: () => io, now: () => 1_000_000 });
  post.post = [{ id: 'p-gift', item: { name: 'Ring' }, claimed: false, read: true }, { id: 'p-letter', item: null, claimed: false, read: false }];
  post.opened.set('p-read', { id: 'p-read' });
  await press('pause', 'Post', ['Open("p-letter")'], () => post.open('p-letter'));
  await press('pause', 'Post', ['Open("p-read")'], () => post.open('p-read'));
  await press('pause', 'Post', ['Throw("p-gift")'], () => post.remove('p-gift'));
  await press('pause', 'Post', ['Throw("p-letter")'], () => post.remove('p-letter'));
  await press('pause', 'Post', ['Retry'], () => post.refresh());
  await press('pause', 'Account', ['SignOut { everywhere: true }'], () => ac.logout(io, true).catch(() => {}));
  await press('pause', 'Account', ['SignOut { everywhere: false }'], () => ac.logout(io, false).catch(() => {}));

  writeFileSync(join(dir, 'cases.json'), JSON.stringify({ books, cases }, null, 1));
}
