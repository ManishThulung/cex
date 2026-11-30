CREATE TABLE assets (
  id               SMALLINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
  symbol           TEXT     NOT NULL,                    
  name             TEXT     NOT NULL,
  asset_type       TEXT     NOT NULL CHECK (asset_type IN ('fiat', 'native', 'token')),
  chain            TEXT,                                 -- 'solana', 'ethereum'; NULL for fiat
  contract_address TEXT,                                 -- token contract / SPL mint; NULL for fiat and native
  decimals         SMALLINT NOT NULL CHECK (decimals BETWEEN 0 AND 18),
  is_active        BOOLEAN  NOT NULL DEFAULT TRUE,
  created_at       TIMESTAMPTZ NOT NULL DEFAULT now(),

  CONSTRAINT assets_shape CHECK (
    (asset_type = 'fiat'   AND chain IS NULL     AND contract_address IS NULL) OR
    (asset_type = 'native' AND chain IS NOT NULL AND contract_address IS NULL) OR
    (asset_type = 'token'  AND chain IS NOT NULL AND contract_address IS NOT NULL)
  )
);

CREATE TABLE balances (
  user_id    UUID     NOT NULL REFERENCES users (id)  ON DELETE RESTRICT,
  asset_id   SMALLINT NOT NULL REFERENCES assets (id) ON DELETE RESTRICT,
  available  NUMERIC(38, 18) NOT NULL DEFAULT 0,
  locked     NUMERIC(38, 18) NOT NULL DEFAULT 0,
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),

  PRIMARY KEY (user_id, asset_id),

  -- The database refuses to go negative even if application code has a bug.
  CONSTRAINT balances_available_non_negative CHECK (available >= 0),
  CONSTRAINT balances_locked_non_negative    CHECK (locked    >= 0)
);