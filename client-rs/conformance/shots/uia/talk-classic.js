// The classic talk screen (TALK01I0 and its strips): Where is on People, a topic list with its second row selected and
// one row too wide for its box, a question pending, the tone Normal, and a conversation of a greeting (copied to the
// logbook), a question and its answer (selected). No portrait (the art's own frame shows).
import { cardsCanvas } from './cards-canvas.js';
import { NativeTalkWindow, preloadTalkArt } from '/src/ui/native/nativeTalk.js';

export async function mount() {
  await cardsCanvas(async (deps) => {
    await preloadTalkArt(deps);
    const w = new NativeTalkWindow('Greetings, stranger. What brings you to Daggerfall on this cold morning?', {
      npcName: 'Lady Brisienna',
      tone: () => 1,
    });
    w._lastCategory = 'people';
    w.topics = ['Castle Daggerfall', 'The Daggerfall Fighters Guild hall by the docks', 'Lord Castellian', 'Mynisera']
      .map((label) => ({ label }));
    w.selected = 1;
    w.question = 'Where is the Daggerfall Fighters Guild hall?';
    w.conversation.push({ text: 'Where is Castle Daggerfall?', kind: 'question' });
    w.conversation.push({ text: 'Castle Daggerfall is in the north of the city, beyond the great gate.', kind: 'answer' });
    w.conversationSelected = 2;
    w.copyIndexes.add(0);
    return w;
  });
}
