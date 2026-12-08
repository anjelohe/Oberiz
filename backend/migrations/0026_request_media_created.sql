-- Whether the movie/series of a request was created by that request (1) or already existed in Oberiz (0).
-- Cancelling a request through the API only stops or removes what the request itself added; a title the
-- user already followed before is never touched.
ALTER TABLE media_requests ADD COLUMN media_created INTEGER NOT NULL DEFAULT 0;

-- Requests made before this column: the movie/series counts as created by the request when both rows were
-- written within two minutes of each other (the request creates it in the same call). Anything else stays 0,
-- the safe side.
UPDATE media_requests SET media_created = 1
WHERE media_id IS NOT NULL AND (
    (media_type = 'movie' AND EXISTS (
        SELECT 1 FROM movies m WHERE m.id = media_requests.media_id
          AND abs(CAST(strftime('%s', m.created_at) AS INTEGER) - CAST(strftime('%s', media_requests.created_at) AS INTEGER)) <= 120))
    OR (media_type = 'series' AND EXISTS (
        SELECT 1 FROM series s WHERE s.id = media_requests.media_id
          AND abs(CAST(strftime('%s', s.created_at) AS INTEGER) - CAST(strftime('%s', media_requests.created_at) AS INTEGER)) <= 120))
);
