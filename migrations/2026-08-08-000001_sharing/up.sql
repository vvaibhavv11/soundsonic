CREATE TABLE shares (
    id          INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    userId      INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    secret      TEXT    NOT NULL UNIQUE,
    description TEXT    NOT NULL DEFAULT '',
    visitCount  INTEGER NOT NULL DEFAULT 0,
    createdAt   TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
    expiresAt   TEXT
);

CREATE TABLE share_entries (
    id        INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    shareId   INTEGER NOT NULL REFERENCES shares(id) ON DELETE CASCADE,
    songId    INTEGER NOT NULL REFERENCES songs(id) ON DELETE CASCADE,
    sortOrder INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX idx_share_entries_share ON share_entries(shareId);
