// The frame's wind (dfo_hosts::wind_drive) against src/systems/wind/windDrive.js: decks with and without a gust
// envelope, calm and storm rows, odd frame steps, the gust phase across shifts, and the flats' sway. Read by
// crates/dfo-hosts/tests/wind_drive.rs.
import { windDrive, gustPhaseAfterShift, gustClock, floraSwayOf, legacyGust } from '../../../src/systems/wind/windDrive.js';

export default function winddrive() {
  const winds = [null, [0, 0], [0.011, 0], [0.008, -0.009], [0.048, 0.02], [-0.1, 0.3], [1e-7, 0]];
  const dts = [0, 0.016, 0.2, -1, NaN];
  const drives = [];
  for (let i = 0; i < winds.length * dts.length * 2; i++) {
    const w = winds[i % winds.length], dt = dts[Math.floor(i / winds.length) % dts.length];
    const envelope = i >= winds.length * dts.length;
    const tsec = i * 3.7 - 20;
    const sky = w ? { cloudShadow: { wind: w }, gustAt: envelope ? (t) => 1 + 0.01 * t : undefined } : null;
    drives.push({ wind: w, envelope, tsec, dt: Number.isNaN(dt) ? 'NaN' : dt, out: windDrive(sky, tsec, dt) });
  }
  const phases = [];
  for (let i = 0; i < 40; i++) {
    const phase = i * 0.7 - 5, off = [i * 37 - 600, 1, 300 - i * 23], v = [[0, 0], [3, 4], [-1e-5, 0], [-2, 7]][i % 4];
    phases.push([phase, off, v, gustPhaseAfterShift(phase, off, v), gustClock(i * 1.3, phase)]);
  }
  const sways = [];
  for (const a of [504, 505, 302]) for (const h of [1, 2.5, 4]) sways.push([a, h, floraSwayOf(a, 504, h), floraSwayOf(a, new Set([504, 505]), h)]);
  const legacy = [-3, 0, 1.5, 100, 1e6].map((t) => [t, legacyGust(t)]);
  return { drives, phases, sways, legacy };
}
