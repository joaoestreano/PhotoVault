//! Repositórios SQLite (PV-010): implementam as interfaces do domínio
//! sobre a conexão de [`super::database::Database`].

use rusqlite::{Row, params};

use crate::domain::{
    Album, AlbumRepository, Collection, CollectionRepository, FavoriteRepository, Media,
    MediaFilter, MediaPage, MediaRepository, MediaType, NewMedia, PersistenceError,
    PersistenceResult, SettingsRepository, Tag, TagRepository,
};

use super::database::{Database, infrastructure_error};

const MEDIA_COLUMNS: &str = "media.id, media.path, media.file_name, media.media_type, \
                             media.file_size, media.width, media.height, media.duration_ms, \
                             media.taken_at, media.imported_at, media.hash, \
                             media.thumbnail_path, media.missing_at, media.camera_make, \
                             media.camera_model, \
                             (SELECT GROUP_CONCAT(name, ',') FROM \
                                (SELECT tag.name AS name FROM tag \
                                 JOIN media_tag ON media_tag.tag_id = tag.id \
                                 WHERE media_tag.media_id = media.id ORDER BY tag.name)), \
                             EXISTS(SELECT 1 FROM favorite WHERE favorite.media_id = media.id)";

fn media_from_row(row: &Row<'_>) -> rusqlite::Result<Media> {
    let media_type: String = row.get(3)?;
    Ok(Media {
        id: row.get(0)?,
        path: row.get(1)?,
        file_name: row.get(2)?,
        media_type: if media_type == "video" {
            MediaType::Video
        } else {
            MediaType::Photo
        },
        file_size: row.get(4)?,
        width: row.get(5)?,
        height: row.get(6)?,
        duration_ms: row.get(7)?,
        taken_at: row.get(8)?,
        imported_at: row.get(9)?,
        hash: row.get(10)?,
        thumbnail_path: row.get(11)?,
        missing_at: row.get(12)?,
        camera_make: row.get(13)?,
        camera_model: row.get(14)?,
        tags: row
            .get::<_, Option<String>>(15)?
            .map(|joined| joined.split(',').map(str::to_string).collect())
            .unwrap_or_default(),
        is_favorite: row.get(16)?,
    })
}

fn expect_one(changed: usize) -> PersistenceResult<()> {
    if changed == 0 {
        Err(PersistenceError::NotFound)
    } else {
        Ok(())
    }
}

pub struct SqliteMediaRepository<'a> {
    database: &'a Database,
}

impl<'a> SqliteMediaRepository<'a> {
    pub fn new(database: &'a Database) -> Self {
        Self { database }
    }
}

fn search_where(filter: &MediaFilter) -> (String, Vec<rusqlite::types::Value>) {
    let mut clauses: Vec<String> = Vec::new();
    let mut values: Vec<rusqlite::types::Value> = Vec::new();
    let like = |text: &str| {
        format!(
            "%{}%",
            text.replace('\\', "\\\\")
                .replace('%', "\\%")
                .replace('_', "\\_")
        )
    };
    if let Some(query) = filter
        .query
        .as_deref()
        .map(str::trim)
        .filter(|q| !q.is_empty())
    {
        clauses.push(
            "(media.file_name LIKE ? ESCAPE '\\' COLLATE NOCASE \
              OR media.path LIKE ? ESCAPE '\\' COLLATE NOCASE)"
                .to_string(),
        );
        values.push(like(query).into());
        values.push(like(query).into());
    }
    if let Some(media_type) = filter.media_type {
        clauses.push("media.media_type = ?".to_string());
        values.push(media_type.as_str().to_string().into());
    }
    if let Some(date_from) = &filter.date_from {
        clauses.push("substr(COALESCE(media.taken_at, media.imported_at), 1, 10) >= ?".into());
        values.push(date_from.clone().into());
    }
    if let Some(date_to) = &filter.date_to {
        clauses.push("substr(COALESCE(media.taken_at, media.imported_at), 1, 10) <= ?".into());
        values.push(date_to.clone().into());
    }
    if let Some(tag) = filter
        .tag
        .as_deref()
        .map(str::trim)
        .filter(|t| !t.is_empty())
    {
        clauses.push(
            "EXISTS(SELECT 1 FROM media_tag JOIN tag ON tag.id = media_tag.tag_id \
             WHERE media_tag.media_id = media.id AND tag.name = ? COLLATE NOCASE)"
                .to_string(),
        );
        values.push(tag.to_lowercase().into());
    }
    if let Some(camera) = filter
        .camera
        .as_deref()
        .map(str::trim)
        .filter(|c| !c.is_empty())
    {
        clauses.push(
            "(media.camera_make LIKE ? ESCAPE '\\' COLLATE NOCASE \
              OR media.camera_model LIKE ? ESCAPE '\\' COLLATE NOCASE)"
                .to_string(),
        );
        values.push(like(camera).into());
        values.push(like(camera).into());
    }
    if filter.favorites_only {
        clauses.push("EXISTS(SELECT 1 FROM favorite WHERE favorite.media_id = media.id)".into());
    }
    if filter.missing_only {
        clauses.push("media.missing_at IS NOT NULL".into());
    }
    let where_clause = if clauses.is_empty() {
        String::new()
    } else {
        format!(" WHERE {}", clauses.join(" AND "))
    };
    (where_clause, values)
}

