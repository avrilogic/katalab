-- name: GetSettings :one
SELECT * FROM tutor_settings;

-- name: LockSettings :one
SELECT * FROM tutor_settings FOR UPDATE;

-- Another budget for the month is worth another warning.
-- name: SaveSettings :exec
UPDATE tutor_settings SET warned = CASE WHEN month_budget = @month_budget THEN warned ELSE '' END, enabled = @enabled, per_minute = @per_minute, per_day = @per_day,
    per_address_day = @per_address_day, day_budget = @day_budget, month_budget = @month_budget, review_weight = @review_weight;

-- name: SetWarned :execrows
UPDATE tutor_settings SET warned = @month WHERE warned <> @month;

-- name: ListProviders :many
SELECT * FROM tutor_providers ORDER BY id;

-- name: SaveProvider :exec
INSERT INTO tutor_providers (id, name, kind, url, sealed_key, enabled)
VALUES ($1, $2, $3, $4, $5, $6)
ON CONFLICT (id) DO UPDATE SET name = excluded.name, kind = excluded.kind, url = excluded.url,
    sealed_key = excluded.sealed_key, enabled = excluded.enabled;

-- name: DeleteProvider :exec
DELETE FROM tutor_providers WHERE id = @id;

-- name: EndAgreements :exec
DELETE FROM tutor_agreements WHERE provider_id = @provider_id;

-- name: ListModels :many
SELECT * FROM tutor_models ORDER BY id;

-- name: SaveModel :exec
INSERT INTO tutor_models (id, provider_id, name, input_price, cached_price, output_price, effort, enabled)
VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
ON CONFLICT (id) DO UPDATE SET provider_id = excluded.provider_id, name = excluded.name, input_price = excluded.input_price,
    cached_price = excluded.cached_price, output_price = excluded.output_price, effort = excluded.effort, enabled = excluded.enabled;

-- name: DeleteModel :exec
DELETE FROM tutor_models WHERE id = @id;

-- name: ListFunctions :many
SELECT * FROM tutor_functions ORDER BY id;

-- name: SaveFunction :exec
INSERT INTO tutor_functions (id, name, place, instructions, former, model_id, second_model_id, max_output, admins_only, enabled, may_change, may_draw)
VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
ON CONFLICT (id) DO UPDATE SET name = excluded.name, place = excluded.place, instructions = excluded.instructions,
    former = excluded.former, model_id = excluded.model_id, second_model_id = excluded.second_model_id,
    max_output = excluded.max_output, admins_only = excluded.admins_only, enabled = excluded.enabled,
    may_change = excluded.may_change, may_draw = excluded.may_draw;

-- name: DeleteFunction :exec
DELETE FROM tutor_functions WHERE id = @id;

-- name: ListAgreed :many
SELECT provider_id FROM tutor_agreements WHERE account_id = @account_id;

-- name: Agree :exec
INSERT INTO tutor_agreements (account_id, provider_id, agreed_at)
SELECT @account_id, id, @agreed_at FROM tutor_providers WHERE id = ANY(@provider_ids::uuid[])
ON CONFLICT DO NOTHING;

-- name: ListMessages :many
SELECT * FROM tutor_messages WHERE account_id = @account_id AND exercise_id = @exercise_id ORDER BY id;

-- name: InsertMessage :exec
INSERT INTO tutor_messages (id, account_id, exercise_id, text, answer, incomplete, created_at, parts)
VALUES ($1, $2, $3, $4, $5, $6, $7, $8);

-- name: DeleteMessages :exec
DELETE FROM tutor_messages WHERE account_id = @account_id AND (exercise_id = @exercise_id OR @exercise_id = '');

-- name: ReportMessage :execrows
UPDATE tutor_messages SET reported = true WHERE id = @id AND account_id = @account_id AND answer;

-- name: DismissMessage :exec
UPDATE tutor_messages SET reported = false WHERE id = @id;

-- The question of a reported answer is the newest one before it.
-- name: ListReports :many
SELECT a.id, a.exercise_id, a.text, a.incomplete, a.created_at, a.parts,
    COALESCE((SELECT q.text FROM tutor_messages q
        WHERE q.account_id = a.account_id AND q.exercise_id = a.exercise_id AND NOT q.answer AND q.id < a.id
        ORDER BY q.id DESC LIMIT 1), '')::text AS question
