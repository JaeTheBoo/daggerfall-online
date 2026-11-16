// @ts-check
// The Gateway object's own memory of what Discord does not resend: a message's words before it was edited or
// deleted, a member's nickname and roles before they changed, where each member sits in voice, and each invite's
// use count. It lives in the Durable Object's SQLite, beside the socket that feeds it, so a busy server costs no
// database writes. Messages are kept a set number of days and then swept.

const SCHEMA = [
  `CREATE TABLE IF NOT EXISTS msg (id TEXT PRIMARY KEY, guild_id TEXT NOT NULL, channel_id TEXT NOT NULL,
     author_id TEXT NOT NULL, author TEXT NOT NULL, content TEXT NOT NULL, files TEXT NOT NULL, at INTEGER NOT NULL)`,
  'CREATE INDEX IF NOT EXISTS msg_at ON msg (at)',
  `CREATE TABLE IF NOT EXISTS member (guild_id TEXT NOT NULL, user_id TEXT NOT NULL, nick TEXT NOT NULL,
     roles TEXT NOT NULL, PRIMARY KEY (guild_id, user_id))`,
  `CREATE TABLE IF NOT EXISTS voice (guild_id TEXT NOT NULL, user_id TEXT NOT NULL, channel_id TEXT NOT NULL,
     since INTEGER NOT NULL, PRIMARY KEY (guild_id, user_id))`,
  `CREATE TABLE IF NOT EXISTS invite (guild_id TEXT NOT NULL, code TEXT NOT NULL, uses INTEGER NOT NULL,
     inviter_id TEXT NOT NULL, PRIMARY KEY (guild_id, code))`,
];

/**
 * The Durable Object's SQL handle, as the runtime gives it.
 * @typedef {{ exec: (query: string, ...bindings: any[]) => { toArray: () => any[] } }} SqlLike
 * @typedef {{ id: string, guildId: string, channelId: string, authorId: string, author: string,
 *   content: string, files: string[], at: number }} CachedMessage
 */

/** @param {SqlLike} sql */
export function createCache(sql) {
  for (const statement of SCHEMA) sql.exec(statement);
  /** @param {string} query @param {...any} bindings */
  const rows = (query, ...bindings) => sql.exec(query, ...bindings).toArray();

  return {
    /** @param {CachedMessage} message */
    putMessage(message) {
      sql.exec(
        'INSERT OR REPLACE INTO msg (id, guild_id, channel_id, author_id, author, content, files, at) VALUES (?, ?, ?, ?, ?, ?, ?, ?)',
        message.id,
        message.guildId,
        message.channelId,
        message.authorId,
        message.author,
        message.content,
        JSON.stringify(message.files),
        message.at,
      );
    },
    /** @param {string} id @returns {CachedMessage | null} */
    getMessage(id) {
      const row = rows('SELECT * FROM msg WHERE id = ?', id)[0];
      if (!row) return null;
      return {
        id: String(row.id),
        guildId: String(row.guild_id),
        channelId: String(row.channel_id),
        authorId: String(row.author_id),
        author: String(row.author),
        content: String(row.content),
        files: JSON.parse(String(row.files)),
        at: Number(row.at),
      };
    },
    /** @param {string} id @param {string} content */
    editMessage(id, content) {
      sql.exec('UPDATE msg SET content = ? WHERE id = ?', content, id);
    },
    /** @param {string} id */
    dropMessage(id) {
      sql.exec('DELETE FROM msg WHERE id = ?', id);
    },
    /** Forget messages older than `beforeMs`. @param {number} beforeMs */
    sweepMessages(beforeMs) {
      sql.exec('DELETE FROM msg WHERE at < ?', beforeMs);
    },
    /** @param {string} guildId @param {string} userId @returns {{ nick: string, roles: string[] } | null} */
    getMember(guildId, userId) {
      const row = rows('SELECT nick, roles FROM member WHERE guild_id = ? AND user_id = ?', guildId, userId)[0];
      return row ? { nick: String(row.nick), roles: JSON.parse(String(row.roles)) } : null;
    },
    /** @param {string} guildId @param {string} userId @param {{ nick: string, roles: string[] }} member */
    putMember(guildId, userId, member) {
      sql.exec(
        'INSERT OR REPLACE INTO member (guild_id, user_id, nick, roles) VALUES (?, ?, ?, ?)',
        guildId,
        userId,
        member.nick,
        JSON.stringify(member.roles),
      );
    },
    /** @param {string} guildId @param {string} userId */
    dropMember(guildId, userId) {
      sql.exec('DELETE FROM member WHERE guild_id = ? AND user_id = ?', guildId, userId);
    },
    /** @param {string} guildId @param {string} userId @returns {{ channelId: string, since: number } | null} */
    getVoice(guildId, userId) {
      const row = rows('SELECT channel_id, since FROM voice WHERE guild_id = ? AND user_id = ?', guildId, userId)[0];
      return row ? { channelId: String(row.channel_id), since: Number(row.since) } : null;
    },
    /** @param {string} guildId @param {string} userId @param {string} channelId @param {number} since */
    putVoice(guildId, userId, channelId, since) {
      sql.exec(
        'INSERT OR REPLACE INTO voice (guild_id, user_id, channel_id, since) VALUES (?, ?, ?, ?)',
        guildId,
        userId,
        channelId,
        since,
      );
    },
    /** @param {string} guildId @param {string} userId */
    dropVoice(guildId, userId) {
      sql.exec('DELETE FROM voice WHERE guild_id = ? AND user_id = ?', guildId, userId);
    },
    /** Everyone in voice in a server. @param {string} guildId */
    inVoice(guildId) {
      return rows('SELECT user_id, channel_id, since FROM voice WHERE guild_id = ?', guildId).map((row) => ({
        userId: String(row.user_id),
        channelId: String(row.channel_id),
        since: Number(row.since),
      }));
    },
    /** @param {string} guildId @returns {Map<string, { uses: number, inviterId: string }>} */
    invites(guildId) {
      return new Map(
        rows('SELECT code, uses, inviter_id FROM invite WHERE guild_id = ?', guildId).map((row) => [
          String(row.code),
          { uses: Number(row.uses), inviterId: String(row.inviter_id) },
        ]),
      );
    },
    /** @param {string} guildId @param {Array<{ code: string, uses: number, inviterId: string }>} list */
    putInvites(guildId, list) {
      sql.exec('DELETE FROM invite WHERE guild_id = ?', guildId);
      for (const invite of list) {
        sql.exec(
          'INSERT INTO invite (guild_id, code, uses, inviter_id) VALUES (?, ?, ?, ?)',
          guildId,
          invite.code,
          invite.uses,
          invite.inviterId,
        );
      }
    },
  };
}

/** @typedef {ReturnType<typeof createCache>} Cache */
