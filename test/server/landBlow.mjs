// A blow the room lands for a seat, for the tests that need a foe hurt or killed by a known number. The server rolls
// every blow itself, so a `hit` carries no number it takes; this lands one through the room's own landing, as a roll
// of its own does: the waking, the hunt, the fighters and the kill.

/** `dmg` landed on foe `i` (a rest encounter's with `xs`) for `seat`. Answers `dmg`, or null for no foe or a dead one. */
export function landBlow(foes, seat, i, dmg, nowMs, xs = false) {
  const f = xs ? foes.rest.get(i) : foes.foes[i];
  if (!f || f.dead) return null;
  foes._land(f, seat, dmg, nowMs);
  return dmg;
}
