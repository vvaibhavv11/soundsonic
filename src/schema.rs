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
    user_music_folders (user_id, music_folder_id) {
        user_id -> Integer,
        music_folder_id -> Integer,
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
diesel::joinable!(songs -> albums (albumId));
diesel::joinable!(songs -> artists (artistId));
diesel::joinable!(songs -> media_folders (mediaFolderId));
diesel::joinable!(user_music_folders -> users (user_id));

diesel::allow_tables_to_appear_in_same_query!(
    albums,
    app_settings,
    artists,
    genres,
    media_folders,
    songs,
    user_music_folders,
    users,
);
