-- Signing in with the operator's own identity provider (spec 014): a person is
-- known by its issuer and its name for them, never by an address.
ALTER TABLE accounts
    ADD COLUMN idp_issuer text,
    ADD COLUMN idp_sub text,
    ADD CONSTRAINT accounts_idp_whole CHECK ((idp_issuer IS NULL) = (idp_sub IS NULL)),
    ADD CONSTRAINT accounts_idp_key UNIQUE (idp_issuer, idp_sub);

-- A connection waits here for the code that was mailed.
ALTER TABLE mail_links
    ADD COLUMN idp_issuer text NOT NULL DEFAULT '',
    ADD COLUMN idp_sub text NOT NULL DEFAULT '',
    DROP CONSTRAINT mail_links_purpose_check,
    ADD CONSTRAINT mail_links_purpose_check CHECK (purpose IN ('register', 'password', 'google', 'google_undo', 'idp'));
