// dfo-netrest's part of round 5: the signature checks the client runs, and the sea referee's numbers the client keeps
// within. Each case is signed here with node:crypto from fixed seeds, through the JS's own signEgCall, and judged by the
// JS's own verifyEgCall; crates/dfo-netrest/tests/net5_netrest.rs must give the same verdict on every case.
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { createPrivateKey, createPublicKey, webcrypto } from 'node:crypto';
import { signEgCall, verifyEgCall, egCallBytes } from '../../../src/net/eliteGates/egCallSig.js';
import { importPublicKey } from '../../../src/net/identityToken.js';
import { SEA_REF } from '../../../src/net/sea/seaRef.js';

const { subtle } = webcrypto;
// An Ed25519 private key's PKCS8 DER is this prefix and its 32-byte seed.
const PKCS8_PREFIX = Buffer.from('302e020100300506032b657004220420', 'hex');
const seedKey = (byte) => Buffer.concat([PKCS8_PREFIX, Buffer.alloc(32, byte)]);
const rawPublic = (der) =>
  Buffer.from(createPublicKey(createPrivateKey({ key: der, format: 'der', type: 'pkcs8' })).export({ format: 'jwk' }).x, 'base64url');

/** A number as the fixture keeps it: -0, NaN and the infinities tagged as netrest's tests read them. */
const tag = (n) =>
  Object.is(n, -0) ? '#num:-0' : Number.isNaN(n) ? '#num:NaN' : n === Infinity ? '#num:Infinity' : n === -Infinity ? '#num:-Infinity' : n;

export default async function (dir) {
  const hub = seedKey(7);
  const other = seedKey(9);
  const signer = await subtle.importKey('pkcs8', hub, { name: 'Ed25519' }, false, ['sign']);
  const hubPub = rawPublic(hub);
  const otherPub = rawPublic(other);
  // 32 bytes that are no point on the curve (y = 2 has no x): the JS imports it as null or a key that verifies nothing.
  const offCurve = Buffer.alloc(32);
  offCurve[0] = 2;

  const base = {
    b: '0123456789abcdef',
    os: 'acct_0123456789abcdefghij',
    o: 'Lysandus',
    op: 1_790_000_000_000,
    site: { px: 205, py: 206, x: 12.5, y: 3.25, z: -40.125, yaw: 1.5707963267948966 },
  };
  /** Calls before signing: the Bay's, one past it (a negative pixel and one past 999), -0 and odd numbers. */
  const calls = [
    { name: 'bay', c: { ...base } },
    { name: 'bay-ew', c: { ...base, ew: 3 } },
    { name: 'past-bay', c: { ...base, ew: 0, site: { px: -5, py: 1200, x: 0.1, y: -0, z: 7, yaw: -0 } } },
    { name: 'far-east', c: { ...base, site: { px: 2999, py: -1, x: 1e21, y: 1e-7, z: -1e-7, yaw: -3.141592653589793 } } },
  ];

  const cases = [];
  const add = async (name, c, key) => {
    const pk = key ? await importPublicKey(key, { subtle }) : null;
    const ok = await verifyEgCall(c, pk, { subtle });
    const site = c.site ? Object.fromEntries(Object.entries(c.site).map(([k, v]) => [k, tag(v)])) : null;
    cases.push({
      name,
      key: key ? Buffer.from(key).toString('base64url') : null,
      call: { b: c.b, os: c.os, o: c.o, op: tag(c.op), ew: c.ew === undefined ? null : tag(c.ew), site, sg: c.sg ?? null },
      bytes: c.site ? egCallBytes(c) : null,
      ok,
    });
  };

  for (const { name, c } of calls) {
    const sg = await signEgCall(c, signer, { subtle });
    const signed = { ...c, sg };
    await add(`${name}:good`, signed, hubPub);
    await add(`${name}:wrong-key`, signed, otherPub);
    await add(`${name}:no-key`, signed, null);
    await add(`${name}:off-curve-key`, signed, offCurve);
    await add(`${name}:op-moved`, { ...signed, op: c.op + 1 }, hubPub);
    await add(`${name}:site-moved`, { ...signed, site: { ...c.site, px: c.site.px + 1 } }, hubPub);
    await add(`${name}:other-opener`, { ...signed, os: 'acct_zyxwvutsrqponmlkjihg' }, hubPub);
    await add(`${name}:ew-said`, { ...signed, ew: (c.ew ?? 0) + 1 }, hubPub);
    // a flipped first character changes the signature's bytes; the last character's low 4 bits are dropped by the reader
    const flip = (ch) => (ch === 'A' ? 'B' : 'A');
    await add(`${name}:sg-first-flipped`, { ...signed, sg: flip(sg[0]) + sg.slice(1) }, hubPub);
    const B64 = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_';
    const sameTop = B64[B64.indexOf(sg[85]) ^ 1];
    await add(`${name}:sg-low-bits`, { ...signed, sg: sg.slice(0, 85) + sameTop }, hubPub);
    await add(`${name}:sg-short`, { ...signed, sg: sg.slice(0, 85) }, hubPub);
    await add(`${name}:sg-long`, { ...signed, sg: sg + 'A' }, hubPub);
    await add(`${name}:sg-padded`, { ...signed, sg: sg.slice(0, 84) + '==' }, hubPub);
    await add(`${name}:sg-plus`, { ...signed, sg: '+' + sg.slice(1) }, hubPub);
    await add(`${name}:sg-empty`, { ...signed, sg: '' }, hubPub);
    await add(`${name}:unsigned`, { ...c }, hubPub);
    // a signature whose S is past the group order: never the hub's
    await add(`${name}:sg-big-s`, { ...signed, sg: Buffer.concat([Buffer.from(sg, 'base64url').subarray(0, 32), Buffer.alloc(32, 0xff)]).toString('base64url') }, hubPub);
  }
  await add('no-site', { ...base, site: undefined, sg: 'A'.repeat(86) }, hubPub);

  writeFileSync(join(dir, 'egcall.json'), JSON.stringify({ hubKey: hubPub.toString('base64url'), cases }, null, 1));
  writeFileSync(join(dir, 'searef.json'), JSON.stringify(SEA_REF, null, 1));
}
