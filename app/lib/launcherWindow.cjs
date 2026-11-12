// The launcher's window size. The page is laid out for LAUNCHER_SIZE and holds together down to LAUNCHER_MIN, so the
// window takes its full size where the screen has room and shrinks to the screen's work area where it has not: a
// 1080p laptop at 150% has 1280x672 to give, and a window taller than that hid Play under the taskbar. FRAME is the
// title bar and borders the content size leaves out.
'use strict';

const LAUNCHER_SIZE = Object.freeze({ width: 1120, height: 680 });
const LAUNCHER_MIN = Object.freeze({ width: 900, height: 600 });
const FRAME = Object.freeze({ width: 16, height: 48 });

/** The content size for a display whose work area is `workArea` ({ width, height } in DIPs). */
function launcherSize(workArea) {
  const fit = (want, min, room) => (Number.isFinite(room) && room > 0 ? Math.max(min, Math.min(want, Math.floor(room))) : want);
  return {
    width: fit(LAUNCHER_SIZE.width, LAUNCHER_MIN.width, Number(workArea?.width) - FRAME.width),
    height: fit(LAUNCHER_SIZE.height, LAUNCHER_MIN.height, Number(workArea?.height) - FRAME.height),
  };
}

module.exports = { LAUNCHER_SIZE, LAUNCHER_MIN, FRAME, launcherSize };
