// @ts-check
// The app's entry: it chooses whether the installed code runs or a newer signed pack of it (lib/shellStart.cjs).
//
// Only an installer changes this file and what it requires, so it stays small. The shell tells it when it came up
// (codeUp), which ends a pack's trial.
'use strict';

/** @type {import('./lib/shellStart.cjs').RunningCode | null} */
let running = null;
let endTrial = () => {};

// set before any of the shell's code runs: main.cjs requires this file while the loader is still running it
module.exports = {
  /** Which code runs: the installed copy's or a pack's, and its version. Null before the loader chose. */
  runningCode: () => running,
  /** The shell came up: a pack on trial has proved itself. Safe to call more than once. */
  codeUp: () => endTrial(),
};

if (require.main === module) {
  const { app } = require('electron');
  const { startShell } = require('./lib/shellStart.cjs');
  startShell({
    app,
    argv: process.argv,
    env: process.env,
    appDir: __dirname,
    chosen: (code, codeUp) => {
      running = code;
      endTrial = codeUp;
    },
  });
}
