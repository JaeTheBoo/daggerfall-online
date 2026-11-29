-- The ranks' tier-ups unsaid (server-account/src/ranks.js tellTiers, DISCORD_RANK_TOLD): every tier found so far is
-- kept as told, so the market channel gets no post for them, now or if the posts are turned on again.

UPDATE rank_tiers SET told = 1 WHERE told = 0;
