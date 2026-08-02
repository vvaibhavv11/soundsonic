CREATE TABLE artists (
    id                  INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    name                TEXT    NOT NULL,
    sortName            TEXT    NOT NULL DEFAULT '',
    coverArt            TEXT    NOT NULL DEFAULT '',
    artistImageUrl      TEXT    NOT NULL DEFAULT '',
    biography           TEXT    NOT NULL DEFAULT '',
    musicBrainzId       TEXT    NOT NULL DEFAULT '',
    smallImageUrl       TEXT    NOT NULL DEFAULT '',
    mediumImageUrl      TEXT    NOT NULL DEFAULT '',
    largeImageUrl       TEXT    NOT NULL DEFAULT '',
    lastFmUrl           TEXT    NOT NULL DEFAULT '',
    mediaFolderId       INTEGER NOT NULL,
    createdAt           TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
    FOREIGN KEY (mediaFolderId) REFERENCES media_folders(id) ON DELETE CASCADE
);
CREATE INDEX idx_artists_name ON artists(name);
CREATE INDEX idx_artists_mediaFolderId ON artists(mediaFolderId);

CREATE TABLE albums (
    id                  INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    name                TEXT    NOT NULL,
    sortName            TEXT    NOT NULL DEFAULT '',
    artistId            INTEGER NOT NULL,
    artistName          TEXT    NOT NULL DEFAULT '',
    coverArt            TEXT    NOT NULL DEFAULT '',
    year                INTEGER,
    genre               TEXT    NOT NULL DEFAULT '',
    duration            INTEGER NOT NULL DEFAULT 0,
    songCount           INTEGER NOT NULL DEFAULT 0,
    playCount           INTEGER NOT NULL DEFAULT 0,
    musicBrainzId       TEXT    NOT NULL DEFAULT '',
    notes               TEXT    NOT NULL DEFAULT '',
    smallImageUrl       TEXT    NOT NULL DEFAULT '',
    mediumImageUrl      TEXT    NOT NULL DEFAULT '',
    largeImageUrl       TEXT    NOT NULL DEFAULT '',
    lastFmUrl           TEXT    NOT NULL DEFAULT '',
    mediaFolderId       INTEGER NOT NULL,
    createdAt           TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
    FOREIGN KEY (artistId)      REFERENCES artists(id) ON DELETE CASCADE,
    FOREIGN KEY (mediaFolderId) REFERENCES media_folders(id) ON DELETE CASCADE
);
CREATE INDEX idx_albums_artistId ON albums(artistId);
CREATE INDEX idx_albums_genre ON albums(genre);
CREATE INDEX idx_albums_mediaFolderId ON albums(mediaFolderId);

CREATE TABLE songs (
    id                  INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    title               TEXT    NOT NULL,
    albumId             INTEGER NOT NULL,
    artistId            INTEGER NOT NULL,
    artistName          TEXT    NOT NULL DEFAULT '',
    albumName           TEXT    NOT NULL DEFAULT '',
    coverArt            TEXT    NOT NULL DEFAULT '',
    track               INTEGER,
    discNumber          INTEGER,
    year                INTEGER,
    genre               TEXT    NOT NULL DEFAULT '',
    duration            INTEGER NOT NULL DEFAULT 0,
    bitRate             INTEGER NOT NULL DEFAULT 0,
    bitDepth            INTEGER,
    samplingRate        INTEGER,
    channelCount        INTEGER,
    size                INTEGER NOT NULL DEFAULT 0,
    contentType         TEXT    NOT NULL DEFAULT '',
    suffix              TEXT    NOT NULL DEFAULT '',
    path                TEXT    NOT NULL DEFAULT '' UNIQUE,
    playCount           INTEGER NOT NULL DEFAULT 0,
    mediaFolderId       INTEGER NOT NULL,
    createdAt           TEXT    NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
    FOREIGN KEY (albumId)       REFERENCES albums(id) ON DELETE CASCADE,
    FOREIGN KEY (artistId)      REFERENCES artists(id) ON DELETE CASCADE,
    FOREIGN KEY (mediaFolderId) REFERENCES media_folders(id) ON DELETE CASCADE
);
CREATE INDEX idx_songs_albumId ON songs(albumId);
CREATE INDEX idx_songs_artistId ON songs(artistId);
CREATE INDEX idx_songs_genre ON songs(genre);
CREATE INDEX idx_songs_playCount ON songs(playCount DESC);
CREATE INDEX idx_songs_mediaFolderId ON songs(mediaFolderId);

CREATE TABLE genres (
    id                  INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
    name                TEXT    NOT NULL UNIQUE
);
