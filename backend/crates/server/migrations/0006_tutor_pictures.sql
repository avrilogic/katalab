-- The catalogue of pictures (specs/006-ai-tutor, step 3). A picture that has
-- helped waits here for an admin. It knows the answer it comes from only to be
-- there once, and no person.
CREATE TABLE tutor_pictures (
    id          uuid PRIMARY KEY,
    message_id  uuid NOT NULL,
    position    integer NOT NULL,
    exercise_id text NOT NULL,
    language    text NOT NULL,
    about       text NOT NULL,
    picture     jsonb NOT NULL,
    published   boolean NOT NULL,
    shown       integer NOT NULL DEFAULT 0,
    created_at  timestamptz NOT NULL,
    UNIQUE (message_id, position)
);

ALTER TABLE tutor_functions DROP CONSTRAINT tutor_functions_place_check;
ALTER TABLE tutor_functions ADD CONSTRAINT tutor_functions_place_check
    CHECK (place IN ('error', 'selection', 'exercise', 'question', 'solved'));
