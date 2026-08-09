// @generated automatically by Diesel CLI.

diesel::table! {
    albums (id) {
        id -> Integer,
        name -> Text,
        sortName -> Text,
        artistId -> Integer,
        artistName -> Text,
        coverArt -> Text,
        year -> Nullable<Integer>,
        genre -> Text,
        duration -> Integer,
        songCount -> Integer,
        playCount -> Integer,
        musicBrainzId -> Text,
        notes -> Text,
        smallImageUrl -> Text,
        mediumImageUrl -> Text,
        largeImageUrl -> Text,
        lastFmUrl -> Text,
        mediaFolderId -> Integer,
        createdAt -> Text,
    }
}

diesel::table! {
    bookmarks (id) {
        id -> Integer,
        userId -> Integer,
        songId -> Integer,
        position -> Integer,
        comment -> Text,
        createdAt -> Text,
        changedAt -> Text,
    }
}

diesel::table! {
    app_settings (id) {
        id -> Integer,
        publicServerUrl -> Text,
        trustProxyHeaders -> Bool,
        allowPublicRegistration -> Bool,
        sessionTimeoutDays -> Integer,
        failedLoginThreshold -> Integer,
        lockoutDurationMinutes -> Integer,
        tempDirectory -> Text,
        artworkCacheSizeGb -> Double,
        transcodingEnabled -> Bool,
        defaultMaxBitrate -> Integer,
        preferredTranscodeFormat -> Text,
        strictApiMode -> Bool,
        reportedApiVersion -> Text,
    }
}

diesel::table! {
    artists (id) {
        id -> Integer,
        name -> Text,
        sortName -> Text,
        coverArt -> Text,
        artistImageUrl -> Text,
        biography -> Text,
        musicBrainzId -> Text,
        smallImageUrl -> Text,
        mediumImageUrl -> Text,
        largeImageUrl -> Text,
        lastFmUrl -> Text,
        mediaFolderId -> Integer,
        createdAt -> Text,
    }
}

diesel::table! {
    genres (id) {
        id -> Integer,
        name -> Text,
    }
}

diesel::table! {
    media_folders (id) {
        id -> Integer,
        path -> Text,
        scanMode -> Text,
    }
}

diesel::table! {
    play_queue_entries (id) {
        id -> Integer,
        queueId -> Integer,
        songId -> Integer,
        sortOrder -> Integer,
    }
}

diesel::table! {
    play_queues (id) {
        id -> Integer,
        userId -> Integer,
        currentSongId -> Nullable<Integer>,
        currentIndex -> Nullable<Integer>,
        position -> Integer,
        changedAt -> Text,
        changedBy -> Text,
    }
}

diesel::table! {
    playlist_songs (id) {
        id -> Integer,
        playlistId -> Integer,
        songId -> Integer,
        sortOrder -> Integer,
    }
}

diesel::table! {
    playlists (id) {
        id -> Integer,
        name -> Text,
        comment -> Text,
        ownerId -> Integer,
        public -> Bool,
        createdAt -> Text,
        changedAt -> Text,
    }
}

diesel::table! {
    share_entries (id) {
        id -> Integer,
        shareId -> Integer,
        songId -> Integer,
        sortOrder -> Integer,
    }
}

diesel::table! {
    shares (id) {
        id -> Integer,
        userId -> Integer,
        secret -> Text,
        description -> Text,
        visitCount -> Integer,
        createdAt -> Text,
        expiresAt -> Nullable<Text>,
    }
}

diesel::table! {
    songs (id) {
        id -> Integer,
        title -> Text,
        albumId -> Integer,
        artistId -> Integer,
        artistName -> Text,
        albumName -> Text,
        coverArt -> Text,
        track -> Nullable<Integer>,
        discNumber -> Nullable<Integer>,
        year -> Nullable<Integer>,
        genre -> Text,
        duration -> Integer,
        bitRate -> Integer,
        bitDepth -> Nullable<Integer>,
        samplingRate -> Nullable<Integer>,
        channelCount -> Nullable<Integer>,
        size -> Integer,
        contentType -> Text,
        suffix -> Text,
        path -> Text,
        playCount -> Integer,
        mediaFolderId -> Integer,
        createdAt -> Text,
    }
}

diesel::table! {
    starred_items (id) {
        id -> Integer,
        userId -> Integer,
        itemId -> Text,
        itemType -> Text,
        createdAt -> Text,
    }
}

diesel::table! {
    user_music_folders (user_id, music_folder_id) {
        user_id -> Integer,
        music_folder_id -> Integer,
    }
}

diesel::table! {
    user_ratings (id) {
        id -> Integer,
        userId -> Integer,
        itemId -> Text,
        rating -> Integer,
    }
}

diesel::table! {
    users (id) {
        id -> Integer,
        username -> Text,
        password -> Text,
        email -> Text,
        ldapAuthenticated -> Bool,
        adminRole -> Bool,
        settingsRole -> Bool,
        streamRole -> Bool,
        jukeboxRole -> Bool,
        downloadRole -> Bool,
        uploadRole -> Bool,
        playlistRole -> Bool,
        coverArtRole -> Bool,
        commentRole -> Bool,
        podcastRole -> Bool,
        shareRole -> Bool,
        videoConversionRole -> Bool,
    }
}

diesel::joinable!(albums -> artists (artistId));
diesel::joinable!(albums -> media_folders (mediaFolderId));
diesel::joinable!(artists -> media_folders (mediaFolderId));
diesel::joinable!(bookmarks -> songs (songId));
diesel::joinable!(bookmarks -> users (userId));
diesel::joinable!(play_queue_entries -> play_queues (queueId));
diesel::joinable!(play_queue_entries -> songs (songId));
diesel::joinable!(play_queues -> users (userId));
diesel::joinable!(playlist_songs -> playlists (playlistId));
diesel::joinable!(playlist_songs -> songs (songId));
diesel::joinable!(playlists -> users (ownerId));
diesel::joinable!(share_entries -> shares (shareId));
diesel::joinable!(share_entries -> songs (songId));
diesel::joinable!(shares -> users (userId));
diesel::joinable!(songs -> albums (albumId));
diesel::joinable!(songs -> artists (artistId));
diesel::joinable!(songs -> media_folders (mediaFolderId));
diesel::joinable!(starred_items -> users (userId));
diesel::joinable!(user_music_folders -> users (user_id));
diesel::joinable!(user_ratings -> users (userId));

diesel::allow_tables_to_appear_in_same_query!(
    albums,
    app_settings,
    artists,
    bookmarks,
    genres,
    media_folders,
    play_queue_entries,
    play_queues,
    playlist_songs,
    playlists,
    share_entries,
    shares,
    songs,
    starred_items,
    user_music_folders,
    user_ratings,
    users,
);
