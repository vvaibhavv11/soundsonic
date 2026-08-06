CREATE TABLE bookmarks (
    id          INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    userId      INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    songId      INTEGER NOT NULL REFERENCES songs(id) ON DELETE CASCADE,
    position    INTEGER NOT NULL DEFAULT 0,
    comment     TEXT    NOT NULL DEFAULT '',
    createdAt   TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
    changedAt   TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
);
CREATE UNIQUE INDEX idx_bookmarks_user_song ON bookmarks(userId, songId);

CREATE TABLE play_queues (
    id            INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    userId        INTEGER NOT NULL UNIQUE REFERENCES users(id) ON DELETE CASCADE,
    currentSongId INTEGER REFERENCES songs(id) ON DELETE SET NULL,
    currentIndex  INTEGER,
    position      INTEGER NOT NULL DEFAULT 0,
    changedAt     TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
    changedBy     TEXT    NOT NULL DEFAULT ''
);

CREATE TABLE play_queue_entries (
    id        INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    queueId   INTEGER NOT NULL REFERENCES play_queues(id) ON DELETE CASCADE,
    songId    INTEGER NOT NULL REFERENCES songs(id) ON DELETE CASCADE,
    sortOrder INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX idx_play_queue_entries_queue ON play_queue_entries(queueId);