FROM tutor_messages a WHERE a.reported ORDER BY a.id DESC LIMIT 100;

-- A review weighs more than a question (FR-009 of spec 010).
-- name: CountQuestions :one
SELECT COALESCE(sum(weight) FILTER (WHERE created_at > @minute), 0)::bigint AS minute, COALESCE(sum(weight), 0)::bigint AS day
FROM tutor_usage WHERE account_id = @account_id AND NOT again AND created_at >= @day;

-- name: SumCost :one
SELECT COALESCE(sum(cost) FILTER (WHERE created_at >= @day), 0)::bigint AS today, COALESCE(sum(cost), 0)::bigint AS month
FROM tutor_usage WHERE created_at >= @month;

-- name: IsBlocked :one
SELECT EXISTS (SELECT FROM tutor_blocked WHERE account_id = @account_id);

-- name: InsertUsage :exec
INSERT INTO tutor_usage (id, account_id, function, model, cost, again, created_at, weight) VALUES ($1, $2, $3, $4, $5, $6, $7, $8);

-- name: SetCost :exec
UPDATE tutor_usage SET cost = @cost WHERE id = @id;

-- name: ForgetMessages :exec
DELETE FROM tutor_messages m WHERE NOT EXISTS (SELECT FROM tutor_messages n
    WHERE n.account_id = m.account_id AND n.exercise_id = m.exercise_id AND n.created_at >= @before);

-- name: ForgetPersons :exec
UPDATE tutor_usage SET account_id = NULL WHERE account_id IS NOT NULL AND created_at < @before;

-- name: BlockAccount :exec
INSERT INTO tutor_blocked (account_id) SELECT id FROM accounts WHERE id = @account_id ON CONFLICT DO NOTHING;

-- name: UnblockAccount :exec
DELETE FROM tutor_blocked WHERE account_id = @account_id;

-- name: SumDays :many
SELECT to_char(created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD')::text AS name, sum(cost)::bigint AS cost, count(*) AS answers
FROM tutor_usage WHERE created_at >= @since GROUP BY 1 ORDER BY 1;

-- name: SumFunctions :many
SELECT function AS name, sum(cost)::bigint AS cost, count(*) AS answers
FROM tutor_usage WHERE created_at >= @since GROUP BY 1 ORDER BY 2 DESC, 1;

-- name: SumModels :many
SELECT model AS name, sum(cost)::bigint AS cost, count(*) AS answers
FROM tutor_usage WHERE created_at >= @since GROUP BY 1 ORDER BY 2 DESC, 1;

-- The twenty who cost most, and everybody who is blocked.
-- name: SumAccounts :many
SELECT a.id, a.email, COALESCE(u.cost, 0)::bigint AS cost, COALESCE(u.answers, 0)::bigint AS answers, (b.account_id IS NOT NULL)::boolean AS blocked
FROM accounts a
LEFT JOIN (SELECT t.account_id, sum(t.cost) AS cost, count(*) AS answers FROM tutor_usage t WHERE t.created_at >= @since GROUP BY 1
    ORDER BY 2 DESC LIMIT 20) u ON u.account_id = a.id
LEFT JOIN tutor_blocked b ON b.account_id = a.id
WHERE u.account_id IS NOT NULL OR b.account_id IS NOT NULL
ORDER BY cost DESC, a.email;

-- name: GetMessage :one
SELECT * FROM tutor_messages WHERE id = @id AND account_id = @account_id AND answer;

-- name: ListPictures :many
SELECT id, exercise_id, language, about, picture, published, shown, created_at
FROM tutor_pictures WHERE published OR NOT @published_only::boolean ORDER BY published, id DESC LIMIT 500;

-- name: InsertPicture :exec
INSERT INTO tutor_pictures (id, message_id, position, exercise_id, language, about, picture, published, created_at)
VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
ON CONFLICT (message_id, position) DO NOTHING;

-- name: SavePicture :execrows
UPDATE tutor_pictures SET language = @language, about = @about, picture = @picture, published = @published WHERE id = @id;

-- name: DeletePicture :exec
DELETE FROM tutor_pictures WHERE id = @id;

-- name: CountShown :exec
UPDATE tutor_pictures SET shown = shown + 1 WHERE id = @id;
