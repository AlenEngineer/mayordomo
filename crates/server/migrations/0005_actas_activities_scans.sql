-- When and where a meeting is, and its acta number, given when it is
-- called. The number is not unique: whoever calls a meeting may write
-- another, and a repeated one is flagged when read, never refused.
ALTER TABLE meetings ADD COLUMN time TEXT;
ALTER TABLE meetings ADD COLUMN place TEXT CHECK (place IS NULL OR json_valid(place));
ALTER TABLE meetings ADD COLUMN acta_body TEXT;
ALTER TABLE meetings ADD COLUMN acta_year INTEGER;
ALTER TABLE meetings ADD COLUMN acta_n INTEGER CHECK (acta_n >= 1);

-- Meetings called before numbers existed take them in date order within
-- their calendar year.
UPDATE meetings SET
    acta_body = 'board',
    acta_year = CAST(substr(date, 1, 4) AS INTEGER),
    acta_n = (SELECT count(*) FROM meetings earlier
              WHERE earlier.state <> 'draft' AND substr(earlier.date, 1, 4) = substr(meetings.date, 1, 4)
                AND (earlier.date < meetings.date OR (earlier.date = meetings.date AND earlier.id <= meetings.id)))
WHERE state <> 'draft';

CREATE INDEX meetings_by_number ON meetings (acta_body, acta_year, acta_n);

-- Each time a meeting's number was written over the one it had or was offered.
CREATE TABLE acta_number_changes (
    id         INTEGER PRIMARY KEY,
    meeting_id INTEGER NOT NULL REFERENCES meetings (id),
    previous   TEXT NOT NULL CHECK (json_valid(previous)),
    now        TEXT NOT NULL CHECK (json_valid(now)),
    by_actor   TEXT NOT NULL CHECK (json_valid(by_actor)),
    at         TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
);

-- The last acta the paper book reached in a year, per body. The latest
-- row for a body and year counts; earlier ones stay as its history.
CREATE TABLE acta_paper_starts (
    id       INTEGER PRIMARY KEY,
    body     TEXT NOT NULL,
    year     INTEGER NOT NULL,
    last     INTEGER NOT NULL CHECK (last >= 0),
    by_actor TEXT NOT NULL CHECK (json_valid(by_actor)),
    at       TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
);

-- Every version of each meeting's acta. A correction adds the next version.
CREATE TABLE acta_versions (
    meeting_id INTEGER NOT NULL REFERENCES meetings (id),
    version    INTEGER NOT NULL CHECK (version >= 1),
    acta       TEXT NOT NULL CHECK (json_valid(acta)),
    by_actor   TEXT NOT NULL CHECK (json_valid(by_actor)),
    at         TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
    PRIMARY KEY (meeting_id, version)
) WITHOUT ROWID;

CREATE TRIGGER acta_versions_are_append_only_on_update BEFORE UPDATE ON acta_versions
BEGIN
    SELECT RAISE(ABORT, 'acta versions are append-only');
END;

CREATE TRIGGER acta_versions_are_append_only_on_delete BEFORE DELETE ON acta_versions
BEGIN
    SELECT RAISE(ABORT, 'acta versions are append-only');
END;

-- The activities' and plans' history, replayed by the domain's `Activities`.
CREATE TABLE activity_events (
    id       INTEGER PRIMARY KEY CHECK (id >= 1),
    by_actor TEXT NOT NULL CHECK (json_valid(by_actor)),
    event    TEXT NOT NULL CHECK (json_valid(event)),
    at       TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
);

CREATE TRIGGER activity_events_are_append_only_on_update BEFORE UPDATE ON activity_events
BEGIN
    SELECT RAISE(ABORT, 'the activities history is append-only');
END;

CREATE TRIGGER activity_events_are_append_only_on_delete BEFORE DELETE ON activity_events
BEGIN
    SELECT RAISE(ABORT, 'the activities history is append-only');
END;

-- Photographed or scanned pages, already downscaled. The same bytes are
-- kept once.
CREATE TABLE scans (
    id          INTEGER PRIMARY KEY,
    media_type  TEXT NOT NULL,
    bytes       BLOB NOT NULL,
    sha256      BLOB NOT NULL UNIQUE CHECK (length(sha256) = 32),
    width       INTEGER,
    height      INTEGER,
    by_actor    TEXT NOT NULL CHECK (json_valid(by_actor)),
    at          TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
);
