// Made-up answers for the Settlements tab (a settlement found, its notes, removed notes and listings), in the shapes the
// staff routes answer. One town is on the Bay's map and one stands past it, west of the Bay, at a negative pixel.

const HOUR = 3600;
const DAY = 24 * HOUR;

/** The made-up settlements a game named to the service: one in the Bay, two past it. */
export const MOCK_SETTLEMENTS = Object.freeze([
  Object.freeze({ map: 4_001_001, name: 'Mock Daggerfall', px: 207, py: 213, region: 17 }),
  Object.freeze({ map: 4_001_002, name: 'Mock Wayrest', px: 700, py: 170, region: 23 }),
  Object.freeze({ map: 4_002_001, name: 'Mock Stros', px: -140, py: 330, region: 63 }),
]);

/** One settlement's made-up board and market. @param {number} map @param {number} nowSeconds */
function settlementOf(map, nowSeconds) {
  const place = MOCK_SETTLEMENTS.find((row) => row.map === map) ?? null;
  const author = (id, name) => ({ author: id, authorName: name });
  return {
    map,
    place: place ? { name: place.name, px: place.px, py: place.py, region: place.region } : null,
    notes: [
      { id: 'mocknote000000000001', ...author('mock000004', 'Copyhand'), subject: 'Cheap ebony, ask me', body: 'Selling ebony blades for gold. Whisper me.', at: nowSeconds - 5 * HOUR, expiresAt: nowSeconds + 2 * DAY, hidden: true, restored: false, reports: 3, lastReport: nowSeconds - HOUR },
      { id: 'mocknote000000000002', ...author('mock000002', 'Sela'), subject: 'Party for the crypt', body: 'Need a healer for the crypt tonight.', at: nowSeconds - DAY, expiresAt: nowSeconds + 6 * DAY, hidden: false, restored: true, reports: 1, lastReport: nowSeconds - 20 * HOUR },
      { id: 'mocknote000000000003', ...author('mock000003', 'Orvald'), subject: 'Fighters wanted', body: 'The guild hall takes new members.', at: nowSeconds - 2 * DAY, expiresAt: nowSeconds + 5 * DAY, hidden: false, restored: false, reports: 0, lastReport: null },
    ],
    removed: [
      { id: 'mocknote000000000009', ...author('mock000004', 'Copyhand'), subject: 'Free gold here', body: 'A link nobody should follow.', at: nowSeconds - 4 * DAY, removedAt: nowSeconds - 3 * DAY, removedBy: { id: 'mock000001', name: 'Mock Admin' }, until: nowSeconds + 27 * DAY },
    ],
    listings: [
      { type: 'listing', id: 'mocklisting000000001', seller: 'mock000004', sellerName: 'Copyhand', kind: 'item', material: null, item: { name: 'Ebony Longsword' }, units: 1, price: 900, currency: 'gold', at: nowSeconds - 3 * HOUR, endsAt: nowSeconds + 4 * DAY, reports: 2 },
      { type: 'listing', id: 'mocklisting000000002', seller: 'mock000005', sellerName: 'Brenna', kind: 'material', material: 'Iron Ore', item: null, units: 40, price: 6, currency: 'marks', at: nowSeconds - DAY, endsAt: nowSeconds + 6 * DAY, reports: 0 },
      { type: 'auction', id: 'mockauction000000001', seller: 'mock000003', sellerName: 'Orvald', kind: 'piece', material: null, item: null, units: 1, price: 2500, currency: null, at: nowSeconds - 6 * HOUR, endsAt: nowSeconds + 18 * HOUR, reports: 0 },
    ],
  };
}

/**
 * The data a staff route would answer, or null when this file has none for it.
 * @param {string} path @param {any} body @param {number} nowSeconds
 */
export function settlementsMockData(path, body, nowSeconds) {
  if (path === '/v1/staff/settlement/find') {
    const wanted = typeof body?.q === 'string' ? body.q.trim().toLowerCase() : '';
    const places = wanted ? MOCK_SETTLEMENTS.filter((row) => row.name.toLowerCase().startsWith(wanted)) : [];
    return { places: places.map((row) => ({ ...row, at: nowSeconds - 2 * HOUR })) };
  }
  if (path === '/v1/staff/settlement') return settlementOf(Number(body?.map), nowSeconds);
  if (path === '/v1/staff/board/moderate') return { ok: true, id: body?.id ?? null, act: body?.act ?? null };
  if (path === '/v1/staff/market/pull') return { ok: true };
  if (path === '/v1/staff/market/remove') return { ok: true, evidence: 'mock-evidence-7', until: nowSeconds + 30 * DAY };
  return null;
}