impl MediaRepository for SqliteMediaRepository<'_> {
    fn insert(&self, media: &NewMedia) -> PersistenceResult<Media> {
        let connection = self.database.lock()?;
        connection
            .execute(
                "INSERT INTO media (path, file_name, media_type, file_size, width, height, \
                 duration_ms, taken_at, imported_at, hash, thumbnail_path, camera_make, \
                 camera_model) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
                params![
                    media.path,
                    media.file_name,
                    media.media_type.as_str(),
                    media.file_size,
                    media.width,
                    media.height,
                    media.duration_ms,
                    media.taken_at,
                    media.imported_at,
                    media.hash,
                    media.thumbnail_path,
                    media.camera_make,
                    media.camera_model,
                ],
            )
            .map_err(infrastructure_error)?;
        let id = connection.last_insert_rowid();
        Ok(Media {
            id,
            path: media.path.clone(),
            file_name: media.file_name.clone(),
            media_type: media.media_type,
            file_size: media.file_size,
            width: media.width,
            height: media.height,
            duration_ms: media.duration_ms,
            taken_at: media.taken_at.clone(),
            imported_at: media.imported_at.clone(),
            hash: media.hash.clone(),
            thumbnail_path: media.thumbnail_path.clone(),
            missing_at: None,
            camera_make: media.camera_make.clone(),
            camera_model: media.camera_model.clone(),
            tags: Vec::new(),
            is_favorite: false,
        })
    }

    fn get_by_id(&self, id: i64) -> PersistenceResult<Option<Media>> {
        let connection = self.database.lock()?;
        let mut statement = connection
            .prepare(&format!(
                "SELECT {MEDIA_COLUMNS} FROM media WHERE media.id = ?1"
            ))
            .map_err(infrastructure_error)?;
        let mut rows = statement
            .query_map([id], media_from_row)
            .map_err(infrastructure_error)?;
        match rows.next() {
            Some(row) => row.map(Some).map_err(infrastructure_error),
            None => Ok(None),
        }
    }

    fn get_by_path(&self, path: &str) -> PersistenceResult<Option<Media>> {
        let connection = self.database.lock()?;
        let mut statement = connection
            .prepare(&format!(
                "SELECT {MEDIA_COLUMNS} FROM media WHERE media.path = ?1"
            ))
            .map_err(infrastructure_error)?;
        let mut rows = statement
            .query_map([path], media_from_row)
            .map_err(infrastructure_error)?;
        match rows.next() {
            Some(row) => row.map(Some).map_err(infrastructure_error),
            None => Ok(None),
        }
    }

    fn list(&self) -> PersistenceResult<Vec<Media>> {
        let connection = self.database.lock()?;
        let mut statement = connection
            .prepare(&format!(
                "SELECT {MEDIA_COLUMNS} FROM media ORDER BY media.imported_at, media.id"
            ))
            .map_err(infrastructure_error)?;
        let rows = statement
            .query_map([], media_from_row)
            .map_err(infrastructure_error)?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(infrastructure_error)
    }

    fn search(&self, filter: &MediaFilter) -> PersistenceResult<Vec<Media>> {
        let (where_clause, values) = search_where(filter);
        let connection = self.database.lock()?;
        let mut statement = connection
            .prepare_cached(&format!(
                "SELECT {MEDIA_COLUMNS} FROM media{where_clause} \
                 ORDER BY media.imported_at, media.id"
            ))
            .map_err(infrastructure_error)?;
        let rows = statement
            .query_map(rusqlite::params_from_iter(values), media_from_row)
            .map_err(infrastructure_error)?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(infrastructure_error)
    }

    fn search_page(
        &self,
        filter: &MediaFilter,
        limit: i64,
        offset: i64,
    ) -> PersistenceResult<MediaPage> {
        let limit = limit.clamp(1, 200);
        let offset = offset.max(0);
        let (where_clause, values) = search_where(filter);
        let connection = self.database.lock()?;
        let total: i64 = connection
            .query_row(
                &format!("SELECT COUNT(*) FROM media{where_clause}"),
                rusqlite::params_from_iter(values.iter()),
                |row| row.get(0),
            )
            .map_err(infrastructure_error)?;
        let mut page_values = values;
        page_values.push(limit.into());
        page_values.push(offset.into());
        let mut statement = connection
            .prepare_cached(&format!(
                "SELECT {MEDIA_COLUMNS} FROM media{where_clause} \
                 ORDER BY media.imported_at, media.id LIMIT ? OFFSET ?"
            ))
            .map_err(infrastructure_error)?;
        let rows = statement
            .query_map(rusqlite::params_from_iter(page_values), media_from_row)
            .map_err(infrastructure_error)?;
        let items = rows
            .collect::<Result<Vec<_>, _>>()
            .map_err(infrastructure_error)?;
        Ok(MediaPage {
            items,
            total,
            limit,
            offset,
        })
    }

    fn mark_missing(&self, id: i64, missing_at: &str) -> PersistenceResult<()> {
        let connection = self.database.lock()?;
        let changed = connection
            .execute(
                "UPDATE media SET missing_at = ?2 WHERE id = ?1",
                params![id, missing_at],
            )
            .map_err(infrastructure_error)?;
        expect_one(changed)
    }

    fn update_hash(&self, id: i64, hash: &str) -> PersistenceResult<()> {
        let connection = self.database.lock()?;
        let changed = connection
            .execute(
                "UPDATE media SET hash = ?2 WHERE id = ?1",
                params![id, hash],
            )
            .map_err(infrastructure_error)?;
        expect_one(changed)
    }

    fn update_metadata(
        &self,
        id: i64,
        width: Option<i64>,
        height: Option<i64>,
        taken_at: Option<&str>,
        camera_make: Option<&str>,
        camera_model: Option<&str>,
    ) -> PersistenceResult<()> {
        let connection = self.database.lock()?;
        let changed = connection
            .execute(
                "UPDATE media SET width = ?2, height = ?3, taken_at = ?4, \
                 camera_make = ?5, camera_model = ?6 WHERE id = ?1",
                params![id, width, height, taken_at, camera_make, camera_model],
            )
            .map_err(infrastructure_error)?;
        expect_one(changed)
    }

    fn update_thumbnail_path(
        &self,
        id: i64,
        thumbnail_path: Option<&str>,
    ) -> PersistenceResult<()> {
        let connection = self.database.lock()?;
        let changed = connection
            .execute(
                "UPDATE media SET thumbnail_path = ?2 WHERE id = ?1",
                params![id, thumbnail_path],
            )
            .map_err(infrastructure_error)?;
        expect_one(changed)
    }

    fn clear_missing(&self, id: i64) -> PersistenceResult<()> {
        let connection = self.database.lock()?;
        let changed = connection
            .execute("UPDATE media SET missing_at = NULL WHERE id = ?1", [id])
            .map_err(infrastructure_error)?;
        expect_one(changed)
    }

    fn delete(&self, id: i64) -> PersistenceResult<()> {
        let connection = self.database.lock()?;
        let changed = connection
            .execute("DELETE FROM media WHERE id = ?1", [id])
            .map_err(infrastructure_error)?;
        expect_one(changed)
    }
}

