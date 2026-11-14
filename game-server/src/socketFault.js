// A socket's fault. `ws` says a frame it cannot read (one past the server's frame limit, bytes that are no WebSocket
// frame) as an 'error' on that socket, and Node ends a process whose 'error' nobody hears. So every socket is heard:
// its fault is logged in a short line and that socket alone is ended, before its hello as after it.

/** The faults are logged at most once this often, with the count since the last line. */
export const FAULT_LOG_MS = 10_000;
/** The most of a fault's own words a line carries: a peer chooses some of them. */
export const FAULT_WORDS_MAX = 120;

/** A fault as the log says it: its code and its message, cut short, on one line. */
export function faultWords(e) {
  const text = `${e?.code ? `${e.code} ` : ''}${e?.message ?? e}`;
  return text.replace(/\s+/g, ' ').slice(0, FAULT_WORDS_MAX);
}

/**
 * The hearer of a server's sockets' faults: `hear(ws, who)` listens to one socket, `who()` naming its seat for the
 * line once a hello is believed. A faulted socket is ended at once, so its seat leaves as at any close.
 * @param {(line: string) => void} log @param {() => number} [nowMs]
 */
export function socketFaults(log, nowMs = Date.now) {
  const told = { n: 0, at: -Infinity };
  return (ws, who = () => null) => {
    ws.on('error', (e) => {
      told.n++;
      const now = nowMs();
      if (now - told.at >= FAULT_LOG_MS) {
        log(`socket: ${told.n} faulted, the last ${String(who() ?? 'before its hello').slice(0, FAULT_WORDS_MAX)}: ${faultWords(e)}`);
        told.at = now;
        told.n = 0;
      }
      ws.terminate();
    });
  };
}
