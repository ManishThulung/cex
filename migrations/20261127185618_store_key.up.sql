CREATE TABLE key_pairs (
  id UUID PRIMARY KEY,
  public_key TEXT NOT NULL UNIQUE,
  private_key TEXT NOT NULL UNIQUE,

  user_id UUID NOT NULL REFERENCES users (id) ON DELETE RESTRICT,

  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  deleted_at TIMESTAMPTZ,

  CONSTRAINT key_pairs_user_id_unique UNIQUE (user_id)
);

CREATE INDEX idx_key_pairs_user_id
    ON key_pairs (user_id);

CREATE INDEX idx_key_pairs_created_at
    ON key_pairs (created_at DESC);