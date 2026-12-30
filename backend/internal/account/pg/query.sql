-- name: InsertAccount :exec
INSERT INTO accounts (id, email, name, password_hash, is_admin, created_at, google_sub, idp_issuer, idp_sub, kept_by, ends_at)
VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11);

-- name: AccountsByEmail :many
SELECT * FROM accounts WHERE email = $1 ORDER BY id;

-- name: VisitBySession :one
SELECT sqlc.embed(a), s.sid, s.created_at AS since FROM accounts a JOIN sessions s ON s.account_id = a.id
WHERE s.token_hash = @token_hash AND s.expires_at > @now;

-- name: ListAccounts :many
SELECT * FROM accounts ORDER BY email;

-- name: AccountByID :one
SELECT * FROM accounts WHERE id = $1;

-- name: DeleteExpiredSessions :exec
DELETE FROM sessions WHERE expires_at <= @now;

-- name: InsertSession :exec
INSERT INTO sessions (token_hash, account_id, created_at, expires_at, sid) VALUES ($1, $2, $3, $4, $5);

-- name: HangSession :exec
UPDATE sessions SET sid = @sid WHERE token_hash = @token_hash;

-- name: DeleteEndedAccounts :exec
DELETE FROM accounts WHERE ends_at <= @now;

-- name: DeleteSession :exec
DELETE FROM sessions WHERE token_hash = $1;

-- name: SetPasswordHash :exec
UPDATE accounts SET password_hash = $2 WHERE id = $1;

-- name: DeleteOtherSessions :many
-- It returns the sessions at idp that nothing hangs on any more.
DELETE FROM sessions WHERE account_id = @account_id AND token_hash <> @keep RETURNING sid;

-- name: LockAccount :one
SELECT * FROM accounts WHERE id = $1 FOR UPDATE;

-- name: SetKeeper :exec
-- Whoever it is, there is no other password then, and nothing waits because of idp.
UPDATE accounts SET kept_by = @kept_by, password_hash = @password_hash, idp_issuer = @idp_issuer, idp_sub = @idp_sub, held_at = NULL
WHERE id = @id;

-- name: CallAccount :exec
UPDATE accounts SET email = @email, name = @name WHERE id = @id;

-- name: LinkedWith :many
SELECT * FROM accounts WHERE idp_issuer = @issuer::text ORDER BY id;

-- name: CountKeptHere :one
SELECT count(*) FROM accounts WHERE kept_by = '';

-- name: AccountByGoogle :one
SELECT * FROM accounts WHERE google_sub = @google_sub::text;

-- name: LinkGoogle :exec
UPDATE accounts SET google_sub = @google_sub::text WHERE id = @id;

-- name: UnlinkGoogle :exec
UPDATE accounts SET google_sub = NULL WHERE id = $1;

-- name: AccountByIdp :one
SELECT * FROM accounts WHERE idp_issuer = @idp_issuer::text AND idp_sub = @idp_sub::text;

-- name: LinkIdp :execrows
UPDATE accounts SET idp_issuer = @idp_issuer::text, idp_sub = @idp_sub::text WHERE id = @id AND idp_sub IS NULL;

-- name: UnlinkIdp :exec
UPDATE accounts SET idp_issuer = NULL, idp_sub = NULL WHERE id = $1;

-- name: SeparateIdp :one
-- Nothing waits because of idp then, either.
UPDATE accounts SET idp_issuer = NULL, idp_sub = NULL, held_at = NULL
WHERE idp_issuer = @idp_issuer::text AND idp_sub = @idp_sub::text RETURNING id;

-- name: DeleteHangingSessions :exec
DELETE FROM sessions WHERE account_id = $1 AND sid <> '';

-- name: CountOtherAdmins :one
SELECT count(*) FROM accounts WHERE is_admin AND ends_at IS NULL AND held_at IS NULL AND id <> $1;

-- name: DeleteAccount :execrows
DELETE FROM accounts WHERE id = $1;

-- name: HoldAccount :exec
UPDATE accounts SET held_at = @now::timestamptz WHERE id = @id AND held_at IS NULL;

-- name: NoteGone :exec
INSERT INTO accounts_gone (at) VALUES ($1);

-- name: DeleteOldGone :exec
DELETE FROM accounts_gone WHERE at <= @before;

-- name: CountGone :one
SELECT (SELECT count(*) FROM accounts_gone) AS gone, (SELECT count(*) FROM accounts WHERE held_at IS NOT NULL) AS held;

-- name: DeleteExpiredLinks :exec
DELETE FROM mail_links WHERE expires_at <= @now;

-- name: InsertLink :exec
INSERT INTO mail_links (token_hash, purpose, email, name, password_hash, google_sub, idp_issuer, idp_sub, expires_at, account_id)
VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10);

-- name: TakeLink :one
DELETE FROM mail_links WHERE token_hash = @token_hash AND purpose = @purpose AND expires_at > @now RETURNING *;

-- name: DeleteLinksTo :exec
-- Those of an account go with it.
DELETE FROM mail_links WHERE email = $1 AND account_id IS NULL;

-- name: DeleteOldGuests :exec
DELETE FROM guests WHERE seen_at <= @before;

-- name: InsertGuest :exec
INSERT INTO guests (id, token_hash, seen_at) VALUES ($1, $2, $3);

-- name: GuestByToken :one
UPDATE guests SET seen_at = @now WHERE token_hash = @token_hash AND seen_at > @before RETURNING id;

-- name: DeleteExpiredWays :exec
DELETE FROM idp_ways WHERE expires_at <= @now;

-- name: InsertWay :exec
INSERT INTO idp_ways (token_hash, wish, account_id, session_hash, next, trip, person, expires_at)
VALUES ($1, $2, $3, $4, $5, $6, $7, $8);

-- name: DeleteWaysOf :exec
-- Those that ask somebody something know their name and address, and perhaps no account.
DELETE FROM idp_ways WHERE person ->> 'issuer' = @issuer::text AND person ->> 'sub' = @sub::text;

-- name: WayByToken :one
SELECT * FROM idp_ways WHERE token_hash = @token_hash AND expires_at > @now;

-- name: TakeWay :one
-- Of two at the same time one gets the row.
DELETE FROM idp_ways WHERE token_hash = @token_hash AND expires_at > @now RETURNING *;

-- name: IdpState :one
SELECT value FROM idp_state WHERE name = $1;

-- name: LockIdpState :one
SELECT value FROM idp_state WHERE name = $1 FOR UPDATE;

-- name: InsertIdpState :execrows
INSERT INTO idp_state (name, value) VALUES ($1, $2) ON CONFLICT DO NOTHING;

-- name: UpdateIdpState :exec
UPDATE idp_state SET value = $2 WHERE name = $1;

-- name: ForgetIdp :exec
-- The sessions that began at idp hang on nothing any more, so they go, too.
WITH gone AS (DELETE FROM idp_state)
DELETE FROM sessions WHERE sid <> '';
