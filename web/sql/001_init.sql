CREATE EXTENSION IF NOT EXISTS pgcrypto;
CREATE TABLE IF NOT EXISTS players (
 id UUID PRIMARY KEY, display_name TEXT NOT NULL, account_hash CHAR(64) NOT NULL UNIQUE,
 rating INTEGER NOT NULL DEFAULT 1000 CHECK (rating >= 0), wins INTEGER NOT NULL DEFAULT 0,
 losses INTEGER NOT NULL DEFAULT 0, draws INTEGER NOT NULL DEFAULT 0,
 created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(), updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE TABLE IF NOT EXISTS match_queue (
 player_id UUID PRIMARY KEY REFERENCES players(id) ON DELETE CASCADE, mode TEXT NOT NULL, region TEXT NOT NULL,
 rating INTEGER NOT NULL DEFAULT 1000, status TEXT NOT NULL DEFAULT 'queued' CHECK (status IN ('queued','allocating')),
 ranked BOOLEAN NOT NULL DEFAULT TRUE,
 created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
ALTER TABLE match_queue ADD COLUMN IF NOT EXISTS ranked BOOLEAN NOT NULL DEFAULT TRUE;
CREATE INDEX IF NOT EXISTS idx_match_queue_region_mode_ranked ON match_queue(mode,region,ranked,status,created_at);
CREATE TABLE IF NOT EXISTS matches (
 id UUID PRIMARY KEY, mode TEXT NOT NULL, region TEXT NOT NULL,
 status TEXT NOT NULL CHECK (status IN ('allocating','ready','running','finished','failed')),
 ranked BOOLEAN NOT NULL DEFAULT TRUE, server_address TEXT, server_port INTEGER,
 result TEXT CHECK (result IN ('blue','red','draw')), created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(), finished_at TIMESTAMPTZ
);
CREATE INDEX IF NOT EXISTS idx_matches_status_created ON matches(status,created_at DESC);
CREATE TABLE IF NOT EXISTS match_players (
 match_id UUID NOT NULL REFERENCES matches(id) ON DELETE CASCADE, player_id UUID NOT NULL REFERENCES players(id) ON DELETE CASCADE,
 slot SMALLINT NOT NULL CHECK (slot BETWEEN 0 AND 9), account_hash CHAR(64) NOT NULL,
 PRIMARY KEY(match_id,player_id), UNIQUE(match_id,slot), UNIQUE(match_id,account_hash)
);
CREATE INDEX IF NOT EXISTS idx_match_players_player ON match_players(player_id,match_id);
CREATE INDEX IF NOT EXISTS idx_matches_status_created_at ON matches(status,created_at);
CREATE INDEX IF NOT EXISTS idx_match_players_player_id ON match_players(player_id,match_id);
