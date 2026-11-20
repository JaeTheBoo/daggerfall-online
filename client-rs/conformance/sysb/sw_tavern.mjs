// The tavern's cases (crates/dfo-sysb/src/sw/tavern.rs): tavern.js. The page is offline here (isOnlinePage false),
// so the haggle's own online is false; the `online` option is the essentials' half.
import * as tv from '../../../src/systems/tavern.js';
import { sysbCases } from './cases.mjs';

const c = sysbCases();
for (const online of [false, true]) {
  c.add('menu', [online], [tv.tavernMenuLabels({ online }), TV_PRICES(online)]);
}
function TV_PRICES(online) {
  return Array.from({ length: 12 }, (_, i) => tv.tavernMenuPrice(i, { online }) ?? null);
}
for (const d of [1, 2, 5, 30, 350, 0, -1])
  for (const doy of [1, 45, 46, 47, 100, 360])
    for (const q of [1, 10, 20])
      for (const sk of [undefined, { mercantile: 50, personality: 60 }, { mercantile: 150, personality: 100 }])
        for (const online of [false, true])
          c.add('roomPrice', [d, doy, q, sk ?? null, online], [tv.calculateRoomCost(d, { dayOfYear: doy }), tv.roomPrice(d, { dayOfYear: doy }, q, sk, { online })]);
const rooms = [
  { expiryMinutes: 1000, mapId: 5, buildingKey: 7 }, { expiryMinutes: 1059, mapId: 5, buildingKey: 8 }, { expiryMinutes: 1060, mapId: 6, buildingKey: 7 },
  { expiryMinutes: 5000, mapId: 6, buildingKey: 8, nights: 2 }, { mapId: 9, buildingKey: 1 },
];
for (const now of [0, 999, 1000, 1001, 4000, -60, 1059.5])
  c.add('rooms', [rooms, now], [rooms.map((r) => tv.roomRemainingHours(r, now)), tv.roomRemainingHours(null, now),
    tv.removeExpiredRooms(rooms, now).length, rooms.map((r) => tv.daysAlreadyRented(r, now)), tv.daysAlreadyRented(null, now)]);
for (const [m, b] of [[5, 7], [5, 9], [6, 8], ['5', 7], [9, 1], [10, 1]])
  for (const inn of [true, false]) {
    const r = tv.findRentedRoom(rooms, m, b, inn);
    c.add('findRentedRoom', [rooms, m, b, inn], r ? rooms.indexOf(r) : null);
  }
const inputs = ['1', '3', ' 7days', '0', '-2', 'x', '', '351', '350', '349', '12.9', '+4', '1e3'];
for (const inp of inputs)
  for (const room of [null, { expiryMinutes: 2880 * 100 }])
    for (const free of [false, true])
      for (const online of [false, true])
        c.add('rentalDecision', [inp, room, free, online], tv.rentalDecision(inp, { room, nowMinutes: 1440, date: { dayOfYear: 45 }, quality: 12, free, skills: { mercantile: 30, personality: 70 }, online }));
for (const r of [{ expiryMinutes: 10, nights: 2 }, { expiryMinutes: 10 }, { expiryMinutes: 10, nights: 'x' }]) {
  const room = structuredClone(r);
  tv.rentRoom([], { room, days: 3, nowMinutes: 0 });
  c.add('renewRoom', [r, 3], room);
}
for (const bed of [1, 3, 0, -2, 4.5])
  for (const roll of [0, 0.5, 0.99]) {
    const list = [];
    const fresh = tv.rentRoom(list, { days: 2, nowMinutes: 100, mapId: 0, buildingKey: 4, name: 'Inn', bedCount: bed, rolls: () => roll });
    c.add('freshRoom', [bed, roll], fresh);
  }
for (const last of [null, 0, 100, 1000]) for (const now of [239, 240, 340, 1239, 1240]) c.add('canEat', [last, now], tv.canEat(last ?? undefined, now));
// eat or drink over the year: New Life (day 1), Harvest's End (day 340 or so), and plain days
const dayMin = (d) => (d - 1) * 1440;
for (const i of [0, 3, 7, 10, 11, 20])
  for (const d of [1, 2, 340, 341, 100])
    for (const gold of [0, 1, 2, 3, 10])
      for (const online of [false, true])
        c.add('eatOrDrink', [i, gold, dayMin(d) + 360 * 1440 * 3, online], tv.eatOrDrink(i, { gold, gameMinutes: dayMin(d) + 360 * 1440 * 3, online }));
console.log(`sysb sw_tavern: ${c.write('sw_tavern.json')} cases`);
