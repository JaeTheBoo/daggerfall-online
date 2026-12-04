-- The two pearls. Fishing's find is the Iridescent Pearl and keeps the key `gem:pearl`, so the units the service counted
-- (a haul's own, and those bought on the market with silver or with gold) stay Iridescent Pearls. Loose units came in
-- from a pack past the carried count: a looted or traded item on DFU's Pearl template (77), which is the Apothecaries'
-- Pearl now. They move to its key, `reagent:pearl`, and stay loose. No `reagent:pearl` unit stands before this runs.
INSERT INTO prof_stores (player, char_id, material, origin, qty)
  SELECT player, char_id, 'reagent:pearl', 'loose', qty FROM prof_stores
  WHERE material = 'gem:pearl' AND origin = 'loose' AND qty > 0
  ON CONFLICT (player, char_id, material, origin) DO UPDATE SET qty = MIN(5000, prof_stores.qty + excluded.qty);
DELETE FROM prof_stores WHERE material = 'gem:pearl' AND origin = 'loose';