pub struct SqliteAlbumRepository<'a> {
    database: &'a Database,
}

impl<'a> SqliteAlbumRepository<'a> {
    pub fn new(database: &'a Database) -> Self {
        Self { database }
    }
}

impl AlbumRepository for SqliteAlbumRepository<'_> {
    fn create(&self, name: &str, description: Option<&str>, now: &str) -> PersistenceResult<Album> {
        let connection = self.database.lock()?;
        connection
            .execute(
                "INSERT INTO album (name, description, created_at, updated_at) \
                 VALUES (?1, ?2, ?3, ?3)",
                params![name, description, now],
            )
            .map_err(infrastructure_error)?;
        Ok(Album {
            id: connection.last_insert_rowid(),
            name: name.to_string(),
            description: description.map(str::to_string),
            cover_media_id: None,
            created_at: now.to_string(),
            updated_at: now.to_string(),
            media_count: 0,
        })
    }

    fn list(&self) -> PersistenceResult<Vec<Album>> {
        let connection = self.database.lock()?;
        let mut statement = connection
            .prepare(
                "SELECT album.id, album.name, album.description, album.cover_media_id, \
                        album.created_at, album.updated_at, COUNT(album_media.media_id) \
                 FROM album LEFT JOIN album_media ON album_media.album_id = album.id \
                 GROUP BY album.id ORDER BY album.name COLLATE NOCASE",
            )
            .map_err(infrastructure_error)?;
        let rows = statement
            .query_map([], |row| {
                Ok(Album {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    description: row.get(2)?,
                    cover_media_id: row.get(3)?,
                    created_at: row.get(4)?,
                    updated_at: row.get(5)?,
                    media_count: row.get(6)?,
                })
            })
            .map_err(infrastructure_error)?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(infrastructure_error)
    }

    fn update(
        &self,
        id: i64,
        name: &str,
        description: Option<&str>,
        now: &str,
    ) -> PersistenceResult<()> {
        let connection = self.database.lock()?;
        let changed = connection
            .execute(
                "UPDATE album SET name = ?2, description = ?3, updated_at = ?4 WHERE id = ?1",
                params![id, name, description, now],
            )
            .map_err(infrastructure_error)?;
        expect_one(changed)
    }

    fn delete(&self, id: i64) -> PersistenceResult<()> {
        let connection = self.database.lock()?;
        let changed = connection
            .execute("DELETE FROM album WHERE id = ?1", [id])
            .map_err(infrastructure_error)?;
        expect_one(changed)
    }

    fn add_media(&self, album_id: i64, media_id: i64, added_at: &str) -> PersistenceResult<()> {
        let connection = self.database.lock()?;
        connection
            .execute(
                "INSERT OR IGNORE INTO album_media (album_id, media_id, added_at, position) \
                 VALUES (?1, ?2, ?3, \
                         (SELECT COALESCE(MAX(position), -1) + 1 FROM album_media \
                          WHERE album_id = ?1))",
                params![album_id, media_id, added_at],
            )
            .map_err(infrastructure_error)?;
        Ok(())
    }

    fn add_media_batch(
        &self,
        album_id: i64,
        media_ids: &[i64],
        added_at: &str,
    ) -> PersistenceResult<()> {
        let mut connection = self.database.lock()?;
        let transaction = connection.transaction().map_err(infrastructure_error)?;
        for media_id in media_ids {
            transaction
                .execute(
                    "INSERT OR IGNORE INTO album_media (album_id, media_id, added_at, position) \
                     VALUES (?1, ?2, ?3, \
                             (SELECT COALESCE(MAX(position), -1) + 1 FROM album_media \
                              WHERE album_id = ?1))",
                    params![album_id, media_id, added_at],
                )
                .map_err(infrastructure_error)?;
        }
        transaction.commit().map_err(infrastructure_error)
    }

    fn remove_media(&self, album_id: i64, media_id: i64) -> PersistenceResult<()> {
        let connection = self.database.lock()?;
        connection
            .execute(
                "DELETE FROM album_media WHERE album_id = ?1 AND media_id = ?2",
                params![album_id, media_id],
            )
            .map_err(infrastructure_error)?;
        Ok(())
    }

    fn remove_media_batch(&self, album_id: i64, media_ids: &[i64]) -> PersistenceResult<()> {
        let mut connection = self.database.lock()?;
        let transaction = connection.transaction().map_err(infrastructure_error)?;
        for media_id in media_ids {
            transaction
                .execute(
                    "DELETE FROM album_media WHERE album_id = ?1 AND media_id = ?2",
                    params![album_id, media_id],
                )
                .map_err(infrastructure_error)?;
        }
        transaction.commit().map_err(infrastructure_error)
    }

    fn list_media(&self, album_id: i64) -> PersistenceResult<Vec<Media>> {
        let connection = self.database.lock()?;
        let mut statement = connection
            .prepare(&format!(
                "SELECT {MEDIA_COLUMNS} FROM media \
                 JOIN album_media ON album_media.media_id = media.id \
                 WHERE album_media.album_id = ?1 \
                 ORDER BY album_media.position, album_media.added_at"
            ))
            .map_err(infrastructure_error)?;
        let rows = statement
            .query_map([album_id], media_from_row)
            .map_err(infrastructure_error)?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(infrastructure_error)
    }
}

