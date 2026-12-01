// @ts-check
// The staff page's Settlements tab: a town found by the name a player's game gave its board (boardPlaces.js), and one
// town's board and market as staff moderate them - every live note with its reports, the notes removed in the last 30
// days, and the open listings and auctions posted at its board. Admins alone. The acts on them are the doors staff
// already had: board/moderate (staffDesk.js) and market/pull and market/remove (staffRealm.js).
import { displayName } from './accounts.js';
import { boardKeyOk } from '../../src/net/boardLaw.js';
import { worldPixelOk } from '../../src/net/wire.js';
import { maskText } from '../../src/net/nameFilter.js';

export const SETTLEMENT_ROUTES = Object.freeze(['/v1/staff/settlement/find', '/v1/staff/settlement']);
/** Towns one search answers. */
export const SETTLEMENTS_FOUND_MAX = 20;
/** Notes, removed notes, listings and auctions one town answers at most, each. */
export const SETTLEMENT_ROWS_MAX = 200;
/** A read is written in the audit log once in this, a member and a view (staff.js STAFF_READ_ROW_S's rule). */
const READ_ROW_S = 10 * 60;

/** The JSON a listing keeps for a piece listed whole, read, or null. @param {unknown} text */
function parsed(text) {
  try {
    return typeof text === 'string' && text ? JSON.parse(text) : null;
  } catch {
    return null;
  }
}

/**
 * THE SETTLEMENTS' DOORS. Answers the route's body, or `{ error }` (staff.js STAFF_STATUS its status).
 * @param {{ db: any, nowS: number }} ctx @param {any} _env @param {string} path @param {any} body
 * @param {{ player: any, role: string }} who
 * @param {(act: string, target?: string|null, detail?: object|null, how?: object) => any} audit
 */
