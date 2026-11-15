// @ts-check
// The World page's entry: the shared clock in its four lists, and the chart with the Sky-Ketch's stations lit.
import { startSite } from '../siteShell.js';
import { worldWords } from '../words/worldPageWords.js';
import { homeWords } from '../words/homePageWords.js';
import { provinceNames } from '../worldChart.js';
import { worldClock } from '../siteClock.js';
import { runClock } from '../clockView.js';

/** Light each city the Sky-Ketch is on station over, and put out the rest. @param {any} doc @param {ReadonlyArray<import('../siteClock.js').ClockRow>} ketch */
export function lightStations(doc, ketch) {
  const docked = new Set(ketch.filter((row) => row.live && row.place).map((row) => row.place));
  for (const city of doc.querySelectorAll('.chart-city')) city.classList.toggle('lit', docked.has(city.getAttribute('data-city')));
  return docked.size;
}

/** The chart's province names in the language chosen now. @param {any} doc */
export function nameProvinces(doc) {
  const names = /** @type {Record<string, string>} */ (provinceNames());
  for (const label of doc.querySelectorAll('.chart-name[data-province]')) label.textContent = names[label.getAttribute('data-province')] ?? label.textContent;
}

if (typeof document !== 'undefined') {
  startSite({ words: { world: worldWords, home: homeWords } }).then(() => {
    const doc = document;
    nameProvinces(doc);
    doc.getElementById('clock-off')?.remove();
    // one reading of the clock a tick, shared by the four lists and the chart
    let kept = { at: -1, clock: worldClock(0) };
    const clockAt = (/** @type {number} */ now) => {
      if (kept.at !== now) kept = { at: now, clock: worldClock(now) };
      return kept.clock;
    };
    runClock(
      doc,
      [
        [doc.getElementById('clock-events'), (now) => [...clockAt(now).gate, ...clockAt(now).serpent]],
        [doc.getElementById('clock-ketch'), (now) => clockAt(now).ketch],
        [doc.getElementById('clock-seat'), (now) => clockAt(now).seat],
        [doc.getElementById('clock-reset'), (now) => clockAt(now).reset],
      ],
      { after: (now) => lightStations(doc, clockAt(now).ketch) },
    );
  });
}
