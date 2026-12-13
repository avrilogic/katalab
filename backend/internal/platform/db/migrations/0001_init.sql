CREATE TABLE accounts (
    id            uuid PRIMARY KEY,
    email         text NOT NULL UNIQUE,
    name          text NOT NULL,
    password_hash text NOT NULL,
    is_admin      boolean NOT NULL,
    created_at    timestamptz NOT NULL
);

CREATE TABLE sessions (
    token_hash bytea PRIMARY KEY,
    account_id uuid NOT NULL REFERENCES accounts ON DELETE CASCADE,
    created_at timestamptz NOT NULL,
    expires_at timestamptz NOT NULL
);
CREATE INDEX sessions_account ON sessions (account_id);

CREATE TABLE notices (
    id            uuid PRIMARY KEY,
    owner_id      uuid NOT NULL REFERENCES accounts,
    version       bigint NOT NULL,
    state         text NOT NULL CHECK (state IN ('draft', 'approved', 'sending', 'delivered', 'failed')),
    title         text NOT NULL,
    text          text NOT NULL,
    webhook_url   text NOT NULL,
    attempts      integer NOT NULL,
    last_error    text NOT NULL,
    created_at    timestamptz NOT NULL,
    updated_at    timestamptz NOT NULL,
    sending_since timestamptz,
    delivered_at  timestamptz
);
-- The list: own notices, newest first (ids ascend with time).
CREATE INDEX notices_owner ON notices (owner_id, id DESC);
