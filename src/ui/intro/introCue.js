// The film's cue sheet: every time is seconds in the DECODED recording, each landmark the decoded flux's own peak on a
// downbeat (tools/introAudioCheck.mjs measures them in both shipped recordings - no capture correction, no lead).
//
// The recording runs at 113.33 BPM, a bar 2.1177 s: seven bars of a dark opening, the theme entering on bar 7, phrases
// of eight from bar 8, a breath on bar 24 and a hit on bar 25. The film follows it over the game's own Imperial City:
// pre-dawn on Lake Rumare beside Talos Bridge; the mist breaking as the theme enters and a flight over the west gate and
// up the White-Gold Tower; the crest; an orbit of the wheel; a dive over the Arena District and out across the city
// wall; the ascent to the whole of Tamriel; the map's words; and the mark landing out of the breath.
import { t } from '../../systems/textManager.js';   // The narrator's words in the player's language
import { tamrielCentre, tamrielSpan } from './introTamriel.js';

/** The recording's landmarks (decoded sample / 12000 Hz - tools/introAudioCheck.mjs measures each). Bar 7: the theme
 *  enters and the mist breaks. */
export const CLOUD_REVEAL_TIME = 178048 / 12000;
/** Bar 12: the camera crests the White-Gold Tower. */
export const CREST_TIME = 305024 / 12000;
/** Bar 16, the second phrase: the dive over the districts. */
export const DISTRICTS_TIME = 406656 / 12000;
/** Bar 20: the ascent. */
export const ASCENT_TIME = 508288 / 12000;
/** Bar 23: the map's words. */
export const MAP_TIME = 584576 / 12000;
/** Bar 25, the hit after the breath of bar 24: the mark lands. */
export const TITLE_IMPACT_TIME = 635392 / 12000;
/** The recording's bar, seconds (113.33 BPM). */
export const INTRO_BAR_SECONDS = 2.117732;
export const TITLE_ENTER_TIME = TITLE_IMPACT_TIME - 0.78;
export const TITLE_READY_TIME = TITLE_IMPACT_TIME + 1.35;
export const MENU_FADE_SECONDS = 1.1;
export const INTRO_HOLD_TIME = TITLE_IMPACT_TIME + 2.4;
// The camera must be at rest BEFORE the logo starts moving, so the landing is
// the only movement on the beat - 0.85 s of stillness ahead of TITLE_ENTER_TIME.
export const LANDSCAPE_HOLD_TIME = TITLE_ENTER_TIME - 0.85;

const unit = (x) => Math.max(0, Math.min(1, x));
export const introEase = (x) => { const k = unit(x); return k * k * k * (k * (k * 6 - 15) + 10); };
const between = (t, a, b) => introEase((t - a) / (b - a));
const lerp = (a, b, k) => a + (b - a) * k;
const rad = (d) => (d * Math.PI) / 180;

/** THE NARRATOR - five lines over the flight, each up while its shot holds and gone before the next cut, none over the
 *  mark. The words are the port's own (3E 405: Uriel Septim VII on the throne, Lysandus dead at
 *  Cryngaine Field, the Numidium sunk in the Bay), in the player's language. */
export const INTRO_NARRATION = Object.freeze([
  Object.freeze({ key: 'narration1', get text() { return t('menu.intro.narration1', 'Four hundred and five years since Tiber Septim forged the Empire, Tamriel endures.'); }, start: 3.2, up: 3.9, out: 11.2, end: 11.95 }),
  Object.freeze({ key: 'narration2', get text() { return t('menu.intro.narration2', 'From the White-Gold Tower, the Emperor holds nine provinces as one.'); }, start: 16.1, up: 16.8, out: 23.5, end: 24.25 }),
  Object.freeze({ key: 'narration3', get text() { return t('menu.intro.narration3', 'But in the west, a murdered king walks the streets of Daggerfall, and the Iliac Bay drifts toward war.'); }, start: 26.35, up: 27.05, out: 32.4, end: 33.15 }),
  Object.freeze({ key: 'narration4', get text() { return t('menu.intro.narration4', 'Beneath its waters, a power that once broke kingdoms waits for a hand to wake it.'); }, start: 34.85, up: 35.55, out: 40.85, end: 41.6 }),
  Object.freeze({ key: 'narration5', get text() { return t('menu.intro.narration5', 'Nine provinces. A thousand roads. The story of this age is yours to write.'); }, start: 43.3, up: 44.0, out: 49.35, end: 50.1 }),
]);

