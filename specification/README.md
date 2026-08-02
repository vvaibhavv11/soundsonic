# OpenSubsonic API Specification

This directory contains categorized Markdown files detailing the complete **OpenSubsonic API Specification**, extracted from the local offline documentation.

## Specification Categories

| Category | Markdown Document | Endpoints Count |
| :--- | :--- | :--- |
| System & Discovery | [system.md](system.md) | 4 |
| Browsing & Music Directory | [browsing.md](browsing.md) | 18 |
| Album & Song Lists | [lists.md](lists.md) | 7 |
| Searching | [searching.md](searching.md) | 3 |
| Media Retrieval & Streaming | [media-retrieval.md](media-retrieval.md) | 8 |
| Playlists | [playlists.md](playlists.md) | 5 |
| Bookmarks & Play Queue | [bookmarks.md](bookmarks.md) | 7 |
| Media Annotation & Scrobbling | [media-annotation.md](media-annotation.md) | 4 |
| User Management | [user-management.md](user-management.md) | 6 |
| Sharing | [sharing.md](sharing.md) | 4 |
| Podcasts | [podcast.md](podcast.md) | 7 |
| Internet Radio | [internet-radio.md](internet-radio.md) | 4 |
| Jukebox | [jukebox.md](jukebox.md) | 1 |
| Chat & Messaging | [chat.md](chat.md) | 2 |
| Media Library Scanning | [media-library-scanning.md](media-library-scanning.md) | 2 |
| Transcoding & Streaming Profiles | [transcoding.md](transcoding.md) | 2 |
| OpenSubsonic Extensions | [extensions.md](extensions.md) | N/A |
| Data Models & Payloads | [payloads.md](payloads.md) | N/A |

## Core Principles
1. **Open and Collaborative**: Standardized and community-driven.
2. **Secure**: Replaces insecure legacy auth modes with modern authentication standards.
3. **Backwards-Compatible**: Drops seamlessly into existing Subsonic clients.
4. **Optional Implementation**: Server features are discovered via `getOpenSubsonicExtensions`.