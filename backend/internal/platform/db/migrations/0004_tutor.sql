-- The tutor (specs/006-ai-tutor). Money is in millionths of a US dollar.

-- One row. Reserving cost locks it, so that two questions at the same time
-- cannot both take what is left of the budget.
CREATE TABLE tutor_settings (
    the_only        boolean PRIMARY KEY DEFAULT true CHECK (the_only),
    enabled         boolean NOT NULL,
    per_minute      integer NOT NULL,
    per_day         integer NOT NULL,
    per_address_day integer NOT NULL,
    day_budget      bigint NOT NULL,
    month_budget    bigint NOT NULL,
    -- The month in which the admins were told that most of it is used.
    warned          text NOT NULL DEFAULT ''
);
INSERT INTO tutor_settings (enabled, per_minute, per_day, per_address_day, day_budget, month_budget)
VALUES (false, 5, 40, 120, 5000000, 80000000);

CREATE TABLE tutor_providers (
    id         uuid PRIMARY KEY,
    name       text NOT NULL,
    kind       text NOT NULL CHECK (kind IN ('anthropic', 'openai')),
    url        text NOT NULL,
    -- Sealed with KATALAB_SECRET_KEY; empty for a server that needs none.
    sealed_key bytea NOT NULL,
    enabled    boolean NOT NULL
);

CREATE TABLE tutor_models (
    id           uuid PRIMARY KEY,
    provider_id  uuid NOT NULL REFERENCES tutor_providers,
    name         text NOT NULL,
    input_price  bigint NOT NULL,
    cached_price bigint NOT NULL,
    output_price bigint NOT NULL,
    effort       text NOT NULL,
    enabled      boolean NOT NULL
);

-- Functions that come with KataLab have a row once an admin has saved them.
CREATE TABLE tutor_functions (
    id              text PRIMARY KEY,
    name            text NOT NULL,
    place           text NOT NULL CHECK (place IN ('error', 'selection', 'exercise', 'question')),
    instructions    text NOT NULL,
    -- Former instructions, the newest first.
    former          text[] NOT NULL,
    model_id        uuid REFERENCES tutor_models,
    second_model_id uuid REFERENCES tutor_models,
    max_output      integer NOT NULL,
    admins_only     boolean NOT NULL,
    enabled         boolean NOT NULL
);

CREATE TABLE tutor_agreements (
    account_id  uuid NOT NULL REFERENCES accounts ON DELETE CASCADE,
    provider_id uuid NOT NULL REFERENCES tutor_providers ON DELETE CASCADE,
    agreed_at   timestamptz NOT NULL,
    PRIMARY KEY (account_id, provider_id)
);

CREATE TABLE tutor_blocked (
    account_id uuid PRIMARY KEY REFERENCES accounts ON DELETE CASCADE
);

-- A conversation is what an account has here for an exercise.
CREATE TABLE tutor_messages (
    id          uuid PRIMARY KEY,
    account_id  uuid NOT NULL REFERENCES accounts ON DELETE CASCADE,
    exercise_id text NOT NULL,
    text        text NOT NULL,
    answer      boolean NOT NULL,
    incomplete  boolean NOT NULL,
    reported    boolean NOT NULL DEFAULT false,
    created_at  timestamptz NOT NULL
);
CREATE INDEX tutor_messages_conversation ON tutor_messages (account_id, exercise_id, id);

-- What answers have cost. While one is being written, its highest possible
-- cost. The person is forgotten with the account or after 30 days; the
-- number stays.
CREATE TABLE tutor_usage (
    id         uuid PRIMARY KEY,
    account_id uuid REFERENCES accounts ON DELETE SET NULL,
    function   text NOT NULL,
    model      text NOT NULL,
    cost       bigint NOT NULL,
    -- A second model after the first has failed is no second question.
    again      boolean NOT NULL,
    created_at timestamptz NOT NULL
);
CREATE INDEX tutor_usage_created ON tutor_usage (created_at);
CREATE INDEX tutor_usage_account ON tutor_usage (account_id, created_at);
