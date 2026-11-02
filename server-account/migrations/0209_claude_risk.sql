-- claude_risk  each player's risk score (src/claudeStaff.js riskPoints): what each sweep's findings add, halved for every
--              day since it was last raised. The top scores fill the Staff Panel's Risk tab. Plain code: no model call.
CREATE TABLE IF NOT EXISTS claude_risk (
  subject    TEXT PRIMARY KEY,
  score      REAL NOT NULL,
  updated_at INTEGER NOT NULL,
  FOREIGN KEY (subject) REFERENCES players(id) ON DELETE CASCADE
);
