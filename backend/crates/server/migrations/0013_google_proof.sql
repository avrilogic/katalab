-- A Google account whose address Google does not speak for waits here for the
-- code that was mailed, and the link that undoes a connection knows which one
-- it was (spec 013).
ALTER TABLE mail_links
    ADD COLUMN google_sub text NOT NULL DEFAULT '',
    DROP CONSTRAINT mail_links_purpose_check,
    ADD CONSTRAINT mail_links_purpose_check CHECK (purpose IN ('register', 'password', 'google', 'google_undo'));
