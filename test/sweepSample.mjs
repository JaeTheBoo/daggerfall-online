// A long sweep over seeds, circles or laws checks only its sample on a pull request's check and on main's deploy, where
// verify.yml sets TEST_SWEEP=sample. The nightly sweep (eg-sweep.yml), a release's gate and a contributor's machine
// check every one of them. A law pin never samples: it hashes every hall it lays, and a sample's hash would say nothing
// about the halls left out.

/** Whether this run checks only each sweep's sample: a pull request's check or main's deploy. */
export const SWEEP_SAMPLED = process.env.TEST_SWEEP === 'sample';

/**
 * The items a sweep checks: every one, or on a pull request's check and main's deploy its sample. The sample must be
 * some of the items, so a sampled run never checks a case the nightly sweep does not.
 * @template T
 * @param {readonly T[]} every all the items the nightly sweep checks
 * @param {readonly T[]} sample the few a pull request's check and main's deploy take
 * @param {boolean} [sampled] whether this run samples (the environment's answer by default)
 * @returns {readonly T[]}
 */
export function sweepOver(every, sample, sampled = SWEEP_SAMPLED) {
  if (sample.length === 0) throw new Error('a sweep\'s sample holds nothing');
  for (const item of sample) {
    if (!every.includes(item)) throw new Error(`a sweep's sample holds ${String(item)}, which the sweep does not`);
  }
  return sampled ? sample : every;
}

/**
 * The whole numbers from `first` to `last`, both kept: a sweep's seeds or circles.
 * @param {number} first @param {number} last
 */
export function numbersFrom(first, last) {
  return Array.from({ length: last - first + 1 }, (_, index) => first + index);
}
