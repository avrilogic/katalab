-- Reviews and the streak (specs/008-for-you, stories 5 and 7).
ALTER TABLE practice_actions DROP CONSTRAINT practice_actions_kind_check;
ALTER TABLE practice_actions ADD CONSTRAINT practice_actions_kind_check
    CHECK (kind IN ('run_passed', 'run_failed', 'hint', 'tutor', 'reset', 'too_easy', 'review_passed', 'review_failed'));
-- A review run on a sibling counts for the exercise that was due.
ALTER TABLE practice_actions ADD COLUMN for_exercise text NOT NULL DEFAULT '';

-- When a list was made: a review after it ticks its entry.
ALTER TABLE practice_days ADD COLUMN made_at timestamptz NOT NULL DEFAULT now();

-- One row: the review intervals in days, which an admin may change (FR-012).
CREATE TABLE practice_settings (
    the_only  boolean PRIMARY KEY DEFAULT true CHECK (the_only),
    intervals integer[] NOT NULL
);
INSERT INTO practice_settings (intervals) VALUES ('{1,3,7,16,35}');
