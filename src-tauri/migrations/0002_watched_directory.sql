-- PhotoVault — migration 0002 (PV-016): diretórios monitorados.
-- Datas em TEXT ISO 8601 (UTC).

CREATE TABLE watched_directory (
    id              INTEGER PRIMARY KEY,
    path            TEXT NOT NULL UNIQUE,
    created_at      TEXT NOT NULL,
    last_scanned_at TEXT
);
