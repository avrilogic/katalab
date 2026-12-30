-- name: InsertMail :exec
-- Whoever is gone meanwhile gets none.
INSERT INTO mails (id, account_id, letter, event, next_at, expires_at)
SELECT @id, sqlc.narg('account_id')::uuid, @letter, sqlc.narg('event'), @next_at, @expires_at
WHERE sqlc.narg('account_id')::uuid IS NULL OR EXISTS (SELECT FROM accounts WHERE id = sqlc.narg('account_id')::uuid)
ON CONFLICT (event) DO NOTHING;

-- name: TakeTurn :execrows
-- Whoever comes second waits here until the first one has looked for what is due,
-- so nothing falls between the two.
INSERT INTO mail_turn AS t (sender, until) VALUES (@sender, clock_timestamp() + make_interval(secs => @seconds))
ON CONFLICT (one) DO UPDATE SET sender = excluded.sender, until = excluded.until
WHERE t.sender = excluded.sender OR t.until < clock_timestamp();

-- name: EndTurn :exec
DELETE FROM mail_turn;

-- name: TakeMail :one
-- What runs out first: a code before news.
UPDATE mails SET next_at = @after WHERE id =
    (SELECT due.id FROM mails due WHERE due.done_at IS NULL AND due.next_at <= @now ORDER BY due.expires_at, due.id LIMIT 1)
RETURNING id, letter, tries, expires_at;

-- name: PutOff :exec
UPDATE mails SET next_at = @until, tries = tries + 1 WHERE id = @id;

-- name: DeleteMail :exec
DELETE FROM mails WHERE id = @id AND event IS NULL;

-- name: EmptyMail :exec
UPDATE mails SET letter = NULL, done_at = @now::timestamptz WHERE id = @id AND done_at IS NULL;

-- name: ForgetMails :exec
DELETE FROM mails WHERE done_at < @before::timestamptz;
