// @generated automatically by Diesel CLI.

diesel::table! {
    user_music_folders (user_id, music_folder_id) {
        user_id -> Integer,
        music_folder_id -> Integer,
    }
}

diesel::table! {
    users (id) {
        id -> Nullable<Integer>,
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

diesel::joinable!(user_music_folders -> users (user_id));

diesel::allow_tables_to_appear_in_same_query!(user_music_folders, users,);
