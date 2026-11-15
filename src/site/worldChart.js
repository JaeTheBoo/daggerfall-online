// @ts-check
// The World page's chart: the site's chart of Tamriel under the page's own words.
import { chartSvg } from './tamrielChart.js';
import { worldWords } from './words/worldPageWords.js';

/** The chart's province names by the geography's keys, in the language chosen now. */
export function provinceNames() {
  const words = worldWords();
  return {
    HighRock: words.provHighRock,
    Hammerfell: words.provHammerfell,
    Skyrim: words.provSkyrim,
    Morrowind: words.provMorrowind,
    Imperial: words.provImperial,
    BlackMarsh: words.provBlackMarsh,
    Elsweyr: words.provElsweyr,
    Valenwood: words.provValenwood,
    Sumurset: words.provSumurset,
  };
}

/** The chart as the World page shows it, over the relief chart's picture where the build gives its address. @param {string} [relief] */
export function worldChartSvg(relief = '') {
  const words = worldWords();
  return chartSvg({ names: provinceNames(), label: words.chartLabel, relief });
}
