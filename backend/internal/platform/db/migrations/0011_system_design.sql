-- The review of a design task (specs/010-system-design, story 4).
ALTER TABLE tutor_functions DROP CONSTRAINT tutor_functions_place_check;
ALTER TABLE tutor_functions ADD CONSTRAINT tutor_functions_place_check
    CHECK (place IN ('error', 'selection', 'exercise', 'question', 'solved', 'for_you', 'design_review'));

-- A review counts as several questions towards the limits (FR-009).
ALTER TABLE tutor_usage ADD COLUMN weight integer NOT NULL DEFAULT 1 CHECK (weight BETWEEN 1 AND 10);
ALTER TABLE tutor_settings ADD COLUMN review_weight integer NOT NULL DEFAULT 3 CHECK (review_weight BETWEEN 1 AND 10);
