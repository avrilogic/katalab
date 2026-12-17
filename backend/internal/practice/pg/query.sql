-- name: InsertAction :exec
INSERT INTO practice_actions (account_id, at, exercise_id, kind, concept_id)
VALUES (@account_id, @at, @exercise_id, @kind, @concept_id);

-- name: ListActions :many
SELECT at, exercise_id, kind, concept_id FROM practice_actions
WHERE account_id = @account_id ORDER BY at, kind;
