-- name: InsertAction :exec
INSERT INTO practice_actions (account_id, at, exercise_id, kind, concept_id, for_exercise)
VALUES (@account_id, @at, @exercise_id, @kind, @concept_id, @for_exercise);

-- name: ListActions :many
SELECT at, exercise_id, kind, concept_id, for_exercise FROM practice_actions
WHERE account_id = @account_id ORDER BY at, kind;

-- name: GetProfile :one
SELECT importance, minutes, language, streak, version FROM practice_profiles WHERE account_id = @account_id;

-- The version is compared in the same statement: of two saves at once, one
-- finds nothing to change.
-- name: SaveProfile :execrows
INSERT INTO practice_profiles (account_id, importance, minutes, language, streak, version)
VALUES (@account_id, @importance, @minutes, @language, @streak, @next_version)
ON CONFLICT (account_id) DO UPDATE
SET importance = excluded.importance, minutes = excluded.minutes, language = excluded.language,
    streak = excluded.streak, version = excluded.version
WHERE practice_profiles.version = @version;

-- name: GetDay :one
SELECT entries, profile_version, note, version, made_at FROM practice_days WHERE account_id = @account_id AND day = @day;

-- name: SaveDay :execrows
INSERT INTO practice_days (account_id, day, entries, profile_version, note, version, made_at)
VALUES (@account_id, @day, @entries, @profile_version, @note, @next_version, @made_at)
ON CONFLICT (account_id, day) DO UPDATE
SET entries = excluded.entries, profile_version = excluded.profile_version, note = excluded.note, version = excluded.version
WHERE practice_days.version = @version;

-- What the streak needs: every list of the account.
-- name: ListDays :many
SELECT day, entries FROM practice_days WHERE account_id = @account_id ORDER BY day;

-- name: GetSettings :one
SELECT intervals FROM practice_settings;

-- name: SaveSettings :exec
UPDATE practice_settings SET intervals = @intervals;
