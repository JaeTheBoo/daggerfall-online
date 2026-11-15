// A journey the judge let go for a realm character (actVerdict.js), noted on the character's carries for its next
// join, which the count's carry reads (vitalsCarry.js takeVitals). It stands apart, with nothing imported, so the
// main thread that keeps the carries between workers (pool.js) reads no room's machinery to note one.

/**
 * Notes on `carry` a journey of `minutes` on the character's own clock, `cautious` when it rested at inns. Two
 * journeys before a join add up, and either one's rest stands.
 * @param {any} carry @param {{ minutes: number, cautious: boolean }} trip
 */
export function journeyed(carry, trip) {
  const minutes = Number(trip?.minutes);
  if (!carry || !Number.isFinite(minutes) || minutes < 0) return;
  carry.trip = { min: (Number(carry.trip?.min) || 0) + minutes, cautious: trip.cautious === true || carry.trip?.cautious === true };
}
