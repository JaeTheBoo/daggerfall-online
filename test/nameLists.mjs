// The name lists a test reads. The repository keeps every list blank in server-account/wrangler.toml, and the real
// ones live in the box's secrets file, so a test that needs a list filled takes these made-up handles instead.

/** Made-up holders of each list, shaped as the real lists are: comma-separated handles, one handle on several lists. */
export const NAME_LISTS = Object.freeze({
  DEVELOPER_HANDLES: 'Ashmark,Brindle,Corvane,Dunmere,Elsworth,Fenrick,gorvin_1',
  OWNER_HANDLES: 'Ashmark,Fenrick',
  OWNER_KEYS: 'Fenrick:uvGD2XPJcLuvRyiDwOsVPrtnU1UEYsH9wXolo02_EWw',
  APPROVER_HANDLES: 'Ashmark',
  REPORT_READER_HANDLES: 'Ashmark',
  MODERATOR_HANDLES: 'Halloway,ivelle,Jestor42',
  CLAUDE_ORDER_HANDLES: 'Fenrick,gorvin_1,Ashmark',
  DISCORD_MODERATORS: '100000000000000001:Ashmark',
  HOURS_FIRST_HANDLES:
    'kaelith,LorcanMeath,MorrowD0n,Nibb,Orrin,PellwickTharn,quessa,Rookwell,sorrel,tamsin,UlricX3,Varrow,Wynn',
  EG_FIRST_HANDLES: 'Xandermoor',
  FIRST_WYRM_RIDER_HANDLES: 'Yorvik',
  DUNGEON_MASTER_HANDLES: 'ZephyrKane',
  DISCIPLE_HANDLES: 'Aldermoss,Brackwater,Cindertop,Dawnfletch,embervale',
  SHADOW_FANG_HANDLES: 'Fenrick',
  PENITENT_HANDLES: 'Fallowmere',
  AEGIS_HANDLES: 'Greyhallow',
  PRIMARCH_HANDLES: 'HX00317',
  CRYSTAL_FIST_HANDLES: 'Dawnfletch',
  WIKIMAID_HANDLES: 'IvyThistle',
  NIRNROOT_SAGE_HANDLES: 'Jory-Quill',
  COLDHARBOUR_HANDLES: 'kestrin',
  WORLD_TURTLE_HANDLES: 'Lumenhal',
});

/**
 * A name list's value as a config's text sets it.
 * @param {string} toml the text of server-account/wrangler.toml
 * @param {string} name the list's var name
 * @returns {string | null} the value between the quotes, or null when the config does not declare the list
 */
export function listInConfig(toml, name) {
  const line = new RegExp(`^${name} = "([^"]*)"\\r?$`, 'm').exec(toml);
  return line ? line[1] : null;
}

/**
 * The account service's config text with each blank name list filled from NAME_LISTS, as the box's secrets file
 * fills them. A list NAME_LISTS does not name stays blank.
 * @param {string} toml the text of server-account/wrangler.toml
 * @returns {string} the same text with the made-up lists in place
 */
export function configWithNameLists(toml) {
  return toml.replace(/^([A-Z][A-Z0-9_]*_HANDLES|DISCORD_MODERATORS|OWNER_KEYS) = ""(\r?)$/gm, (line, name, carriageReturn) =>
    Object.hasOwn(NAME_LISTS, name) ? `${name} = ${JSON.stringify(NAME_LISTS[name])}${carriageReturn}` : line,
  );
}
