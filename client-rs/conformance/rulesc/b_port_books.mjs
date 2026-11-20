// The port's own books (systems/portBooks.js) against the Rust port: their files, byte for byte, and their prices.
import * as P from '../../../src/systems/portBooks.js';
import { rulescCases } from './cases.mjs';

const { add, write } = rulescCases();
for (const id of [...P.PORT_BOOK_IDS, 1, 416, 420]) {
  add('isPortBook', [id], P.isPortBook(id));
  add('portBookTitle', [id], P.portBookTitle(id));
  const b = P.portBookBytes(id);
  add('portBookBytes', [id], b ? [...b] : null);
  add('portBookPrice', [id], P.portBookPrice(id));
}
add('portBookIds', [], P.PORT_BOOK_IDS);
console.log('b_port_books', write('b_port_books.json'));