pub struct SqliteTagRepository<'a> {
    database: &'a Database,
}

impl<'a> SqliteTagRepository<'a> {
    pub fn new(database: &'a Database) -> Self {
        Self { database }
    }
}

impl TagRepository for SqliteTagRepository<'_> {
    fn create_or_get(&self, name: &str, now: &str) -> PersistenceResult<Tag> {
        let normalized = name.trim().to_lowercase();
        let connection = self.database.lock()?;
        connection
            .execute(
                "INSERT OR IGNORE INTO tag (name, created_at) VALUES (?1, ?2)",
                params![normalized, now],
            )
            .map_err(infrastructure_error)?;
        connection
            .query_row(
                "SELECT tag.id, tag.name, tag.created_at, COUNT(media_tag.media_id) \
                 FROM tag LEFT JOIN media_tag ON media_tag.tag_id = tag.id \
                 WHERE tag.name = ?1 GROUP BY tag.id",
                [&normalized],
                |row| {
                    Ok(Tag {
                        id: row.get(0)?,
                        name: row.get(1)?,
                        created_at: row.get(2)?,
                        media_count: row.get(3)?,
                    })
                },
            )
            .map_err(infrastructure_error)
    }

    fn tag_media(&self, media_id: i64, tag_id: i64) -> PersistenceResult<()> {
        let connection = self.database.lock()?;
        connection
            .execute(
                "INSERT OR IGNORE INTO media_tag (media_id, tag_id) VALUES (?1, ?2)",
                params![media_id, tag_id],
            )
            .map_err(infrastructure_error)?;
        Ok(())
    }

    fn list(&self) -> PersistenceResult<Vec<Tag>> {
        let connection = self.database.lock()?;
        let mut statement = connection
            .prepare(
                "SELECT tag.id, tag.name, tag.created_at, COUNT(media_tag.media_id) \
                 FROM tag LEFT JOIN media_tag ON media_tag.tag_id = tag.id \
                 GROUP BY tag.id ORDER BY tag.name",
            )
            .map_err(infrastructure_error)?;
        let rows = statement
            .query_map([], |row| {
                Ok(Tag {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    created_at: row.get(2)?,
                    media_count: row.get(3)?,
                })
            })
            .map_err(infrastructure_error)?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(infrastructure_error)
    }

    fn rename(&self, id: i64, name: &str) -> PersistenceResult<()> {
        let normalized = name.trim().to_lowercase();
        let connection = self.database.lock()?;
        let changed = connection
            .execute(
                "UPDATE tag SET name = ?2 WHERE id = ?1",
                params![id, normalized],
            )
            .map_err(infrastructure_error)?;
        expect_one(changed)
    }

    fn delete(&self, id: i64) -> PersistenceResult<()> {
        let connection = self.database.lock()?;
        let changed = connection
            .execute("DELETE FROM tag WHERE id = ?1", [id])
            .map_err(infrastructure_error)?;
        expect_one(changed)
    }

    fn tag_media_batch(&self, name: &str, media_ids: &[i64], now: &str) -> PersistenceResult<Tag> {
        let normalized = name.trim().to_lowercase();
        let mut connection = self.database.lock()?;
        let transaction = connection.transaction().map_err(infrastructure_error)?;
        transaction
            .execute(
                "INSERT OR IGNORE INTO tag (name, created_at) VALUES (?1, ?2)",
                params![normalized, now],
            )
            .map_err(infrastructure_error)?;
        let tag_id: i64 = transaction
            .query_row("SELECT id FROM tag WHERE name = ?1", [&normalized], |row| {
                row.get(0)
            })
            .map_err(infrastructure_error)?;
        for media_id in media_ids {
            transaction
                .execute(
                    "INSERT OR IGNORE INTO media_tag (media_id, tag_id) VALUES (?1, ?2)",
                    params![media_id, tag_id],
                )
                .map_err(infrastructure_error)?;
        }
        let tag = transaction
            .query_row(
                "SELECT tag.id, tag.name, tag.created_at, COUNT(media_tag.media_id) \
                 FROM tag LEFT JOIN media_tag ON media_tag.tag_id = tag.id \
                 WHERE tag.id = ?1 GROUP BY tag.id",
                [tag_id],
                |row| {
                    Ok(Tag {
                        id: row.get(0)?,
                        name: row.get(1)?,
                        created_at: row.get(2)?,
                        media_count: row.get(3)?,
                    })
                },
            )
            .map_err(infrastructure_error)?;
        transaction.commit().map_err(infrastructure_error)?;
        Ok(tag)
    }

    fn untag_media(&self, media_id: i64, tag_id: i64) -> PersistenceResult<()> {
        let connection = self.database.lock()?;
        connection
            .execute(
                "DELETE FROM media_tag WHERE media_id = ?1 AND tag_id = ?2",
                params![media_id, tag_id],
            )
            .map_err(infrastructure_error)?;
        Ok(())
    }

    fn list_media(&self, tag_id: i64) -> PersistenceResult<Vec<Media>> {
        let connection = self.database.lock()?;
        let mut statement = connection
            .prepare(&format!(
                "SELECT {MEDIA_COLUMNS} FROM media \
                 JOIN media_tag ON media_tag.media_id = media.id \
                 WHERE media_tag.tag_id = ?1 \
                 ORDER BY media.imported_at, media.id"
            ))
            .map_err(infrastructure_error)?;
        let rows = statement
            .query_map([tag_id], media_from_row)
            .map_err(infrastructure_error)?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(infrastructure_error)
    }

    fn list_for_media(&self, media_id: i64) -> PersistenceResult<Vec<Tag>> {
        let connection = self.database.lock()?;
        let mut statement = connection
            .prepare(
                "SELECT tag.id, tag.name, tag.created_at, \
                        (SELECT COUNT(*) FROM media_tag WHERE media_tag.tag_id = tag.id) \
                 FROM tag JOIN media_tag ON media_tag.tag_id = tag.id \
                 WHERE media_tag.media_id = ?1 ORDER BY tag.name",
            )
            .map_err(infrastructure_error)?;
        let rows = statement
            .query_map([media_id], |row| {
                Ok(Tag {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    created_at: row.get(2)?,
                    media_count: row.get(3)?,
                })
            })
            .map_err(infrastructure_error)?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(infrastructure_error)
    }
}

