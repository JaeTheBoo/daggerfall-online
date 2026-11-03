// Preloaded into a server a bench starts (`node --import`): a listen that names no address takes 127.0.0.1. The game
// server listens on every address, and a bench on a shared box must not be reachable from outside it.
import net from 'node:net';

const listen = net.Server.prototype.listen;

net.Server.prototype.listen = function loopbackListen(...args) {
  const [first] = args;
  if (typeof first === 'number' || (typeof first === 'string' && /^\d+$/.test(first))) {
    if (typeof args[1] !== 'string') args.splice(1, 0, '127.0.0.1');
  } else if (first && typeof first === 'object' && first.host == null && first.path == null) {
    args[0] = { ...first, host: '127.0.0.1' };
  }
  return listen.apply(this, args);
};
