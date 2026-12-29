import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import type { Media } from "../types/media";

/** Acesso aos comandos Tauri do catálogo. O frontend nunca acessa
 * arquivos nem banco diretamente. */
export function listMedia(): Promise<Media[]> {
  return invoke<Media[]>("list_media");
}

import { open, save } from "@tauri-apps/plugin-dialog";
import type { ImportSummary } from "../types/media";

export const PHOTO_EXTENSIONS = ["jpg", "jpeg", "png", "gif", "webp", "bmp"];
export const VIDEO_EXTENSIONS = ["mp4", "mov", "mkv", "webm", "avi", "m4v"];

/** Abre o seletor nativo de arquivos (PV-014). `null` = cancelado. */
export async function pickFiles(): Promise<string[] | null> {
  const selected = await open({
    multiple: true,
    title: "Importar fotos e vídeos",
    filters: [
      {
        name: "Fotos e vídeos",
        extensions: [...PHOTO_EXTENSIONS, ...VIDEO_EXTENSIONS],
      },
    ],
  });
  if (selected === null) return null;
  return Array.isArray(selected) ? selected : [selected];
}

export function importFiles(paths: string[]): Promise<ImportSummary> {
  return invoke<ImportSummary>("import_files", { paths });
}

/** Abre o seletor nativo de pasta (PV-015). `null` = cancelado. */
export async function pickDirectory(): Promise<string | null> {
  const selected = await open({
    directory: true,
    multiple: false,
    title: "Indexar pasta",
  });
  return typeof selected === "string" ? selected : null;
}

export function indexDirectory(path: string): Promise<ImportSummary> {
  return invoke<ImportSummary>("index_directory", { path });
}

import type { WatchedDirectory } from "../types/media";

export function listWatchedDirectories(): Promise<WatchedDirectory[]> {
  return invoke<WatchedDirectory[]>("list_watched_directories");
}

export function addWatchedDirectory(path: string): Promise<ImportSummary> {
  return invoke<ImportSummary>("add_watched_directory", { path });
}

export function removeWatchedDirectory(id: number): Promise<void> {
  return invoke<void>("remove_watched_directory", { id });
}

export function syncWatchedDirectories(): Promise<ImportSummary> {
  return invoke<ImportSummary>("sync_watched_directories");
}

import type { DuplicatesResult } from "../types/media";

export function findDuplicates(): Promise<DuplicatesResult> {
  return invoke<DuplicatesResult>("find_duplicates");
}

export function refreshMetadata(): Promise<ImportSummary> {
  return invoke<ImportSummary>("refresh_metadata");
}

const thumbnailCache = new Map<number, Promise<string | null>>();

/** Miniatura em cache (PV-019) como URL do asset protocol.
 * Falha/vídeo/ausente devolve `null` e o cartão mantém o placeholder. */
export function getThumbnail(mediaId: number): Promise<string | null> {
  let pending = thumbnailCache.get(mediaId);
  if (!pending) {
    pending = invoke<string | null>("get_thumbnail", { mediaId })
      .then((path) => (path ? convertFileSrc(path) : null))
      .catch(() => null)
      .then((url) => {
        // Falha/vídeo/ausente não fica cacheado a sessão inteira:
        // próxima montagem do cartão tenta de novo.
        if (!url) thumbnailCache.delete(mediaId);
        return url;
      });
    thumbnailCache.set(mediaId, pending);
  }
  return pending;
}

import type { Album } from "../types/media";

export function listAlbums(): Promise<Album[]> {
  return invoke<Album[]>("list_albums");
}

export function createAlbum(
  name: string,
  description: string | null,
): Promise<Album> {
  return invoke<Album>("create_album", { name, description });
}

export function updateAlbum(
  id: number,
  name: string,
  description: string | null,
): Promise<void> {
  return invoke<void>("update_album", { id, name, description });
}

export function deleteAlbum(id: number): Promise<void> {
  return invoke<void>("delete_album", { id });
}

export function listAlbumMedia(albumId: number): Promise<Media[]> {
  return invoke<Media[]>("list_album_media", { albumId });
}

export function addMediaToAlbum(
  albumId: number,
  mediaIds: number[],
): Promise<void> {
  return invoke<void>("add_media_to_album", { albumId, mediaIds });
}

export function removeMediaFromAlbum(
  albumId: number,
  mediaIds: number[],
): Promise<void> {
  return invoke<void>("remove_media_from_album", { albumId, mediaIds });
}

import type { Tag } from "../types/media";

export function listTags(): Promise<Tag[]> {
  return invoke<Tag[]>("list_tags");
}

export function createTag(name: string): Promise<Tag> {
  return invoke<Tag>("create_tag", { name });
}

export function renameTag(id: number, name: string): Promise<void> {
  return invoke<void>("rename_tag", { id, name });
}

export function deleteTag(id: number): Promise<void> {
  return invoke<void>("delete_tag", { id });
}

export function tagMedia(mediaIds: number[], name: string): Promise<Tag> {
  return invoke<Tag>("tag_media", { mediaIds, name });
}

export function untagMedia(mediaId: number, name: string): Promise<void> {
  return invoke<void>("untag_media", { mediaId, name });
}

export function listMediaByTag(tagId: number): Promise<Media[]> {
  return invoke<Media[]>("list_media_by_tag", { tagId });
}

export function setFavorite(mediaId: number, favorite: boolean): Promise<void> {
  return invoke<void>("set_favorite", { mediaId, favorite });
}

export function listFavorites(): Promise<Media[]> {
  return invoke<Media[]>("list_favorites");
}

import type { MediaFilter, MediaPage } from "../types/media";

export function searchMedia(filter: MediaFilter): Promise<Media[]> {
  return invoke<Media[]>("search_media", { filter });
}

/** URL do asset protocol para uma mídia catalogada (PV-024).
 * O backend só autoriza arquivos que estão no catálogo. */
export async function getMediaSrc(mediaId: number): Promise<string> {
  const path = await invoke<string>("authorize_media", { mediaId });
  return convertFileSrc(path);
}

export function searchMediaPage(
  filter: MediaFilter,
  limit: number,
  offset: number,
): Promise<MediaPage> {
  return invoke<MediaPage>("search_media_page", { filter, limit, offset });
}

import type { BackupInfo, RestoreInfo } from "../types/media";

/** Seletor nativo de destino do backup (PV-029). */
export async function pickBackupDestination(): Promise<string | null> {
  const selected = await save({
    title: "Criar backup do catálogo",
    defaultPath: "photovault-backup.pvbackup",
    filters: [{ name: "Backup do PhotoVault", extensions: ["pvbackup"] }],
  });
  return typeof selected === "string" ? selected : null;
}

/** Seletor nativo do arquivo de backup a restaurar (PV-029). */
export async function pickBackupFile(): Promise<string | null> {
  const selected = await open({
    multiple: false,
    title: "Restaurar backup do catálogo",
    filters: [{ name: "Backup do PhotoVault", extensions: ["pvbackup"] }],
  });
  return typeof selected === "string" ? selected : null;
}

export function exportBackup(path: string): Promise<BackupInfo> {
  return invoke<BackupInfo>("export_backup", { path });
}

export function restoreBackup(path: string): Promise<RestoreInfo> {
  return invoke<RestoreInfo>("restore_backup", { path });
}