pub struct SqliteFavoriteRepository<'a> {
    database: &'a Database,
}

impl<'a> SqliteFavoriteRepository<'a> {
    pub fn new(database: &'a Database) -> Self {
        Self { database }
    }
}

impl FavoriteRepository for SqliteFavoriteRepository<'_> {
    fn add(&self, media_id: i64, favorited_at: &str) -> PersistenceResult<()> {
        let connection = self.database.lock()?;
        connection
            .execute(
                "INSERT OR IGNORE INTO favorite (media_id, favorited_at) VALUES (?1, ?2)",
                params![media_id, favorited_at],
            )
            .map_err(infrastructure_error)?;
        Ok(())
    }

    fn remove(&self, media_id: i64) -> PersistenceResult<()> {
        let connection = self.database.lock()?;
        connection
            .execute("DELETE FROM favorite WHERE media_id = ?1", [media_id])
            .map_err(infrastructure_error)?;
        Ok(())
    }

    fn is_favorite(&self, media_id: i64) -> PersistenceResult<bool> {
        let connection = self.database.lock()?;
        connection
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM favorite WHERE media_id = ?1)",
                [media_id],
                |row| row.get(0),
            )
            .map_err(infrastructure_error)
    }

    fn list(&self) -> PersistenceResult<Vec<Media>> {
        let connection = self.database.lock()?;
        let mut statement = connection
            .prepare(&format!(
                "SELECT {MEDIA_COLUMNS} FROM media \
                 JOIN favorite ON favorite.media_id = media.id \
                 ORDER BY favorite.favorited_at DESC"
            ))
            .map_err(infrastructure_error)?;
        let rows = statement
            .query_map([], media_from_row)
            .map_err(infrastructure_error)?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(infrastructure_error)
    }
}

