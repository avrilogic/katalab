-- What a member did, for the concept map (specs/008-for-you). Levels are not
-- stored: they are computed from these rows every time. Guests leave none.
CREATE TABLE practice_actions (
    account_id  uuid NOT NULL REFERENCES accounts ON DELETE CASCADE,
    at          timestamptz NOT NULL,
    -- Empty for a reset.
    exercise_id text NOT NULL,
    kind        text NOT NULL CHECK (kind IN ('run_passed', 'run_failed', 'hint', 'tutor', 'reset')),
    -- For a reset: the concept, or empty for the whole map.
    concept_id  text NOT NULL DEFAULT ''
);
CREATE INDEX practice_actions_account ON practice_actions (account_id, at);