export function introNarrationOpacity(line, time) {
  return between(time, line.start, line.up) * (1 - between(time, line.out, line.end));
}

/** "I want the logo to fly in from the screen, not from the top
 * of the screen. If that makes sense. Needs to feel powerful, not goofy").
 *
 * The mark no longer drops in from above. It comes out of the DEPTH of the
 * shot, dead centre on the camera axis, and stops on the beat.
 *
 * The apparent size of something travelling at a CONSTANT speed toward a lens
 * is 1/z, so a linear sweep of z from TITLE_DEPTH to 1 is the real thing: far
 * and almost still for most of the approach, then filling the frame over the
 * last few frames. An eased size ramp is exactly what reads as goofy, and so
 * does an overshoot - this has neither. The mark stops dead at 1, and the
 * recoil belongs to the WORLD (impact: bloom and a settling frame), not to a
 * bouncing wordmark. Depth of field closes with the distance, so it resolves
 * as it arrives instead of sliding in already sharp.
 *
 * y stays 0 at every time: the entrance has no vertical component at all. */
export const TITLE_DEPTH = 5.5;
export const TITLE_BLUR = 7;
export function introTitleAt(time, reducedMotion = false) {
  // Reduced motion keeps the musical reveal and nothing that flies.
  if (reducedMotion) return { opacity: time < TITLE_IMPACT_TIME ? 0 : 1, y: 0, scale: 1, blur: 0, impact: 0 };
  if (time < TITLE_ENTER_TIME) return { opacity: 0, y: 0, scale: 1 / TITLE_DEPTH, blur: TITLE_BLUR, impact: 0 };
  if (time < TITLE_IMPACT_TIME) {
    const k = unit((time - TITLE_ENTER_TIME) / (TITLE_IMPACT_TIME - TITLE_ENTER_TIME));
    const z = TITLE_DEPTH - (TITLE_DEPTH - 1) * k;
    return { opacity: between(k, 0, 0.16), y: 0, scale: 1 / z, blur: TITLE_BLUR * (z - 1) / (TITLE_DEPTH - 1), impact: 0 };
  }
  return { opacity: 1, y: 0, scale: 1, blur: 0, impact: Math.exp(-(time - TITLE_IMPACT_TIME) * 8) };
}

// ── THE FLIGHT ─────────────────────────────────────────────────────
//
// Metres in the city's own frame (world/imperialCity.js IMPERIAL): its middle on its ground, x east, y up, z south. A
// bearing is clockwise from north, as the city's own `polar` reads one. The Tower stands at the origin (its crown to
// 1210 m, its spire to 1360), the palace wall at 2300 m, the city wall at 6900, Lake Rumare from 7900 to 10000, Talos
// Bridge west on bearing 270 from the wall to the far shore, Daggerfall's arena east at 4600. test/ui/intro4_film.test.js
// holds every frame of this path clear of the landmarks' own measures.

const at = (b, r, y) => [r * Math.sin(rad(b)), y, -r * Math.cos(rad(b))];

