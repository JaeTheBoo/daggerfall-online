// The skin and the two weather switches are asked hundreds of times a frame, and each ask read the address and a pref
// or three. Inside a frame (frameClock.js frameMark) the first answer stands; these hold that the answer is a fresh
// read's on every new frame and whenever no frame is open, and that the skin's setter and the tests' overrides are
// heard at once.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { uiSkin, isEnhanced, setUiSkin } from '../../src/systems/uiSkin.js';
import { weatherFieldOn, snowGroundLawOn, setWeatherFieldLaw, setSnowGroundLaw } from '../../src/systems/weather/weatherSim.js';
import { setPref, resetPrefs } from '../../src/systems/uiPrefs.js';
import { frameBegin, frameEnd, frameAbort, frameMark, _resetFrameClock } from '../../src/systems/frameClock.js';

const clean = () => { _resetFrameClock(); resetPrefs(); setWeatherFieldLaw(null); setSnowGroundLaw(null); };

test('outside a frame every ask is a fresh read', () => {
  clean();
  try {
    assert.equal(frameMark(), null);
    setPref('skin', 'classic');
    assert.equal(uiSkin(), 'classic');
    setPref('skin', 'enhanced');
    assert.equal(uiSkin(), 'enhanced', 'no frame: read again');
    setPref('enhancedEnvironments', true); setPref('weatherEvents', true);
    assert.equal(weatherFieldOn(), true); assert.equal(snowGroundLawOn(), true);
    setPref('enhancedEnvironments', false);
    assert.equal(weatherFieldOn(), false); assert.equal(snowGroundLawOn(), false);
  } finally { clean(); }
});

test('inside a frame the first answer stands, and the next frame reads again', () => {
  clean();
  try {
    setPref('skin', 'enhanced'); setPref('enhancedEnvironments', true); setPref('weatherEvents', true);
    frameBegin(1000);
    assert.notEqual(frameMark(), null);
    assert.deepEqual([uiSkin(), isEnhanced(), weatherFieldOn(), snowGroundLawOn()], ['enhanced', true, true, true]);
    setPref('enhancedEnvironments', false);
    assert.deepEqual([weatherFieldOn(), snowGroundLawOn()], [true, true], 'the frame\'s answer stands');
    setPref('skin', 'classic');   // the store written past the setter: the frame keeps its answer
    assert.equal(uiSkin(), 'enhanced');
    assert.equal(uiSkin('?skin=classic'), 'classic', 'a search handed in is always read');
    frameEnd(1010);
    frameBegin(1016);
    assert.deepEqual([uiSkin(), weatherFieldOn(), snowGroundLawOn()], ['classic', false, false], 'a new frame: read again');
    frameAbort();
    setPref('skin', 'enhanced');
    assert.equal(uiSkin(), 'enhanced', 'a frame that never closed keeps nothing');
  } finally { clean(); }
});

test('the skin\'s setter and the tests\' overrides are heard inside the frame', () => {
  clean();
  try {
    setPref('skin', 'enhanced'); setPref('enhancedEnvironments', true); setPref('weatherEvents', true);
    frameBegin(2000);
    assert.equal(uiSkin(), 'enhanced');
    setUiSkin('classic');
    assert.equal(uiSkin(), 'classic', 'the setter lets the frame\'s answer go');
    assert.equal(weatherFieldOn(), false, 'the classic skin: no field (first asked now)');
    setWeatherFieldLaw(true); setSnowGroundLaw(true);
    assert.deepEqual([weatherFieldOn(), snowGroundLawOn()], [true, true], 'an override is read before the kept answer');
    setWeatherFieldLaw(false);
    assert.equal(weatherFieldOn(), false);
    frameEnd(2010);
  } finally { clean(); }
});
