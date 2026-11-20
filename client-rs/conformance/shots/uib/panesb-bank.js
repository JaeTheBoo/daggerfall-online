// The classic banking window: ?layer=main (a deposit field open with 150 typed) or box (a Yes/No offer). The labels
// are pinned by overriding labels(), as the Rust example's BankView pins them.
import { canvasShot } from './canvas.js';
import { BankWindow, preloadBankArt } from '/src/ui/bankWindow.js';
import { preloadMessageBoxArt } from '/src/ui/messageBox.js';
import { TRANSACTION_TYPE } from '/src/systems/banking.js';

export async function mount(params) {
  const layer = params.layer ?? 'main';
  await canvasShot(async (deps) => {
    await Promise.all([preloadBankArt(deps), preloadMessageBoxArt(deps)]);
    const w = new BankWindow({ accounts: () => [], regionIndex: () => 17, player: { gold: () => 300 } });
    w.labels = () => ({ account: '1250', inventory: '300 (+40)', loanDue: '200', loanBy: '3 Rain\'s Hand' });
    if (layer === 'main') { w.transactionType = TRANSACTION_TYPE.Depositing_gold; w.value = '150'; }
    if (layer === 'box') {
      w.box = { rows: [{ text: 'We will buy your house', center: true }, { text: 'for 52000 gold. Agreed?', center: true }],
        buttons: 'YesNo', amount: 0, onYes: null };
    }
    return w;
  });
}
