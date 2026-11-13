-- The market's tiers measured again (server-account/src/ranks.js, src/net/rankLaw.js).
--
-- The market's thresholds rose to 250,000, 2,500,000 and 25,000,000 silver sold. Every market tier found under the
-- lower ones is cleared once here, so the next hour finds each account's tier again on the new amounts. The silver
-- counted (rank_tally) and the activity track are kept. rank_roles is kept too: it is how the bot knows which market
-- roles it gave, so it takes back any role whose tier is gone (giveRoles). The account row's word drops its 'm'.

DELETE FROM rank_tiers WHERE track = 'market';
UPDATE players SET rank_tiers = COALESCE((
  SELECT group_concat(word, ' ') FROM (
    SELECT substr(t.track, 1, 1) || t.tier AS word FROM rank_tiers t WHERE t.player_id = players.id ORDER BY t.track
  )
), '') WHERE rank_tiers <> '';
