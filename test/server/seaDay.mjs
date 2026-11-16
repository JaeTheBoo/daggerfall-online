// The realm's day a sea test runs on, whatever the date: the wall-clock instant an hour after the realm's midnight of
// the day the suite starts, so a test's ticks (a realm day is two real hours) never carry its offers into the next day.
import { sharedClassicMinutes, ONLINE_MINUTES_PER_MS } from '../../src/net/wire.js';

/** The instant, ms, an hour of the realm after its midnight of the day of `now`. @param {number} now */
export function seaDayStart(now) {
  const m = sharedClassicMinutes(now);
  return now + (Math.floor(m / 1440) * 1440 + 60 - m) / ONLINE_MINUTES_PER_MS;
}

/** The wall clock held to `seaDayStart`, running on from there as real time runs; returns the restore. */
export function holdSeaDay() {
  const real = Date.now;
  const t0 = real();
  const start = seaDayStart(t0);
  Date.now = () => start + (real() - t0);
  return () => {
    Date.now = real;
  };
}