pub struct SqliteCollectionRepository<'a> {
    database: &'a Database,
}

impl<'a> SqliteCollectionRepository<'a> {
    pub fn new(database: &'a Database) -> Self {
        Self { database }
    }
}

impl CollectionRepository for SqliteCollectionRepository<'_> {
    fn create(&self, name: &str, rule_json: &str, now: &str) -> PersistenceResult<Collection> {
        let connection = self.database.lock()?;
        connection
            .execute(
                "INSERT INTO collection (name, rule_json, created_at, updated_at) \
                 VALUES (?1, ?2, ?3, ?3)",
                params![name, rule_json, now],
            )
            .map_err(infrastructure_error)?;
        Ok(Collection {
            id: connection.last_insert_rowid(),
            name: name.to_string(),
            rule_json: rule_json.to_string(),
            created_at: now.to_string(),
            updated_at: now.to_string(),
        })
    }

    fn list(&self) -> PersistenceResult<Vec<Collection>> {
        let connection = self.database.lock()?;
        let mut statement = connection
            .prepare(
                "SELECT id, name, rule_json, created_at, updated_at \
                 FROM collection ORDER BY name",
            )
            .map_err(infrastructure_error)?;
        let rows = statement
            .query_map([], |row| {
                Ok(Collection {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    rule_json: row.get(2)?,
                    created_at: row.get(3)?,
                    updated_at: row.get(4)?,
                })
            })
            .map_err(infrastructure_error)?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(infrastructure_error)
    }
}

pub struct SqliteSettingsRepository<'a> {
    database: &'a Database,
}

impl<'a> SqliteSettingsRepository<'a> {
    pub fn new(database: &'a Database) -> Self {
        Self { database }
    }
}

impl SettingsRepository for SqliteSettingsRepository<'_> {
    fn get(&self, key: &str) -> PersistenceResult<Option<String>> {
        let connection = self.database.lock()?;
        let mut statement = connection
            .prepare("SELECT value FROM settings WHERE key = ?1")
            .map_err(infrastructure_error)?;
        let mut rows = statement
            .query_map([key], |row| row.get::<_, String>(0))
            .map_err(infrastructure_error)?;
        match rows.next() {
            Some(row) => row.map(Some).map_err(infrastructure_error),
            None => Ok(None),
        }
    }

    fn set(&self, key: &str, value: &str, now: &str) -> PersistenceResult<()> {
        let connection = self.database.lock()?;
        connection
            .execute(
                "INSERT INTO settings (key, value, updated_at) VALUES (?1, ?2, ?3) \
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value, \
                                                 updated_at = excluded.updated_at",
                params![key, value, now],
            )
            .map_err(infrastructure_error)?;
        Ok(())
    }
}

pub struct SqliteWatchedDirectoryRepository<'a> {
    database: &'a Database,
}

impl<'a> SqliteWatchedDirectoryRepository<'a> {
    pub fn new(database: &'a Database) -> Self {
        Self { database }
    }
}

