-- name: Entries :many
-- Newest first.
SELECT * FROM notifications
WHERE account_id = @account_id AND listed
    AND (NOT @only_new::boolean OR read_at IS NULL)
    AND (sqlc.narg('before')::uuid IS NULL OR id < sqlc.narg('before'))
ORDER BY id DESC
LIMIT @page_size;

-- name: CountNew :one
SELECT count(*) FROM notifications WHERE account_id = $1 AND listed AND read_at IS NULL;

-- name: MarkRead :exec
UPDATE notifications SET read_at = @now::timestamptz
WHERE account_id = @account_id AND id = ANY (@ids::uuid[]) AND listed AND read_at IS NULL;

-- name: MarkReadUntil :exec
UPDATE notifications SET read_at = @now::timestamptz
WHERE account_id = @account_id AND id <= @last AND listed AND read_at IS NULL;

-- name: InsertEntry :exec
-- Whoever is gone meanwhile needs none.
INSERT INTO notifications (id, account_id, kind, event, title, text, target, at, listed, daily)
SELECT @id, a.id, @kind, sqlc.narg('event'), @title, @text, @target, @at, @listed, @daily
FROM accounts a WHERE a.id = @account_id
ON CONFLICT (account_id, event) DO NOTHING;

-- name: ForTheDay :many
SELECT * FROM notifications WHERE daily AND at < @before ORDER BY account_id, id;

-- name: DeleteTold :exec
-- What is not listed was only there for the mail of the day.
DELETE FROM notifications WHERE account_id = @account_id AND daily AND at < @before AND NOT listed;

-- name: MarkTold :exec
UPDATE notifications SET daily = false WHERE account_id = @account_id AND daily AND at < @before;

-- name: ForgetEntries :exec
DELETE FROM notifications WHERE at < @before;

-- name: GetWays :one
SELECT preset, own FROM notification_ways WHERE account_id = $1;

-- name: SaveWays :exec
INSERT INTO notification_ways (account_id, preset, own) VALUES (@account_id, @preset, @own)
ON CONFLICT (account_id) DO UPDATE SET preset = excluded.preset, own = excluded.own;