/** The keyed shots up to the ascent: [time, eye, aim, horizontal field of view]. */
export const INTRO_KEYS = Object.freeze([
  // pre-dawn on the lake beside the bridge, long-lensed on the Tower, a silhouette against the first light
  [0, [-9420, 26, -150], [0, 560, 0], 0.6],
  [5.0, [-9060, 22, -146], [0, 600, 0], 0.6],
  [10.0, [-8700, 19, -142], [0, 630, 0], 0.61],
  [CLOUD_REVEAL_TIME, [-8380, 20, -138], [0, 660, 0], 0.62],
  // the mist breaks: up off the water, over the west gate, down Talos Plaza's avenue and up the Tower's west face
  [16.4, [-7900, 70, -120], [0, 720, 0], 0.68],
  [18.2, [-6950, 210, -100], [0, 800, 0], 0.76],
  [20.4, [-5350, 460, -80], [0, 880, 0], 0.84],
  [22.7, [-3500, 780, -80], [0, 1000, 0], 0.9],
  // the crest: level with the crown as the sun clears the spire
  [CREST_TIME, at(282, 700, 1250), [0, 1230, 0], 0.98],
  // the orbit: north round the crown, opening onto the wheel of the districts
  [28.2, at(318, 1050, 1420), [0, 1000, 0], 1.04],
  [31.0, at(352, 1500, 1640), at(40, 1500, 300), 1.08],
  [DISTRICTS_TIME, at(26, 2050, 1700), at(70, 2600, 0), 1.1],
  // the dive: down over the Arena District and Daggerfall's arena, then out across the city wall toward the lake
  [36.4, at(64, 3500, 700), [4557, 10, 51], 1.04],
  [38.4, at(81, 4180, 230), [4557, 10, 51], 0.98],
  [40.3, at(92, 5250, 220), at(90, 7200, 20), 1.04],
  [ASCENT_TIME, at(89, 6450, 260), at(88, 7250, 0), 1.08],
]);

/** Non-uniform Catmull-Rom through the keys' `field` (1 eye, 2 aim, 3 fov), C1 at every key; the last key's tangent
 *  the ascent's opening velocity. */
function keyed(time, field) {
  const K = INTRO_KEYS;
  let i = 0;
  while (i < K.length - 2 && time > K[i + 1][0]) i++;
  const t0 = K[i][0], t1 = K[i + 1][0], h = t1 - t0, s = unit((time - t0) / h);
  const v = (k) => K[k][field];
  const tangent = (k) => {
    const a = Math.max(0, k - 1), b = Math.min(K.length - 1, k + 1);
    const pa = v(a), pb = v(b), dt = K[b][0] - K[a][0];
    return Array.isArray(pa) ? pa.map((q, j) => (pb[j] - q) / dt) : (pb - pa) / dt;
  };
  const h00 = 2 * s ** 3 - 3 * s ** 2 + 1, h10 = s ** 3 - 2 * s ** 2 + s, h01 = -2 * s ** 3 + 3 * s ** 2, h11 = s ** 3 - s ** 2;
  const p0 = v(i), p1 = v(i + 1), m0 = tangent(i), m1 = tangent(i + 1);
  if (!Array.isArray(p0)) return h00 * p0 + h10 * h * m0 + h01 * p1 + h11 * h * m1;
  return p0.map((q, j) => h00 * q + h10 * h * m0[j] + h01 * p1[j] + h11 * h * m1[j]);
}

/** The last frame: north up, looking down at the middle of the land from the south, the whole of it in frame. */
export const MAP_PITCH = rad(-78);
export const MAP_FOV = 1.04;
/** How far the last frame stands from the land's middle - all of it between the letterbox's bars, its width held on a
 *  narrow screen and its height on a wide one. */
export function mapDistance(aspect = 16 / 9) {
  const [w, h] = tamrielSpan();
  const halfV = Math.tan(MAP_FOV / 2) / Math.max(0.45, aspect);
  return 0.93 * Math.max((w * 0.56) / Math.tan(MAP_FOV / 2), (h * 0.62) / (halfV * 0.89));
}

const forward = (yaw, pitch) => [Math.sin(yaw) * Math.cos(pitch), Math.sin(pitch), -Math.cos(yaw) * Math.cos(pitch)];
const dirOf = (eye, aim) => { const d = aim.map((q, j) => q - eye[j]), l = Math.hypot(...d); return d.map((q) => q / l); };

/**
 * THE ASCENT (bar 20 to the hold): from the dive's last frame the camera climbs - slowly, the city still under it, then
 * through the cloud and away, Cyrodiil, then the continent - turning north and down as it goes, its aim swinging back
 * over the city's wheel and then out to the land's middle. The climb is even in the logarithm of the distance (each
 * second a like multiple), eased at both ends and done a little before the hold, so the map's words come up over the
 * whole continent; the dive's own speed carries into the first second, so there is no stop at the cut.
 */