impl crate::domain::WatchedDirectoryRepository for SqliteWatchedDirectoryRepository<'_> {
    fn add(&self, path: &str, now: &str) -> PersistenceResult<crate::domain::WatchedDirectory> {
        let connection = self.database.lock()?;
        connection
            .execute(
                "INSERT OR IGNORE INTO watched_directory (path, created_at) \
                 VALUES (?1, ?2)",
                params![path, now],
            )
            .map_err(infrastructure_error)?;
        connection
            .query_row(
                "SELECT id, path, created_at, last_scanned_at \
                 FROM watched_directory WHERE path = ?1",
                [path],
                |row| {
                    Ok(crate::domain::WatchedDirectory {
                        id: row.get(0)?,
                        path: row.get(1)?,
                        created_at: row.get(2)?,
                        last_scanned_at: row.get(3)?,
                    })
                },
            )
            .map_err(infrastructure_error)
    }

    fn list(&self) -> PersistenceResult<Vec<crate::domain::WatchedDirectory>> {
        let connection = self.database.lock()?;
        let mut statement = connection
            .prepare(
                "SELECT id, path, created_at, last_scanned_at \
                 FROM watched_directory ORDER BY path",
            )
            .map_err(infrastructure_error)?;
        let rows = statement
            .query_map([], |row| {
                Ok(crate::domain::WatchedDirectory {
                    id: row.get(0)?,
                    path: row.get(1)?,
                    created_at: row.get(2)?,
                    last_scanned_at: row.get(3)?,
                })
            })
            .map_err(infrastructure_error)?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(infrastructure_error)
    }

    fn remove(&self, id: i64) -> PersistenceResult<()> {
        let connection = self.database.lock()?;
        let changed = connection
            .execute("DELETE FROM watched_directory WHERE id = ?1", [id])
            .map_err(infrastructure_error)?;
        expect_one(changed)
    }

    fn mark_scanned(&self, id: i64, scanned_at: &str) -> PersistenceResult<()> {
        let connection = self.database.lock()?;
        connection
            .execute(
                "UPDATE watched_directory SET last_scanned_at = ?2 WHERE id = ?1",
                params![id, scanned_at],
            )
            .map_err(infrastructure_error)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: &str = "2026-12-22T20:00:00Z";

    fn sample_media(path: &str) -> NewMedia {
        NewMedia {
            path: path.to_string(),
            file_name: "foto.jpg".to_string(),
            media_type: MediaType::Photo,
            file_size: 1234,
            width: Some(800),
            height: Some(600),
            duration_ms: None,
            taken_at: Some("2026-12-20T12:00:00Z".to_string()),
            imported_at: NOW.to_string(),
            hash: Some("abc123".to_string()),
            thumbnail_path: None,
            camera_make: Some("Canon".to_string()),
            camera_model: Some("Canon EOS R50".to_string()),
        }
    }

    #[test]
    fn media_round_trip_and_missing_mark() {
        let database = Database::open_in_memory().expect("banco");
        let repository = SqliteMediaRepository::new(&database);

        let inserted = repository
            .insert(&sample_media("/fotos/foto.jpg"))
            .expect("inserir");
        assert_eq!(inserted.media_type, MediaType::Photo);
        assert_eq!(
            repository
                .get_by_path("/fotos/foto.jpg")
                .expect("buscar por path"),
            Some(inserted.clone())
        );
        assert_eq!(repository.list().expect("listar").len(), 1);

        // Ausente: marca sem apagar; volta: limpa a marca.
        repository
            .mark_missing(inserted.id, NOW)
            .expect("marcar ausente");
        let missing = repository
            .get_by_id(inserted.id)
            .expect("buscar")
            .expect("registro preservado");
        assert_eq!(missing.missing_at.as_deref(), Some(NOW));
        repository.clear_missing(inserted.id).expect("limpar marca");
        assert_eq!(
            repository
                .get_by_id(inserted.id)
                .expect("buscar")
                .expect("existe")
                .missing_at,
            None
        );

        repository.delete(inserted.id).expect("apagar");
        assert_eq!(repository.get_by_id(inserted.id).expect("buscar"), None);
    }

    #[test]
    fn album_tag_favorite_collection_and_settings() {
        let database = Database::open_in_memory().expect("banco");
        let media = SqliteMediaRepository::new(&database)
            .insert(&sample_media("/fotos/foto.jpg"))
            .expect("inserir mídia");

        let albums = SqliteAlbumRepository::new(&database);
        let album = albums
            .create("Viagem", Some("férias"), NOW)
            .expect("criar álbum");
        albums
            .add_media(album.id, media.id, NOW)
            .expect("adicionar ao álbum");
        albums
            .add_media(album.id, media.id, NOW)
            .expect("repetir é idempotente");
        assert_eq!(albums.list().expect("listar álbuns").len(), 1);
        assert_eq!(
            albums.list_media(album.id).expect("mídias do álbum").len(),
            1
        );
        assert_eq!(albums.list().expect("contagem")[0].media_count, 1);
        albums
            .update(album.id, "Viagem 2026", None, NOW)
            .expect("editar álbum");
        assert_eq!(albums.list().expect("editado")[0].name, "Viagem 2026");
        albums
            .remove_media(album.id, media.id)
            .expect("remover mídia do álbum");
        assert!(albums.list_media(album.id).expect("vazio").is_empty());
        albums.delete(album.id).expect("excluir álbum");
        assert!(albums.list().expect("sem álbuns").is_empty());
        assert_eq!(
            SqliteMediaRepository::new(&database)
                .list()
                .expect("mídia preservada")
                .len(),
            1
        );

        let tags = SqliteTagRepository::new(&database);
        let tag = tags.create_or_get("  Viagem ", NOW).expect("criar tag");
        assert_eq!(tag.name, "viagem");
        assert_eq!(
            tags.create_or_get("VIAGEM", NOW).expect("tag existente").id,
            tag.id
        );
        tags.tag_media(media.id, tag.id).expect("marcar mídia");
        assert_eq!(
            tags.list_for_media(media.id).expect("tags da mídia").len(),
            1
        );
        assert_eq!(tags.list().expect("listar tags")[0].media_count, 1);
        assert_eq!(tags.list_media(tag.id).expect("filtrar por tag").len(), 1);
        assert_eq!(
            SqliteMediaRepository::new(&database)
                .get_by_id(media.id)
                .expect("mídia com tags")
                .expect("existe")
                .tags,
            vec!["viagem".to_string()]
        );
        tags.rename(tag.id, "Férias").expect("renomear tag");
        assert_eq!(tags.list().expect("renomeada")[0].name, "férias");
        tags.untag_media(media.id, tag.id)
            .expect("remover associação");
        assert!(tags.list_media(tag.id).expect("sem mídias").is_empty());
        tags.delete(tag.id).expect("excluir tag");
        assert!(tags.list().expect("sem tags").is_empty());

        let favorites = SqliteFavoriteRepository::new(&database);
        assert!(!favorites.is_favorite(media.id).expect("não favorito"));
        favorites.add(media.id, NOW).expect("favoritar");
        assert!(favorites.is_favorite(media.id).expect("favorito"));
        assert_eq!(favorites.list().expect("listar favoritos").len(), 1);
        favorites.remove(media.id).expect("desfavoritar");
        assert!(!favorites.is_favorite(media.id).expect("não favorito"));

        let collections = SqliteCollectionRepository::new(&database);
        collections
            .create("Viagens", "{\"tag\":\"viagem\"}", NOW)
            .expect("criar coleção");
        assert_eq!(collections.list().expect("listar coleções").len(), 1);

        let settings = SqliteSettingsRepository::new(&database);
        assert_eq!(settings.get("tema").expect("sem tema"), None);
        settings.set("tema", "escuro", NOW).expect("salvar tema");
        settings.set("tema", "claro", NOW).expect("atualizar tema");
        assert_eq!(
            settings.get("tema").expect("tema").as_deref(),
            Some("claro")
        );
    }

    #[test]
    fn search_combines_filters() {
        let database = Database::open_in_memory().expect("banco");
        let repository = SqliteMediaRepository::new(&database);
        let photo = repository
            .insert(&sample_media("/fotos/praia.jpg"))
            .expect("foto");
        let mut video = sample_media("/videos/praia.mp4");
        video.media_type = MediaType::Video;
        video.taken_at = Some("2025-01-10T12:00:00Z".to_string());
        video.camera_make = None;
        video.camera_model = None;
        repository.insert(&video).expect("vídeo");
        let tag = SqliteTagRepository::new(&database)
            .create_or_get("viagem", NOW)
            .expect("tag");
        SqliteTagRepository::new(&database)
            .tag_media(photo.id, tag.id)
            .expect("associar");
        SqliteFavoriteRepository::new(&database)
            .add(photo.id, NOW)
            .expect("favoritar");

        let by_name = repository
            .search(&MediaFilter {
                query: Some("PRAIA".to_string()),
                ..MediaFilter::default()
            })
            .expect("por nome");
        assert_eq!(by_name.len(), 2);
        let combined = repository
            .search(&MediaFilter {
                query: Some("praia".to_string()),
                media_type: Some(MediaType::Photo),
                date_from: Some("2026-01-01".to_string()),
                date_to: Some("2026-12-31".to_string()),
                tag: Some("viagem".to_string()),
                camera: Some("canon".to_string()),
                favorites_only: true,
                missing_only: false,
            })
            .expect("combinado");
        assert_eq!(combined.len(), 1);
        assert_eq!(combined[0].id, photo.id);
        assert!(combined[0].is_favorite);
        let none = repository
            .search(&MediaFilter {
                query: Some("praia".to_string()),
                media_type: Some(MediaType::Video),
                favorites_only: true,
                ..MediaFilter::default()
            })
            .expect("sem resultado");
        assert!(none.is_empty());
        // % do usuário é literal, não curinga.
        let literal = repository
            .search(&MediaFilter {
                query: Some("%".to_string()),
                ..MediaFilter::default()
            })
            .expect("literal");
        assert!(literal.is_empty());
    }

    #[test]
    fn search_page_limits_and_counts() {
        let database = Database::open_in_memory().expect("banco");
        let repository = SqliteMediaRepository::new(&database);
        for index in 0..5 {
            repository
                .insert(&sample_media(&format!("/fotos/{index}.jpg")))
                .expect("inserir");
        }
        let first = repository
            .search_page(&MediaFilter::default(), 2, 0)
            .expect("primeira página");
        assert_eq!(first.total, 5);
        assert_eq!(first.items.len(), 2);
        let last = repository
            .search_page(&MediaFilter::default(), 2, 4)
            .expect("última página");
        assert_eq!(last.items.len(), 1);
        assert_ne!(first.items[0].id, last.items[0].id);
        let clamped = repository
            .search_page(&MediaFilter::default(), 10_000, -5)
            .expect("limites");
        assert_eq!(clamped.limit, 200);
        assert_eq!(clamped.offset, 0);
    }

    #[test]
    fn deleting_media_cascades_links() {
        let database = Database::open_in_memory().expect("banco");
        let media_repository = SqliteMediaRepository::new(&database);
        let media = media_repository
            .insert(&sample_media("/fotos/foto.jpg"))
            .expect("inserir mídia");
        SqliteFavoriteRepository::new(&database)
            .add(media.id, NOW)
            .expect("favoritar");

        media_repository.delete(media.id).expect("apagar mídia");
        assert!(
            SqliteFavoriteRepository::new(&database)
                .list()
                .expect("favoritos")
                .is_empty(),
            "favorite deveria cair em CASCADE"
        );
    }
}
