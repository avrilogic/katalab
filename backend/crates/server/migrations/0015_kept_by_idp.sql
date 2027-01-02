-- Accounts that idp keeps (spec 015). kept_by is its issuer; empty: KataLab keeps
-- name, address and password itself. An account with two keepers would have two
-- passwords.
ALTER TABLE accounts
    ADD COLUMN kept_by text NOT NULL DEFAULT '',
    -- For an account that ends by itself; after that nobody signs in to it.
    ADD COLUMN ends_at timestamptz,
    ADD CONSTRAINT accounts_kept_whole
        CHECK (kept_by = '' OR idp_issuer IS NOT NULL AND idp_issuer = kept_by AND password_hash = ''),
    DROP CONSTRAINT accounts_email_key;

-- At idp two people can swap their addresses, and somebody can take the one of an
-- account here. Only among those that are kept here an address means one account.
CREATE UNIQUE INDEX accounts_email_kept_here ON accounts (email) WHERE kept_by = '';
CREATE INDEX accounts_email ON accounts (email);

-- The session at idp that one here hangs on; empty: on none.
ALTER TABLE sessions ADD COLUMN sid text NOT NULL DEFAULT '';

-- Browsers on their way to idp and back, found by the hash of a cookie. trip
-- belongs to idp-kit, person is set while a page asks them something.
CREATE TABLE idp_ways (
    token_hash   bytea PRIMARY KEY,
    wish         text NOT NULL,
    account_id   uuid REFERENCES accounts ON DELETE CASCADE,
    session_hash bytea,
    next         text NOT NULL,
    trip         jsonb NOT NULL,
    person       jsonb,
    expires_at   timestamptz NOT NULL
);

-- What idp-kit keeps, sealed with KATALAB_SECRET_KEY: the connection, which holds
-- a private key, and what it knows of sessions and accounts at idp.
CREATE TABLE idp_state (
    name  text PRIMARY KEY,
    value bytea NOT NULL
);
