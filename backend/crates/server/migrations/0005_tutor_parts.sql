-- What a function may add to its words (specs/006-ai-tutor, step 2).
ALTER TABLE tutor_functions
    ADD COLUMN may_change boolean NOT NULL DEFAULT false,
    ADD COLUMN may_draw   boolean NOT NULL DEFAULT false;
-- Those that come with KataLab and were saved before.
UPDATE tutor_functions SET may_draw = true WHERE id IN ('explain-error', 'explain-selection', 'next-step', 'question');

-- A change and pictures as data of fixed kinds (tutor.Parts), checked before
-- they come here.
ALTER TABLE tutor_messages ADD COLUMN parts jsonb NOT NULL DEFAULT '{}';
