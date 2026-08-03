CREATE TABLE starred_items (
    id INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
    userId INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    itemId TEXT NOT NULL,
    itemType TEXT NOT NULL,
    createdAt TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
);
CREATE UNIQUE INDEX idx_starred_user_item ON starred_items(userId, itemId);

CREATE TABLE user_ratings (
    id INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
    userId INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    itemId TEXT NOT NULL,
    rating INTEGER NOT NULL DEFAULT 0
);
CREATE UNIQUE INDEX idx_rating_user_item ON user_ratings(userId, itemId);

CREATE TABLE playlists (
    id INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    comment TEXT NOT NULL DEFAULT '',
    ownerId INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    public BOOLEAN NOT NULL DEFAULT 0,
    createdAt TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
    changedAt TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
);

CREATE TABLE playlist_songs (
    id INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
    playlistId INTEGER NOT NULL REFERENCES playlists(id) ON DELETE CASCADE,
    songId INTEGER NOT NULL REFERENCES songs(id) ON DELETE CASCADE,
    sortOrder INTEGER NOT NULL DEFAULT 0
);
