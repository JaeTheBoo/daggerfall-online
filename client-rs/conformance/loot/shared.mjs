// The shared dice (src/systems/seededRolls.js): hashStream and seededRolls draws for a few names.
import { hashStream, seededRolls } from '../../../src/systems/seededRolls.js';
import { lootCases } from './cases.mjs';

const c = lootCases();
const names = ['', 'a', 'room|1|2', 'gender|Ébène', 'Tamriel past the Bay 3,2', '🐉 dragon', 'x'.repeat(300)];
for (const n of names) {
  const h = hashStream(n);
  c.add('hashStream', [n], Array.from({ length: 8 }, () => h()));
  const r = seededRolls(n);
  c.add('seededRolls', [n], Array.from({ length: 32 }, () => r()));
}
console.log(`loot shared: ${c.write('shared.json')} cases`);
