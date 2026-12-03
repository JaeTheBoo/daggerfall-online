// The token bucket the server paces a seat's claims with.

/** A token bucket: `n` tokens now, refilled at `rate` a second up to `most`. Takes one and answers true, or answers false. */
export function take(bank, nowMs, rate, most) {
  bank.n = Math.min(most, bank.n + (Math.max(0, nowMs - bank.at) / 1000) * rate);
  bank.at = nowMs;
  if (bank.n < 1) return false;
  bank.n -= 1;
  return true;
}
