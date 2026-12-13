-- name: GetWork :one
SELECT * FROM works WHERE account_id = @account_id AND exercise_id = @exercise_id;

-- name: ListWorks :many
SELECT * FROM works WHERE account_id = @account_id;

-- The version is compared in the same statement, so of two saves at the same
-- time one finds nothing to change. Noting a success does not raise the
-- version; COALESCE keeps it if a save that did not know of it comes next.
-- name: SaveWork :execrows
INSERT INTO works (account_id, exercise_id, source, version, changed_at, solved_at)
VALUES (@account_id, @exercise_id, @source, @next_version, @changed_at, @solved_at)
ON CONFLICT (account_id, exercise_id) DO UPDATE
SET source = excluded.source, version = excluded.version, changed_at = excluded.changed_at,
    solved_at = COALESCE(works.solved_at, excluded.solved_at)
WHERE works.version = @version;

-- name: ListGuestSolved :many
SELECT exercise_id, solved_at FROM guest_solved WHERE guest_id = @guest_id;

-- name: InsertGuestSolved :exec
INSERT INTO guest_solved (guest_id, exercise_id, solved_at) VALUES ($1, $2, $3) ON CONFLICT DO NOTHING;

-- name: DeleteGuestSolved :exec
DELETE FROM guest_solved WHERE guest_id = @guest_id;
