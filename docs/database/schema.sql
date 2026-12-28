-- PhotoVault — schema SQLite (PV-009)
-- Modelo aprovado em 2026-12-22. A PV-010 implementa conexão,
-- migrations versionadas e repositórios sobre este schema.
-- Datas em TEXT ISO 8601 (UTC). PRAGMA foreign_keys = ON é
-- responsabilidade da conexão (PV-010).

CREATE TABLE media (
    id             INTEGER PRIMARY KEY,
    path           TEXT NOT NULL UNIQUE,
    file_name      TEXT NOT NULL,
    media_type     TEXT NOT NULL CHECK (media_type IN ('photo', 'video')),
    file_size      INTEGER NOT NULL CHECK (file_size >= 0),
    width          INTEGER CHECK (width IS NULL OR width > 0),
    height         INTEGER CHECK (height IS NULL OR height > 0),
    duration_ms    INTEGER CHECK (duration_ms IS NULL OR duration_ms >= 0),
    taken_at       TEXT,
    imported_at    TEXT NOT NULL,
    hash           TEXT,
    thumbnail_path TEXT,
    missing_at     TEXT
);

CREATE INDEX idx_media_hash ON media (hash);
CREATE INDEX idx_media_taken_at ON media (taken_at);
CREATE INDEX idx_media_missing_at ON media (missing_at);

CREATE TABLE album (
    id             INTEGER PRIMARY KEY,
    name           TEXT NOT NULL UNIQUE,
    description    TEXT,
    cover_media_id INTEGER REFERENCES media (id) ON DELETE SET NULL,
    created_at     TEXT NOT NULL,
    updated_at     TEXT NOT NULL
);

CREATE TABLE album_media (
    album_id INTEGER NOT NULL REFERENCES album (id) ON DELETE CASCADE,
    media_id INTEGER NOT NULL REFERENCES media (id) ON DELETE CASCADE,
    added_at TEXT NOT NULL,
    position INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (album_id, media_id)
);

CREATE TABLE tag (
    id         INTEGER PRIMARY KEY,
    name       TEXT NOT NULL UNIQUE,
    created_at TEXT NOT NULL
);

CREATE TABLE media_tag (
    media_id INTEGER NOT NULL REFERENCES media (id) ON DELETE CASCADE,
    tag_id   INTEGER NOT NULL REFERENCES tag (id) ON DELETE CASCADE,
    PRIMARY KEY (media_id, tag_id)
);

CREATE TABLE favorite (
    media_id     INTEGER PRIMARY KEY REFERENCES media (id) ON DELETE CASCADE,
    favorited_at TEXT NOT NULL
);

CREATE TABLE collection (
    id         INTEGER PRIMARY KEY,
    name       TEXT NOT NULL UNIQUE,
    rule_json  TEXT NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE settings (
    key        TEXT PRIMARY KEY,
    value      TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

-- PV-016: diretórios monitorados (migration 0002).
CREATE TABLE watched_directory (
    id              INTEGER PRIMARY KEY,
    path            TEXT NOT NULL UNIQUE,
    created_at      TEXT NOT NULL,
    last_scanned_at TEXT
);

-- PV-018: câmera dos metadados EXIF (migration 0003).
ALTER TABLE media ADD COLUMN camera_make TEXT;
ALTER TABLE media ADD COLUMN camera_model TEXT;