function ascent(time, aspect) {
  const T0 = ASCENT_TIME, T1 = LANDSCAPE_HOLD_TIME, u = unit((time - T0) / (T1 - T0)), dt = Math.max(0, time - T0);
  const K = INTRO_KEYS[INTRO_KEYS.length - 1], K1 = INTRO_KEYS[INTRO_KEYS.length - 2];
  const eye0 = K[1], dir0 = dirOf(eye0, K[2]);
  const yaw0 = Math.atan2(dir0[0], -dir0[2]), pitch0 = Math.asin(dir0[1]);
  const D0 = eye0[1] / Math.sin(-pitch0), D1 = mapDistance(aspect);
  const ground0 = eye0.map((q, j) => q + dir0[j] * D0);
  // the dive's velocity, coasting out over 1.5 s
  const v0 = eye0.map((q, j) => (q - K1[1][j]) / (K[0] - K1[0])), tau = 1.5, coast = tau * (1 - Math.exp(-dt / tau));
  const climb = introEase(u / 0.84);
  const D = Math.exp(lerp(Math.log(D0), Math.log(D1), climb));
  const yaw = lerp(yaw0, 0, introEase(u / 0.62));
  const pitch = lerp(pitch0, rad(-64), introEase(u / 0.5)) + (MAP_PITCH - rad(-64)) * introEase((u - 0.4) / 0.6);
  // the aim: back over the city, then out to the land's middle as the continent fills the frame
  const [cx, cz] = tamrielCentre();
  const toCity = introEase(climb / 0.4), toLand = introEase((climb - 0.55) / 0.42);
  const aim = [lerp(lerp(ground0[0], 0, toCity), cx, toLand) + v0[0] * coast, 0, lerp(lerp(ground0[2], 0, toCity), cz, toLand) + v0[2] * coast];
  const f = forward(yaw, pitch);
  const eye = aim.map((q, j) => q - f[j] * D);
  return { eye, aim, hfov: lerp(K[3], MAP_FOV, introEase(u)) };
}

/** One perspective camera, the whole film: keyed shots to the ascent, the ascent to the hold, held after. A portrait
 *  screen widens vertically, keeping the shot's width. Reduced motion holds the last frame throughout. */
export function introCameraAt(time, aspect = 16 / 9, reducedMotion = false) {
  const tt = reducedMotion ? LANDSCAPE_HOLD_TIME : Math.max(0, Math.min(LANDSCAPE_HOLD_TIME, time));
  let eye, aim, hfov;
  if (tt < ASCENT_TIME) { eye = keyed(tt, 1); aim = keyed(tt, 2); hfov = keyed(tt, 3); }
  else ({ eye, aim, hfov } = ascent(tt, aspect));
  const fov = 2 * Math.atan(Math.tan(hfov / 2) / Math.max(0.45, aspect));
  return { eye, aim, fov };
}

/** THE MORNING: the sun's elevation (radians) and bearing over the film - below the horizon over the dark opening,
 *  rising behind the Tower as the mist breaks, clearing its spire at the crest, a low gold sun through the flight. */
export function introSunAt(time) {
  const tt = Math.max(0, Math.min(LANDSCAPE_HOLD_TIME, time));
  // up through the horizon as the mist breaks, quickest just after (low and gold at the crest), then on into the morning
  const rise = unit((tt - CLOUD_REVEAL_TIME) / (ASCENT_TIME - CLOUD_REVEAL_TIME));
  const elevation = rad(-7 + 7.4 * unit(tt / CLOUD_REVEAL_TIME) ** 1.6 + 9.5 * (1 - (1 - rise) ** 2) + lerp(0, 14, introEase((tt - ASCENT_TIME) / (LANDSCAPE_HOLD_TIME - ASCENT_TIME))));
  return { elevation, bearing: rad(lerp(70, 92, tt / LANDSCAPE_HOLD_TIME)) };
}

/** The cloud deck's band (metres): the ascent passes through it. */
export const CLOUD_DECK = Object.freeze([2600, 3700]);

