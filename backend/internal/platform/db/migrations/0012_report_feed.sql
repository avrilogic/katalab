-- How far the answers to bug reports have been read from postgate. The
-- reports themselves are not kept here.
CREATE TABLE report_feed (
    only_one boolean PRIMARY KEY DEFAULT true CHECK (only_one),
    cursor   bigint  NOT NULL DEFAULT 0
);
INSERT INTO report_feed DEFAULT VALUES;
