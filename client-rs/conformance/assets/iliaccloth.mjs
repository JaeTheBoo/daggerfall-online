// Iliac Hand on the cloth as iliacCloth.js lays it: the places for both viewers, and a board's poses over a throw as
// cards land (the landing book walked through three views).
import './_worldpins.mjs';
import { f64s } from './_mesh.mjs';

const I = await import('../../../src/world/iliacCloth.js');

const card = (uid, extra = {}) => ({ uid, id: `c${uid}`, ...extra });
export const VIEWS = [
  { holdings: [{ id: 'keep', sides: [[card(1)], []] }, { id: 'ford', sides: [[], [card(2, { down: true })]] }, { id: 'mill', sides: [[], []] }] },
  { holdings: [{ id: 'keep', sides: [[card(1), card(3, { form: 'rat' })], [card(4)]] }, { id: 'ford', sides: [[], [card(2, { down: true })]] }, { id: 'mill', sides: [[card(5)], []] }] },
  { holdings: [{ id: 'keep', sides: [[card(3, { form: 'rat' })], [card(4)]] }, { id: 'ford', sides: [[], []] }, { id: 'mill', sides: [[card(5), card(6)], [card(7)]] }] },
];

export default async function () {
  const frame = { centre: [2, 0.8, -1], halfShort: 0.55 };
  const out = {};
  for (const viewer of [0, 1]) {
    const pl = I.iliacPlaces(frame, [2.3, 0, 0.2], [1.6, 0, -2.1], viewer);
    const landed = new Map();
    const rows = [], cards = [];
    VIEWS.forEach((v, n) => {
      I.iliacLanded(landed, v, n * 1.0, n === 0);
      for (const t of [n, n + 0.1, n + 0.3, n + 0.5]) {
        for (const p of I.iliacPoses(v, pl, t, landed)) {
          cards.push([p.card, String(p.uid)]);
          rows.push(...p.pos, p.yaw);
        }
      }
    });
    out[viewer] = {
      yaw: pl.yaw,
      spots: f64s([0, 1, 2].flatMap((h) => [...pl.holding(h), ...pl.side(h, 0, 2), ...pl.side(h, 1, 0)]).concat(pl.edge(0), pl.edge(1))),
      cards,
      poses: f64s(rows),
    };
  }
  return out;
}
