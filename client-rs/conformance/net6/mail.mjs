// The Letters tab's read of the box, off the real JS: net/mail.js MailBox takes a run of inbox answers (letters, a
// box past its max, a refusal, a guest's, a signed-out word) at a fixed clock, and after each the panel's words are kept
// as ui/socialPanel.js draws them - the state and its sentence (letterWordText over accountRefusalText), each letter's
// age (letterAgeText) and whether Reply can reach its sender (handleShapeOk). Writes mail/mail.json, read by
// crates/dfo-net/tests/net6_social.rs.
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';

export default async function mail(dir) {
  const { MailBox, letterAgeText } = await import('../../../src/net/mail.js');
  const { accountRefusalText, handleShapeOk } = await import('../../../src/net/accountClient.js');
  const { LETTERS_SIGNED_OUT_TEXT } = await import('../../../src/ui/socialPanel.js');
  const NOW = 5_000_000_000;
  const box = new MailBox({ ioOf: () => ({ fetch: null, base: 'x', secret: 's' }), now: () => NOW });
  const letter = (id, from, subject, sentAt, read) => ({ id, from, title: null, glyphs: [], subject, sentAt, read });
  const answers = [
    { ok: true, data: { letters: [letter('letter-0000000001', 'Bobby', 'Iron', NOW / 1000 - 30, false), letter('letter-0000000002', 'x', 'From a system', NOW / 1000 - 7200, true), letter('letter-0000000003', 'Ada Two', 'Spaces', NOW / 1000 - 90000, false)], max: 50 } },
    { ok: false, error: 'server' },
    { ok: true, data: { letters: [letter('letter-0000000003', 'Ada', 'Back', NOW / 1000 - 3 * 86400, true)] } },
    { ok: false, error: 'mail-needs-account' },
    { ok: false, error: 'signed-out' },
    { ok: false, error: 'rate' },
  ];
  const word = (e) => (e === 'signed-out' ? LETTERS_SIGNED_OUT_TEXT : accountRefusalText(e));
  const steps = answers.map((r) => {
    box._take(structuredClone(r));
    return {
      r,
      state: box.state,
      word: box.state === 'error' ? word(box.error) : box.state === 'guest' ? accountRefusalText('mail-needs-account') : '',
      letters: box.letters.map((l) => [l.id, l.from, l.subject, l.read, letterAgeText(l.sentAt, NOW), handleShapeOk(l.from)]),
      max: box.max,
    };
  });
  writeFileSync(join(dir, 'mail.json'), JSON.stringify({ now: NOW, steps }, null, 1));
}
