// @ts-check
// STAFF-FLATMAP (2026-10-24; design
// doc Flat map: a third in-game view, one region from above, dots red/grey, the Most urgent list) - THE FLAT MAP'S HOST,
// out of bootWorld (HOST-SPLIT): made by the staff view (scenes/staffViewHost.js) and opened with Shift+N. It watches one
// region at a time on the map's hidden link (net/staffMap.js - Hide me on, or nothing is sent and the sheet says so),
// opens on the region the staff member stands in, and steps to the previous or next one. The land is the politic map's
// own (`politicAt`, its region's map pixels against its neighbours' and the sea), each traveller a dot by their most
// urgent flag (the panel's tags, net/staffHook.js validTags), the Most urgent list beside it, and a press on either is
// the staff view's `choose` (the tag menu). What a region's room cannot say stays unsaid on the map and said in the hint:
// a player indoors or in a dungeon sends no mark (wire.js TV3).
import { CHAT_REGION_COUNT } from '../net/wire.js';
import { REGION_NAMES, isProvinceRegion } from '../formats/mapsTables.js';
import { tamrielFrameInBay, tamrielFit } from '../world/tamriel/tamrielFrame.js'; // AUDIT TAMRIEL-WIDE B4/C7: a province's frame
import { createStaffFlatMap } from '../ui/staffFlatMap.js';
import { t } from '../systems/textManager.js';

/** BAY-OWN: the Bay's politic map (POLITIC.PAK), map pixels - every Bay region's land is on it. */
const MAP_W = 1000,
  MAP_H = 500;
/** AUDIT TAMRIEL-WIDE B4/C7: a province's land is looked for over the continent's frame this many map pixels apart. */
const COARSE = 8;
/** A region's box is grown by this many map pixels each side, so its coast and borders show. */
const MARGIN = 4;
const RANK = Object.freeze({ high: 0, medium: 1, low: 2 });

/**
 * Walks each side of a region's box out a map pixel at a time: samples COARSE apart miss a cape or spit narrower than
 * that. A side stops once COARSE lines in a row hold none of the land, and the walk goes round again while a side
 * moved, so a spit that runs off at a slant is followed.
 * @param {(x: number, y: number) => boolean} isOwn whether a map pixel is the region's
 * @param {{ x0: number, y0: number, x1: number, y1: number }} box the land's extent so far, widened in place
 * @param {{ x0: number, y0: number, x1: number, y1: number }} frame the bounds no side passes
 */
function walkBoxOut(isOwn, box, frame) {
  const sides = /** @type {const} */ ([
    ['y0', -1, true],
    ['y1', 1, true],
    ['x0', -1, false],
    ['x1', 1, false],
  ]);
  for (let moved = true; moved;) {
    moved = false;
    for (const [edge, dir, row] of sides) {
      const from = row ? Math.max(frame.x0, box.x0 - COARSE) : Math.max(frame.y0, box.y0 - COARSE);
      const to = row ? Math.min(frame.x1, box.x1 + COARSE) : Math.min(frame.y1, box.y1 + COARSE);
      for (let at = box[edge] + dir, empty = 0; empty < COARSE && at * dir <= frame[edge] * dir; at += dir) {
        let found = false;
        for (let i = from; i <= to && !found; i++) found = row ? isOwn(i, at) : isOwn(at, i);
        if (!found) empty++;
        else {
          box[edge] = at;
          empty = 0;
          moved = true;
        }
      }
    }
  }
}

/**
 * `map` the region map's link (net/staffMap.js createStaffMap), `politicAt(x, y)` the politic map's index at a map pixel
 * (128 + a region; under 128 the sea), `pixel()` the staff member's map pixel, `flagOf(sub)` the panel's most urgent flag
 * for an account, `words(flag)` a flag's words (staffTagWords), `choose(id, sub, name, at)` a dot's or a row's press.
 * @param {{ map: any, politicAt: (x: number, y: number) => number, pixel: () => { x: number, y: number } | null, flagOf: (sub: string|null) => any, words: (flag: any) => string, choose: (id: string, sub: string|null, name: string, at: { x: number, y: number }) => void, doc?: any, makeSheet?: typeof createStaffFlatMap }} deps
 */
