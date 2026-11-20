// dfo-net round 5, the dfo-ui-world windows: the presses whose JS sends a request of its own, each built by the JS
// builder its handler calls and kept. The Elite Breach's start window opens through egClient.js `open` (the accountEg
// door's `open`), its panel's Take, Vote and Surplus through `online.sendEg(k, fields)` (egClient.js drawEgPanel's
// callbacks; the frame is what sendEg sends, `validEgIn` its projection, and the relay's `parseClient` says it takes
// it); the POI panels through src/poi/poiService.js. The held map's pick past the Bay is kept with its worldPixelKey.
// Writes world/cases.json, read by crates/dfo-net/tests/net5_world.rs.
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';

const BASE = 'https://acct.example';
const SESSION = { id: 'a1', name: 'Ada', kind: 'account', sessionId: 's1', secret: 'sec-1' };

export default async function world(dir) {
  const ac = await import('../../../src/net/accountClient.js');
  const poi = await import('../../../src/poi/poiService.js');
  const { validEgIn, parseClient, worldPixelOk } = await import('../../../src/net/wire.js');
  const { worldPixelKey } = await import('../../../src/world/worldWide/worldGrid.js');

  const sent = [];
  const fetch = async (url, init = undefined) => {
    sent.push({ url, method: init?.method ?? 'GET', body: typeof init?.body === 'string' ? JSON.parse(init.body) : null });
    const h = { 'content-type': 'application/json' };
    return { ok: false, status: 503, headers: { get: (k) => h[k.toLowerCase()] ?? null }, json: async () => ({ error: 'server' }), text: async () => '{"error":"server"}' };
  };
  const m = new Map([[ac.SERVICE_KEY, BASE], [ac.SESSION_KEY, JSON.stringify(SESSION)]]);
  const storage = { getItem: (k) => m.get(k) ?? null, setItem: (k, v) => { m.set(k, String(v)); }, removeItem: (k) => { m.delete(k); } };
  const io = { fetch, base: BASE, secret: 'sec-1' };
  const asked = () => {
    const s = sent.splice(0);
    if (s.length !== 1) throw new Error(`one request expected, ${s.length} sent`);
    const { url, method, body } = s[0];
    return { kind: 'Account', method, path: url.slice(BASE.length), body };
  };

  const books = {
    eg_rq: 'rq0a1b2c3d4e5f6g7h8i9j0k1', eg_wager: [2, 5],
    poi_open: ['poi-open'], poi_dropping: 'shelf-2', poi_notes: { 'poi-7:3': 'The roof floats.' },
    poi_doc_sha: { 'poi-7:3': 'ab12cd' }, poi_history_id: 'poi-9', poi_putting_back: 4,
  };
  const cases = [];
  const acct = async (screen, verb, args, call) => { await call(); cases.push({ screen, verb, args, route: asked() }); };

  // egStartWindow.js pickMain: an open row chooses { ew, wg: the Wager }, the Rehearsal { ew: 0, wg: [], rh: true };
  // egClient.js open(rh, { ew, wg }) asks account.open(rq, rh, { ew, wg })
  const eg = ac.accountEg({ fetch, storage });
  await acct('egstart', 'Open', ['ew=3'], () => eg.open(books.eg_rq, false, { ew: 3, wg: books.eg_wager }));
  await acct('egstart', 'Open', ['ew=0'], () => eg.open(books.eg_rq, false, { ew: 0, wg: books.eg_wager }));
  await acct('egstart', 'Rehearse', [], () => eg.open(books.eg_rq, true, { ew: 0, wg: [] }));

  // egClient.js drawEgPanel: onPick(card) sendEg('pick', { v: card }), onVote(q, y) sendEg('vote', { q, y }),
  // onSurplus(use) sendEg('surplus', { use }) - 0 a fourth card, 1 new cards
  const egWord = (screen, verb, args, k, fields) => {
    const w = validEgIn({ ...fields, k });
    const frame = w ? { t: 'eg', ...w } : null;
    const took = frame ? parseClient(JSON.stringify(frame), { hasHello: true }) : null;
    cases.push({ screen, verb, args, route: { kind: 'RelaySend', send: 'send_eg', arg: [k, fields] }, frame, accepted: !!took && !took.error });
  };
  egWord('egpanel', 'Take', ['17'], 'pick', { v: 17 });
  egWord('egpanel', 'Vote', ['q=respite', 'opt=1'], 'vote', { q: 'respite', y: 1 });
  egWord('egpanel', 'SurplusCard', [], 'surplus', { use: 0 });
  egWord('egpanel', 'SurplusReroll', [], 'surplus', { use: 1 });

  // poiLibraryPanel.js: refresh, place, saveGlb and beginEdit read the shelf; drop's second press takes it off
  await acct('poilibrary', 'Refresh', [], () => poi.poiShelf(io));
  await acct('poilibrary', 'Place', ['shelf-1'], () => poi.poiShelfEntry(io, 'shelf-1'));
  await acct('poilibrary', 'SaveGlb', ['shelf-1'], () => poi.poiShelfEntry(io, 'shelf-1'));
  await acct('poilibrary', 'Change', ['shelf-3'], () => poi.poiShelfEntry(io, 'shelf-3'));
  await acct('poilibrary', 'Drop', [books.poi_dropping], () => poi.poiUnshelve(io, books.poi_dropping));
  // poiReviewPanel.js: the queue, decideOn(item, 'approve' | 'reject', note) with the queue's docSha, putBack's second press
  await acct('poireview', 'Refresh', [], () => poi.poiQueue(io));
  await acct('poireview', 'Approve', ['poi-7', '3'], () => poi.poiReview(io, 'poi-7', 3, 'approve', books.poi_notes['poi-7:3'], books.poi_doc_sha['poi-7:3']));
  await acct('poireview', 'Approve', ['poi-8', '1'], () => poi.poiReview(io, 'poi-8', 1, 'approve', null, null));
  await acct('poireview', 'SendBack', ['poi-7', '3'], () => poi.poiReview(io, 'poi-7', 3, 'reject', books.poi_notes['poi-7:3'], books.poi_doc_sha['poi-7:3']));
  await acct('poihistory', 'PutBack', ['4'], () => poi.poiRollback(io, books.poi_history_id, 4));
  // poiEditorPanel.js: refreshList, and openPoi of one the editor does not hold
  await acct('poieditor', 'Refresh', [], () => poi.poiList(io));
  await acct('poieditor', 'Open', ['poi-12'], () => poi.poiHistory(io, 'poi-12'));

  // heldMap.js: a pick past the Bay (Cyrodiil's side of the world), handed on with its world pixel
  const picks = [[-37, 1412], [1650, -220], [512, 300]].map(([px, py]) => ({ pixel: [px, py], ok: worldPixelOk(px) && worldPixelOk(py), key: worldPixelKey(px, py) }));
  writeFileSync(join(dir, 'cases.json'), JSON.stringify({ books, cases, picks }, null, 1));
}
