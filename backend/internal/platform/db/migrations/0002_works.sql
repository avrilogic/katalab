-- The example module of the template.
DROP TABLE notices;

-- What an account has typed and solved. An exercise without a row was never
-- touched. Exercises are files, not rows, so there is nothing to refer to.
CREATE TABLE works (
    account_id  uuid NOT NULL REFERENCES accounts ON DELETE CASCADE,
    exercise_id text NOT NULL,
    source      text NOT NULL,
    version     bigint NOT NULL,
    changed_at  timestamptz NOT NULL,
    solved_at   timestamptz,
    PRIMARY KEY (account_id, exercise_id)
);
