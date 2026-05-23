CREATE TABLE app_settings (
  id                        INTEGER PRIMARY KEY CHECK (id = 1),
  publicServerUrl           TEXT    NOT NULL DEFAULT '',
  trustProxyHeaders         BOOLEAN NOT NULL DEFAULT 0 CHECK (trustProxyHeaders IN (0,1)),
  allowPublicRegistration   BOOLEAN NOT NULL DEFAULT 0 CHECK (allowPublicRegistration IN (0,1)),
  sessionTimeoutDays        INTEGER NOT NULL DEFAULT 30,
  failedLoginThreshold      INTEGER NOT NULL DEFAULT 5,
  lockoutDurationMinutes    INTEGER NOT NULL DEFAULT 15,
  tempDirectory             TEXT    NOT NULL DEFAULT '/tmp/soundsonic',
  artworkCacheSizeGb        DOUBLE  NOT NULL DEFAULT 1.0,
  transcodingEnabled        BOOLEAN NOT NULL DEFAULT 0 CHECK (transcodingEnabled IN (0,1)),
  defaultMaxBitrate         INTEGER NOT NULL DEFAULT 320,
  preferredTranscodeFormat  TEXT    NOT NULL DEFAULT 'opus',
  strictApiMode             BOOLEAN NOT NULL DEFAULT 0 CHECK (strictApiMode IN (0,1)),
  reportedApiVersion        TEXT    NOT NULL DEFAULT '1.16.1'
);

INSERT INTO app_settings (id) VALUES (1);

CREATE TABLE media_folders (
  id        INTEGER PRIMARY KEY AUTOINCREMENT,
  path      TEXT NOT NULL UNIQUE,
  scanMode  TEXT NOT NULL DEFAULT 'scheduled' CHECK (scanMode IN ('scheduled', 'watch'))
);
