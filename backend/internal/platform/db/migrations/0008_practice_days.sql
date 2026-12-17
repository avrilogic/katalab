-- What matters to a member and their list of each day (specs/008-for-you,
-- stories 3 and 4).
ALTER TABLE practice_actions DROP CONSTRAINT practice_actions_kind_check;
ALTER TABLE practice_actions ADD CONSTRAINT practice_actions_kind_check
    CHECK (kind IN ('run_passed', 'run_failed', 'hint', 'tutor', 'reset', 'too_easy'));

CREATE TABLE practice_profiles (
    account_id uuid PRIMARY KEY REFERENCES accounts ON DELETE CASCADE,
    -- Area id to importance, 0 to 4.
    importance jsonb NOT NULL,
    minutes    integer NOT NULL,
    language   text NOT NULL,
    streak     boolean NOT NULL,
    version    bigint NOT NULL
);

-- One list per account and day. The entries are one value: they are read and
-- written together, and nothing looks into them from SQL.
CREATE TABLE practice_days (
    account_id      uuid NOT NULL REFERENCES accounts ON DELETE CASCADE,
    day             date NOT NULL,
    entries         jsonb NOT NULL,
    profile_version bigint NOT NULL,
    note            text NOT NULL,
    version         bigint NOT NULL,
    PRIMARY KEY (account_id, day)
);