export function createStaffFlatMapHost({
  map,
  politicAt,
  pixel,
  flagOf,
  words,
  choose,
  doc = globalThis.document,
  makeSheet = createStaffFlatMap,
}) {
  let region = /** @type {number|null} */ (null),
    open = false;
  /** @type {Map<number, { fit: any, box: { x0: number, y0: number, x1: number, y1: number } | null }>} */
  const boxes = new Map();
  /** A region's own box on the politic map (with a margin), found once a fit. AUDIT TAMRIEL-WIDE B4/C7: a province's
   *  land is past the Bay's map, so it is looked for over the continent's frame, COARSE apart. @param {number} r */
  function boxOf(r) {
    const fit = tamrielFit(),
      kept = boxes.get(r);
    if (kept && kept.fit === fit) return kept.box;
    const f = isProvinceRegion(r) ? tamrielFrameInBay() : { x0: 0, y0: 0, w: MAP_W, h: MAP_H };
    const coarse = isProvinceRegion(r),
      step = coarse ? COARSE : 1;
    const frame = {
      x0: Math.floor(f.x0),
      y0: Math.floor(f.y0),
      x1: Math.ceil(f.x0 + f.w) - 1,
      y1: Math.ceil(f.y0 + f.h) - 1,
    };
    const isOwn = (/** @type {number} */ x, /** @type {number} */ y) => politicAt(x, y) - 128 === r;
    const land = { x0: Infinity, y0: Infinity, x1: -Infinity, y1: -Infinity };
    for (let y = frame.y0; y <= frame.y1; y += step)
      for (let x = frame.x0; x <= frame.x1; x += step) {
        if (!isOwn(x, y)) continue;
        land.x0 = Math.min(land.x0, x);
        land.x1 = Math.max(land.x1, x);
        land.y0 = Math.min(land.y0, y);
        land.y1 = Math.max(land.y1, y);
      }
    if (coarse && land.x0 <= land.x1) walkBoxOut(isOwn, land, frame);
    const box =
      land.x1 < land.x0
        ? null
        : {
            x0: Math.max(frame.x0, land.x0 - MARGIN),
            y0: Math.max(frame.y0, land.y0 - MARGIN),
            x1: Math.min(frame.x1, land.x1 + MARGIN),
            y1: Math.min(frame.y1, land.y1 + MARGIN),
          };
    boxes.set(r, { fit, box });
    return box;
  }
  const regionHere = () => {
    const p = pixel();
    const r = p ? politicAt(p.x, p.y) - 128 : -1;
    return r >= 0 && r < CHAT_REGION_COUNT ? r : null;
  };
  let players = /** @type {any[]} */ ([]);
  const sheet = makeSheet({
    doc,
    onPick: (id, at) => {
      const p = players.find((x) => x.id === id);
      if (p) choose(p.id, p.sub, p.name, at);
    },
    onRegion: (step) => {
      const r = ((region ?? 0) + step + CHAT_REGION_COUNT) % CHAT_REGION_COUNT;
      region = r;
      map.pick(r);
    },
    onClose: () => host.toggle(),
  });
  const host = {
    /** Shift+N: open on the region the staff member stands in (else the last one), or close - the link let go with it. */
    toggle() {
      open = !open;
      if (open) {
        region = regionHere() ?? region ?? 0;
        map.pick(region);
      } else {
        map.pick(null);
        sheet.hide();
      }
      return open;
    },
    isOpen: () => open,
    /** The game's frame, while open: the region's travellers as the link last heard them, most urgent first. */
    frame() {
      if (!open || region === null) return;
      const v = map.answer();
      players = (v?.region === region ? v.list : [])
        .map((/** @type {any} */ p) => {
          const flag = flagOf(p.sub ?? null);
          return {
            id: p.id,
            sub: p.sub ?? null,
            name: String(p.name ?? ''),
            line: words(flag),
            level: flag?.level ?? (flag?.watch ? 'low' : ''),
            px: p.px,
            py: p.py,
          };
        })
        .sort(
          (/** @type {any} */ a, /** @type {any} */ b) =>
            (RANK[/** @type {keyof typeof RANK} */ (a.level)] ?? 3) -
              (RANK[/** @type {keyof typeof RANK} */ (b.level)] ?? 3) || a.name.localeCompare(b.name),
        );
      const state = v?.region === region ? v.state : 'connecting';
      const hint =
        state === 'hide'
          ? t(
              'net.staffFlat.hideOff',
              'Turn Hide me on (the bar at the top) to watch a region - it opens only while you are hidden.',
            )
          : state === 'open'
            ? t(
                'net.staffFlat.count',
                '{n, plural, one {# traveller} other {# travellers}} outdoors - indoors and dungeons send no position',
                { n: players.length },
              )
            : t('net.staffFlat.connecting', 'Connecting…');
      const me = pixel();
      const box = boxOf(region);
      const inBox = me && box && me.x >= box.x0 && me.x <= box.x1 && me.y >= box.y0 && me.y <= box.y1;
      sheet.show({
        region,
        name: REGION_NAMES[region] ?? `#${region}`,
        hint,
        box,
        players,
        me: inBox ? { x: me.x + 0.5, y: me.y + 0.5 } : null,
        landAt: (/** @type {number} */ x, /** @type {number} */ y) => {
          const p = politicAt(x, y);
          return p - 128 === region ? 'own' : p < 128 ? 'sea' : 'other';
        },
      });
    },
    dispose() {
      if (open) map.pick(null);
      open = false;
      sheet.dispose();
    },
  };
  return host;
}
