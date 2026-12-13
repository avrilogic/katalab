-- name: InsertAccount :exec
INSERT INTO accounts (id, email, name, password_hash, is_admin, created_at)
VALUES ($1, $2, $3, $4, $5, $6);

-- name: AccountByEmail :one
SELECT * FROM accounts WHERE email = $1;

-- name: AccountBySession :one
SELECT a.* FROM accounts a JOIN sessions s ON s.account_id = a.id
WHERE s.token_hash = @token_hash AND s.expires_at > @now;

-- name: ListAccounts :many
SELECT * FROM accounts ORDER BY email;

-- name: DeleteExpiredSessions :exec
DELETE FROM sessions WHERE expires_at <= @now;

-- name: InsertSession :exec
INSERT INTO sessions (token_hash, account_id, created_at, expires_at) VALUES ($1, $2, $3, $4);

-- name: DeleteSession :exec
DELETE FROM sessions WHERE token_hash = $1;

-- name: SetPasswordHash :exec
UPDATE accounts SET password_hash = $2 WHERE id = $1;

-- name: DeleteOtherSessions :exec
DELETE FROM sessions WHERE account_id = @account_id AND token_hash <> @keep;