export async function staffSettlement(ctx, _env, path, body, who, audit) {
  const { db, nowS } = ctx;
  if (who.role !== 'admin') {
    await audit('refused', null, { path, need: 'admin' }, { outcome: 'denied' }).run();
    return { error: 'staff-admin' };
  }

  if (path === '/v1/staff/settlement/find') {
    const typed = typeof body.q === 'string' ? body.q.trim().toLowerCase().slice(0, 48) : '';
    if (!typed) return { places: [] };
    // a prefix read on the name's index: every name from the typed words up to the last one that starts with them
    const [found] = await db.batch([
      db
        .prepare('SELECT map_id, name, px, py, at FROM board_places WHERE name_lc >= ?1 AND name_lc < ?2 ORDER BY name_lc LIMIT ?3')
        .bind(typed, `${typed}￿`, SETTLEMENTS_FOUND_MAX),
      audit('settlements-read', null, null, { onceIn: READ_ROW_S }),
    ]);
    return {
      places: (found?.results ?? []).map((/** @type {any} */ row) => ({ map: row.map_id, name: row.name, px: row.px, py: row.py, region: null, at: row.at })),
    };
  }

  if (path !== '/v1/staff/settlement') return { error: 'not-found' };
  const mapId = Number(body.map);
  if (!boardKeyOk(mapId)) return { error: 'bad-board' };
  const place = await db.prepare('SELECT name, px, py FROM board_places WHERE map_id = ?1').bind(mapId).first();
  // the page's own pixel for a town it read from the game's files, else the one a game gave with its name
  const asked = worldPixelOk(body.px) && worldPixelOk(body.py);
  const pixel = asked ? { x: body.px, y: body.py } : place ? { x: place.px, y: place.py } : null;
  // shortcut: a town's notes and listings are read whole up to SETTLEMENT_ROWS_MAX each - a board holds far fewer; page
  // them if a town ever holds more
  const reads = [
    db
      .prepare(
        `SELECT n.id, n.author, n.author_name, n.subject, n.body, n.at, n.expires_at, n.hidden,
          (SELECT COUNT(*) FROM board_reports r WHERE r.note_id = n.id) AS reports, (SELECT MAX(r.at) FROM board_reports r WHERE r.note_id = n.id) AS last
        FROM board_notes n WHERE n.map_id = ?1 AND n.expires_at > ?2 ORDER BY (n.hidden = 1) DESC, n.at DESC LIMIT ?3`,
      )
      .bind(mapId, nowS, SETTLEMENT_ROWS_MAX),
    db
      .prepare('SELECT * FROM board_notes_removed WHERE map_id = ?1 AND until > ?2 ORDER BY removed_at DESC LIMIT ?3')
      .bind(mapId, nowS, SETTLEMENT_ROWS_MAX),
  ];
  if (pixel) {
    reads.push(
      db
        .prepare(
          `SELECT l.id, l.seller, l.kind, l.material, l.item, l.units, l.price, l.currency, l.at, l.expires_at, p.handle, p.guest_name,
            (SELECT COUNT(*) FROM market_reports r WHERE r.listing = l.id) AS reports
          FROM market_listings l LEFT JOIN players p ON p.id = l.seller WHERE l.state = 'open' AND l.board_x = ?1 AND l.board_y = ?2
          ORDER BY l.at DESC LIMIT ?3`,
        )
        .bind(pixel.x, pixel.y, SETTLEMENT_ROWS_MAX),
      db
        .prepare(
          `SELECT a.id, a.seller, COALESCE(a.high, a.opening) AS price, a.bids, a.at, a.ends_at, p.handle, p.guest_name,
            (SELECT COUNT(*) FROM market_auction_reports r WHERE r.auction = a.id) AS reports
          FROM market_auctions a LEFT JOIN players p ON p.id = a.seller WHERE a.state = 'open' AND a.board_x = ?1 AND a.board_y = ?2
          ORDER BY a.at DESC LIMIT ?3`,
        )
        .bind(pixel.x, pixel.y, SETTLEMENT_ROWS_MAX),
    );
  }
  const answers = await db.batch([...reads, audit('settlement-read', null, { map: mapId }, { onceIn: READ_ROW_S })]);
  const [notes, removed, listings = [], auctions = []] = answers.slice(0, reads.length).map((/** @type {any} */ answer) => answer?.results ?? []);
  // a note's words starred as every reader of the board reads them (board.js)
  return {
    map: mapId,
    place: place ? { name: place.name, px: place.px, py: place.py, region: null } : null,
    notes: notes.map((/** @type {any} */ note) => ({
      id: note.id,
      author: note.author,
      authorName: note.author_name,
      subject: maskText(note.subject),
      body: maskText(note.body),
      at: note.at,
      expiresAt: note.expires_at,
      hidden: note.hidden === 1,
      restored: note.hidden === 2,
      reports: Number(note.reports) || 0,
      lastReport: note.last ?? null,
    })),
    removed: removed.map((/** @type {any} */ note) => ({
      id: note.id,
      author: note.author ?? null,
      authorName: note.author_name,
      subject: maskText(note.subject),
      body: maskText(note.body),
      at: note.at,
      removedAt: note.removed_at,
      removedBy: { id: note.removed_by ?? null, name: note.removed_by_name ?? null },
      until: note.until,
    })),
    listings: [
      ...listings.map((/** @type {any} */ listing) => ({
        type: 'listing',
        id: listing.id,
        seller: listing.seller,
        sellerName: displayName(listing),
        kind: listing.kind,
        material: listing.material ?? null,
        item: parsed(listing.item),
        units: listing.units,
        price: listing.price,
        currency: listing.currency ?? null,
        at: listing.at,
        endsAt: listing.expires_at,
        reports: Number(listing.reports) || 0,
      })),
      ...auctions.map((/** @type {any} */ auction) => ({
        type: 'auction',
        id: auction.id,
        seller: auction.seller,
        sellerName: displayName(auction),
        kind: 'piece',
        material: null,
        item: null,
        units: 1,
        price: auction.price,
        currency: 'marks',
        bids: Number(auction.bids) || 0,
        at: auction.at,
        endsAt: auction.ends_at,
        reports: Number(auction.reports) || 0,
      })),
    ].sort((first, second) => second.at - first.at),
  };
}
