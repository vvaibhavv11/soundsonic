# SoundSonic

A Rust-based server implementing parts of the [OpenSubsonic](https://opensubsonic.netlify.app/) API protocol, with a server-rendered admin panel.

## Overview

SoundSonic is a lightweight server built with Rust that implements the OpenSubsonic API specification. The long-term goal is to support streaming a local music collection to OpenSubsonic-compatible clients. It includes a media library scanner (audio tag reading via `lofty`), SQLite storage, and an admin panel for user/media-folder management.

## Status

This project is under active development. A subset of the OpenSubsonic API is implemented today (see **API Endpoints**). Endpoint behavior is verified by an in-file test suite (63 tests).

## Features

- **OpenSubsonic Response Envelope**: Consistent `subsonic-response` JSON format
- **OpenSubsonic Extensions Endpoint**: Exposes supported extensions via `getOpenSubsonicExtensions`
- **55 API endpoints**: System, user management, scanning, browsing, lists, search, annotation, media retrieval (streaming, cover art, lyrics), playlists, bookmarks, play queues and sharing
- **Byte-range streaming**: HTTP `Range` support for audio streaming
- **Media library scanner**: Walks media folders, reads audio tags (lofty), discovers cover art and LRC lyrics
- **Admin panel**: Server-rendered UI for user, media folder, and settings management
- **SQLite + Diesel**: Lightweight local storage
- **Axum + Tokio**: Async HTTP server runtime

## Technologies

- **Rust** (Edition 2024)
- **Axum** - Web framework
- **Tokio** - Async runtime
- **Diesel** - ORM with SQLite
- **Maud** - Server-side HTML templates (admin panel)
- **Serde** - Serialization/deserialization

## Prerequisites

- Rust (latest stable version)
- SQLite (system library)

## Installation

1. Clone the repository:
```bash
git clone <your-repository-url>
cd soundsonic
```

2. Set up the database URL (optional — defaults to `~/.local/share/soundsonic/soundsonic.db`):
```bash
export DATABASE_URL=database.db
```

Or create a `.env` file:
```
DATABASE_URL=database.db
```

3. Build and run the server:
```bash
cargo run
```

The server will start on `http://0.0.0.0:3311`. Database migrations run automatically on startup (no Diesel CLI needed). The admin panel is available at `/admin` (bootstrap credentials: `admin/admin` on first run).

## API Endpoints

All endpoints are nested under the `/rest` prefix and accept both `GET` and `POST` (with `application/x-www-form-urlencoded`). Authentication uses the standard OpenSubsonic token scheme (`t = md5(password + salt)`).

### System

- `ping`
- `license`
- `getOpenSubsonicExtensions`

### User Management

- `createUser`
- `getUser`
- `getUsers`

### Scanning

- `startScan`
- `getScanStatus`

### Browsing

- `getMusicFolders`
- `getIndexes`
- `getMusicDirectory`
- `getArtists`
- `getArtist`
- `getArtistInfo`
- `getArtistInfo2`
- `getAlbum`
- `getAlbumInfo`
- `getAlbumInfo2`
- `getGenres`
- `getSong`
- `getTopSongs`
- `getSimilarSongs`
- `getSimilarSongs2`
- `getNowPlaying`

### Lists

- `getRandomSongs`
- `getSongsByGenre`
- `getStarred`
- `getStarred2`

### Search

- `search2`
- `search3`

### Annotation

- `scrobble`
- `star`
- `unstar`
- `setRating`

### Media Retrieval

- `stream` (supports HTTP byte-range requests)
- `download`
- `getCoverArt`
- `getLyrics`
- `getLyricsBySongId`

### Playlists

- `getPlaylists`
- `getPlaylist`
- `createPlaylist`
- `updatePlaylist`
- `deletePlaylist`

### Bookmarks & Play Queues

- `createBookmark`
- `deleteBookmark`
- `getBookmarks`
- `savePlayQueue`
- `savePlayQueueByIndex`
- `getPlayQueue`
- `getPlayQueueByIndex`

### Sharing

- `createShare`
- `getShares`
- `updateShare`
- `deleteShare`

Shared media links (`/share.php?id=..&secret=..`) are publicly viewable; the `secret` grants access and cannot be recovered from the URL alone.

Example:
```bash
curl -X POST 'http://localhost:3311/rest/createUser' \
  -d 'u=admin&t=<md5-token>&s=<salt>&v=1.16.1&c=curl&f=json&username=alice&password=secret&email=alice@example.com&adminRole=true&streamRole=true'
```

### Request/Response Format

All API responses follow the OpenSubsonic response format:

```json
{
  "subsonic-response": {
    "status": "ok",
    "version": "1.16.1",
    "type": "SoundSonic",
    "serverVersion": "1.16.1",
    "openSubsonic": true
  }
}
```

## User Roles

Users can have the following permissions:

- `adminRole` - Administrative privileges
- `streamRole` - Stream music
- `downloadRole` - Download music
- `uploadRole` - Upload music
- `playlistRole` - Manage playlists
- `coverArtRole` - Manage cover art
- `commentRole` - Add comments
- `podcastRole` - Access podcasts
- `shareRole` - Share content
- `jukeboxRole` - Jukebox control
- `videoConversionRole` - Video conversion
- `settingsRole` - Change settings
- `ldapAuthenticated` - LDAP authentication

## Configuration

The server can be configured via environment variables:

- `DATABASE_URL` - Path to the SQLite database file (defaults to `~/.local/share/soundsonic/soundsonic.db`)

## Development

### Running in development mode:
```bash
cargo run
```

### Building for production:
```bash
cargo build --release
```

### Running tests:
```bash
cargo test
```

The test suite (63 tests) spins up isolated temporary databases and fixtures and exercises all routers end-to-end. Tests live in `#[cfg(test)]` modules within each router file, backed by a shared harness in `src/testing.rs`.

### Database schema changes:
```bash
cargo install diesel_cli --no-default-features --features sqlite
diesel migration generate <migration_name>
diesel migration run
```

Migrations are embedded and applied automatically on server start; `src/schema.rs` is regenerated by `diesel migration run` (do not hand-edit it).

## Supported OpenSubsonic Extensions

- `apiKeyAuthentication` - API key-based authentication
- `formPost` - Form-based POST requests
- `indexBasedQueue` - Index-based queue management
- `songLyrics` - Song lyrics support
- `transcodeOffset` - Transcoding offset support
- `transcoding` - Audio transcoding capabilities

## License

MIT (see `LICENSE`).

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## Acknowledgments

- [OpenSubsonic](https://opensubsonic.netlify.app/) - The API specification this server implements
- [Subsonic](http://www.subsonic.org/) - The original music streaming server
