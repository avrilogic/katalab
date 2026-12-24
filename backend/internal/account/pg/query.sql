-- name: InsertAccount :exec
INSERT INTO accounts (id, email, name, password_hash, is_admin, created_at, google_sub)
VALUES ($1, $2, $3, $4, $5, $6, $7);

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

-- name: AccountByGoogle :one
SELECT * FROM accounts WHERE google_sub = @google_sub::text;

-- name: LinkGoogle :exec
UPDATE accounts SET google_sub = @google_sub::text WHERE id = @id;

-- name: UnlinkGoogle :exec
UPDATE accounts SET google_sub = NULL WHERE id = $1;

-- name: AccountByIdp :one
SELECT * FROM accounts WHERE idp_issuer = @idp_issuer::text AND idp_sub = @idp_sub::text;

-- name: LinkIdp :exec
UPDATE accounts SET idp_issuer = @idp_issuer::text, idp_sub = @idp_sub::text WHERE id = @id;

-- name: UnlinkIdp :exec
UPDATE accounts SET idp_issuer = NULL, idp_sub = NULL WHERE id = $1;

-- name: DeleteSessionsOf :exec
DELETE FROM sessions WHERE account_id = $1;

-- name: CountAdmins :one
SELECT count(*) FROM accounts WHERE is_admin;

-- name: DeleteAccount :exec
DELETE FROM accounts WHERE id = $1;

-- name: DeleteExpiredLinks :exec
DELETE FROM mail_links WHERE expires_at <= @now;

-- name: InsertLink :exec
INSERT INTO mail_links (token_hash, purpose, email, name, password_hash, google_sub, idp_issuer, idp_sub, expires_at)
VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9);

-- name: TakeLink :one
DELETE FROM mail_links WHERE token_hash = @token_hash AND purpose = @purpose AND expires_at > @now RETURNING *;

-- name: DeleteLinksOf :exec
DELETE FROM mail_links WHERE email = $1;

-- name: DeleteOldGuests :exec
DELETE FROM guests WHERE seen_at <= @before;

-- name: InsertGuest :exec
INSERT INTO guests (id, token_hash, seen_at) VALUES ($1, $2, $3);

-- name: GuestByToken :one
UPDATE guests SET seen_at = @now WHERE token_hash = @token_hash AND seen_at > @before RETURNING id;
