-- Signing in with Google: its name for the person, which never changes. An
-- account without a password has the empty hash.
ALTER TABLE accounts ADD COLUMN google_sub text UNIQUE;

-- What a link in a mail stands for. A registration waits here with name and
-- password hash; it is no account yet. Only the hash of the token is stored.
CREATE TABLE mail_links (
    token_hash    bytea PRIMARY KEY,
    purpose       text NOT NULL CHECK (purpose IN ('register', 'password')),
    email         text NOT NULL,
    name          text NOT NULL,
    password_hash text NOT NULL,
    expires_at    timestamptz NOT NULL
);
CREATE INDEX mail_links_email ON mail_links (email);

-- Browsers without an account that have run code.
CREATE TABLE guests (
    id         uuid PRIMARY KEY,
    token_hash bytea NOT NULL UNIQUE,
    seen_at    timestamptz NOT NULL
);

-- What a guest has solved. The code itself stays in the browser.
CREATE TABLE guest_solved (
    guest_id    uuid NOT NULL REFERENCES guests ON DELETE CASCADE,
    exercise_id text NOT NULL,
    solved_at   timestamptz NOT NULL,
    PRIMARY KEY (guest_id, exercise_id)
);
