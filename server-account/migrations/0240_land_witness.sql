-- THE LAND PAST THE BAY CHANGED (src/world/tamriel/landLaw.js LAND_LAW). What the witnesses said of a place past the
-- Bay on the older land goes, so the players on this one say it again (src/net/landWitnessLaw.js):
--   a countryside place's or a lair's halls, towns, strikes and trade: its id is made from its pixel, and names other
--   ground now (pixelMadeId: lanes 0x300 to 0x340, bit 0x80000);
--   every town's, seat's, seat of power's and hub's report in a province's region (62 to 70): each names where it stood;
--   every board's name past the Bay's own map.
-- A capital's and an Arena place's halls stand: those places keep their ids and their buildings.
-- A key's confirmation goes before its answers, so no answer's delete settles it again (migration 0135's triggers).

DELETE FROM witness_confirmed WHERE kind = 'npchall'
  AND (((CAST(substr(key, instr(key, ':') + 1) AS INTEGER)) >> 20) & 4095) BETWEEN 768 AND 832
  AND ((CAST(substr(key, instr(key, ':') + 1) AS INTEGER)) & 524288) != 0;
DELETE FROM world_witness WHERE kind = 'npchall'
  AND (((CAST(substr(key, instr(key, ':') + 1) AS INTEGER)) >> 20) & 4095) BETWEEN 768 AND 832
  AND ((CAST(substr(key, instr(key, ':') + 1) AS INTEGER)) & 524288) != 0;
DELETE FROM npc_hall_strikes WHERE (((map_id) >> 20) & 4095) BETWEEN 768 AND 832 AND ((map_id) & 524288) != 0;
UPDATE npc_hall_regions SET ver = ver + 1 WHERE region >= 62;

DELETE FROM witness_confirmed WHERE kind = 'seat'
  AND key IN (SELECT key FROM world_witness WHERE kind = 'seat' AND region >= 62);
DELETE FROM world_witness WHERE kind = 'seat' AND region >= 62;
DELETE FROM seat_facts_kept;
DELETE FROM town_domain_witness WHERE region >= 62;

DELETE FROM world_witness WHERE kind = 'town' AND (region >= 62
  OR ((((CAST(substr(key, instr(key, ':') + 1) AS INTEGER)) >> 20) & 4095) BETWEEN 768 AND 832
    AND ((CAST(substr(key, instr(key, ':') + 1) AS INTEGER)) & 524288) != 0));
DELETE FROM town_econ_towns WHERE region >= 62 OR ((((map) >> 20) & 4095) BETWEEN 768 AND 832 AND ((map) & 524288) != 0);
DELETE FROM town_econ_acts WHERE (((map) >> 20) & 4095) BETWEEN 768 AND 832 AND ((map) & 524288) != 0;
DELETE FROM town_econ_days WHERE (((map) >> 20) & 4095) BETWEEN 768 AND 832 AND ((map) & 524288) != 0;
DELETE FROM town_econ_struck WHERE (((map) >> 20) & 4095) BETWEEN 768 AND 832 AND ((map) & 524288) != 0;
DELETE FROM town_econ_kept;

DELETE FROM world_witness WHERE kind = 'hub' AND region >= 62;

-- BAY-OWN: the Bay's own map, 1000 x 500 (world/tamriel/tamrielFrame.js inBay).
DELETE FROM board_places WHERE NOT (px >= 0 AND px < 1000 AND py >= 0 AND py < 500)
  OR ((((map_id) >> 20) & 4095) BETWEEN 768 AND 832 AND ((map_id) & 524288) != 0);
