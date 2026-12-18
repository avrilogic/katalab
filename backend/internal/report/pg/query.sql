-- name: GetCursor :one
SELECT cursor FROM report_feed;

-- name: SaveCursor :exec
UPDATE report_feed SET cursor = @cursor;
