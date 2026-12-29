-- PhotoVault — migration 0004 (PV-028): índices para busca/paginação.

CREATE INDEX idx_media_imported_id ON media (imported_at, id);
CREATE INDEX idx_media_type_imported ON media (media_type, imported_at, id);
CREATE INDEX idx_media_file_name_nocase ON media (file_name COLLATE NOCASE);
CREATE INDEX idx_media_camera ON media (camera_make, camera_model);
CREATE INDEX idx_album_media_media ON album_media (media_id);
CREATE INDEX idx_media_tag_tag ON media_tag (tag_id, media_id);
CREATE INDEX idx_favorite_at ON favorite (favorited_at DESC, media_id);
