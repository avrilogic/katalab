-- What people are told, and the mails that wait for the mail server
-- (docu/notifications.md, docu/mail.md).

CREATE TABLE mails (
    id         uuid PRIMARY KEY,
    -- to, subject, text and html. What was sent and had an event stays without
    -- it, so that nobody tells it once more.
    letter     jsonb,
    event      text UNIQUE, -- names what it tells and whom
    tries      integer NOT NULL DEFAULT 0,
    next_at    timestamptz NOT NULL,
    expires_at timestamptz NOT NULL,
    done_at    timestamptz,
    CHECK ((letter IS NULL) = (done_at IS NOT NULL))
);
CREATE INDEX mails_waiting ON mails (expires_at, id) WHERE done_at IS NULL;

-- Which process sends now: one row, or none. By the clock of the database, since
-- the clocks of two machines differ.
CREATE TABLE mail_turn (
    one    boolean PRIMARY KEY DEFAULT true CHECK (one),
    sender uuid NOT NULL,
    until  timestamptz NOT NULL
);

CREATE TABLE notifications (
    id         uuid PRIMARY KEY,
    account_id uuid NOT NULL REFERENCES accounts ON DELETE CASCADE,
    kind       text NOT NULL,
    event      text, -- names what it tells
    title      text NOT NULL,
    text       text NOT NULL,
    target     text NOT NULL,
    at         timestamptz NOT NULL,
    listed     boolean NOT NULL,
    read_at    timestamptz,
    daily      boolean NOT NULL, -- the mail of the day has yet to tell it
    UNIQUE (account_id, event)
);
CREATE INDEX notifications_own ON notifications (account_id, id DESC) WHERE listed;
CREATE INDEX notifications_daily ON notifications (at) WHERE daily;

-- What somebody chose. Whoever has no row chose nothing.
CREATE TABLE notification_ways (
    account_id uuid PRIMARY KEY REFERENCES accounts ON DELETE CASCADE,
    preset     text NOT NULL,
    own        jsonb NOT NULL -- by kind: whether it is listed, and when its mail comes
);