const smoothRange = (a, b, v) => { const k = unit((v - a) / (b - a)); return k * k * (3 - 2 * k); };
const mix3 = (a, b, k) => a.map((q, j) => q + (b[j] - q) * k);

/** THE AIR over the film, at a time: the sun (a unit vector toward it, its light), the sky's light and the ground's,
 *  how much of the night is left (the stars, the city's lit windows), the lake's mist, the haze, the cloud deck and the
 *  continent's clouds, the map's ink and the Imperial City's mark, the grade's warmth at the end and the flare at the
 *  crest. Linear light; the renderer's own scale. */
export function introAtmosphereAt(time) {
  const tt = Math.max(0, Math.min(LANDSCAPE_HOLD_TIME, time));
  const { elevation, bearing } = introSunAt(tt);
  const e = Math.sin(elevation);
  const sun = [Math.sin(bearing) * Math.cos(elevation), e, -Math.cos(bearing) * Math.cos(elevation)];
  const tint = mix3([1.0, 0.36, 0.13], [1.0, 0.82, 0.63], smoothRange(0.0, 0.34, e));
  const sunCol = tint.map((q) => q * 2.35 * smoothRange(-0.03, 0.12, e));
  const day = smoothRange(-0.16, 0.3, e);
  return {
    sun, sunCol,
    skyAmb: mix3([0.01, 0.014, 0.032], [0.19, 0.25, 0.35], day),
    groundAmb: mix3([0.004, 0.004, 0.006], [0.08, 0.07, 0.05], day),
    night: 1 - between(tt, 12.5, 26),
    mist: 0.1 + 0.9 * (1 - between(tt, 15.0, 20.5)),
    fogA: lerp(1 / 24000, 1 / 52000, day),
    fogH: 1700,
    cirrus: 0.8,
    deck: 0.55,
    clouds: 0.6 - 0.42 * between(tt, MAP_TIME - 3.5, MAP_TIME + 1),
    borders: between(tt, MAP_TIME - 0.6, MAP_TIME + 1.4),
    marker: between(tt, MAP_TIME, MAP_TIME + 1.2),
    warm: 0.8 * between(tt, MAP_TIME - 1.5, MAP_TIME + 2),
    flare: Math.exp(-(((tt - CREST_TIME) / 0.45) ** 2)),
  };
}

/** The title persists indefinitely. Only the player's action ends the intro. */
export function introFrameAt(time, reducedMotion = false) {
  const tt = Math.max(0, time);
  const held = reducedMotion ? LANDSCAPE_HOLD_TIME : Math.min(tt, LANDSCAPE_HOLD_TIME);
  const eyeY = introCameraAt(held, 16 / 9, reducedMotion).eye[1];
  const inDeck = between(eyeY, CLOUD_DECK[0] - 500, CLOUD_DECK[0] + 300) * (1 - between(eyeY, CLOUD_DECK[1] - 300, CLOUD_DECK[1] + 900));
  return {
    time: tt,
    landscapeTime: held,
    opening: between(tt, 0, 1.5),
    // the mist's white-out into the cloud break, and the cloud deck as the ascent passes through it
    cloud: Math.max(between(tt, 13.38, 14.48) * (1 - between(tt, CLOUD_REVEAL_TIME, 15.47)), reducedMotion ? 0 : inDeck * 0.55),
    shade: 0.1 + 0.52 * between(tt, LANDSCAPE_HOLD_TIME, TITLE_IMPACT_TIME + 0.25),
    // the map's words, and the provinces' borders inked under them
    labels: reducedMotion ? 1 : between(tt, MAP_TIME, MAP_TIME + 1.6),
    borders: reducedMotion ? 1 : between(tt, MAP_TIME - 0.6, MAP_TIME + 1.4),
    title: introTitleAt(tt, reducedMotion),
    narration: INTRO_NARRATION.map((line) => ({ key: line.key, opacity: introNarrationOpacity(line, tt) })),
    ready: tt >= TITLE_READY_TIME,
    prompt: between(tt, TITLE_READY_TIME, TITLE_READY_TIME + 0.65),
  };
}
