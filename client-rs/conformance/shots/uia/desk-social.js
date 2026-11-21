// The menu on a body over Ada: Inspect, a refused Add friend (already friends), Invite, a refused Trade, Cancel.
import { createSocialMenu } from '/src/ui/socialMenu.js';

export async function mount() {
  document.body.style.background = '#000';
  const menu = createSocialMenu({});
  menu.show({
    name: 'Ada',
    peerId: 'p1',
    actions: { canInvite: true, whyNotFriend: 'already friends', canInspect: true, canTrade: false, whyNotTrade: 'too far' },
  });
  await document.fonts?.ready;
}
