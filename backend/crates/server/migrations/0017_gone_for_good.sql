-- Whoever deletes their account at idp for good is deleted here, too
-- (docu/architecture.md, "Gone at idp").

-- More of them than usual within a day wait here for the yes of an admin.
ALTER TABLE accounts ADD COLUMN held_at timestamptz;

-- When one of them went, for that count. It does not say who.
CREATE TABLE accounts_gone (
    at timestamptz NOT NULL
);

-- What has the address of an account goes with it, also if it is written while the
-- account goes. NULL: it belongs to nobody who has an account.
ALTER TABLE mails ADD COLUMN account_id uuid REFERENCES accounts ON DELETE CASCADE;
CREATE INDEX mails_account ON mails (account_id);
ALTER TABLE mail_links ADD COLUMN account_id uuid REFERENCES accounts ON DELETE CASCADE;
CREATE INDEX mail_links_account ON mail_links (account_id);

-- Whose the mails are that are there already: their event names the account, or else
-- one account alone has the address.
UPDATE mails m SET account_id = a.id FROM accounts a WHERE strpos(m.event, a.id::text) > 0;
UPDATE mails m SET account_id = a.id FROM accounts a
WHERE m.account_id IS NULL AND m.letter ->> 'to' = a.email
    AND NOT EXISTS (SELECT FROM accounts b WHERE b.email = a.email AND b.id <> a.id);
-- The event of somebody who is gone.
DELETE FROM mails WHERE account_id IS NULL AND done_at IS NOT NULL;
-- The other links are good for an hour, and found by their address.
UPDATE mail_links l SET account_id = a.id FROM accounts a WHERE l.purpose = 'google_undo' AND l.google_sub = a.google_sub;
