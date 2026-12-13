-- name: InsertNotice :exec
INSERT INTO notices (id, owner_id, version, state, title, text, webhook_url, attempts, last_error,
    created_at, updated_at, sending_since, delivered_at)
VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13);

-- name: GetNotice :one
SELECT * FROM notices WHERE id = $1 AND owner_id = $2;

-- name: SaveNotice :one
-- Nothing comes back if somebody changed the notice since it was read.
UPDATE notices SET version = version + 1, state = @state, title = @title, text = @text,
    webhook_url = @webhook_url, attempts = @attempts, last_error = @last_error, updated_at = @updated_at,
    sending_since = @sending_since, delivered_at = @delivered_at
WHERE id = @id AND owner_id = @owner_id AND version = @version
RETURNING *;

-- name: DeleteNotice :execrows
DELETE FROM notices WHERE id = $1 AND owner_id = $2 AND version = $3;

-- name: ListNotices :many
-- Newest first. No state means every state, no "before" the first page.
SELECT id, state, title, updated_at FROM notices
WHERE owner_id = @owner_id
    AND (sqlc.narg('state')::text IS NULL OR state = sqlc.narg('state'))
    AND (sqlc.narg('before')::uuid IS NULL OR id < sqlc.narg('before'))
ORDER BY id DESC
LIMIT @page_size;
