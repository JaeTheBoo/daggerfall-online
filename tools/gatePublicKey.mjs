// The public half of a receipt key, worked out from its private half. The relay signs spawn grants with its receipt
// key (GATE_SIGNING_KEY, base64 PKCS8), and the game server reads them with the public half (GS_SPAWN_KEY, 32 bytes
// as base64url). The beta's stack pipes the one in and writes the other out.
//
//   printf '%s' "$GATE_SIGNING_KEY" | node tools/gatePublicKey.mjs
//
// The private half comes on stdin, never on the command line, and nothing is written to disk. Text that is no
// Ed25519 private key prints nothing, and the tool still ends well, so a caller's run goes on.
import { createPrivateKey, createPublicKey } from 'node:crypto';

/** The public half of `pkcs8`, base64 PKCS8 text, as base64url; '' for anything else. @param {unknown} pkcs8 */
export function gatePublicKeyOf(pkcs8) {
  const text = typeof pkcs8 === 'string' ? pkcs8.trim() : '';
  if (!text || !/^[A-Za-z0-9+/]+=*$/.test(text)) return '';
  try {
    const priv = createPrivateKey({ key: Buffer.from(text, 'base64'), format: 'der', type: 'pkcs8' });
    const jwk = createPublicKey(priv).export({ format: 'jwk' });
    return jwk.kty === 'OKP' && jwk.crv === 'Ed25519' && typeof jwk.x === 'string' ? jwk.x : '';
  } catch {
    return '';
  }
}

if (process.argv[1] && import.meta.url === (await import('node:url')).pathToFileURL(process.argv[1]).href) {
  let text = '';
  process.stdin.setEncoding('utf8');
  for await (const chunk of process.stdin) text += chunk;
  process.stdout.write(gatePublicKeyOf(text));
}
