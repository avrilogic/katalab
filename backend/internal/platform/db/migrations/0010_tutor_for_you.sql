-- The tutor on For You (specs/008-for-you, story 6).
ALTER TABLE tutor_functions DROP CONSTRAINT tutor_functions_place_check;
ALTER TABLE tutor_functions ADD CONSTRAINT tutor_functions_place_check
    CHECK (place IN ('error', 'selection', 'exercise', 'question', 'solved', 'for_you'));
